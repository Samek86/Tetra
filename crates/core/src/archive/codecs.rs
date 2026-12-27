//! The stream codecs of the tar family (`.tar.gz`, `.tar.xz`, ...) and of one-file `.gz`/`.zst`/
//! ... ([`pack_single`]/[`unpack_single`]), all pure Rust so they work the same on every system
//! instead of through Windows' libarchive (which is left with RAR alone).
//!
//! | codec | crate | Store | Fast | Normal | Max |
//! |-------|-------|-------|------|--------|-----|
//! | gzip | flate2 | 0 (stored blocks) | 1 | 6 | 9 |
//! | xz | lzma-rust2 | preset 0 | preset 1 | preset 6 | preset 9 |
//! | bzip2 | bzip2 (libbz2-rs-sys) | 1 | 1 | 6 | 9 |
//! | zstd | ruzstd | uncompressed frame | fastest | fastest | fastest |
//! | LZ4 | lz4_flex | independent 64 KiB blocks | same | linked 1 MiB | linked 4 MiB + checksum |
//! | brotli | brotli | quality 0 | quality 2 | quality 6 | quality 11 |
//!
//! The limits are the crates': ruzstd's encoder implements only its fastest level (roughly zstd
//! level 1) and stored, bzip2 and xz have no stored mode, and LZ4 has no levels at all. Decoding
//! has no such limits: every level of every codec reads back, multi-stream files included
//! (pigz/pbzip2 members, concatenated xz/zstd/LZ4 frames).
//!
//! Parallelism: xz encodes and decodes on several threads when the caller allows workers
//! (`XzWriterMt`/`XzReaderMt`); the other codecs are one stream by construction.

use super::mark::Mark;
use super::pack::{partial_file, publish, wants_split};
use super::split::{Source, SplitFile};
use super::{
    ArchiveDetail, ArchiveError, CompressSummary, CompressionLevel, CountingReader, ExtractOptions,
    ExtractProgress, ExtractSummary, PackOptions, SingleKind, VerifyOptions, VerifySummary, Watch,
    archive_kind,
};
use ruzstd::decoding::{FrameDecoder, StreamingDecoder};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::Ordering;

/// The codec a tar stream (or a one-file stream) is wrapped in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TarCodec {
    Plain,
    Gzip,
    Xz,
    Bzip2,
    Zstd,
    Lz4,
    Brotli,
}

/// A damaged stream as an `io::Error` whose detail is Tetra's, the library's English in the log.
fn damaged(what: &str, error: &dyn std::fmt::Display) -> io::Error {
    log::debug!("{what} stream could not be read: {error}");
    io::Error::new(io::ErrorKind::InvalidData, ArchiveDetail::DamagedData)
}

/// A reader that fails its first read with a stored error: a decoder that could not even start
/// (xz's multi-threaded reader reads the index up front) still fails where the others do, in
/// the reading, so the caller's error mapping is the same.
struct Failed(Option<io::Error>);

impl Read for Failed {
    fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
        Err(self.0.take().unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, ArchiveDetail::DamagedData)
        }))
    }
}

/// Decodes a tar stream of `codec` from `reader`. `workers` above 1 lets xz decode on several
/// threads (it seeks, which is why the reader must).
pub(super) fn tar_reader<'a, R: Read + Seek + 'a>(
    codec: TarCodec,
    reader: R,
    workers: usize,
) -> Box<dyn Read + 'a> {
    match codec {
        TarCodec::Plain => Box::new(reader),
        // Every member, not just the first: pigz writes several.
        TarCodec::Gzip => Box::new(flate2::read::MultiGzDecoder::new(reader)),
        TarCodec::Xz if workers > 1 => xz_reader_mt(reader, workers),
        TarCodec::Xz => Box::new(lzma_rust2::XzReader::new(reader, true)),
        // Every stream, not just the first: pbzip2 writes several.
        TarCodec::Bzip2 => Box::new(bzip2::read::MultiBzDecoder::new(reader)),
        TarCodec::Zstd => match ZstdReader::new(reader) {
            Ok(decoder) => Box::new(decoder),
            Err(error) => Box::new(Failed(Some(error))),
        },
        // Frame after frame, the legacy format and skippable frames included.
        TarCodec::Lz4 => Box::new(Lz4Reader::new(reader)),
        TarCodec::Brotli => Box::new(BrotliReader::new(reader)),
    }
}

/// Multi-threaded xz decode of one stream. Concatenated streams (and Stream Padding between
/// them) are valid xz, and the sizes of every Stream are already multiples of four, so empty
/// padding is enough: `XzReader` reads them. `XzReaderMt` does not: it matches the first
/// stream header against the last footer and fails. Those files take the single-thread reader
/// instead, so a `.tar.xz` of several streams still extracts when workers are allowed.
fn xz_reader_mt<'a, R: Read + Seek + 'a>(mut reader: R, workers: usize) -> Box<dyn Read + 'a> {
    match xz_is_single_stream(&mut reader) {
        Ok(true) => {
            if let Err(error) = reader.seek(SeekFrom::Start(0)) {
                return Box::new(Failed(Some(error)));
            }
            match lzma_rust2::XzReaderMt::new(reader, true, workers.min(256) as u32) {
                Ok(decoder) => Box::new(decoder),
                Err(error) => Box::new(Failed(Some(damaged("xz", &format!("{error:?}"))))),
            }
        }
        Ok(false) => {
            if let Err(error) = reader.seek(SeekFrom::Start(0)) {
                return Box::new(Failed(Some(error)));
            }
            Box::new(lzma_rust2::XzReader::new(reader, true))
        }
        Err(error) => {
            let _ = reader.seek(SeekFrom::Start(0));
            Box::new(Failed(Some(damaged("xz", &error))))
        }
    }
}

/// Whether `reader` holds one xz stream (trailing Stream Padding allowed). The last stream is
/// walked from the footer: if it does not start at the beginning of the file, another stream
/// sits in front of it. The reader is left wherever the walk stopped; the caller rewinds.
fn xz_is_single_stream<R: Read + Seek>(reader: &mut R) -> io::Result<bool> {
    let file_size = reader.seek(SeekFrom::End(0))?;
    let padding = xz_trailing_zeros(reader, file_size)?;
    if padding % 4 != 0 {
        return Err(damaged("xz", &"stream padding size not multiple of 4"));
    }
    let stream_end = file_size - padding;
    if stream_end < 32 {
        return Err(damaged(
            "xz",
            &"file too small to contain a valid XZ stream",
        ));
    }
    reader.seek(SeekFrom::Start(stream_end - 12))?;
    let mut footer = [0_u8; 12];
    reader.read_exact(&mut footer)?;
    if footer[10..] != *b"YZ" {
        return Err(damaged("xz", &"footer magic missing"));
    }
    let mut backward = [0_u8; 4];
    backward.copy_from_slice(&footer[4..8]);
    let backward_size = u32::from_le_bytes(backward);
    let index_size = u64::from(backward_size)
        .checked_add(1)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| damaged("xz", &"XZ index size overflow"))?;
    let index_start = stream_end
        .checked_sub(12)
        .and_then(|n| n.checked_sub(index_size))
        .ok_or_else(|| damaged("xz", &"XZ index size larger than file"))?;
    reader.seek(SeekFrom::Start(index_start))?;
    let mut indicator = [0_u8; 1];
    reader.read_exact(&mut indicator)?;
    if indicator[0] != 0 {
        return Err(damaged("xz", &"invalid XZ index indicator"));
    }
    let records = xz_vli(reader)?;
    let mut blocks = 0_u64;
    for _ in 0..records {
        let unpadded = xz_vli(reader)?;
        let _uncompressed = xz_vli(reader)?;
        let padded = unpadded
            .checked_add((4 - (unpadded % 4)) % 4)
            .ok_or_else(|| damaged("xz", &"XZ block position overflow"))?;
        blocks = blocks
            .checked_add(padded)
            .ok_or_else(|| damaged("xz", &"XZ block position overflow"))?;
    }
    let stream_start = index_start
        .checked_sub(blocks)
        .and_then(|n| n.checked_sub(12))
        .ok_or_else(|| damaged("xz", &"XZ stream start before the file"))?;
    Ok(stream_start == 0)
}

/// Trailing null bytes of an xz file (Stream Padding after the last Stream).
fn xz_trailing_zeros<R: Read + Seek>(reader: &mut R, file_size: u64) -> io::Result<u64> {
    let mut buffer = [0_u8; 4096];
    let mut end = file_size;
    while end > 0 {
        let len = usize::try_from(end.min(buffer.len() as u64)).unwrap_or(buffer.len());
        let start = end - len as u64;
        reader.seek(SeekFrom::Start(start))?;
        reader.read_exact(&mut buffer[..len])?;
        if let Some(last) = buffer[..len].iter().rposition(|&byte| byte != 0) {
            return Ok(file_size - (start + last as u64 + 1));
        }
        end = start;
    }
    Ok(file_size)
}

/// An xz variable-length integer (1 to 9 bytes).
fn xz_vli(reader: &mut impl Read) -> io::Result<u64> {
    let mut value = 0_u64;
    for i in 0..9 {
        let mut byte = [0_u8; 1];
        reader.read_exact(&mut byte)?;
        value |= u64::from(byte[0] & 0x7f) << (i * 7);
        if byte[0] & 0x80 == 0 {
            if i > 0 && byte[0] == 0 {
                return Err(damaged("xz", &"XZ integer encoding"));
            }
            return Ok(value);
        }
    }
    Err(damaged("xz", &"XZ integer encoding"))
}

/// A zstd stream, frame after frame (a parallel compressor writes several, and a skippable
/// frame may come first). ruzstd's decoder reads one frame; the next starts where it ended.
struct ZstdReader<R: Read> {
    decoder: Option<StreamingDecoder<BufReader<R>, FrameDecoder>>,
}

impl<R: Read> ZstdReader<R> {
    fn new(reader: R) -> io::Result<Self> {
        let decoder =
            StreamingDecoder::new(BufReader::new(reader)).map_err(|e| damaged("zstd", &e))?;
        Ok(Self {
            decoder: Some(decoder),
        })
    }
}

impl<R: Read> Read for ZstdReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let Some(decoder) = self.decoder.as_mut() else {
                return Ok(0);
            };
            let n = decoder.read(buf).map_err(|e| damaged("zstd", &e))?;
            if n > 0 || buf.is_empty() {
                return Ok(n);
            }
            // A frame ended: another follows while bytes are left. Trailing garbage fails
            // starting the next frame, as damage, instead of being silently dropped.
            let Some(decoder) = self.decoder.take() else {
                return Ok(0);
            };
            let (mut source, frame) = decoder.into_parts();
            if source.fill_buf()?.is_empty() {
                return Ok(0);
            }
            self.decoder = Some(
                StreamingDecoder::new_with_decoder(source, frame)
                    .map_err(|e| damaged("zstd", &e))?,
            );
        }
    }
}

/// An LZ4 stream, frame after frame. lz4_flex's decoder reads one frame and then reports the
/// end, even when another frame (or a skippable frame) follows; a parallel compressor and a
/// file of several `.lz4` laid end to end both write that. The legacy format is one frame
/// that runs to the end of the file, as the format itself has it.
struct Lz4Reader<R: Read> {
    decoder: lz4_flex::frame::FrameDecoder<BufReader<R>>,
    started: bool,
}

impl<R: Read> Lz4Reader<R> {
    fn new(reader: R) -> Self {
        Self {
            decoder: lz4_flex::frame::FrameDecoder::new(BufReader::new(reader)),
            started: false,
        }
    }
}

/// The payload size of a skippable LZ4 frame, if `error` is that frame's header. The decoder
/// has already consumed the eight-byte header; the caller skips the payload.
fn lz4_skippable_len(error: &io::Error) -> Option<u32> {
    match error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<lz4_flex::frame::Error>())
    {
        Some(lz4_flex::frame::Error::SkippableFrame(len)) => Some(*len),
        _ => None,
    }
}

/// Drops `n` bytes from `reader`, or fails if the stream ends first.
fn skip_exact(reader: &mut impl Read, mut n: u64) -> io::Result<()> {
    let mut buf = [0_u8; 4096];
    while n > 0 {
        let want = usize::try_from(n.min(buf.len() as u64)).unwrap_or(buf.len());
        let got = reader.read(&mut buf[..want])?;
        if got == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "lz4 skippable frame truncated",
            ));
        }
        n -= got as u64;
    }
    Ok(())
}

impl<R: Read> Read for Lz4Reader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if !self.started {
            self.started = true;
            // A zero-byte file is a truncated archive, not an empty one: the decoder
            // alone would report a clean end for it.
            if self.decoder.get_mut().fill_buf()?.is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "lz4 stream is empty",
                ));
            }
        }
        loop {
            match self.decoder.read(buf) {
                Ok(0) if buf.is_empty() => return Ok(0),
                Ok(0) => {
                    // A frame ended. Another follows while bytes are left; the same decoder
                    // starts it on the next read, because it cleared the frame it finished.
                    if self.decoder.get_mut().fill_buf()?.is_empty() {
                        return Ok(0);
                    }
                }
                Ok(n) => return Ok(n),
                Err(error) => {
                    let Some(len) = lz4_skippable_len(&error) else {
                        return Err(error);
                    };
                    skip_exact(self.decoder.get_mut(), u64::from(len))?;
                }
            }
        }
    }
}

/// Heap cells for the brotli decoder. The crate's `Decompressor` reads ahead into its own
/// buffer and drops the leftover on `into_inner`, so a second stream that fitted there would
/// vanish. Decoding here keeps that leftover for the next stream.
#[derive(Default)]
struct BrotliAlloc;

/// One allocated cell of the brotli decoder.
#[derive(Default)]
struct BrotliMem<T>(Vec<T>);

impl<T> brotli::SliceWrapper<T> for BrotliMem<T> {
    fn slice(&self) -> &[T] {
        &self.0
    }
}

impl<T> brotli::SliceWrapperMut<T> for BrotliMem<T> {
    fn slice_mut(&mut self) -> &mut [T] {
        &mut self.0
    }
}

impl<T: Clone + Default> brotli::Allocator<T> for BrotliAlloc {
    type AllocatedMemory = BrotliMem<T>;

    fn alloc_cell(&mut self, len: usize) -> Self::AllocatedMemory {
        BrotliMem(vec![T::default(); len])
    }

    fn free_cell(&mut self, _data: Self::AllocatedMemory) {}
}

/// A fresh decoder state for one brotli stream.
fn brotli_state() -> brotli::BrotliState<BrotliAlloc, BrotliAlloc, BrotliAlloc> {
    brotli::BrotliState::new(BrotliAlloc, BrotliAlloc, BrotliAlloc)
}

/// A brotli stream, and the next one after it if the file holds several back to back.
struct BrotliReader<R: Read> {
    source: BufReader<R>,
    state: brotli::BrotliState<BrotliAlloc, BrotliAlloc, BrotliAlloc>,
    input: Vec<u8>,
    input_offset: usize,
    /// The current stream ended; the next read either starts another or reports EOF.
    ended: bool,
    /// The source gave every byte it has; the decoder may still hold output to drain.
    source_eof: bool,
    eof: bool,
}

impl<R: Read> BrotliReader<R> {
    fn new(reader: R) -> Self {
        Self {
            source: BufReader::new(reader),
            state: brotli_state(),
            input: Vec::new(),
            input_offset: 0,
            ended: false,
            source_eof: false,
            eof: false,
        }
    }

    /// Pulls more compressed bytes, keeping any leftover the decoder has not consumed.
    /// `false` when the source is exhausted.
    fn fill(&mut self) -> io::Result<bool> {
        if self.source_eof {
            return Ok(false);
        }
        // What the decoder consumed goes: keeping it would grow the buffer by a
        // chunk at a time to the whole compressed file. The unconsumed tail stays,
        // at the front, and the offset starts over with it.
        if self.input_offset > 0 {
            self.input.drain(..self.input_offset);
            self.input_offset = 0;
        }
        let start = self.input.len();
        self.input.resize(start + 8192, 0);
        let n = self.source.read(&mut self.input[start..])?;
        self.input.truncate(start + n);
        self.source_eof = n == 0;
        Ok(n > 0)
    }
}

impl<R: Read> Read for BrotliReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() || self.eof {
            return Ok(0);
        }
        loop {
            if self.ended {
                // A stream ended. Another follows while compressed bytes remain; trailing
                // garbage fails starting that stream, as damage, instead of being dropped.
                if self.input_offset >= self.input.len() && !self.fill()? {
                    self.eof = true;
                    return Ok(0);
                }
                self.state = brotli_state();
                self.ended = false;
            }
            // Even with no input left the decoder is called: it may hold a whole stream's
            // output internally after consuming every compressed byte at once.
            let mut available_in = self.input.len().saturating_sub(self.input_offset);
            if available_in == 0 {
                self.fill()?;
                available_in = self.input.len().saturating_sub(self.input_offset);
            }
            let mut available_out = buf.len();
            let mut output_offset = 0;
            match brotli::BrotliDecompressStream(
                &mut available_in,
                &mut self.input_offset,
                &self.input,
                &mut available_out,
                &mut output_offset,
                buf,
                &mut 0,
                &mut self.state,
            ) {
                brotli::BrotliResult::NeedsMoreInput => {
                    if output_offset > 0 {
                        return Ok(output_offset);
                    }
                    if !self.fill()? {
                        return Err(damaged("brotli", &"truncated stream"));
                    }
                }
                brotli::BrotliResult::NeedsMoreOutput => return Ok(output_offset),
                brotli::BrotliResult::ResultSuccess => {
                    self.ended = true;
                    if output_offset > 0 {
                        return Ok(output_offset);
                    }
                }
                brotli::BrotliResult::ResultFailure => {
                    return Err(damaged("brotli", &"invalid stream"));
                }
            }
        }
    }
}

/// Encodes a tar stream (or a one-file stream) into `out` at `level`; `workers` above 1 lets xz
/// encode on several threads. [`TarWriter::finish`] must be called: dropping one leaves the
/// stream unfinished (the partial file it was going into is deleted by the caller then).
pub(super) enum TarWriter {
    Plain(BufWriter<File>),
    Gzip(flate2::write::GzEncoder<BufWriter<File>>),
    Xz(lzma_rust2::XzWriter<BufWriter<File>>),
    XzMt(Box<lzma_rust2::XzWriterMt<BufWriter<File>>>),
    Bzip2(bzip2::write::BzEncoder<BufWriter<File>>),
    Zstd(ZstdWriter),
    Lz4(lz4_flex::frame::FrameEncoder<BufWriter<File>>),
    // Captured: brotli's into_inner swallows the final flush's error (a full disk
    // would publish a truncated archive as success), so the error is kept aside.
    Brotli(Box<brotli::CompressorWriter<Captured<BufWriter<File>>>>),
}

/// xz's options at `level`; `block_size` is what the multi-threaded writer splits the stream
/// into (it refuses to start without one).
fn xz_options(level: CompressionLevel, workers: usize) -> lzma_rust2::XzOptions {
    let preset = match level {
        CompressionLevel::Store => 0,
        CompressionLevel::Fast => 1,
        CompressionLevel::Normal => 6,
        CompressionLevel::Max => 9,
    };
    let mut options = lzma_rust2::XzOptions::with_preset(preset);
    if workers > 1 {
        // At least the dictionary, as the crate clamps it; 8 MiB blocks keep several workers
        // busy without giving up much ratio.
        options.set_block_size(std::num::NonZeroU64::new(8 << 20));
    }
    options
}

/// An xz writer's error: the system's own (a full disk) as it is, the library's English as
/// Tetra's detail, with the original in the log.
fn lzma_error(error: io::Error) -> io::Error {
    if error.raw_os_error().is_some() {
        return error;
    }
    log::debug!("xz stream could not be written: {error}");
    io::Error::new(io::ErrorKind::InvalidData, ArchiveDetail::DamagedData)
}

pub(super) fn tar_writer(
    codec: TarCodec,
    level: CompressionLevel,
    workers: usize,
    out: BufWriter<File>,
) -> io::Result<TarWriter> {
    Ok(match codec {
        TarCodec::Plain => TarWriter::Plain(out),
        TarCodec::Gzip => {
            let level = match level {
                CompressionLevel::Store => 0,
                CompressionLevel::Fast => 1,
                CompressionLevel::Normal => 6,
                CompressionLevel::Max => 9,
            };
            TarWriter::Gzip(flate2::write::GzEncoder::new(
                out,
                flate2::Compression::new(level),
            ))
        }
        TarCodec::Xz if workers > 1 => TarWriter::XzMt(Box::new(
            lzma_rust2::XzWriterMt::new(out, xz_options(level, workers), workers.min(256) as u32)
                .map_err(lzma_error)?,
        )),
        TarCodec::Xz => {
            TarWriter::Xz(lzma_rust2::XzWriter::new(out, xz_options(level, 1)).map_err(lzma_error)?)
        }
        TarCodec::Bzip2 => {
            let level = match level {
                CompressionLevel::Store | CompressionLevel::Fast => 1,
                CompressionLevel::Normal => 6,
                CompressionLevel::Max => 9,
            };
            TarWriter::Bzip2(bzip2::write::BzEncoder::new(
                out,
                bzip2::Compression::new(level),
            ))
        }
        TarCodec::Zstd => TarWriter::Zstd(ZstdWriter::new(out, level)?),
        TarCodec::Lz4 => {
            use lz4_flex::frame::{BlockMode, BlockSize, FrameEncoder, FrameInfo};
            // LZ4 has no levels; what can be traded is the block size and whether blocks may
            // refer back into the ones before them.
            let info = match level {
                CompressionLevel::Store | CompressionLevel::Fast => FrameInfo::new()
                    .block_size(BlockSize::Max64KB)
                    .block_mode(BlockMode::Independent),
                CompressionLevel::Normal => FrameInfo::new()
                    .block_size(BlockSize::Max1MB)
                    .block_mode(BlockMode::Linked),
                CompressionLevel::Max => FrameInfo::new()
                    .block_size(BlockSize::Max4MB)
                    .block_mode(BlockMode::Linked)
                    .content_checksum(true),
            };
            TarWriter::Lz4(FrameEncoder::with_frame_info(info, out))
        }
        TarCodec::Brotli => {
            let quality = match level {
                CompressionLevel::Store => 0,
                CompressionLevel::Fast => 2,
                CompressionLevel::Normal => 6,
                CompressionLevel::Max => 11,
            };
            // lgwin 22 is the largest window every brotli decoder takes.
            TarWriter::Brotli(Box::new(brotli::CompressorWriter::new(
                Captured {
                    inner: out,
                    error: None,
                },
                8192,
                quality,
                22,
            )))
        }
    })
}

impl TarWriter {
    /// Ends the stream and flushes the file under it.
    pub(super) fn finish(self) -> io::Result<()> {
        let mut out = match self {
            Self::Plain(out) => out,
            Self::Gzip(encoder) => encoder.finish()?,
            Self::Xz(encoder) => encoder.finish().map_err(lzma_error)?,
            Self::XzMt(encoder) => encoder.finish().map_err(lzma_error)?,
            Self::Bzip2(encoder) => encoder.finish()?,
            Self::Zstd(writer) => return writer.finish(),
            Self::Lz4(encoder) => encoder
                .finish()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?,
            Self::Brotli(encoder) => {
                let captured = encoder.into_inner();
                if let Some(error) = captured.error {
                    return Err(error);
                }
                captured.inner
            }
        };
        out.flush()
    }
}

impl Write for TarWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(w) => w.write(buf),
            Self::Gzip(w) => w.write(buf),
            Self::Xz(w) => w.write(buf).map_err(lzma_error),
            Self::XzMt(w) => w.write(buf).map_err(lzma_error),
            Self::Bzip2(w) => w.write(buf),
            Self::Zstd(w) => w.write(buf),
            Self::Lz4(w) => w.write(buf),
            Self::Brotli(w) => w.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(w) => w.flush(),
            Self::Gzip(w) => w.flush(),
            Self::Xz(w) => w.flush().map_err(lzma_error),
            Self::XzMt(w) => w.flush().map_err(lzma_error),
            Self::Bzip2(w) => w.flush(),
            Self::Zstd(w) => w.flush(),
            Self::Lz4(w) => w.flush(),
            Self::Brotli(w) => w.flush(),
        }
    }
}

/// A reader/writer that keeps its first error instead of returning it: ruzstd's encoder unwraps
/// the errors of both ends, so it is fed ends that never fail and the real error is taken out
/// afterwards.
pub(super) struct Captured<T> {
    inner: T,
    error: Option<io::Error>,
}

impl<R: Read> Read for Captured<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.inner.read(buf) {
            Ok(n) => Ok(n),
            Err(error) => {
                self.error.get_or_insert(error);
                Ok(0)
            }
        }
    }
}

impl<W: Write> Write for Captured<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // All of it or the error is kept: a partial write reported as whole would
        // silently drop the rest of the stream.
        match self.inner.write_all(buf) {
            Ok(()) => Ok(buf.len()),
            Err(error) => {
                self.error.get_or_insert(error);
                Ok(buf.len())
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        if let Err(error) = self.inner.flush() {
            self.error.get_or_insert(error);
        }
        Ok(())
    }
}

/// Writing a zstd stream. ruzstd's encoder pulls from a reader instead of being pushed to, so
/// it runs on its own thread behind a pipe; the tar (or the one file) is written into the pipe.
pub(super) struct ZstdWriter {
    pipe: Option<io::PipeWriter>,
    thread: Option<std::thread::JoinHandle<io::Result<()>>>,
}

impl ZstdWriter {
    fn new(out: BufWriter<File>, level: CompressionLevel) -> io::Result<Self> {
        let (reader, writer) = io::pipe()?;
        let level = match level {
            CompressionLevel::Store => ruzstd::encoding::CompressionLevel::Uncompressed,
            // The only compressing level ruzstd's encoder implements.
            _ => ruzstd::encoding::CompressionLevel::Fastest,
        };
        let thread = std::thread::Builder::new()
            .name("zstd-pack".to_owned())
            .spawn(move || {
                let mut compressor = ruzstd::encoding::FrameCompressor::new(level);
                compressor.set_source(Captured {
                    inner: reader,
                    error: None,
                });
                compressor.set_drain(Captured {
                    inner: out,
                    error: None,
                });
                compressor.compress();
                let source_error = compressor.take_source().and_then(|s| s.error);
                let mut drain = compressor.take_drain();
                let drain_error = drain.as_mut().and_then(|d| d.error.take());
                if let Some(drain) = drain.as_mut() {
                    drain.inner.flush()?;
                }
                match (source_error, drain_error) {
                    (Some(error), _) | (None, Some(error)) => Err(error),
                    (None, None) => Ok(()),
                }
            })?;
        Ok(Self {
            pipe: Some(writer),
            thread: Some(thread),
        })
    }

    /// Closes the pipe and waits for the encoder, whose error (a full disk, say) is the result.
    fn finish(mut self) -> io::Result<()> {
        drop(self.pipe.take());
        match self.thread.take().map(std::thread::JoinHandle::join) {
            Some(Ok(result)) => result,
            Some(Err(_)) => Err(io::Error::other("zstd encoder thread panicked")),
            None => Ok(()),
        }
    }
}

impl Write for ZstdWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let Some(pipe) = self.pipe.as_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "zstd stream closed",
            ));
        };
        match pipe.write(buf) {
            Ok(n) => Ok(n),
            // The encoder thread ended: its error is the real one (the pipe only says so).
            Err(error) => Err(self.finish_error().unwrap_or(error)),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.pipe.as_mut() {
            Some(pipe) => pipe.flush(),
            None => Ok(()),
        }
    }
}

impl ZstdWriter {
    /// The encoder thread's error, if it has ended with one. Consumes the thread either way
    /// once it has ended; a thread still running is left for [`Self::finish`].
    fn finish_error(&mut self) -> Option<io::Error> {
        if !self
            .thread
            .as_ref()
            .is_some_and(std::thread::JoinHandle::is_finished)
        {
            return None;
        }
        drop(self.pipe.take());
        match self.thread.take().map(std::thread::JoinHandle::join) {
            Some(Ok(Err(error))) => Some(error),
            Some(Err(_)) => Some(io::Error::other("zstd encoder thread panicked")),
            _ => None,
        }
    }
}

impl Drop for ZstdWriter {
    fn drop(&mut self) {
        // Unfinished (cancelled, or a write failed): close the pipe so the encoder ends, and
        // wait for it, so it isn't writing into the partial file while it is deleted.
        drop(self.pipe.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

// ───────────────────────── One file by itself ─────────────────────────

/// The one-file codec a file called `name` is, by its extension; `None` for an archive (a
/// `.tar.gz` is an archive, not a `.gz`) and for anything else.
pub fn single_kind(name: &str) -> Option<SingleKind> {
    if archive_kind(name).is_some() {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    [
        (".gzip", SingleKind::Gzip),
        (".gz", SingleKind::Gzip),
        (".bzip2", SingleKind::Bzip2),
        (".bz2", SingleKind::Bzip2),
        (".xz", SingleKind::Xz),
        (".zstd", SingleKind::Zstd),
        (".zst", SingleKind::Zstd),
        (".lz4", SingleKind::Lz4),
        (".brotli", SingleKind::Brotli),
        (".br", SingleKind::Brotli),
    ]
    .into_iter()
    .find_map(|(suffix, kind)| lower.ends_with(suffix).then_some(kind))
}

/// Opens a one-file stream, joining its volumes when `source` is the first of a split set
/// (`x.gz.001`, `x.gz.002`...) another tool made. [`pack_single`] itself does not split.
fn open_single(source: &Path, kind: SingleKind) -> Result<Source, ArchiveError> {
    let file = File::open(source).map_err(|source_error| ArchiveError::Open {
        path: source.to_path_buf(),
        source: source_error,
    })?;
    let name = source
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    let Some((prefix, width, number)) = name.rfind('.').and_then(|dot| {
        let digits = &name[dot + 1..];
        ((3..=6).contains(&digits.len())
            && digits.bytes().all(|b| b.is_ascii_digit())
            && single_kind(&name[..dot]) == Some(kind))
        .then(|| {
            (
                name[..=dot].to_owned(),
                digits.len(),
                digits.parse::<u32>().unwrap_or(1),
            )
        })
    }) else {
        return Ok(Source::Plain(file));
    };
    drop(file);
    let volume = |n: u32| source.with_file_name(format!("{prefix}{n:0width$}"));
    let mut paths = vec![source.to_path_buf()];
    let mut n = number.saturating_add(1);
    let next = loop {
        let path = volume(n);
        if !path.is_file() {
            break path;
        }
        paths.push(path);
        n += 1;
    };
    // A gap with more volumes past it is a missing part, as for a split archive.
    if (n + 1..=n + 16).any(|later| volume(later).is_file()) {
        return Err(ArchiveError::MissingPart { path: next });
    }
    Ok(Source::Split(SplitFile::joined(paths)?))
}

/// Compresses the one file `source` into `dest` (`.gz`, `.zst`...), like [`super::pack`]:
/// written to a partial name and published, never overwriting, deleted on cancel or failure.
/// A folder is refused; a password is [`ArchiveError::PackPasswordUnsupported`]; a split is
/// [`ArchiveError::PackSplitUnsupported`]. Already-made volumes (`x.gz.001`...) are still read.
#[expect(clippy::too_many_lines, reason = "one stream, every step in order")]
pub fn pack_single(
    source: &Path,
    dest: &Path,
    kind: SingleKind,
    opts: &PackOptions<'_>,
) -> Result<CompressSummary, ArchiveError> {
    crate::fs::debug_assert_not_ui_thread("pack_single", dest);
    if opts.password().is_some() {
        return Err(ArchiveError::PackPasswordUnsupported {
            format: kind.label(),
        });
    }
    if wants_split(opts) {
        return Err(ArchiveError::PackSplitUnsupported {
            format: kind.label(),
        });
    }
    let mut input = File::open(source).map_err(|source_error| ArchiveError::Open {
        path: source.to_path_buf(),
        source: source_error,
    })?;
    let meta = input
        .metadata()
        .map_err(|source_error| ArchiveError::Open {
            path: source.to_path_buf(),
            source: source_error,
        })?;
    if !meta.is_file() {
        return Err(ArchiveError::WriteArchive {
            format: kind.label(),
            source: io::Error::new(io::ErrorKind::InvalidInput, "not a file"),
        });
    }
    if dest.exists() {
        return Err(ArchiveError::Exists {
            path: dest.to_path_buf(),
        });
    }
    let (partial, file) = partial_file(dest)?;
    let mut progress = ExtractProgress {
        total: meta.len(),
        ..ExtractProgress::default()
    };
    let result = (|| -> io::Result<bool> {
        let mut writer = tar_writer(
            kind.codec(),
            opts.level,
            opts.workers,
            BufWriter::with_capacity(256 * 1024, file),
        )?;
        let mut buf = vec![0_u8; 256 * 1024];
        loop {
            if opts.cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }
            let n = input.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            progress.done += n as u64;
            (opts.progress)(progress);
        }
        writer.finish()?;
        Ok(true)
    })();
    let result = match result {
        Ok(true) if opts.verify => {
            // The bar is at its end; repeating it lets a paused job wait here too.
            progress.done = progress.total;
            progress.files = 1;
            match verify_single(
                &partial,
                kind,
                &VerifyOptions {
                    cancel: opts.cancel,
                    progress: &|_| (opts.progress)(progress),
                    decode_legacy: &|raw| String::from_utf8_lossy(raw).into_owned(),
                    local_time: opts.local_time,
                    password: None,
                    workers: opts.workers,
                },
            ) {
                Ok(summary) => Ok(!summary.cancelled),
                Err(error) => {
                    let _ = fs::remove_file(&partial);
                    return Err(error);
                }
            }
        }
        result => result,
    };
    match result {
        Ok(true) => {
            publish(&partial, dest)?;
            progress.files = 1;
            (opts.progress)(progress);
            Ok(CompressSummary {
                files: 1,
                ..CompressSummary::default()
            })
        }
        Ok(false) => {
            let _ = fs::remove_file(&partial);
            Ok(CompressSummary {
                cancelled: true,
                ..CompressSummary::default()
            })
        }
        Err(source) => {
            let _ = fs::remove_file(&partial);
            Err(ArchiveError::WriteArchive {
                format: kind.label(),
                source,
            })
        }
    }
}

/// Decompresses the one-file stream `source` into the file `dest`, with the rules of
/// [`super::extract`]: an existing `dest` is left alone and counted as skipped, a cancelled or
/// damaged stream leaves no partial file, and the mark of the web comes with it.
pub fn unpack_single(
    source: &Path,
    dest: &Path,
    kind: SingleKind,
    opts: &ExtractOptions<'_>,
) -> Result<ExtractSummary, ArchiveError> {
    crate::fs::debug_assert_not_ui_thread("unpack_single", dest);
    if dest.exists() {
        return Ok(ExtractSummary {
            skipped_existing: 1,
            ..ExtractSummary::default()
        });
    }
    let total = fs::metadata(source).map_or(0, |meta| meta.len());
    let file = open_single(source, kind)?;
    let watch = Watch {
        cancel: opts.cancel,
        tick: &|_| {},
    };
    let counting = CountingReader::new(file, watch);
    let read = counting.read_counter();
    let mut decoder = tar_reader(kind.codec(), counting, opts.workers);
    let (partial, out) = partial_file(dest)?;
    let mut progress = ExtractProgress {
        total,
        ..ExtractProgress::default()
    };
    let result = (|| -> io::Result<()> {
        let mut out = BufWriter::with_capacity(256 * 1024, out);
        let mut buf = vec![0_u8; 256 * 1024];
        loop {
            let n = decoder.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            progress.done = read.load(Ordering::Relaxed);
            (opts.progress)(progress);
        }
        out.flush()
    })();
    if opts.cancel.load(Ordering::Relaxed) {
        let _ = fs::remove_file(&partial);
        return Ok(ExtractSummary {
            cancelled: true,
            ..ExtractSummary::default()
        });
    }
    match result {
        Ok(()) => {
            Mark::of(source).put(&partial);
            match publish(&partial, dest) {
                Ok(()) => {
                    progress.done = total;
                    progress.files = 1;
                    (opts.progress)(progress);
                    Ok(ExtractSummary {
                        files: 1,
                        ..ExtractSummary::default()
                    })
                }
                // Something by that name appeared while it was being written: left alone.
                Err(ArchiveError::Exists { .. }) => Ok(ExtractSummary {
                    skipped_existing: 1,
                    ..ExtractSummary::default()
                }),
                Err(error) => Err(error),
            }
        }
        Err(source_error) => {
            let _ = fs::remove_file(&partial);
            Err(ArchiveError::Read {
                path: dest.to_path_buf(),
                source: source_error,
            })
        }
    }
}

/// Reads a one-file stream through without writing it: decoded to its end, the codec's own
/// checksum held against it where it has one. The one-file half of [`super::verify`].
pub fn verify_single(
    source: &Path,
    kind: SingleKind,
    opts: &VerifyOptions<'_>,
) -> Result<VerifySummary, ArchiveError> {
    crate::fs::debug_assert_not_ui_thread("verify_single", source);
    let total = fs::metadata(source).map_or(0, |meta| meta.len());
    let file = open_single(source, kind)?;
    let watch = Watch {
        cancel: opts.cancel,
        tick: &|_| {},
    };
    let counting = CountingReader::new(file, watch);
    let read = counting.read_counter();
    let mut decoder = tar_reader(kind.codec(), counting, opts.workers);
    let mut progress = ExtractProgress {
        total,
        ..ExtractProgress::default()
    };
    let mut bytes = 0_u64;
    let mut buf = vec![0_u8; 256 * 1024];
    loop {
        if opts.cancel.load(Ordering::Relaxed) {
            return Ok(VerifySummary {
                files: 0,
                dirs: 0,
                bytes,
                cancelled: true,
            });
        }
        match decoder.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                bytes += n as u64;
                progress.done = read.load(Ordering::Relaxed);
                (opts.progress)(progress);
            }
            Err(_) if opts.cancel.load(Ordering::Relaxed) => {
                return Ok(VerifySummary {
                    files: 0,
                    dirs: 0,
                    bytes,
                    cancelled: true,
                });
            }
            Err(source_error) => {
                return Err(ArchiveError::Read {
                    path: source.to_path_buf(),
                    source: source_error,
                });
            }
        }
    }
    progress.done = total;
    progress.files = 1;
    (opts.progress)(progress);
    Ok(VerifySummary {
        files: 1,
        dirs: 0,
        bytes,
        cancelled: false,
    })
}

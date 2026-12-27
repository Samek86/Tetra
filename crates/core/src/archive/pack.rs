//! Making archives: [`pack`], the one way in for every format Tetra writes.
//!
//! - zip: deflate at the level asked (stored for what deflate can't shrink, as always), AES-256
//!   with a password. Names stay readable, as in every zip.
//! - 7z: LZMA2 solid blocks (COPY when stored), AES-256 with a password, the header encrypted
//!   too when names are to be hidden. Blocks are prepared side by side when workers allow it
//!   (`sevenz_rust2::prepare_block`); a block is at most [`BLOCK_BYTES`] of content, so the
//!   memory held is roughly the compressed size of one block per worker. One file bigger than
//!   that streams instead, with LZMA2 itself on several threads.
//! - the tar family: one stream through its codec (`codecs`), which is also where xz gets its
//!   threads. No password: tar has none of its own. No split into volumes either: zip and 7z
//!   are the formats [`pack`] cuts.
//!
//! Whatever the format: links and junctions are skipped and named in the summary, never
//! followed; the archive is written to a partial name beside the destination and published by
//! hard link, so an existing destination is never overwritten and a cancelled or failed job
//! leaves nothing behind. A partial left by a crash stays, and a number is added to the name.

use super::codecs::tar_writer;
use super::{
    Adding, ArchiveError, ArchiveKind, CompressSummary, CompressionLevel, Entry, ExtractProgress,
    Lock, PackOptions, VerifyOptions, collect, total_size, verify, write_zip,
};
use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
use sevenz_rust2::{
    ArchiveEntry, ArchiveWriter, EncoderConfiguration, EncoderMethod, Password, SourceReader,
};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Most content in one 7z solid block. Bigger blocks squeeze a little more and hold a lot more
/// memory while they are prepared off-thread; 128 MiB is where the trade stops paying.
const BLOCK_BYTES: u64 = 128 << 20;
/// Most entries in one 7z block: bounds the files open at once while a block is prepared.
const BLOCK_ENTRIES: usize = 256;

/// Whether [`PackOptions::split_size`] asks for volumes (`None` and zero do not).
pub(super) fn wants_split(opts: &PackOptions<'_>) -> bool {
    opts.split_size.is_some_and(|size| size > 0)
}

/// What a writer made, before it is published.
struct Packed {
    files: u64,
    dirs: u64,
    skipped: Vec<PathBuf>,
    cancelled: bool,
}

/// The first partial name beside `dest` that isn't there yet (`dest.partial`, then
/// `dest.1.partial`...), opened for writing. One already there stays, whoever made it (this
/// program before a crash, or another): it isn't this job's to delete.
pub(super) fn partial_file(dest: &Path) -> Result<(PathBuf, File), ArchiveError> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    let name = dest
        .file_name()
        .map_or_default(std::ffi::OsStr::to_os_string);
    let mut n = 0_u32;
    loop {
        let mut partial_name = name.clone();
        partial_name.push(match n {
            0 => ".partial".to_owned(),
            n => format!(".{n}.partial"),
        });
        let partial = dest.with_file_name(partial_name);
        match options.open(&partial) {
            Ok(file) => return Ok((partial, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && n < 1000 => n += 1,
            Err(source) => {
                return Err(ArchiveError::Create {
                    // Told by the name the user knows, not by the temporary one.
                    path: dest.to_path_buf(),
                    source,
                });
            }
        }
    }
}

/// Publishes a finished partial file as `dest`, by hard link, not rename: a destination that
/// appeared while the archive was being written is never replaced (rename would overwrite it).
/// The partial name is removed either way.
pub(super) fn publish(partial: &Path, dest: &Path) -> Result<(), ArchiveError> {
    match fs::hard_link(partial, dest) {
        Ok(()) => {
            let _ = fs::remove_file(partial);
            Ok(())
        }
        Err(source) if source.kind() == io::ErrorKind::AlreadyExists => {
            let _ = fs::remove_file(partial);
            Err(ArchiveError::Exists {
                path: dest.to_path_buf(),
            })
        }
        Err(_) => {
            // FAT32/exFAT and some network drives have no hard links. Fall back to a
            // rename, but only while the destination is still absent, and keep the
            // finished partial if even that fails instead of deleting the archive.
            if dest.exists() {
                let _ = fs::remove_file(partial);
                return Err(ArchiveError::Exists {
                    path: dest.to_path_buf(),
                });
            }
            fs::rename(partial, dest).map_err(|source| ArchiveError::Create {
                path: dest.to_path_buf(),
                source,
            })
        }
    }
}

/// The name of volume `n` of a split archive at `dest` (`dest.001`, `dest.002`...; the number
/// grows past three digits when it has to).
pub(super) fn volume_name(dest: &Path, n: u32) -> PathBuf {
    let mut name = dest
        .file_name()
        .map_or_default(std::ffi::OsStr::to_os_string);
    name.push(format!(".{n:03}"));
    dest.with_file_name(name)
}

/// Cuts the finished archive at `partial` into volumes of at most `size` bytes beside
/// `dest`. Nothing is published under a volume's own name until every volume is written
/// whole under a partial name: the set then appears by hard link, one volume after
/// another, and a failure or a cancel at any point removes what was made or linked, so
/// no half set is left for another program (or a later Tetra) to mistake for the
/// archive. Volumes are never overwritten: one already there, at any number, is
/// [`ArchiveError::Exists`] before anything is written. `tick` is called as the volumes
/// are written, so a paused job waits here too. `Ok(None)`: cancelled.
pub(in crate::archive) fn split_into_volumes(
    partial: &Path,
    dest: &Path,
    kind: ArchiveKind,
    size: u64,
    cancel: &std::sync::atomic::AtomicBool,
    tick: &(dyn Fn() + Sync),
) -> Result<Option<Vec<PathBuf>>, ArchiveError> {
    let mut input = File::open(partial).map_err(|source| ArchiveError::Open {
        path: dest.to_path_buf(),
        source,
    })?;
    let len = input
        .metadata()
        .map_err(|source| ArchiveError::Open {
            path: dest.to_path_buf(),
            source,
        })?
        .len();
    // An archive that fits still gets its `.001`; one that is an exact multiple of
    // the volume size gets no trailing empty volume.
    let count = len.div_ceil(size).max(1);
    if count > u64::from(super::MAX_VOLUMES) {
        return Err(ArchiveError::WriteArchive {
            format: kind.label(),
            source: io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("split into {count} volumes is more than Tetra reads back"),
            ),
        });
    }
    let volumes: Vec<PathBuf> = (1..=count as u32).map(|n| volume_name(dest, n)).collect();
    if dest.exists() {
        return Err(ArchiveError::Exists {
            path: dest.to_path_buf(),
        });
    }
    for volume in &volumes {
        if volume.exists() {
            return Err(ArchiveError::Exists {
                path: volume.clone(),
            });
        }
    }
    // Write every volume whole under a partial name first.
    let mut temps: Vec<PathBuf> = Vec::with_capacity(volumes.len());
    let written = (|| -> io::Result<bool> {
        let mut buf = vec![0_u8; 256 * 1024];
        let mut left_total = len;
        for volume in &volumes {
            let (temp, mut out) = partial_file(volume).map_err(|error| match error {
                ArchiveError::Create { source, .. } => source,
                other => io::Error::other(other.to_string()),
            })?;
            temps.push(temp);
            let mut left = size.min(left_total);
            while left > 0 {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(false);
                }
                let want = usize::try_from(left.min(buf.len() as u64)).unwrap_or(buf.len());
                let n = input.read(&mut buf[..want])?;
                if n == 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "the finished archive shrank while it was split",
                    ));
                }
                out.write_all(&buf[..n])?;
                left -= n as u64;
                left_total -= n as u64;
                tick();
            }
            out.flush()?;
        }
        Ok(true)
    })();
    let remove_temps = |temps: &[PathBuf]| {
        for temp in temps {
            let _ = fs::remove_file(temp);
        }
    };
    match written {
        Ok(false) => {
            remove_temps(&temps);
            return Ok(None);
        }
        Err(source) => {
            remove_temps(&temps);
            return Err(ArchiveError::Create {
                path: dest.to_path_buf(),
                source,
            });
        }
        Ok(true) => {}
    }
    match publish_volumes(&temps, &volumes, cancel) {
        Ok(true) => {}
        Ok(false) => {
            remove_temps(&temps);
            return Ok(None);
        }
        Err(e) => {
            remove_temps(&temps);
            return Err(e);
        }
    }
    remove_temps(&temps);
    Ok(Some(volumes))
}

/// Publishes written volumes by hard link, never overwriting, the first volume
/// last. It is the commit marker: a set without its `.001` is not offered as an
/// archive, so a process killed mid-publish leaves later volumes that nothing
/// mistakes for (or joins with) a readable set. A name taken in the meantime, or
/// a cancel, takes back the volumes already linked. `Ok(false)`: cancelled.
fn publish_volumes(
    temps: &[PathBuf],
    volumes: &[PathBuf],
    cancel: &AtomicBool,
) -> Result<bool, ArchiveError> {
    let mut linked: Vec<&PathBuf> = Vec::with_capacity(volumes.len());
    for index in (1..volumes.len()).chain([0]) {
        let (temp, volume) = (&temps[index], &volumes[index]);
        if cancel.load(Ordering::Relaxed) {
            for volume in &linked {
                let _ = fs::remove_file(volume);
            }
            return Ok(false);
        }
        // Hard link where the filesystem has them; rename fallback for FAT32/exFAT
        // and network drives, only while the volume name is still absent.
        let linked_result = fs::hard_link(temp, volume).or_else(|source| {
            if source.kind() == io::ErrorKind::AlreadyExists || volume.exists() {
                Err(source)
            } else {
                fs::rename(temp, volume)
            }
        });
        if let Err(source) = linked_result {
            for volume in &linked {
                let _ = fs::remove_file(volume);
            }
            return Err(if source.kind() == io::ErrorKind::AlreadyExists {
                ArchiveError::Exists {
                    path: volume.clone(),
                }
            } else {
                ArchiveError::Create {
                    path: volume.clone(),
                    source,
                }
            });
        }
        linked.push(volume);
    }
    Ok(true)
}

/// Reads a just-made archive back, when [`PackOptions::verify`] asks. The packing
/// progress is already at its end, so `tick` only repeats it: the bar stays where it
/// was, and a paused job waits in the progress callback instead of verifying on.
/// `Ok(false)`: cancelled while verifying.
pub(super) fn verify_made(
    partial: &Path,
    kind: ArchiveKind,
    opts: &PackOptions<'_>,
    tick: &(dyn Fn() + Sync),
) -> Result<bool, ArchiveError> {
    if !opts.verify {
        return Ok(true);
    }
    let summary = verify(
        partial,
        kind,
        &VerifyOptions {
            cancel: opts.cancel,
            progress: &|_| tick(),
            // The names are the ones just written, UTF-8; nothing here needs a legacy decoder.
            decode_legacy: &|raw| String::from_utf8_lossy(raw).into_owned(),
            local_time: opts.local_time,
            password: opts.password(),
            workers: opts.workers,
        },
    )?;
    Ok(!summary.cancelled)
}

/// Compresses `sources` (files and folders in one folder) into `dest`, an archive of `kind`.
///
/// Fails if `dest` exists (no overwrite); the caller picks a unique name first. RAR is
/// [`ArchiveError::PackUnsupported`], a password for a tar is
/// [`ArchiveError::PackPasswordUnsupported`], and a split of a tar is
/// [`ArchiveError::PackSplitUnsupported`]. See the module docs for the rest of the rules.
#[expect(clippy::too_many_lines, reason = "the pack steps, in order")]
pub fn pack(
    sources: &[PathBuf],
    dest: &Path,
    kind: ArchiveKind,
    opts: &PackOptions<'_>,
) -> Result<CompressSummary, ArchiveError> {
    crate::fs::debug_assert_not_ui_thread("pack", dest);
    if !kind.can_pack() {
        return Err(ArchiveError::PackUnsupported {
            format: kind.label(),
        });
    }
    if opts.password().is_some() && !kind.can_password() {
        return Err(ArchiveError::PackPasswordUnsupported {
            format: kind.label(),
        });
    }
    if wants_split(opts) && kind.tar_codec().is_some() {
        return Err(ArchiveError::PackSplitUnsupported {
            format: kind.label(),
        });
    }
    let mut entries = Vec::new();
    let mut skipped = Vec::new();
    for source in sources {
        let Some(name) = source.file_name().map(|n| n.to_string_lossy().into_owned()) else {
            continue;
        };
        collect(source, &name, &mut entries, &mut skipped, opts.cancel);
    }
    if opts.cancel.load(Ordering::Relaxed) {
        return Ok(CompressSummary {
            skipped,
            cancelled: true,
            ..CompressSummary::default()
        });
    }
    if entries.is_empty() {
        return Err(ArchiveError::PackNothing);
    }
    {
        // Duplicate names (case-insensitively, as Windows sees them) would lose one
        // of the files on extraction, or fail halfway in a zip. Refuse up front.
        let mut seen = std::collections::HashSet::new();
        for entry in &entries {
            let name = match entry {
                Entry::Dir { name, .. } | Entry::File { name, .. } => name,
            };
            if !seen.insert(name.trim_end_matches('/').to_lowercase()) {
                return Err(ArchiveError::PackDuplicate { name: name.clone() });
            }
        }
    }
    if dest.exists() {
        return Err(ArchiveError::Exists {
            path: dest.to_path_buf(),
        });
    }
    let split_size = opts.split_size.filter(|size| *size > 0);
    if split_size.is_some() {
        let first = volume_name(dest, 1);
        if first.exists() {
            return Err(ArchiveError::Exists { path: first });
        }
    }
    let (partial, file) = partial_file(dest)?;
    let meter = Meter::new(total_size(&entries), opts);
    let result = match kind {
        ArchiveKind::Zip => write_zip_pack(file, &entries, opts, &meter),
        ArchiveKind::SevenZip => write_7z(file, &entries, opts, &meter),
        _ => write_tar(file, &entries, kind, opts, &meter),
    };
    let result = match result {
        Ok(packed) if !packed.cancelled => {
            match verify_made(&partial, kind, opts, &|| meter.report()) {
                Ok(true) => Ok(packed),
                Ok(false) => Ok(Packed {
                    cancelled: true,
                    ..packed
                }),
                Err(error) => Err(error),
            }
        }
        result => result,
    };
    match result {
        Ok(packed) if !packed.cancelled => {
            let volumes = if let Some(size) = split_size {
                match split_into_volumes(&partial, dest, kind, size, opts.cancel, &|| {
                    meter.report();
                }) {
                    Ok(Some(volumes)) => {
                        let _ = fs::remove_file(&partial);
                        volumes
                    }
                    Ok(None) => {
                        let _ = fs::remove_file(&partial);
                        return Ok(CompressSummary {
                            files: packed.files,
                            dirs: packed.dirs,
                            skipped: [skipped, packed.skipped].concat(),
                            cancelled: true,
                            volumes: Vec::new(),
                        });
                    }
                    Err(error) => {
                        let _ = fs::remove_file(&partial);
                        return Err(error);
                    }
                }
            } else {
                publish(&partial, dest)?;
                Vec::new()
            };
            Ok(CompressSummary {
                files: packed.files,
                dirs: packed.dirs,
                skipped: [skipped, packed.skipped].concat(),
                cancelled: false,
                volumes,
            })
        }
        Ok(packed) => {
            let _ = fs::remove_file(&partial);
            Ok(CompressSummary {
                files: packed.files,
                dirs: packed.dirs,
                skipped: [skipped, packed.skipped].concat(),
                cancelled: true,
                volumes: Vec::new(),
            })
        }
        Err(error) => {
            let _ = fs::remove_file(&partial);
            Err(error)
        }
    }
}

/// Progress shared by the packing threads: bytes read of the sources, and files finished.
struct Meter<'a> {
    opts: &'a PackOptions<'a>,
    total: u64,
    done: AtomicU64,
    files: AtomicU64,
}

impl<'a> Meter<'a> {
    fn new(total: u64, opts: &'a PackOptions<'a>) -> Self {
        Self {
            opts,
            total,
            done: AtomicU64::new(0),
            files: AtomicU64::new(0),
        }
    }

    fn report(&self) {
        (self.opts.progress)(ExtractProgress {
            // A source that grew while it was read must not report past the end.
            done: self.done.load(Ordering::Relaxed).min(self.total),
            total: self.total,
            files: self.files.load(Ordering::Relaxed),
        });
    }

    fn cancelled(&self) -> bool {
        self.opts.cancel.load(Ordering::Relaxed)
    }
}

/// A source file being read into an archive: counted, and stopped by cancel. `count_file`:
/// reaching its end counts one file done (the 7z blocks, where nothing else knows).
struct MeterReader<'a> {
    /// `None` for an entry with no content (a folder, an empty file): reads as empty.
    file: Option<File>,
    meter: &'a Meter<'a>,
    count_file: bool,
    counted: AtomicBool,
}

impl Read for MeterReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.meter.cancelled() {
            return Err(io::Error::other("cancelled"));
        }
        let n = match self.file.as_mut() {
            Some(file) => file.read(buf)?,
            None => 0,
        };
        if n == 0 {
            if self.count_file && !self.counted.swap(true, Ordering::Relaxed) {
                self.meter.files.fetch_add(1, Ordering::Relaxed);
                self.meter.report();
            }
        } else {
            self.meter.done.fetch_add(n as u64, Ordering::Relaxed);
            self.meter.report();
        }
        Ok(n)
    }
}

// ───────────────────────── zip ─────────────────────────

fn write_zip_pack(
    file: File,
    entries: &[Entry],
    opts: &PackOptions<'_>,
    meter: &Meter<'_>,
) -> Result<Packed, ArchiveError> {
    let compress = opts.compress_options();
    let mut adding = Adding::new(meter.total, &compress);
    adding.level = opts.level;
    adding.lock = opts
        .password()
        .map(|password| Lock::Aes(zip::AesMode::Aes256, password.as_bytes().to_vec()));
    let done = write_zip(file, entries, &mut adding)?;
    Ok(Packed {
        files: adding.progress.files,
        dirs: adding.dirs,
        skipped: adding.skipped,
        cancelled: !done,
    })
}

// ───────────────────────── 7z ─────────────────────────

/// The coders of one 7z block, outermost first (the order sevenz-rust2 takes them): AES around
/// LZMA2, so the data is compressed and then encrypted. A fresh salt and IV every call, so no
/// two blocks (or the header) share one. `threads` above 1 is LZMA2's own multi-threading, for
/// a block that streams instead of being prepared.
fn sevenz_methods(
    level: CompressionLevel,
    password: Option<&str>,
    threads: usize,
) -> Vec<EncoderConfiguration> {
    let mut methods = Vec::new();
    if let Some(password) = password {
        // 7-Zip's own default key stretching (2^19 SHA-256 rounds); the crate's
        // default of 2^8 makes offline password guessing 2048x faster.
        let mut aes = AesEncoderOptions::new(Password::from(password));
        aes.num_cycles_power = 19;
        methods.push(aes.into());
    }
    if level == CompressionLevel::Store {
        methods.push(EncoderMethod::COPY.into());
    } else {
        let preset = match level {
            CompressionLevel::Fast => 1,
            CompressionLevel::Normal => 6,
            CompressionLevel::Max => 9,
            CompressionLevel::Store => unreachable!(),
        };
        let options = if threads > 1 {
            Lzma2Options::from_level_mt(preset, threads.min(256) as u32, 16 << 20)
        } else {
            Lzma2Options::from_level(preset)
        };
        methods.push(options.into());
    }
    methods
}

fn sevenz_error(error: sevenz_rust2::Error) -> ArchiveError {
    use sevenz_rust2::Error as E;
    let source = match error {
        E::Io(inner, _) | E::FileOpen(inner, _) | E::MaybeBadPassword(inner) => inner,
        other => {
            log::debug!("7z writer failed: {other}");
            io::Error::other(other.to_string())
        }
    };
    ArchiveError::WriteArchive {
        format: ArchiveKind::SevenZip.label(),
        source,
    }
}

/// The entries of one block, opened: what couldn't be opened is skipped and named, as in a zip.
struct Block<'a> {
    entries: Vec<ArchiveEntry>,
    readers: Vec<SourceReader<MeterReader<'a>>>,
    skipped: Vec<PathBuf>,
    /// Content bytes, for deciding how the block is written.
    size: u64,
}

fn open_block<'a>(entries: &[Entry], meter: &'a Meter<'a>) -> Block<'a> {
    let mut block = Block {
        entries: Vec::with_capacity(entries.len()),
        readers: Vec::with_capacity(entries.len()),
        skipped: Vec::new(),
        size: 0,
    };
    for entry in entries {
        match entry {
            Entry::Dir { name, modified } => {
                let mut archive_entry = ArchiveEntry::new_directory(name.trim_end_matches('/'));
                set_7z_entry(&mut archive_entry, *modified, true);
                block.entries.push(archive_entry);
                block.readers.push(SourceReader::new(MeterReader {
                    file: None,
                    meter,
                    count_file: false,
                    counted: AtomicBool::new(true),
                }));
            }
            Entry::File {
                path,
                name,
                modified,
                ..
            } => {
                let Ok(file) = File::open(path) else {
                    block.skipped.push(path.clone());
                    continue;
                };
                let size = file.metadata().map_or(0, |meta| meta.len());
                let mut archive_entry = ArchiveEntry::new_file(name);
                set_7z_entry(&mut archive_entry, *modified, false);
                block.size += size;
                block.entries.push(archive_entry);
                block.readers.push(SourceReader::new(MeterReader {
                    // Read as it is now: a file that was empty when listed and has
                    // since grown is packed with what it holds, not as empty.
                    file: Some(file),
                    meter,
                    count_file: true,
                    counted: AtomicBool::new(false),
                }));
            }
        }
    }
    block
}

/// The date and Windows attributes of a 7z entry (a folder's bit, a file's archive bit, as
/// 7-Zip sets them).
fn set_7z_entry(entry: &mut ArchiveEntry, modified: Option<std::time::SystemTime>, is_dir: bool) {
    if let Some(ticks) = modified.and_then(crate::time::filetime_from_system_time) {
        entry.has_last_modified_date = true;
        entry.last_modified_date = ticks.into();
    }
    entry.has_windows_attributes = true;
    entry.windows_attributes = if is_dir { 0x10 } else { 0x20 };
}

/// The entries split into solid blocks of at most [`BLOCK_BYTES`] and [`BLOCK_ENTRIES`]; one
/// file bigger than a block is a block by itself.
fn blocks(entries: &[Entry]) -> Vec<&[Entry]> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut bytes = 0_u64;
    for (index, entry) in entries.iter().enumerate() {
        let size = match entry {
            Entry::File { size, .. } => *size,
            Entry::Dir { .. } => 0,
        };
        if index > start && (bytes + size > BLOCK_BYTES || index - start >= BLOCK_ENTRIES) {
            out.push(&entries[start..index]);
            start = index;
            bytes = 0;
        }
        bytes += size;
    }
    if start < entries.len() {
        out.push(&entries[start..]);
    }
    out
}

#[expect(
    clippy::too_many_lines,
    reason = "blocks, passwords and progress in one pass"
)]
fn write_7z(
    file: File,
    entries: &[Entry],
    opts: &PackOptions<'_>,
    meter: &Meter<'_>,
) -> Result<Packed, ArchiveError> {
    let password = opts.password();
    let mut writer = ArchiveWriter::new(file).map_err(sevenz_error)?;
    // The writer's own methods are what the header is encrypted with, and what a streaming
    // block uses; prepared blocks bring fresh ones (a fresh salt and IV each).
    writer.set_content_methods(sevenz_methods(opts.level, password, opts.workers));
    writer.set_encrypt_header(password.is_some() && opts.encrypt_names);
    let dirs = entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Dir { .. }))
        .count() as u64;
    let mut skipped = Vec::new();
    let blocks = blocks(entries);
    // Prepared side by side only when there is more than one block and none of them is a
    // single huge file (whose compressed form would be held in memory whole).
    let parallel = opts.workers > 1
        && blocks.len() > 1
        && blocks.iter().all(|block| {
            block
                .iter()
                .map(|entry| match entry {
                    Entry::File { size, .. } => *size,
                    Entry::Dir { .. } => 0,
                })
                .sum::<u64>()
                <= BLOCK_BYTES
        });
    if parallel {
        for group in blocks.chunks(opts.workers) {
            if meter.cancelled() {
                return Ok(Packed {
                    files: meter.files.load(Ordering::Relaxed),
                    dirs,
                    skipped,
                    cancelled: true,
                });
            }
            let prepared: Vec<Result<_, ArchiveError>> = std::thread::scope(|scope| {
                let handles: Vec<_> = group
                    .iter()
                    .map(|block| {
                        scope.spawn(move || {
                            let opened = open_block(block, meter);
                            let methods = Arc::new(sevenz_methods(opts.level, password, 1));
                            sevenz_rust2::prepare_block(methods, opened.entries, opened.readers)
                                .map(|prepared| (prepared, opened.skipped))
                                .map_err(sevenz_error)
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| {
                        handle.join().unwrap_or_else(|_| {
                            Err(ArchiveError::WriteArchive {
                                format: ArchiveKind::SevenZip.label(),
                                source: io::Error::other("7z block thread panicked"),
                            })
                        })
                    })
                    .collect()
            });
            for block in prepared {
                match block {
                    Ok((prepared, block_skipped)) => {
                        skipped.extend(block_skipped);
                        writer.push_prepared_block(prepared).map_err(sevenz_error)?;
                    }
                    Err(error) => {
                        if meter.cancelled() {
                            return Ok(Packed {
                                files: meter.files.load(Ordering::Relaxed),
                                dirs,
                                skipped,
                                cancelled: true,
                            });
                        }
                        return Err(error);
                    }
                }
            }
        }
    } else {
        for block in &blocks {
            if meter.cancelled() {
                return Ok(Packed {
                    files: meter.files.load(Ordering::Relaxed),
                    dirs,
                    skipped,
                    cancelled: true,
                });
            }
            let opened = open_block(block, meter);
            skipped.extend(opened.skipped);
            // A block that fits is prepared (fresh salt and IV, one compressed copy in
            // memory); a huge one streams through the writer, LZMA2 on `workers` threads.
            let result = if opened.size <= BLOCK_BYTES {
                let methods = Arc::new(sevenz_methods(opts.level, password, 1));
                sevenz_rust2::prepare_block(methods, opened.entries, opened.readers)
                    .and_then(|prepared| writer.push_prepared_block(prepared).map(|_| ()))
            } else {
                writer
                    .push_archive_entries(opened.entries, opened.readers)
                    .map(|_| ())
            };
            if let Err(error) = result {
                if meter.cancelled() {
                    return Ok(Packed {
                        files: meter.files.load(Ordering::Relaxed),
                        dirs,
                        skipped,
                        cancelled: true,
                    });
                }
                return Err(sevenz_error(error));
            }
        }
    }
    let mut out = writer
        .finish()
        .map_err(|source| ArchiveError::WriteArchive {
            format: ArchiveKind::SevenZip.label(),
            source,
        })?;
    out.flush().map_err(|source| ArchiveError::WriteArchive {
        format: ArchiveKind::SevenZip.label(),
        source,
    })?;
    Ok(Packed {
        files: meter.files.load(Ordering::Relaxed),
        dirs,
        skipped,
        cancelled: meter.cancelled(),
    })
}

// ───────────────────────── tar family ─────────────────────────

/// Exactly `size` bytes from a file. If the file shrinks or grows while it is read,
/// that is an error, not zeroes padded or a tail cut off: a backup must not silently
/// hold content that never existed, and the integrity test cannot tell the difference.
struct ExactReader<'a> {
    inner: MeterReader<'a>,
    remaining: u64,
    checked_end: bool,
}

impl Read for ExactReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.remaining == 0 {
            if !self.checked_end {
                self.checked_end = true;
                let mut extra = [0_u8; 1];
                if self.inner.read(&mut extra)? > 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the file grew while it was compressed",
                    ));
                }
            }
            return Ok(0);
        }
        let want = usize::try_from(self.remaining.min(buf.len() as u64)).unwrap_or(buf.len());
        let n = self.inner.read(&mut buf[..want])?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the file shrank while it was compressed",
            ));
        }
        self.remaining -= n as u64;
        Ok(n)
    }
}

fn tar_header(modified: Option<std::time::SystemTime>, mode: u32, size: u64) -> tar::Header {
    let mut header = tar::Header::new_gnu();
    header.set_mode(mode);
    header.set_size(size);
    let mtime = modified
        .and_then(|time| time.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs());
    header.set_mtime(mtime);
    header
}

fn write_tar(
    file: File,
    entries: &[Entry],
    kind: ArchiveKind,
    opts: &PackOptions<'_>,
    meter: &Meter<'_>,
) -> Result<Packed, ArchiveError> {
    let codec = kind.tar_codec().unwrap_or(super::codecs::TarCodec::Plain);
    let write_error = |source: io::Error| ArchiveError::WriteArchive {
        format: kind.label(),
        source,
    };
    let writer = tar_writer(
        codec,
        opts.level,
        opts.workers,
        BufWriter::with_capacity(256 * 1024, file),
    )
    .map_err(write_error)?;
    let mut builder = tar::Builder::new(writer);
    let mut packed = Packed {
        files: 0,
        dirs: 0,
        skipped: Vec::new(),
        cancelled: false,
    };
    for entry in entries {
        if meter.cancelled() {
            packed.cancelled = true;
            return Ok(packed);
        }
        let result = match entry {
            Entry::Dir { name, modified } => {
                let mut header = tar_header(*modified, 0o755, 0);
                header.set_entry_type(tar::EntryType::Directory);
                builder
                    .append_data(&mut header, name.as_str(), io::empty())
                    .map(|()| packed.dirs += 1)
            }
            Entry::File {
                path,
                name,
                modified,
                ..
            } => {
                let Ok(file) = File::open(path) else {
                    packed.skipped.push(path.clone());
                    continue;
                };
                let size = file.metadata().map_or(0, |meta| meta.len());
                let mut header = tar_header(*modified, 0o644, size);
                let reader = ExactReader {
                    inner: MeterReader {
                        file: Some(file),
                        meter,
                        count_file: false,
                        counted: AtomicBool::new(true),
                    },
                    remaining: size,
                    checked_end: false,
                };
                builder
                    .append_data(&mut header, name.as_str(), reader)
                    .map(|()| {
                        packed.files += 1;
                        meter.files.fetch_add(1, Ordering::Relaxed);
                        meter.report();
                    })
            }
        };
        if let Err(error) = result {
            if meter.cancelled() {
                packed.cancelled = true;
                return Ok(packed);
            }
            return Err(write_error(error));
        }
    }
    let writer = builder.into_inner().map_err(write_error)?;
    writer.finish().map_err(write_error)?;
    packed.cancelled = meter.cancelled();
    Ok(packed)
}

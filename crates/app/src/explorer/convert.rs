//! Convert pictures to another format, beside the original.
//!
//! Decoded with the `image` crate (EXIF orientation applied, about 100 megapixels at most).
//! JPEG and PDF flatten alpha onto white. BMP keeps its alpha channel. WebP from this crate is
//! lossless, so the quality setting does not change it. GIF is the first frame. ICO is capped at
//! 256 px. PDF is a one-page file written here, with that page's JPEG embedded: no PDF crate.
//! `.avif` and `.jxl` are outputs only. AVIF decoding needs a native decoder, and no pure-Rust
//! JPEG XL decoder is wired in.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use image::codecs::avif::AvifEncoder;
use image::codecs::bmp::BmpEncoder;
use image::codecs::gif::GifEncoder;
use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::qoi::QoiEncoder;
use image::codecs::tiff::TiffEncoder;
use image::codecs::webp::WebPEncoder;
use image::{
    DynamicImage, ExtendedColorType, ImageDecoder, ImageEncoder, ImageError, ImageReader, RgbImage,
};
use rust_i18n::t;

use super::{AppEvent, Explorer, spawn_thread};

/// Decoded pixels, width times height, before and after scaling.
const MAX_PIXELS: u64 = 100_000_000;

/// One side of a decoded image. A thin panorama can be this long and still be under [`MAX_PIXELS`].
const MAX_SIDE: u32 = 100_000_000;

/// AVIF encode speed (1 slowest, 10 fastest). 4 is what the image crate uses by default.
const AVIF_SPEED: u8 = 4;

/// A format Convert can write. `Copy`, so a menu command can carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
    JpegXl,
    Tiff,
    Bmp,
    Gif,
    Ico,
    Qoi,
    Pdf,
}

impl OutFormat {
    /// Menu order.
    pub(crate) const ALL: [Self; 11] = [
        Self::Jpeg,
        Self::Png,
        Self::Webp,
        Self::Avif,
        Self::JpegXl,
        Self::Tiff,
        Self::Bmp,
        Self::Gif,
        Self::Ico,
        Self::Qoi,
        Self::Pdf,
    ];

    /// File extension, without the dot.
    pub(crate) const fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
            Self::JpegXl => "jxl",
            Self::Tiff => "tiff",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
            Self::Ico => "ico",
            Self::Qoi => "qoi",
            Self::Pdf => "pdf",
        }
    }

    /// `access.convert_*` name of the row.
    pub(crate) const fn access_name(self) -> &'static str {
        match self {
            Self::Jpeg => "convert_jpeg",
            Self::Png => "convert_png",
            Self::Webp => "convert_webp",
            Self::Avif => "convert_avif",
            Self::JpegXl => "convert_jxl",
            Self::Tiff => "convert_tiff",
            Self::Bmp => "convert_bmp",
            Self::Gif => "convert_gif",
            Self::Ico => "convert_ico",
            Self::Qoi => "convert_qoi",
            Self::Pdf => "convert_pdf",
        }
    }
}

/// Quality and scale from a plain click (the defaults) or the options dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    /// 1–100. JPEG, AVIF, JPEG XL and the JPEG inside a PDF use it.
    pub(crate) quality: u8,
    /// Percent, 10–400. 100 leaves the pixels as decoded.
    pub(crate) scale_percent: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: 90,
            scale_percent: 100,
        }
    }
}

impl Options {
    fn clamped(self) -> Self {
        Self {
            quality: self.quality.clamp(1, 100),
            scale_percent: self.scale_percent.clamp(10, 400),
        }
    }
}

/// Quality field: empty is 90, a whole number is clamped to 1–100, anything else is refused.
pub(crate) fn parse_quality(text: &str) -> Result<u8, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(90);
    }
    let n: u32 = text.parse().map_err(|_err| ())?;
    match u8::try_from(n.clamp(1, 100)) {
        Ok(n) => Ok(n),
        Err(_) => Ok(90),
    }
}

/// Scale field: empty is 100, a whole number is clamped to 10–400, anything else is refused.
pub(crate) fn parse_scale(text: &str) -> Result<u32, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(100);
    }
    let n: u32 = text.parse().map_err(|_err| ())?;
    Ok(n.clamp(10, 400))
}

/// Whether every selected file can be decoded here. Extension only: the menu must not decode.
pub(crate) fn is_source(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "tif" | "tiff" | "bmp" | "gif" | "ico" | "qoi"
    )
}

/// How a batch finished, for the toast.
pub(crate) struct Report {
    ok: usize,
    errors: Vec<String>,
}

impl Report {
    /// Toast text. `Err` when nothing was written.
    pub(crate) fn notice(&self) -> Result<String, String> {
        if self.ok == 0 {
            let error = self.errors.first().map_or("", String::as_str);
            let n = self.errors.len().max(1);
            return Err(tn!("convert.failed", n, error = error).into_owned());
        }
        if self.errors.is_empty() {
            return Ok(tn!("convert.done", self.ok).into_owned());
        }
        let errors = arke_core::format::format_count(self.errors.len());
        Ok(tn!("convert.partial", self.ok, errors = errors).into_owned())
    }
}

impl Explorer {
    /// Convert on a background thread, then toast and refresh the list.
    pub(super) fn start_convert(&self, paths: Vec<PathBuf>, format: OutFormat, opts: Options) {
        if paths.is_empty() {
            return;
        }
        let tx = self.events_tx.clone();
        spawn_thread("image-convert", move || {
            let report = convert_all(&paths, format, opts);
            let _ = tx.send(AppEvent::Notice(report.notice()));
            let _ = tx.send(AppEvent::ImagesConverted);
        });
    }
}

/// Convert each path. One failure does not stop the rest. Names already chosen in this batch
/// count as taken, so two sources with the same stem do not land on one file.
pub(crate) fn convert_all(paths: &[PathBuf], format: OutFormat, opts: Options) -> Report {
    let opts = opts.clamped();
    let mut claimed: HashSet<String> = HashSet::new();
    let mut listed: HashSet<PathBuf> = HashSet::new();
    let mut names_of: Vec<(PathBuf, HashSet<String>)> = Vec::new();
    let mut ok = 0;
    let mut errors = Vec::new();
    for path in paths {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        if !listed.contains(parent) {
            names_of.push((parent.to_path_buf(), dir_names(parent)));
            listed.insert(parent.to_path_buf());
        }
        let names = names_of
            .iter()
            .find(|(dir, _)| dir == parent)
            .map(|(_, names)| names);
        let converted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            convert_one(path, format, opts, names, &mut claimed)
        }));
        match converted {
            Ok(Ok(())) => ok += 1,
            Ok(Err(msg)) => errors.push(msg),
            Err(_) => errors.push(t!("convert.err_read", name = file_name(path)).into_owned()),
        }
    }
    Report { ok, errors }
}

fn convert_one(
    path: &Path,
    format: OutFormat,
    opts: Options,
    names: Option<&HashSet<String>>,
    claimed: &mut HashSet<String>,
) -> Result<(), String> {
    let image = decode(path)?;
    let image = scale(image, opts.scale_percent, path)?;
    let image = fit_ico(image, format);
    let bytes = encode(&image, format, opts.quality).map_err(|err| {
        log::warn!("convert {} failed: {err:?}", path.display());
        match err {
            Fail::Large => t!("convert.err_large", name = file_name(path)).into_owned(),
            Fail::Encode => t!("convert.err_encode", name = file_name(path)).into_owned(),
        }
    })?;
    let dest = destination(path, format.extension(), names, claimed);
    write_new(&dest, &bytes).map_err(|err| {
        log::warn!("convert {}: {err}", dest.display());
        t!("convert.err_save", name = file_name(path)).into_owned()
    })?;
    claimed.insert(path_key(&dest));
    Ok(())
}

#[derive(Debug)]
enum Fail {
    Large,
    Encode,
}

fn decode(path: &Path) -> Result<DynamicImage, String> {
    let read_err = || t!("convert.err_read", name = file_name(path)).into_owned();
    let large_err = || t!("convert.err_large", name = file_name(path)).into_owned();
    // `with_guessed_format` returns `io::Error`, not `ImageError`.
    let reader = ImageReader::open(path)
        .map_err(|err| {
            log::warn!("convert {}: {err}", path.display());
            read_err()
        })?
        .with_guessed_format()
        .map_err(|err| {
            log::warn!("convert {}: {err}", path.display());
            read_err()
        })?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    // 100 megapixels of a wide pixel, plus a decoder's own buffers. The default cap is 512 MiB.
    limits.max_alloc = Some(MAX_PIXELS.saturating_mul(16));
    let mut reader = reader;
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|err| map_decode(path, err))?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(large_err());
    }
    let orientation = decoder.orientation().map_err(|err| map_decode(path, err))?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|err| map_decode(path, err))?;
    image.apply_orientation(orientation);
    Ok(image)
}

fn map_decode(path: &Path, err: ImageError) -> String {
    log::warn!("convert {}: {err}", path.display());
    match err {
        ImageError::Limits(_) => t!("convert.err_large", name = file_name(path)).into_owned(),
        _ => t!("convert.err_read", name = file_name(path)).into_owned(),
    }
}

fn scale(image: DynamicImage, percent: u32, path: &Path) -> Result<DynamicImage, String> {
    let Some((width, height)) = scaled_size(image.width(), image.height(), percent) else {
        return Err(t!("convert.err_large", name = file_name(path)).into_owned());
    };
    if width == image.width() && height == image.height() {
        return Ok(image);
    }
    Ok(image.resize_exact(width, height, image::imageops::FilterType::Lanczos3))
}

/// Output size for `percent` (10–400). `None` when that would pass [`MAX_PIXELS`].
fn scaled_size(width: u32, height: u32, percent: u32) -> Option<(u32, u32)> {
    if percent == 100 {
        return Some((width, height));
    }
    let width = (u64::from(width) * u64::from(percent) / 100).max(1);
    let height = (u64::from(height) * u64::from(percent) / 100).max(1);
    if width.saturating_mul(height) > MAX_PIXELS {
        return None;
    }
    Some((u32::try_from(width).ok()?, u32::try_from(height).ok()?))
}

/// ICO frames are at most 256 px on a side. Other formats are unchanged.
fn fit_ico(image: DynamicImage, format: OutFormat) -> DynamicImage {
    if format != OutFormat::Ico {
        return image;
    }
    let Some((width, height)) = ico_size(image.width(), image.height()) else {
        return image;
    };
    if width == image.width() && height == image.height() {
        return image;
    }
    image.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
}

/// Long side 256, aspect kept, never enlarged. `None` when it already fits.
fn ico_size(width: u32, height: u32) -> Option<(u32, u32)> {
    let long = width.max(height);
    if long <= 256 {
        return None;
    }
    let width = (u64::from(width) * 256 / u64::from(long)).max(1);
    let height = (u64::from(height) * 256 / u64::from(long)).max(1);
    Some((
        u32::try_from(width).unwrap_or(1),
        u32::try_from(height).unwrap_or(1),
    ))
}

fn fail_encode(kind: &str, err: impl std::fmt::Display) -> Fail {
    log::warn!("convert {kind}: {err}");
    Fail::Encode
}

fn encode(image: &DynamicImage, format: OutFormat, quality: u8) -> Result<Vec<u8>, Fail> {
    let quality = quality.clamp(1, 100);
    match format {
        OutFormat::Jpeg => encode_jpeg(image, quality),
        OutFormat::Png => encode_rgba(image, |buf, rgba, w, h| {
            PngEncoder::new(buf)
                .write_image(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("png", err))
        }),
        OutFormat::Webp => encode_rgba(image, |buf, rgba, w, h| {
            WebPEncoder::new_lossless(buf)
                .write_image(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("webp", err))
        }),
        OutFormat::Avif => encode_rgba(image, |buf, rgba, w, h| {
            AvifEncoder::new_with_speed_quality(buf, AVIF_SPEED, quality)
                .write_image(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("avif", err))
        }),
        OutFormat::JpegXl => encode_jxl(image, quality),
        OutFormat::Tiff => encode_tiff(image),
        OutFormat::Bmp => encode_rgba(image, |buf, rgba, w, h| {
            BmpEncoder::new(buf)
                .encode(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("bmp", err))
        }),
        OutFormat::Gif => encode_rgba(image, |buf, rgba, w, h| {
            GifEncoder::new(buf)
                .encode(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("gif", err))
        }),
        OutFormat::Ico => encode_ico(image),
        OutFormat::Qoi => encode_rgba(image, |buf, rgba, w, h| {
            QoiEncoder::new(buf)
                .write_image(rgba, w, h, ExtendedColorType::Rgba8)
                .map_err(|err| fail_encode("qoi", err))
        }),
        OutFormat::Pdf => encode_pdf(image, quality),
    }
}

fn encode_rgba(
    image: &DynamicImage,
    write: impl FnOnce(&mut Vec<u8>, &[u8], u32, u32) -> Result<(), Fail>,
) -> Result<Vec<u8>, Fail> {
    let rgba = image.to_rgba8();
    let mut buf = Vec::new();
    write(&mut buf, rgba.as_raw(), rgba.width(), rgba.height())?;
    Ok(buf)
}

fn encode_jpeg(image: &DynamicImage, quality: u8) -> Result<Vec<u8>, Fail> {
    let rgb = flatten_on_white(&image.to_rgba8());
    let mut buf = Vec::new();
    JpegEncoder::new_with_quality(&mut buf, quality)
        .encode_image(&rgb)
        .map_err(|err| {
            log::warn!("convert jpeg: {err}");
            if matches!(err, ImageError::Parameter(_)) {
                Fail::Large
            } else {
                Fail::Encode
            }
        })?;
    Ok(buf)
}

fn encode_jxl(image: &DynamicImage, quality: u8) -> Result<Vec<u8>, Fail> {
    let rgba = image.to_rgba8();
    // 100 is bit-exact. Lower values are near-lossless; alpha stays exact.
    let options = if quality >= 100 {
        jxlite::EncodeOptions::visual()
    } else {
        jxlite::EncodeOptions::visual().with_quality(f32::from(quality))
    };
    jxlite::encode_rgba8(rgba.as_raw(), rgba.width(), rgba.height(), options).map_err(|err| {
        log::warn!("convert jpeg xl: {err}");
        Fail::Encode
    })
}

fn encode_tiff(image: &DynamicImage) -> Result<Vec<u8>, Fail> {
    let rgba = image.to_rgba8();
    let mut buf = Cursor::new(Vec::new());
    TiffEncoder::new(&mut buf)
        .write_image(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            ExtendedColorType::Rgba8,
        )
        .map_err(|err| fail_encode("tiff", err))?;
    Ok(buf.into_inner())
}

fn encode_ico(image: &DynamicImage) -> Result<Vec<u8>, Fail> {
    let rgba = image.to_rgba8();
    let frame = IcoFrame::as_png(
        rgba.as_raw(),
        rgba.width(),
        rgba.height(),
        ExtendedColorType::Rgba8,
    )
    .map_err(|err| fail_encode("ico", err))?;
    let mut buf = Vec::new();
    IcoEncoder::new(&mut buf)
        .encode_images(&[frame])
        .map_err(|err| fail_encode("ico", err))?;
    Ok(buf)
}

fn encode_pdf(image: &DynamicImage, quality: u8) -> Result<Vec<u8>, Fail> {
    let rgb = flatten_on_white(&image.to_rgba8());
    let jpeg = encode_jpeg_rgb(&rgb, quality)?;
    Ok(pdf_with_jpeg(&jpeg, rgb.width(), rgb.height()))
}

fn encode_jpeg_rgb(rgb: &RgbImage, quality: u8) -> Result<Vec<u8>, Fail> {
    let mut buf = Vec::new();
    JpegEncoder::new_with_quality(&mut buf, quality)
        .encode_image(rgb)
        .map_err(|err| fail_encode("jpeg", err))?;
    Ok(buf)
}

/// Straight alpha onto white. Fully transparent becomes white.
/// Channel = (c * a + 255 * (255 - a) + 127) / 255.
pub(crate) fn flatten_on_white(image: &image::RgbaImage) -> RgbImage {
    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let pixel = image.get_pixel(x, y);
        image::Rgb([
            mix(pixel[0], pixel[3]),
            mix(pixel[1], pixel[3]),
            mix(pixel[2], pixel[3]),
        ])
    })
}

fn mix(channel: u8, alpha: u8) -> u8 {
    let channel = u32::from(channel);
    let alpha = u32::from(alpha);
    let mixed = channel * alpha + 255 * (255 - alpha) + 127;
    u8::try_from(mixed / 255).unwrap_or(255)
}

/// A one-page PDF the size of the image, with `jpeg` as a `/DCTDecode` image.
fn pdf_with_jpeg(jpeg: &[u8], width: u32, height: u32) -> Vec<u8> {
    let content = format!("q\n{width} 0 0 {height} 0 0 cm\n/Im Do\nQ\n");
    let objects: [Vec<u8>; 5] = [
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents 4 0 R /Resources << /XObject << /Im 5 0 R >> >> >>"
        )
        .into_bytes(),
        format!("<< /Length {} >>\nstream\n{content}endstream", content.len()).into_bytes(),
        {
            let mut body = format!(
                "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                jpeg.len()
            )
            .into_bytes();
            body.extend(jpeg);
            body.extend(b"\nendstream");
            body
        },
    ];
    let mut out = Vec::new();
    // The binary comment marks the file as binary, so a reader keeps the JPEG bytes intact.
    out.extend(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = [0u64; 6];
    for (index, body) in objects.iter().enumerate() {
        let number = index + 1;
        offsets[number] = u64::try_from(out.len()).unwrap_or(0);
        out.extend(format!("{number} 0 obj\n").as_bytes());
        out.extend(body);
        if !body.ends_with(b"\n") {
            out.push(b'\n');
        }
        out.extend(b"endobj\n");
    }
    let xref = u64::try_from(out.len()).unwrap_or(0);
    out.extend(b"xref\n0 6\n0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    );
    out
}

/// `stem.ext`, or `stem (1).ext` and up when that name is taken. `exists` is given the lower-case
/// candidate, as Windows file names are.
pub(crate) fn taken_name(stem: &str, ext: &str, exists: impl Fn(&str) -> bool) -> String {
    let plain = format!("{stem}.{ext}");
    if !exists(&plain.to_lowercase()) {
        return plain;
    }
    for n in 1..100_000u32 {
        let candidate = format!("{stem} ({n}).{ext}");
        if !exists(&candidate.to_lowercase()) {
            return candidate;
        }
    }
    plain
}

fn destination(
    source: &Path,
    ext: &str,
    names: Option<&HashSet<String>>,
    claimed: &HashSet<String>,
) -> PathBuf {
    let dir = source.parent().unwrap_or_else(|| Path::new("."));
    let stem = source
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "image".to_owned());
    let file_name = taken_name(&stem, ext, |lower| {
        names.is_some_and(|names| names.contains(lower))
            || claimed.contains(&path_key(&dir.join(lower)))
    });
    let path = dir.join(file_name);
    if path.exists() || claimed.contains(&path_key(&path)) {
        // The listing missed a file that is there now, or only the case differs.
        let fallback = taken_name(&stem, ext, |lower| {
            names.is_some_and(|names| names.contains(lower))
                || claimed.contains(&path_key(&dir.join(lower)))
                || dir.join(lower).exists()
        });
        return dir.join(fallback);
    }
    path
}

fn dir_names(dir: &Path) -> HashSet<String> {
    let mut names = HashSet::new();
    let Ok(read) = std::fs::read_dir(dir) else {
        return names;
    };
    for entry in read.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            names.insert(name.to_lowercase());
        }
    }
    names
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_default(|name| name.to_string_lossy().into_owned())
}

/// `create_new`, so an existing file is left as it is. A short write is removed.
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Err(err) = file.write_all(bytes) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn sample() -> DynamicImage {
        let mut image = image::RgbaImage::new(2, 2);
        image.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        image.put_pixel(1, 0, image::Rgba([0, 255, 0, 128]));
        image.put_pixel(0, 1, image::Rgba([0, 0, 255, 0]));
        image.put_pixel(1, 1, image::Rgba([255, 255, 255, 255]));
        DynamicImage::ImageRgba8(image)
    }

    fn encoded(format: OutFormat) -> Vec<u8> {
        encode(&sample(), format, 90).expect("encode")
    }

    #[test]
    fn each_format_starts_with_its_magic() {
        let jpeg = encoded(OutFormat::Jpeg);
        assert!(jpeg.starts_with(&[0xFF, 0xD8]), "{jpeg:02X?}");
        assert!(encoded(OutFormat::Png).starts_with(&[0x89, b'P', b'N', b'G']));
        let webp = encoded(OutFormat::Webp);
        assert!(webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP");
        let avif = encoded(OutFormat::Avif);
        assert!(avif.len() > 8 && &avif[4..8] == b"ftyp", "{avif:02X?}");
        let jxl = encoded(OutFormat::JpegXl);
        let container = jxl.len() >= 12 && &jxl[4..8] == b"JXL ";
        assert!(jxl.starts_with(&[0xFF, 0x0A]) || container, "{jxl:02X?}");
        let tiff = encoded(OutFormat::Tiff);
        assert!(
            tiff.starts_with(b"II*\0") || tiff.starts_with(b"MM\0*"),
            "{tiff:02X?}"
        );
        assert!(encoded(OutFormat::Bmp).starts_with(b"BM"));
        let gif = encoded(OutFormat::Gif);
        assert!(gif.starts_with(b"GIF87a") || gif.starts_with(b"GIF89a"));
        assert!(encoded(OutFormat::Ico).starts_with(&[0x00, 0x00, 0x01, 0x00]));
        assert!(encoded(OutFormat::Qoi).starts_with(b"qoif"));
        let pdf = encoded(OutFormat::Pdf);
        assert!(pdf.starts_with(b"%PDF"));
        assert!(pdf.windows(2).any(|pair| pair == [0xFF, 0xD8]));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/MediaBox [0 0 2 2]"), "{text}");
        assert!(text.contains("/Filter /DCTDecode"));
    }

    #[test]
    fn pdf_xref_points_at_each_object() {
        let pdf = encoded(OutFormat::Pdf);
        let text = String::from_utf8_lossy(&pdf);
        // "startxref" also ends in "xref", so the table is the line that begins with it.
        let xref = text.rfind("\nxref\n").expect("xref");
        let table = &text[xref + "\nxref\n".len()..];
        let mut lines = table.lines();
        assert_eq!(lines.next(), Some("0 6"));
        let _free = lines.next();
        for number in 1..=5u64 {
            let line = lines.next().expect("entry");
            let offset: usize = line.split(' ').next().unwrap().parse().unwrap();
            let head = format!("{number} 0 obj");
            assert!(
                pdf[offset..].starts_with(head.as_bytes()),
                "object {number} at {offset}"
            );
        }
    }

    #[test]
    fn alpha_on_white_matches_the_over_formula() {
        let mut image = image::RgbaImage::new(4, 1);
        image.put_pixel(0, 0, image::Rgba([0, 0, 255, 0]));
        image.put_pixel(1, 0, image::Rgba([0, 0, 255, 255]));
        image.put_pixel(2, 0, image::Rgba([0, 0, 255, 128]));
        image.put_pixel(3, 0, image::Rgba([255, 0, 0, 128]));
        let flat = flatten_on_white(&image);
        assert_eq!(flat.get_pixel(0, 0).0, [255, 255, 255]);
        assert_eq!(flat.get_pixel(1, 0).0, [0, 0, 255]);
        assert_eq!(flat.get_pixel(2, 0).0, [127, 127, 255]);
        assert_eq!(flat.get_pixel(3, 0).0, [255, 127, 127]);
    }

    #[test]
    fn a_taken_name_counts_from_one_and_ignores_case() {
        let exists = |name: &str| name == "photo.png" || name == "photo (1).png";
        assert_eq!(taken_name("photo", "png", exists), "photo (2).png");
        assert_eq!(taken_name("other", "png", exists), "other.png");
        let exists = |name: &str| name == "photo.png";
        assert_eq!(taken_name("Photo", "PNG", exists), "Photo (1).PNG");
    }

    #[test]
    fn scale_changes_the_pixel_size_and_stops_at_the_cap() {
        assert_eq!(scaled_size(4, 2, 200), Some((8, 4)));
        assert_eq!(scaled_size(4, 2, 100), Some((4, 2)));
        assert_eq!(scaled_size(4, 2, 10), Some((1, 1)));
        assert!(scaled_size(20_000, 20_000, 400).is_none());
    }

    #[test]
    fn a_scaled_png_decodes_at_the_new_size() {
        let image = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            4,
            2,
            image::Rgba([9, 8, 7, 255]),
        ));
        let scaled = scale(image, 200, Path::new("pic.png")).unwrap();
        let bytes = encode(&scaled, OutFormat::Png, 90).unwrap();
        let back = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .unwrap()
            .decode()
            .unwrap();
        assert_eq!((back.width(), back.height()), (8, 4));
    }

    #[test]
    fn ico_shrinks_the_long_side_to_256() {
        assert_eq!(ico_size(100, 50), None);
        assert_eq!(ico_size(300, 20), Some((256, 17)));
        let wide = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            300,
            20,
            image::Rgba([1, 2, 3, 255]),
        ));
        let fitted = fit_ico(wide, OutFormat::Ico);
        assert_eq!((fitted.width(), fitted.height()), (256, 17));
        let bytes = encode(&fitted, OutFormat::Ico, 90).unwrap();
        let back = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .unwrap()
            .decode()
            .unwrap();
        assert_eq!((back.width(), back.height()), (256, 17));
    }

    #[test]
    fn names_are_not_overwritten_and_a_bad_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("photo.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([4, 5, 6, 255]))
            .save(&png)
            .unwrap();
        let before = std::fs::read(&png).unwrap();
        let report = convert_all(
            std::slice::from_ref(&png),
            OutFormat::Png,
            Options::default(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        assert_eq!(std::fs::read(&png).unwrap(), before);
        assert!(dir.path().join("photo (1).png").is_file());

        let lower_ext = dir.path().join("photo.jpg");
        let four_letter = dir.path().join("photo.jpeg");
        std::fs::copy(&png, &lower_ext).unwrap();
        std::fs::copy(&png, &four_letter).unwrap();
        let report = convert_all(
            &[lower_ext, four_letter],
            OutFormat::Png,
            Options::default(),
        );
        assert_eq!(report.ok, 2, "{:?}", report.errors);
        assert!(dir.path().join("photo (2).png").is_file());
        assert!(dir.path().join("photo (3).png").is_file());

        let bad = dir.path().join("bad.png");
        std::fs::write(&bad, b"this is not a png").unwrap();
        let report = convert_all(&[bad], OutFormat::Jpeg, Options::default());
        assert_eq!(report.ok, 0);
        assert_eq!(report.errors.len(), 1);
        assert!(report.notice().is_err());
    }

    #[test]
    fn quality_and_scale_fields_clamp_numbers_and_refuse_words() {
        assert_eq!(parse_quality(""), Ok(90));
        assert_eq!(parse_quality(" 80 "), Ok(80));
        assert_eq!(parse_quality("0"), Ok(1));
        assert_eq!(parse_quality("400"), Ok(100));
        assert!(parse_quality("high").is_err());
        assert_eq!(parse_scale(""), Ok(100));
        assert_eq!(parse_scale("5"), Ok(10));
        assert_eq!(parse_scale("250"), Ok(250));
        assert_eq!(parse_scale("900"), Ok(400));
        assert!(parse_scale("10%").is_err());
    }
}

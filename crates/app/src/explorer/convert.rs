//! Convert pictures and videos to another format, beside the original.
//!
//! Videos (MP4, MOV, MKV and WebM) convert to MP4 (H.264 and AAC), an animated GIF or an
//! animated WebP, decoded and encoded by pito-codecs (pure Rust, no ffmpeg; MIT, see
//! THIRD_PARTY_NOTICES.md). GIF and WebP are at most 800 px wide at 12 fps before scaling,
//! as pcod, pito-codecs' command line, does by default.
//!
//! Decoded with the `image` crate, HEIC/HEIF with heic-rs (orientation applied, about 100 megapixels at most).
//! JPEG and PDF flatten alpha onto white. BMP keeps its alpha channel. WebP from this crate is
//! lossless, so the quality setting does not change it. GIF is the first frame. ICO is capped at
//! 256 px. `.avif` and `.jxl` are outputs only. AVIF decoding needs a native decoder, and no
//! pure-Rust JPEG XL decoder is wired in.
//!
//! Pictures to PDF and PDF to pictures have their own detail dialog (`convert_dialog.rs`):
//! several pictures become one PDF (or one each) on a chosen page size, and a PDF's pages
//! become PNG, JPEG, WebP or TIFF files at a chosen resolution, up to 600 dpi. The PDF is
//! written here, each page's JPEG embedded: no PDF crate. Its pages are drawn by the same
//! renderer as the preview (hayro, then the operating system's), through the shell.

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
    /// Video only: H.264 and AAC in an MP4 container.
    Mp4,
}

impl OutFormat {
    /// Menu order for a picture.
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

    /// Menu order for a video.
    pub(crate) const VIDEO_ALL: [Self; 3] = [Self::Mp4, Self::Gif, Self::Webp];

    /// Menu order for a PDF: one picture file per page.
    pub(crate) const PDF_ALL: [Self; 4] = [Self::Png, Self::Jpeg, Self::Webp, Self::Tiff];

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
            Self::Mp4 => "mp4",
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
            Self::Mp4 => "convert_mp4",
        }
    }
}

/// The page a picture is put on, pictures to PDF.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PageSize {
    /// The picture's own pixels, as points (the old one-page PDF).
    Original,
    #[default]
    A4,
    A5,
    /// JIS B5, 182×257 mm.
    B5,
    Letter,
}

impl PageSize {
    pub(crate) const ALL: [Self; 5] = [Self::Original, Self::A4, Self::A5, Self::B5, Self::Letter];

    /// Portrait size in points, or `None` for the picture's own size.
    fn points(self) -> Option<(f32, f32)> {
        match self {
            Self::Original => None,
            Self::A4 => Some((595.28, 841.89)),
            Self::A5 => Some((419.53, 595.28)),
            Self::B5 => Some((515.91, 728.50)),
            Self::Letter => Some((612.0, 792.0)),
        }
    }
}

/// Which way round the page is, pictures to PDF.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Orientation {
    /// A wide picture gets a wide page.
    #[default]
    Auto,
    Portrait,
    Landscape,
}

impl Orientation {
    pub(crate) const ALL: [Self; 3] = [Self::Auto, Self::Portrait, Self::Landscape];
}

/// How the picture sits on the page, pictures to PDF.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Fit {
    /// The whole picture, with page showing around it.
    #[default]
    Contain,
    /// The page covered, the picture cropped by its edges.
    Cover,
}

impl Fit {
    pub(crate) const ALL: [Self; 2] = [Self::Contain, Self::Cover];
}

/// The page margin kept around the picture, pictures to PDF.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Margin {
    #[default]
    None,
    /// 10 mm.
    Small,
    /// 20 mm.
    Normal,
}

impl Margin {
    pub(crate) const ALL: [Self; 3] = [Self::None, Self::Small, Self::Normal];

    fn points(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Small => 28.35,
            Self::Normal => 56.69,
        }
    }
}

/// How much picture goes into the PDF: the long side kept, and the JPEG quality.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PdfQuality {
    /// 1600 px, quality 75: a small file.
    Small,
    /// 2400 px, quality 90.
    #[default]
    Normal,
    /// The picture as it is, quality 95.
    Large,
}

impl PdfQuality {
    pub(crate) const ALL: [Self; 3] = [Self::Small, Self::Normal, Self::Large];

    fn max_long(self) -> Option<u32> {
        match self {
            Self::Small => Some(1600),
            Self::Normal => Some(2400),
            Self::Large => None,
        }
    }

    fn jpeg_quality(self) -> u8 {
        match self {
            Self::Small => 75,
            Self::Normal => 90,
            Self::Large => 95,
        }
    }
}

/// Resolutions the PDF-to-pictures dialog offers, in dpi.
pub(crate) const DPI_CHOICES: [u32; 5] = [150, 200, 300, 450, 600];

/// Quality and scale from a plain click (the defaults) or the options dialog, and the
/// pictures↔PDF detail dialog's choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    /// 1–100. JPEG, AVIF and JPEG XL use it.
    pub(crate) quality: u8,
    /// Percent, 10–400. 100 leaves the pixels as decoded.
    pub(crate) scale_percent: u32,
    /// Pictures to PDF: one PDF with a page each, not a PDF per picture.
    pub(crate) combine_pdf: bool,
    pub(crate) page_size: PageSize,
    pub(crate) orientation: Orientation,
    pub(crate) fit: Fit,
    pub(crate) margin: Margin,
    pub(crate) pdf_quality: PdfQuality,
    /// PDF to pictures: the resolution, 72–600 dpi.
    pub(crate) dpi: u32,
    /// PDF to pictures: pages as written (`1-3, 5`), empty for every page.
    pub(crate) pages: String,
    /// PDF to pictures: into a folder named after the document, when several pages come out.
    pub(crate) into_folder: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: 90,
            scale_percent: 100,
            combine_pdf: true,
            page_size: PageSize::default(),
            orientation: Orientation::default(),
            fit: Fit::default(),
            margin: Margin::default(),
            pdf_quality: PdfQuality::default(),
            dpi: 200,
            pages: String::new(),
            into_folder: true,
        }
    }
}

impl Options {
    fn clamped(mut self) -> Self {
        self.quality = self.quality.clamp(1, 100);
        self.scale_percent = self.scale_percent.clamp(10, 400);
        self.dpi = self.dpi.clamp(72, 600);
        self
    }
}

/// The pages a spec names: `None` for every page (an empty spec), else the 1-based ranges as
/// written. `Err` for anything that is not a page or a range of pages.
pub(crate) fn parse_page_spec(text: &str) -> Result<Option<Vec<(u32, u32)>>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let mut ranges = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        let (first, last) = match part.split_once('-') {
            Some((first, last)) => (first.trim(), last.trim()),
            None => (part, part),
        };
        let first: u32 = first.parse().map_err(|_err| ())?;
        let last: u32 = last.parse().map_err(|_err| ())?;
        if first == 0 || last < first {
            return Err(());
        }
        ranges.push((first, last));
    }
    Ok(Some(ranges))
}

/// The 0-based pages `spec` picks out of `total`, each once, in order. Pages past the end
/// are left out.
fn expand_pages(spec: Option<&[(u32, u32)]>, total: u32) -> Vec<u32> {
    let Some(ranges) = spec else {
        return (0..total).collect();
    };
    let mut pages: Vec<u32> = ranges
        .iter()
        .flat_map(|&(first, last)| first.saturating_sub(1)..last.min(total))
        .collect();
    pages.sort_unstable();
    pages.dedup();
    pages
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
        "png"
            | "jpg"
            | "jpeg"
            | "webp"
            | "tif"
            | "tiff"
            | "bmp"
            | "gif"
            | "ico"
            | "qoi"
            | "heic"
            | "heif"
    )
}

/// Whether the file is a PDF, whose pages Convert can write as pictures. Extension only.
pub(crate) fn is_pdf_source(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
}

/// Whether every selected file is a video pito-codecs can read. Extension only, as above.
/// The containers are the ones its `media` front opens: MP4, MOV, MKV and WebM.
pub(crate) fn is_video_source(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp4" | "mov" | "mkv" | "webm"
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
        let shell = std::sync::Arc::clone(&self.services.shell);
        spawn_thread("convert", move || {
            let render = |path: &Path, page: u32, dpi: Option<u32>| {
                let drawn = match dpi {
                    Some(dpi) => shell.render_pdf_export(path, page, dpi),
                    None => shell.render_pdf(path, page, (2, 2)),
                };
                drawn.map_err(|err| err.to_string())
            };
            let report = convert_all(&paths, format, opts, &render);
            let _ = tx.send(AppEvent::Notice(report.notice()));
            let _ = tx.send(AppEvent::ImagesConverted);
        });
    }
}

/// Draws a PDF page for Convert: `None` dpi asks the page count, `Some(dpi)` the page.
pub(crate) type PdfRenderer<'a> =
    dyn Fn(&Path, u32, Option<u32>) -> Result<crate::shell::PdfRender, String> + 'a;

/// Convert each path. One failure does not stop the rest. Names already chosen in this batch
/// count as taken, so two sources with the same stem do not land on one file. `render`
/// draws a PDF's pages (PDF to pictures): `None` dpi asks the page count with a small
/// render, `Some(dpi)` draws the page at that resolution.
pub(crate) fn convert_all(
    paths: &[PathBuf],
    format: OutFormat,
    opts: Options,
    render: &PdfRenderer<'_>,
) -> Report {
    let opts = opts.clamped();
    if format == OutFormat::Pdf && paths.iter().all(|path| is_source(path)) {
        return pictures_to_pdf(paths, &opts);
    }
    if OutFormat::PDF_ALL.contains(&format) && paths.iter().all(|path| is_pdf_source(path)) {
        return pdf_to_pictures(paths, format, &opts, render);
    }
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
            convert_one(path, format, &opts, names, &mut claimed)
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
    opts: &Options,
    names: Option<&HashSet<String>>,
    claimed: &mut HashSet<String>,
) -> Result<(), String> {
    if is_video_source(path) {
        return convert_video_one(path, format, opts, names, claimed);
    }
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

/// Pictures to PDF: one PDF with a page per picture, or a PDF per picture, beside the
/// first (or each) original. A picture that fails is left out; the rest still make a PDF.
fn pictures_to_pdf(paths: &[PathBuf], opts: &Options) -> Report {
    let mut claimed: HashSet<String> = HashSet::new();
    let mut ok = 0;
    let mut errors = Vec::new();
    let mut pages: Vec<PdfPage> = Vec::new();
    for path in paths {
        let made =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pdf_page_of(path, opts)));
        match made {
            Ok(Ok(page)) => {
                if opts.combine_pdf {
                    pages.push(page);
                } else {
                    match write_pdf(path, &[page], &mut claimed) {
                        Ok(()) => ok += 1,
                        Err(msg) => errors.push(msg),
                    }
                }
            }
            Ok(Err(msg)) => errors.push(msg),
            Err(_) => errors.push(t!("convert.err_read", name = file_name(path)).into_owned()),
        }
    }
    if opts.combine_pdf && !pages.is_empty() {
        match write_pdf(&paths[0], &pages, &mut claimed) {
            Ok(()) => ok += 1,
            Err(msg) => errors.push(msg),
        }
    }
    Report { ok, errors }
}

fn write_pdf(
    source: &Path,
    pages: &[PdfPage],
    claimed: &mut HashSet<String>,
) -> Result<(), String> {
    let dest = destination(source, "pdf", None, claimed);
    write_new(&dest, &pdf_with_pages(pages)).map_err(|err| {
        log::warn!("convert {}: {err}", dest.display());
        t!("convert.err_save", name = file_name(source)).into_owned()
    })?;
    claimed.insert(path_key(&dest));
    Ok(())
}

/// One picture as a PDF page: flattened on white, shrunk to the quality preset's long
/// side, JPEG-encoded, and placed on the chosen page.
fn pdf_page_of(path: &Path, opts: &Options) -> Result<PdfPage, String> {
    let image = decode(path)?;
    let image = shrink_long_side(image, opts.pdf_quality.max_long());
    let rgb = flatten_on_white(&image.to_rgba8());
    let jpeg = encode_jpeg_rgb(&rgb, opts.pdf_quality.jpeg_quality()).map_err(|err| {
        log::warn!("convert {} failed: {err:?}", path.display());
        t!("convert.err_encode", name = file_name(path)).into_owned()
    })?;
    let (page_w, page_h, x, y, w, h) = page_layout(rgb.width(), rgb.height(), opts);
    Ok(PdfPage {
        jpeg,
        width: rgb.width(),
        height: rgb.height(),
        page_w,
        page_h,
        x,
        y,
        w,
        h,
    })
}

/// Never enlarged: a picture past `max_long` comes down to it, aspect kept.
fn shrink_long_side(image: DynamicImage, max_long: Option<u32>) -> DynamicImage {
    let Some(max_long) = max_long else {
        return image;
    };
    let long = image.width().max(image.height());
    if long <= max_long {
        return image;
    }
    let width = (u64::from(image.width()) * u64::from(max_long) / u64::from(long)).max(1);
    let height = (u64::from(image.height()) * u64::from(max_long) / u64::from(long)).max(1);
    image.resize_exact(
        u32::try_from(width).unwrap_or(1),
        u32::try_from(height).unwrap_or(1),
        image::imageops::FilterType::Lanczos3,
    )
}

/// Where a picture sits on its page, in points: the page, then the picture's box from the
/// page's bottom-left. Centered either way; `Cover` overflows and the page crops it.
fn page_layout(image_w: u32, image_h: u32, opts: &Options) -> (f32, f32, f32, f32, f32, f32) {
    let (iw, ih) = (image_w.max(1) as f32, image_h.max(1) as f32);
    let Some((mut page_w, mut page_h)) = opts.page_size.points() else {
        return (iw, ih, 0.0, 0.0, iw, ih);
    };
    let landscape = match opts.orientation {
        Orientation::Auto => iw > ih,
        Orientation::Portrait => false,
        Orientation::Landscape => true,
    };
    if landscape {
        std::mem::swap(&mut page_w, &mut page_h);
    }
    let margin = opts.margin.points();
    let avail_w = (page_w - 2.0 * margin).max(1.0);
    let avail_h = (page_h - 2.0 * margin).max(1.0);
    let scale = match opts.fit {
        Fit::Contain => (avail_w / iw).min(avail_h / ih),
        Fit::Cover => (avail_w / iw).max(avail_h / ih),
    };
    let (w, h) = (iw * scale, ih * scale);
    (page_w, page_h, (page_w - w) / 2.0, (page_h - h) / 2.0, w, h)
}

/// A PDF's pages as picture files: `stem-001.png` and on, beside the PDF or in a folder
/// named after it. One page failing does not stop the rest.
fn pdf_to_pictures(
    paths: &[PathBuf],
    format: OutFormat,
    opts: &Options,
    render: &PdfRenderer<'_>,
) -> Report {
    let spec = parse_page_spec(&opts.pages).ok().flatten();
    let mut claimed: HashSet<String> = HashSet::new();
    let mut ok = 0;
    let mut errors = Vec::new();
    for path in paths {
        match pdf_pages_to_pictures(path, format, opts, spec.as_deref(), render, &mut claimed) {
            Ok((written, mut page_errors)) => {
                ok += written;
                errors.append(&mut page_errors);
            }
            Err(msg) => errors.push(msg),
        }
    }
    Report { ok, errors }
}

fn pdf_pages_to_pictures(
    path: &Path,
    format: OutFormat,
    opts: &Options,
    spec: Option<&[(u32, u32)]>,
    render: &PdfRenderer<'_>,
    claimed: &mut HashSet<String>,
) -> Result<(usize, Vec<String>), String> {
    let read_err = || t!("convert.err_read", name = file_name(path)).into_owned();
    // A small render first: the page count names the files and picks the pages.
    let probe = render(path, 0, None).map_err(|err| {
        log::warn!("convert {}: {err}", path.display());
        read_err()
    })?;
    let total = probe.pages;
    if total == 0 {
        return Err(read_err());
    }
    let pages = expand_pages(spec, total);
    if pages.is_empty() {
        return Err(t!("convert.err_no_pages", name = file_name(path)).into_owned());
    }
    let dir = page_dir(path, pages.len(), opts, claimed)?;
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "page".to_owned());
    let digits = total.to_string().len().max(3);
    let mut written = 0;
    let mut errors = Vec::new();
    for page in pages {
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            write_page_picture(
                path, page, &dir, &stem, digits, format, opts, render, claimed,
            )
        }));
        match made {
            Ok(Ok(())) => written += 1,
            Ok(Err(msg)) => errors.push(msg),
            Err(_) => errors
                .push(t!("convert.err_page", name = file_name(path), page = page + 1).into_owned()),
        }
    }
    Ok((written, errors))
}

/// Where a PDF's page pictures go: beside it, or in a new folder named after it when
/// several pages come out and the dialog asked for one. The folder never overwrites.
fn page_dir(
    path: &Path,
    count: usize,
    opts: &Options,
    claimed: &mut HashSet<String>,
) -> Result<PathBuf, String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    if !opts.into_folder || count < 2 {
        return Ok(parent.to_path_buf());
    }
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "page".to_owned());
    for n in 0..100_000u32 {
        let name = if n == 0 {
            stem.clone()
        } else {
            format!("{stem} ({n})")
        };
        let dir = parent.join(&name);
        if claimed.contains(&path_key(&dir)) {
            continue;
        }
        match std::fs::create_dir(&dir) {
            Ok(()) => {
                claimed.insert(path_key(&dir));
                return Ok(dir);
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(err) => {
                log::warn!("convert {}: {err}", dir.display());
                return Err(t!("convert.err_save", name = file_name(path)).into_owned());
            }
        }
    }
    Err(t!("convert.err_save", name = file_name(path)).into_owned())
}

#[expect(
    clippy::too_many_arguments,
    reason = "one page's whole context, named at the call"
)]
fn write_page_picture(
    path: &Path,
    page: u32,
    dir: &Path,
    stem: &str,
    digits: usize,
    format: OutFormat,
    opts: &Options,
    render: &PdfRenderer<'_>,
    claimed: &mut HashSet<String>,
) -> Result<(), String> {
    let page_err = || t!("convert.err_page", name = file_name(path), page = page + 1).into_owned();
    let rendered = render(path, page, Some(opts.dpi)).map_err(|err| {
        log::warn!("convert {} page {}: {err}", path.display(), page + 1);
        page_err()
    })?;
    let image = rendered.image;
    let rgba =
        image::RgbaImage::from_raw(image.width, image.height, image.rgba).ok_or_else(page_err)?;
    let bytes = encode(&DynamicImage::ImageRgba8(rgba), format, opts.quality).map_err(|err| {
        log::warn!(
            "convert {} page {} failed: {err:?}",
            path.display(),
            page + 1
        );
        page_err()
    })?;
    let page_stem = format!("{stem}-{:0digits$}", page + 1);
    let name = taken_name(&page_stem, format.extension(), |lower| {
        claimed.contains(&path_key(&dir.join(lower))) || dir.join(lower).exists()
    });
    let dest = dir.join(name);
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
    // HEIC/HEIF: the `image` crate has no decoder; Tetra's own (heic-rs) gives the
    // upright picture whole, within the same pixel cap as the other formats.
    if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "heic" | "heif"))
    {
        if std::fs::metadata(path).is_ok_and(|meta| meta.len() > 256 * 1024 * 1024) {
            return Err(large_err());
        }
        let bytes = std::fs::read(path).map_err(|err| {
            log::warn!("convert {}: {err}", path.display());
            read_err()
        })?;
        let photo = arke_core::thumbs::decode_photo(&bytes, u32::MAX).map_err(|err| {
            log::warn!("convert {}: {err}", path.display());
            match err {
                arke_core::thumbs::DecodeError::TooLarge { .. } => large_err(),
                _ => read_err(),
            }
        })?;
        if u64::from(photo.width) * u64::from(photo.height) > MAX_PIXELS {
            return Err(large_err());
        }
        let rgba =
            image::RgbaImage::from_raw(photo.image.width, photo.image.height, photo.image.rgba)
                .ok_or_else(read_err)?;
        return Ok(DynamicImage::ImageRgba8(rgba));
    }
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
        // A picture is never offered MP4; a video takes `convert_video_one`.
        OutFormat::Mp4 => Err(Fail::Encode),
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

/// One page of a written PDF: a JPEG, its pixel size, and where it sits on the page
/// (points, from the page's bottom-left).
struct PdfPage {
    jpeg: Vec<u8>,
    width: u32,
    height: u32,
    page_w: f32,
    page_h: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// A point size as PDF writes it: whole numbers plain, fractions to two places.
fn pt(value: f32) -> String {
    if (value - value.round()).abs() < 0.005 {
        format!("{}", value.round() as i64)
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// A PDF of `pages`, each page's JPEG as a `/DCTDecode` image placed by its box.
fn pdf_with_pages(pages: &[PdfPage]) -> Vec<u8> {
    let kids: Vec<String> = (0..pages.len())
        .map(|index| format!("{} 0 R", 3 + index * 3))
        .collect();
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into_bytes(),
    ];
    for (index, page) in pages.iter().enumerate() {
        let content_at = 4 + index * 3;
        let image_at = 5 + index * 3;
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {content_at} 0 R /Resources << /XObject << /Im {image_at} 0 R >> >> >>",
                pt(page.page_w),
                pt(page.page_h)
            )
            .into_bytes(),
        );
        let content = format!(
            "q\n{} 0 0 {} {} {} cm\n/Im Do\nQ\n",
            pt(page.w),
            pt(page.h),
            pt(page.x),
            pt(page.y)
        );
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{content}endstream",
                content.len()
            )
            .into_bytes(),
        );
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            page.width,
            page.height,
            page.jpeg.len()
        )
        .into_bytes();
        body.extend(&page.jpeg);
        body.extend(b"\nendstream");
        objects.push(body);
    }
    let mut out = Vec::new();
    // The binary comment marks the file as binary, so a reader keeps the JPEG bytes intact.
    out.extend(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0u64; objects.len() + 1];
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
    let _ = writeln!(out, "xref\n0 {}", objects.len() + 1);
    out.extend(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        let _ = writeln!(out, "{offset:010} 00000 n ");
    }
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    out
}

/// A one-page PDF the size of the image, with `jpeg` as a `/DCTDecode` image.
fn pdf_with_jpeg(jpeg: &[u8], width: u32, height: u32) -> Vec<u8> {
    pdf_with_pages(&[PdfPage {
        jpeg: jpeg.to_vec(),
        width,
        height,
        page_w: width as f32,
        page_h: height as f32,
        x: 0.0,
        y: 0.0,
        w: width as f32,
        h: height as f32,
    }])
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

/// Animated GIF/WebP frames at most: five minutes at the 12 fps cap below.
const MAX_ANIM_FRAMES: u64 = 3600;

/// Animated GIF/WebP width at most, before the scale option (pcod's default).
const ANIM_WIDTH: u32 = 800;

/// Animated GIF/WebP frame rate at most (pcod's default).
const ANIM_FPS: u32 = 12;

/// Quality 1–100 as an H.264 CRF: 100 is 12, the default 90 is 15, 1 is 40.
fn crf_for_quality(quality: u8) -> u8 {
    let quality = u32::from(quality.clamp(1, 100));
    u8::try_from(40 - (quality - 1) * 28 / 99).unwrap_or(18)
}

fn convert_video_one(
    path: &Path,
    format: OutFormat,
    opts: &Options,
    names: Option<&HashSet<String>>,
    claimed: &mut HashSet<String>,
) -> Result<(), String> {
    use pito_codecs::media::{Prefs, probe};

    if !matches!(format, OutFormat::Mp4 | OutFormat::Gif | OutFormat::Webp) {
        return Err(t!("convert.err_encode", name = file_name(path)).into_owned());
    }
    let prefs = Prefs::default();
    let info = probe(path, &prefs).map_err(|err| {
        log::warn!("convert {}: {err}", path.display());
        t!("convert.err_read", name = file_name(path)).into_owned()
    })?;
    if info.duration <= 0.0 || info.width == 0 || info.height == 0 {
        return Err(t!("convert.err_read", name = file_name(path)).into_owned());
    }
    let dest = destination(path, format.extension(), names, claimed);
    match format {
        OutFormat::Mp4 => export_mp4(path, &info, &dest, opts, &prefs)?,
        OutFormat::Gif | OutFormat::Webp => {
            let bytes = encode_animated(path, &info, format, opts, &prefs)?;
            write_new(&dest, &bytes).map_err(|err| {
                log::warn!("convert {}: {err}", dest.display());
                t!("convert.err_save", name = file_name(path)).into_owned()
            })?;
        }
        _ => unreachable!("checked above"),
    }
    claimed.insert(path_key(&dest));
    Ok(())
}

/// Write the MP4 beside the original, under a partial name first, so a failure or a name
/// taken in the meantime never leaves a half-written file at the destination.
fn export_mp4(
    path: &Path,
    info: &pito_codecs::media::Probe,
    dest: &Path,
    opts: &Options,
    prefs: &pito_codecs::media::Prefs,
) -> Result<(), String> {
    use pito_codecs::media::{Codec, ExportOptions, Piece, export};

    let encode_err = || t!("convert.err_encode", name = file_name(path)).into_owned();
    let tmp = partial_path(dest);
    let options = ExportOptions {
        video: Codec::H264,
        crf: crf_for_quality(opts.quality),
        qp: None,
        audio_kbps: 192,
        prefs: prefs.clone(),
        ..ExportOptions::default()
    };
    let done = if opts.scale_percent == 100 {
        export(
            &tmp,
            &[Piece {
                path: path.to_path_buf(),
                from: 0.0,
                to: info.duration,
            }],
            options,
            |_progress| true,
        )
        .map(|_exported| ())
    } else {
        export_scaled_mp4(path, info, &tmp, opts, options)
    };
    if let Err(err) = done {
        log::warn!("convert {}: {err}", path.display());
        let _ = std::fs::remove_file(&tmp);
        return Err(encode_err());
    }
    if dest.exists() || std::fs::rename(&tmp, dest).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err(t!("convert.err_save", name = file_name(path)).into_owned());
    }
    Ok(())
}

/// `stem.tetra-partial.mp4`, counted up while taken, beside `dest`.
fn partial_path(dest: &Path) -> PathBuf {
    let dir = dest.parent().unwrap_or_else(|| Path::new("."));
    let stem = dest.file_stem().map_or_else(
        || "video".to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    for n in 0..100_000u32 {
        let name = if n == 0 {
            format!("{stem}.tetra-partial.mp4")
        } else {
            format!("{stem}.tetra-partial-{n}.mp4")
        };
        let candidate = dir.join(name);
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}.tetra-partial.mp4"))
}

/// The scaled MP4: decoded at the scaled height and re-encoded frame by frame, with the
/// soundtrack mixed to stereo. An odd scaled size, or frames that are not 8-bit 4:2:0,
/// fail rather than silently keeping the original size.
fn export_scaled_mp4(
    path: &Path,
    info: &pito_codecs::media::Probe,
    tmp: &Path,
    opts: &Options,
    options: pito_codecs::media::ExportOptions,
) -> pito_codecs::media::Result<()> {
    use pito_codecs::media::{
        AudioBuffer, Canvas, Error, PixelFormat, VideoFrame, audio_mix, decode_video, export_frames,
    };

    let prefs = options.prefs.clone();
    let (_shown_w, shown_h) = info.shown_size();
    let height = (u64::from(shown_h) * u64::from(opts.scale_percent) / 100).max(2);
    let height = u32::try_from(height & !1)
        .map_err(|_err| Error::Invalid(format!("scaled-height:{height}")))?;
    let mut video = decode_video(path, 0.0, Some(height), &prefs)?;
    let (width, height) = (video.width, video.height);
    if width == 0 || height == 0 || width % 2 == 1 || height % 2 == 1 {
        return Err(Error::Invalid(format!("scaled-picture:{width}x{height}")));
    }
    let fps = info.fps;
    let frames = (info.duration * f64::from(fps.0) / f64::from(fps.1.max(1))).round();
    let frames = if frames.is_finite() && frames > 0.0 {
        Some(frames as u64)
    } else {
        None
    };
    let sound = if info.audio.is_empty() {
        AudioBuffer::new(48_000, 2)
    } else {
        audio_mix(path, &[], 0.0, info.duration, 48_000, &prefs)?
    };
    let mut cursor = 0usize;
    export_frames(
        tmp,
        Canvas {
            width,
            height,
            fps,
            frames,
        },
        options,
        |_n, _spent| match video.next() {
            Some(Ok(frame))
                if frame.format == PixelFormat::Yuv420p8
                    && (frame.width, frame.height) == (width, height) =>
            {
                Ok(Some(VideoFrame::Cpu(frame)))
            }
            Some(Ok(frame)) => Err(Error::Unsupported(format!(
                "scaled-frames:{:?}:{}x{}",
                frame.format, frame.width, frame.height
            ))),
            Some(Err(err)) => Err(err),
            None => Ok(None),
        },
        |_upto, n| {
            let want = n.saturating_mul(2);
            let mut samples = vec![0.0f32; want];
            let have = sound.samples.len().saturating_sub(cursor).min(want);
            samples[..have].copy_from_slice(&sound.samples[cursor..cursor + have]);
            cursor += want;
            Ok(AudioBuffer {
                samples,
                rate: 48_000,
                channels: 2,
            })
        },
        |_progress| true,
    )
    .map(|_exported| ())
}

/// An animated GIF or WebP of the whole video: at most [`ANIM_WIDTH`] px wide and
/// [`ANIM_FPS`] fps before scaling, looping forever, as pcod writes by default.
fn encode_animated(
    path: &Path,
    info: &pito_codecs::media::Probe,
    format: OutFormat,
    opts: &Options,
    prefs: &pito_codecs::media::Prefs,
) -> Result<Vec<u8>, String> {
    use pito_codecs::media::{Seek, frames_at_seek};

    let encode_err = || t!("convert.err_encode", name = file_name(path)).into_owned();
    let (shown_w, shown_h) = info.shown_size();
    let width = u64::from(shown_w.min(ANIM_WIDTH)) * u64::from(opts.scale_percent) / 100;
    let width = width.max(2);
    let height = (u64::from(shown_h) * width / u64::from(shown_w.max(1))).max(2);
    if width.saturating_mul(height) > 16_000_000 {
        return Err(t!("convert.err_large", name = file_name(path)).into_owned());
    }
    let height = u32::try_from(height).map_err(|_err| encode_err())?;
    let fps = if u64::from(info.fps.0) <= u64::from(ANIM_FPS) * u64::from(info.fps.1.max(1)) {
        info.fps
    } else {
        (ANIM_FPS, 1)
    };
    let rate = f64::from(fps.0) / f64::from(fps.1.max(1));
    let count = (info.duration * rate).ceil();
    if !count.is_finite() || count < 1.0 || count > MAX_ANIM_FRAMES as f64 {
        return Err(t!("convert.err_large", name = file_name(path)).into_owned());
    }
    let count = count as u64;
    let times: Vec<f64> = (0..count)
        .map(|i| ((i as f64 + 0.5) / rate).min(info.duration * 0.999))
        .collect();
    let frames = frames_at_seek(path, &times, height, Seek::Exact, prefs).map_err(|err| {
        log::warn!("convert {}: {err}", path.display());
        encode_err()
    })?;
    let first = frames.first().ok_or_else(encode_err)?;
    let (width, height) = (first.width, first.height);
    if frames
        .iter()
        .any(|frame| (frame.width, frame.height) != (width, height))
    {
        return Err(encode_err());
    }
    match format {
        OutFormat::Gif => {
            let delays: Vec<u16> = (0..count)
                .map(|i| pito_codecs::gif::delay_cs(i, fps.0, fps.1))
                .collect();
            let colors = match opts.quality {
                90..=100 => 256,
                50..=89 => 128,
                _ => 64,
            };
            pito_codecs::gif::encode(
                &frames,
                &delays,
                pito_codecs::gif::EncodeOptions {
                    colors,
                    ..pito_codecs::gif::EncodeOptions::default()
                },
            )
            .map_err(|err| {
                log::warn!("convert {}: {err}", path.display());
                encode_err()
            })
        }
        OutFormat::Webp => {
            let mut encoder = pito_codecs::webp::AnimEncoder::new(
                width,
                height,
                pito_codecs::webp::Options::lossy(f32::from(opts.quality)),
                0,
            )
            .map_err(|err| {
                log::warn!("convert {}: {err}", path.display());
                encode_err()
            })?;
            let millis = (1000.0 / rate).round().max(1.0) as u32;
            for frame in &frames {
                encoder.add(frame, millis).map_err(|err| {
                    log::warn!("convert {}: {err}", path.display());
                    encode_err()
                })?;
            }
            encoder.finish().map_err(|err| {
                log::warn!("convert {}: {err}", path.display());
                encode_err()
            })
        }
        _ => Err(encode_err()),
    }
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
            &fake_render(),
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
            &fake_render(),
        );
        assert_eq!(report.ok, 2, "{:?}", report.errors);
        assert!(dir.path().join("photo (2).png").is_file());
        assert!(dir.path().join("photo (3).png").is_file());

        let bad = dir.path().join("bad.png");
        std::fs::write(&bad, b"this is not a png").unwrap();
        let report = convert_all(&[bad], OutFormat::Jpeg, Options::default(), &fake_render());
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
    /// A two-second 64x48 clip with a moving box and a silent soundtrack, written by
    /// pito-codecs itself so the test needs no fixture file.
    fn sample_video(dir: &Path) -> PathBuf {
        use pito_codecs::media::{
            AudioBuffer, Canvas, Codec, ExportOptions, Frame, PixelFormat, TimeBase, VideoFrame,
            export_frames,
        };
        let path = dir.join("clip.mp4");
        export_frames(
            &path,
            Canvas {
                width: 64,
                height: 48,
                fps: (12, 1),
                frames: Some(24),
            },
            ExportOptions {
                video: Codec::H264,
                crf: 18,
                qp: None,
                ..ExportOptions::default()
            },
            |n, spent| {
                let mut frame = spent.unwrap_or_else(|| {
                    Frame::new(PixelFormat::Yuv420p8, 64, 48, 0, TimeBase::new(1, 12))
                });
                for plane in &mut frame.planes {
                    plane.data.fill(128);
                }
                let left = (n as usize * 2) % 48;
                for y in 16..32usize {
                    for x in 0..64usize {
                        let inside = (left..left + 16).contains(&x);
                        frame.planes[0].data[y * frame.planes[0].stride + x] =
                            if inside { 235 } else { 40 };
                    }
                }
                frame.pts = n.cast_signed();
                Ok(Some(VideoFrame::Cpu(frame)))
            },
            |_upto, n| {
                Ok(AudioBuffer {
                    samples: vec![0.0; n * 2],
                    rate: 48_000,
                    channels: 2,
                })
            },
            |_progress| true,
        )
        .expect("sample video");
        path
    }

    #[test]
    fn video_sources_are_the_containers_pito_codecs_opens() {
        for name in ["a.mp4", "a.MOV", "a.mkv", "a.webm"] {
            assert!(is_video_source(Path::new(name)), "{name}");
            assert!(!is_source(Path::new(name)), "{name}");
        }
        for name in ["a.avi", "a.png", "a"] {
            assert!(!is_video_source(Path::new(name)), "{name}");
        }
        assert_eq!(crf_for_quality(100), 12);
        assert_eq!(crf_for_quality(90), 15);
        assert_eq!(crf_for_quality(1), 40);
    }

    #[test]
    fn a_video_converts_to_mp4_gif_and_webp_beside_the_original() {
        let dir = tempfile::tempdir().unwrap();
        let clip = sample_video(dir.path());
        let before = std::fs::read(&clip).unwrap();

        let report = convert_all(
            std::slice::from_ref(&clip),
            OutFormat::Mp4,
            Options::default(),
            &fake_render(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        assert_eq!(std::fs::read(&clip).unwrap(), before, "original untouched");
        let mp4 = dir.path().join("clip (1).mp4");
        let info = pito_codecs::media::probe(&mp4, &pito_codecs::media::Prefs::default())
            .expect("probe converted mp4");
        assert_eq!((info.width, info.height), (64, 48));
        assert_eq!(info.video_codec, Some(pito_codecs::media::Codec::H264));

        let report = convert_all(
            std::slice::from_ref(&clip),
            OutFormat::Gif,
            Options::default(),
            &fake_render(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        let gif = std::fs::read(dir.path().join("clip.gif")).unwrap();
        assert!(gif.starts_with(b"GIF89a"), "{gif:02X?}");
        let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(gif)).expect("gif decoder");
        let frames = image::AnimationDecoder::into_frames(decoder)
            .collect_frames()
            .expect("gif frames");
        assert!(frames.len() > 1, "animated, {} frames", frames.len());

        let report = convert_all(
            std::slice::from_ref(&clip),
            OutFormat::Webp,
            Options::default(),
            &fake_render(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        let webp = std::fs::read(dir.path().join("clip.webp")).unwrap();
        assert!(webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP");
        assert!(
            webp.windows(4).any(|chunk| chunk == b"ANIM"),
            "animated webp"
        );
    }

    #[test]
    fn a_scaled_video_converts_at_the_scaled_size() {
        let dir = tempfile::tempdir().unwrap();
        let clip = sample_video(dir.path());
        let report = convert_all(
            std::slice::from_ref(&clip),
            OutFormat::Mp4,
            Options {
                quality: 90,
                scale_percent: 50,
                ..Options::default()
            },
            &fake_render(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        let info = pito_codecs::media::probe(
            &dir.path().join("clip (1).mp4"),
            &pito_codecs::media::Prefs::default(),
        )
        .expect("probe scaled mp4");
        assert_eq!((info.width, info.height), (32, 24));
    }

    /// A renderer that draws a three-page PDF as solid pages.
    fn fake_render() -> impl Fn(&Path, u32, Option<u32>) -> Result<crate::shell::PdfRender, String>
    {
        |_path, page, dpi| Ok(fake_drawn(page, dpi))
    }

    fn fake_drawn(page: u32, dpi: Option<u32>) -> crate::shell::PdfRender {
        match dpi {
            None => fake_page(2, 2),
            Some(dpi) => {
                // A page a tenth of an inch square at the dpi asked for, tinted by number.
                let side = dpi / 10;
                let mut rendered = fake_page(side, side);
                for pixel in rendered.image.rgba.as_chunks_mut::<4>().0 {
                    pixel[0] = u8::try_from(page * 40).unwrap_or(0);
                }
                rendered
            }
        }
    }

    fn fake_page(width: u32, height: u32) -> crate::shell::PdfRender {
        crate::shell::PdfRender {
            pages: 3,
            image: arke_core::thumbs::Thumbnail {
                width,
                height,
                rgba: vec![255; (width * height * 4) as usize],
            },
            text: std::sync::Arc::from([]),
        }
    }

    #[test]
    fn page_specs_parse_and_expand() {
        assert_eq!(parse_page_spec(""), Ok(None));
        assert_eq!(parse_page_spec("  "), Ok(None));
        assert_eq!(parse_page_spec("1-3, 5"), Ok(Some(vec![(1, 3), (5, 5)])));
        assert!(parse_page_spec("0").is_err());
        assert!(parse_page_spec("3-1").is_err());
        assert!(parse_page_spec("a").is_err());
        assert!(parse_page_spec("1,,2").is_err());
        assert_eq!(expand_pages(None, 3), [0, 1, 2]);
        assert_eq!(expand_pages(Some(&[(2, 9), (1, 1), (2, 2)]), 3), [0, 1, 2]);
        assert_eq!(expand_pages(Some(&[(9, 9)]), 3), Vec::<u32>::new());
    }

    #[test]
    fn page_layout_centers_on_the_chosen_page() {
        let opts = Options::default();
        // A wide picture on A4: the page turns landscape and the picture fills its width.
        let (pw, ph, x, y, w, h) = page_layout(4000, 2000, &opts);
        assert!(
            (pw - 841.89).abs() < 0.01 && (ph - 595.28).abs() < 0.01,
            "{pw}x{ph}"
        );
        assert!((w - pw).abs() < 0.01 && x.abs() < 0.01, "{x} {w}");
        assert!(y > 0.0 && (y * 2.0 + h - ph).abs() < 0.01, "{y} {h}");
        // Cover with a margin: the picture overflows the page instead of showing it.
        let opts = Options {
            fit: Fit::Cover,
            margin: Margin::Normal,
            orientation: Orientation::Portrait,
            ..Options::default()
        };
        let (pw, ph, x, _y, w, h) = page_layout(4000, 3000, &opts);
        assert!(pw < ph && w > pw && x < 0.0, "{pw}x{ph} {x} {w}x{h}");
        // Original: the page is the picture.
        let opts = Options {
            page_size: PageSize::Original,
            ..Options::default()
        };
        assert_eq!(
            page_layout(640, 480, &opts),
            (640.0, 480.0, 0.0, 0.0, 640.0, 480.0)
        );
    }

    #[test]
    fn pictures_combine_into_one_pdf_or_one_each() {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Vec::new();
        for name in ["one.png", "two.png"] {
            let path = dir.path().join(name);
            image::RgbaImage::from_pixel(40, 30, image::Rgba([9, 8, 7, 255]))
                .save(&path)
                .unwrap();
            paths.push(path);
        }
        let report = convert_all(&paths, OutFormat::Pdf, Options::default(), &fake_render());
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        let pdf = std::fs::read(dir.path().join("one.pdf")).unwrap();
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Count 2"), "{text}");
        assert!(text.contains("/MediaBox [0 0 841.89 595.28]"), "{text}");
        assert!(!dir.path().join("two.pdf").exists());

        let report = convert_all(
            &paths,
            OutFormat::Pdf,
            Options {
                combine_pdf: false,
                page_size: PageSize::Original,
                ..Options::default()
            },
            &fake_render(),
        );
        assert_eq!(report.ok, 2, "{:?}", report.errors);
        for name in ["one (1).pdf", "two.pdf"] {
            let pdf = std::fs::read(dir.path().join(name)).unwrap();
            let text = String::from_utf8_lossy(&pdf);
            assert!(text.contains("/Count 1"), "{name}: {text}");
            assert!(text.contains("/MediaBox [0 0 40 30]"), "{name}: {text}");
        }
    }

    #[test]
    fn a_pdf_becomes_page_pictures_at_the_dpi() {
        let dir = tempfile::tempdir().unwrap();
        let pdf = dir.path().join("doc.pdf");
        std::fs::write(&pdf, b"%PDF-1.4 fake").unwrap();
        let asked = std::sync::Arc::new(parking_lot::Mutex::new(Vec::new()));
        let log = std::sync::Arc::clone(&asked);
        let render = move |_path: &Path, page: u32, dpi: Option<u32>| {
            if let Some(dpi) = dpi {
                log.lock().push(dpi);
            }
            Ok(fake_drawn(page, dpi))
        };
        let report = convert_all(
            std::slice::from_ref(&pdf),
            OutFormat::Png,
            Options {
                dpi: 600,
                pages: "2-3".to_owned(),
                ..Options::default()
            },
            &render,
        );
        assert_eq!(report.ok, 2, "{:?}", report.errors);
        assert_eq!(*asked.lock(), [600, 600]);
        // Two pages: into a folder named after the document, numbered from the document.
        for name in ["doc-002.png", "doc-003.png"] {
            let bytes = std::fs::read(dir.path().join("doc").join(name)).unwrap();
            let back = ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .unwrap()
                .decode()
                .unwrap();
            assert_eq!((back.width(), back.height()), (60, 60), "{name}");
        }
        // One page, no folder: beside the PDF.
        let report = convert_all(
            std::slice::from_ref(&pdf),
            OutFormat::Jpeg,
            Options {
                pages: "1".to_owned(),
                ..Options::default()
            },
            &fake_render(),
        );
        assert_eq!(report.ok, 1, "{:?}", report.errors);
        assert!(dir.path().join("doc-001.jpg").is_file());
        // A spec past the end writes nothing and says so.
        let report = convert_all(
            std::slice::from_ref(&pdf),
            OutFormat::Png,
            Options {
                pages: "9".to_owned(),
                ..Options::default()
            },
            &fake_render(),
        );
        assert_eq!(report.ok, 0);
        assert_eq!(report.errors.len(), 1);
    }
}

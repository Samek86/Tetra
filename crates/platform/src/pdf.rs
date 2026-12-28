//! PDF pages for previews and thumbnails, drawn with hayro on every system.
//!
//! The page image and its characters come from one read of the file. When this path cannot read a
//! file (damaged, encrypted, past the size and page limits, or still running after the time limit),
//! it returns an error and the caller uses the operating system's renderer.
//!
//! Characters follow the glyph-run model in rpdf (`src/text.rs`, MIT License, Copyright (c) 2026
//! hamed, <https://github.com/Hamed-Ej/rpdf>): one cell per character, a space where the pen jumped,
//! and a line break between visual lines. The notice is in `THIRD_PARTY_NOTICES.md`.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use hayro::hayro_interpret::font::{FallbackFontQuery, FontData, FontQuery, Glyph, GlyphRun};
use hayro::hayro_interpret::hayro_cmap::{BfString, CidFamily};
use hayro::hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, Paint, SoftMask, TransformExt, interpret_page,
};
use hayro::hayro_syntax::page::Page;
use hayro::kurbo::{Affine, BezPath, Rect};
use hayro::vello_cpu::color::PremulRgba8;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};

use crate::error::PlatformError;
use crate::types::{PdfRender, PdfTextCell};

/// Largest side of a rendered page, in pixels, whatever the caller asks for.
pub(crate) const MAX_SIDE: u32 = 4096;

/// Largest side of an exported page (Convert, PDF to pictures). A4 at 600 dpi is 4961×7016.
pub(crate) const EXPORT_MAX_SIDE: u32 = 12_000;

/// Most pixels an exported page may have. A4 at 600 dpi is about 35 megapixels; past this the
/// page is left unexported rather than holding several hundred megabytes of pixels.
const EXPORT_MAX_PIXELS: u64 = 48_000_000;

/// How long one exported page may take. Export is a batch the user asked for, not a preview.
const EXPORT_LIMIT: Duration = Duration::from_secs(60);

/// A file larger than this is left to the operating system's renderer, which can stream it.
const MAX_BYTES: usize = 128 << 20;

/// Pages read out of one document. A file with more is left to the operating system's renderer.
const MAX_PAGES: usize = 10_000;

/// Characters kept from one page. The rest are dropped, and the image is still returned.
const MAX_CELLS: usize = 80_000;

/// Characters kept from one whole-document read ([`extract_file`]), across all its pages.
/// At [`MAX_CELLS`] a page, a long document would otherwise hold hundreds of millions of
/// cells for as long as its find bar stays open.
const MAX_TOTAL_CELLS: usize = 2_000_000;

/// Matches [`search`] returns at most. A one-letter query in a long document matches
/// hundreds of thousands of times; nobody steps through those, and every hit is a
/// highlight rectangle waiting to be drawn.
pub const MAX_HITS: usize = 1_000;

/// Characters one glyph may expand to through its ToUnicode map. Real expansions are
/// ligatures (a few characters); a crafted map can name thousands for every glyph.
const MAX_CHARS_PER_GLYPH: usize = 16;

/// Page count a fallback renderer may report. Past this the count is not believed: it
/// sizes per-page vectors and page arithmetic in the callers.
pub(crate) const MAX_REPORTED_PAGES: u32 = 100_000;

/// `pages` when a fallback renderer may be believed, else `None`.
pub(crate) fn sane_page_count(pages: u32) -> Option<u32> {
    (1..=MAX_REPORTED_PAGES).contains(&pages).then_some(pages)
}

/// How long one page may take before the operating system's renderer is used instead.
const RENDER_LIMIT: Duration = Duration::from_secs(8);

/// How long a background text read may run before it returns the pages it has.
const EXTRACT_LIMIT: Duration = Duration::from_secs(8);

/// Hard bound on a background text read, open and page list included: a read still
/// running (or panicked) past it is an error, not a thread left behind for good.
const EXTRACT_HARD_LIMIT: Duration = Duration::from_secs(16);

/// Pretendard JP, the same file the UI already ships. One copy on disk; the bytes are referenced.
const PRETENDARD_JP: &[u8] = include_bytes!("../../app/fonts/PretendardJPVariable.ttf");

/// Bytes of the bundled face. `Arc` holds the reference, so the face is not copied on a query.
struct BundledFont(&'static [u8]);

impl AsRef<[u8]> for BundledFont {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

/// A match from [`search`]: an inclusive cell range on one page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdfHit {
    /// Page index, counting from 0.
    pub page: u32,
    /// First cell of the match.
    pub start: u32,
    /// Last cell of the match.
    pub end: u32,
}

/// Pixel size that fits a `page_w` × `page_h` page inside `max`, keeping its aspect ratio.
/// Never 0, never past [`MAX_SIDE`].
pub(crate) fn fit_page(page_w: f32, page_h: f32, max: (u32, u32)) -> (u32, u32) {
    fit_page_capped(page_w, page_h, max, MAX_SIDE)
}

/// [`fit_page`] with the caller's own side cap (export, past the preview cap).
pub(crate) fn fit_page_capped(page_w: f32, page_h: f32, max: (u32, u32), cap: u32) -> (u32, u32) {
    let (mw, mh) = (max.0.clamp(1, cap) as f32, max.1.clamp(1, cap) as f32);
    let (pw, ph) = (page_w.max(1.), page_h.max(1.));
    let scale = (mw / pw).min(mh / ph);
    let side = |v: f32| ((v * scale).round() as u32).clamp(1, cap);
    (side(pw), side(ph))
}

/// Pixel size of a `page_w` × `page_h` point page at `dpi`, or `None` past the export caps.
pub(crate) fn export_size(page_w: f32, page_h: f32, dpi: u32) -> Option<(u32, u32)> {
    let (page_w, page_h) = sane_points(page_w, page_h)?;
    let scale = f64::from(dpi.clamp(1, 600)) / 72.0;
    let width = (f64::from(page_w) * scale).round();
    let height = (f64::from(page_h) * scale).round();
    if !(1.0..=f64::from(EXPORT_MAX_SIDE)).contains(&width)
        || !(1.0..=f64::from(EXPORT_MAX_SIDE)).contains(&height)
        || width * height > EXPORT_MAX_PIXELS as f64
    {
        return None;
    }
    Some((width as u32, height as u32))
}

/// Draws page `page` (0-based; past the end, the last) of the PDF at `path` to fit within `max`
/// device pixels, and reads that page's characters. Background threads only: a page that panics
/// or outlives [`RENDER_LIMIT`] is an error, so the caller can use the other renderer.
pub(crate) fn render_file(
    path: &std::path::Path,
    page: u32,
    max: (u32, u32),
) -> Result<PdfRender, PlatformError> {
    let bytes = read_limited(path)?;
    run_bounded(RENDER_LIMIT, move || render_owned(bytes, page, max))?
}

/// Draws page `page` of the PDF at `path` at `dpi` (72–600), for Convert's PDF to pictures.
/// No characters are read. Background threads only, as [`render_file`].
pub(crate) fn render_export_file(
    path: &std::path::Path,
    page: u32,
    dpi: u32,
) -> Result<PdfRender, PlatformError> {
    let bytes = read_limited(path)?;
    run_bounded(EXPORT_LIMIT, move || export_owned(bytes, page, dpi))?
}

/// Characters of a whole document, from [`extract_file`].
#[derive(Debug, Default)]
pub struct PdfExtract {
    /// One entry per page read, in reading order.
    pub pages: Vec<Arc<[PdfTextCell]>>,
    /// The read stopped early (time, page or character budget): later pages, or the
    /// tail of the last one, are missing, so a search over `pages` is not exhaustive.
    pub truncated: bool,
}

/// Characters of every page of the PDF at `path`, in reading order, for search across pages.
/// Stops after [`EXTRACT_LIMIT`] (or the character budget) and returns the pages read by
/// then, marked truncated. A page that panics contributes no characters and the read
/// continues; a panic or hang in opening the document is an error. Background threads only.
pub fn extract_file(path: &std::path::Path) -> Result<PdfExtract, PlatformError> {
    let bytes = read_limited(path)?;
    run_bounded(EXTRACT_HARD_LIMIT, move || extract_owned(bytes))?
}

/// Inclusive cell range `start`..=`end` as a string. Line breaks stay; spaces at the end of a
/// line go.
pub fn selected_text(cells: &[PdfTextCell], start: u32, end: u32) -> String {
    if cells.is_empty() {
        return String::new();
    }
    let last = cells.len() - 1;
    let a = (start.min(end) as usize).min(last);
    let b = (start.max(end) as usize).min(last);
    let mut raw = String::new();
    for cell in &cells[a..=b] {
        raw.push(cell.ch);
    }
    let mut out = String::with_capacity(raw.len());
    for (i, line) in raw.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(line.trim_end());
    }
    while out.ends_with('\n') {
        out.pop();
    }
    out
}

/// Cell under a point in normalized page coordinates: the nearest line, then the nearest
/// character on it.
pub fn hit_test(cells: &[PdfTextCell], x: f32, y: f32) -> Option<u32> {
    let bands = line_bands(cells);
    let (band_at, _) = bands.iter().enumerate().min_by(|(ai, a), (bi, b)| {
        vertical(y, a.y0, a.y1)
            .total_cmp(&vertical(y, b.y0, b.y1))
            .then(ai.cmp(bi))
    })?;
    let band = bands.get(band_at)?;
    let mut best: Option<(f32, u32)> = None;
    for (index, cell) in cells
        .iter()
        .enumerate()
        .take(band.last + 1)
        .skip(band.first)
    {
        if cell.ch == '\n' {
            continue;
        }
        let [x0, y0, x1, y1] = cell.rect;
        let score = horizontal(x, x0, x1) + vertical(y, y0, y1) * 0.25;
        if best.is_none_or(|(other, _)| score < other) {
            best = Some((score, u32::try_from(index).unwrap_or(u32::MAX)));
        }
    }
    best.map(|(_, index)| index)
}

/// Inclusive range of the word around `index` (letters, digits, apostrophes, underscores) on
/// that character's line.
pub fn word_bounds(cells: &[PdfTextCell], index: u32) -> (u32, u32) {
    bounds_while(cells, index, |cell| {
        cell.ch.is_alphanumeric() || matches!(cell.ch, '\'' | '\u{2019}' | '_')
    })
}

/// Inclusive range of the line around `index`, without the line-break cell.
pub fn line_bounds(cells: &[PdfTextCell], index: u32) -> (u32, u32) {
    let (mut a, mut b) = bounds_while(cells, index, |_| true);
    while b > a && cells.get(b as usize).is_some_and(|cell| cell.ch == '\n') {
        b -= 1;
    }
    if cells.get(a as usize).is_some_and(|cell| cell.ch == '\n') && a < b {
        a += 1;
    }
    (a, b)
}

/// Highlight rectangles for an inclusive cell range, one per run of characters on a line.
pub fn range_rects(cells: &[PdfTextCell], start: u32, end: u32) -> Vec<[f32; 4]> {
    if cells.is_empty() {
        return Vec::new();
    }
    let last = cells.len() - 1;
    let a = (start.min(end) as usize).min(last);
    let b = (start.max(end) as usize).min(last);
    let mut rects = Vec::new();
    let mut current: Option<(u32, [f32; 4])> = None;
    for cell in &cells[a..=b] {
        let wide = matches!(
            cell.rect[2].partial_cmp(&cell.rect[0]),
            Some(std::cmp::Ordering::Greater)
        );
        if cell.ch == '\n' || !wide {
            if let Some((_, rect)) = current.take() {
                rects.push(rect);
            }
            continue;
        }
        match &mut current {
            Some((line, rect)) if *line == cell.line => grow(rect, cell.rect),
            _ => {
                if let Some((_, rect)) = current.take() {
                    rects.push(rect);
                }
                current = Some((cell.line, cell.rect));
            }
        }
    }
    if let Some((_, rect)) = current {
        rects.push(rect);
    }
    rects
}

/// Matches of `query` in `pages`, in reading order, at most [`MAX_HITS`]. The match ignores
/// case, and a run of whitespace in the query matches any run in the page, including a
/// line break.
pub fn search(pages: &[Arc<[PdfTextCell]>], query: &str) -> Vec<PdfHit> {
    let needle = fold_query(query);
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (page, cells) in pages.iter().enumerate() {
        let Some(page) = u32::try_from(page).ok() else {
            break;
        };
        let (hay, map) = haystack(cells);
        if needle.len() > hay.len() {
            continue;
        }
        let mut at = 0;
        while at + needle.len() <= hay.len() {
            if hay[at..at + needle.len()] == needle[..] {
                let start = map[at];
                let end = map[at + needle.len() - 1];
                hits.push(PdfHit {
                    page,
                    start: start.min(end),
                    end: start.max(end),
                });
                if hits.len() >= MAX_HITS {
                    return hits;
                }
                at += needle.len().max(1);
            } else {
                at += 1;
            }
        }
    }
    hits
}

fn read_limited(path: &std::path::Path) -> Result<Vec<u8>, PlatformError> {
    // Open first, then judge the opened file: a path swapped between a metadata check
    // and a read, a device or a pipe must not turn the size check into a fiction, and
    // the read itself is capped so a file growing under us cannot outgrow the limit.
    let file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(failed("not a regular file"));
    }
    if meta.len() > MAX_BYTES as u64 {
        return Err(too_large());
    }
    read_capped(file, MAX_BYTES)
}

/// At most `max` bytes from `reader`; one byte more is [`too_large`], unread past that.
fn read_capped(reader: impl std::io::Read, max: usize) -> Result<Vec<u8>, PlatformError> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    reader
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(PlatformError::Io)?;
    if bytes.len() > max {
        return Err(too_large());
    }
    Ok(bytes)
}

fn too_large() -> PlatformError {
    PlatformError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "the PDF is too large to preview this way",
    ))
}

fn failed(reason: impl std::fmt::Display) -> PlatformError {
    PlatformError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("the PDF can't be read: {reason}"),
    ))
}

/// Runs `work` on a thread of its own and waits `limit`. A panic or a timeout is an
/// error. On a timeout the thread is left to finish; its result is dropped.
fn run_bounded<T: Send + 'static>(
    limit: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, PlatformError> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("pdf-hayro".into())
        .stack_size(8 << 20)
        .spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
            // The waiter may have timed out and dropped its end.
            drop(tx.send(result));
        })
        .map_err(PlatformError::Io)?;
    match rx.recv_timeout(limit) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(_)) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err(failed("the renderer stopped"))
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(failed("the renderer timed out")),
    }
}

fn render_owned(bytes: Vec<u8>, page: u32, max: (u32, u32)) -> Result<PdfRender, PlatformError> {
    let pdf = open_pdf(bytes)?;
    let document = pdf.pages();
    let count = document.len();
    if count == 0 || count > MAX_PAGES {
        return Err(failed("the page count is unusable"));
    }
    let index = (page as usize).min(count - 1);
    let shown = document
        .get(index)
        .ok_or_else(|| failed("the page is missing"))?;
    let text = Arc::<[PdfTextCell]>::from(cells_of(shown));
    let (width, height) = shown.render_dimensions();
    let (width, height) =
        sane_points(width, height).ok_or_else(|| failed("the page size is unusable"))?;
    let image = draw_page(shown, fit_page(width, height, max))?;
    Ok(PdfRender {
        pages: u32::try_from(count).unwrap_or(u32::MAX),
        image,
        text,
    })
}

fn export_owned(bytes: Vec<u8>, page: u32, dpi: u32) -> Result<PdfRender, PlatformError> {
    let pdf = open_pdf(bytes)?;
    let document = pdf.pages();
    let count = document.len();
    if count == 0 || count > MAX_PAGES {
        return Err(failed("the page count is unusable"));
    }
    let index = (page as usize).min(count - 1);
    let shown = document
        .get(index)
        .ok_or_else(|| failed("the page is missing"))?;
    let (width, height) = shown.render_dimensions();
    let target = export_size(width, height, dpi)
        .ok_or_else(|| failed("the page is too large to export at this resolution"))?;
    let image = draw_page(shown, target)?;
    Ok(PdfRender {
        pages: u32::try_from(count).unwrap_or(u32::MAX),
        image,
        text: Arc::from([]),
    })
}

fn extract_owned(bytes: Vec<u8>) -> Result<PdfExtract, PlatformError> {
    let pdf = open_pdf(bytes)?;
    let document = pdf.pages();
    if document.is_empty() {
        return Err(failed("the PDF has no pages"));
    }
    let started = Instant::now();
    let mut pages = Vec::with_capacity(document.len().min(MAX_PAGES));
    let mut total = 0usize;
    let mut truncated = document.len() > MAX_PAGES;
    for page in document.iter().take(MAX_PAGES) {
        if started.elapsed() > EXTRACT_LIMIT || total >= MAX_TOTAL_CELLS {
            truncated = true;
            break;
        }
        let mut cells = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cells_of(page)))
            .unwrap_or_default();
        if total + cells.len() > MAX_TOTAL_CELLS {
            cells.truncate(MAX_TOTAL_CELLS - total);
            truncated = true;
        }
        total += cells.len();
        pages.push(Arc::from(cells));
        if truncated {
            break;
        }
    }
    Ok(PdfExtract { pages, truncated })
}

fn open_pdf(bytes: Vec<u8>) -> Result<hayro::hayro_syntax::Pdf, PlatformError> {
    hayro::hayro_syntax::Pdf::new(bytes).map_err(failed)
}

fn draw_page(
    page: &Page<'_>,
    target: (u32, u32),
) -> Result<arke_core::thumbs::Thumbnail, PlatformError> {
    let (width, height) = page.render_dimensions();
    let (width, height) =
        sane_points(width, height).ok_or_else(|| failed("the page size is unusable"))?;
    let (target_w, target_h) = target;
    let cache = RenderCache::new();
    let pixmap = hayro::render(
        page,
        &cache,
        &interpreter(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: target_w as f32 / width,
            y_scale: target_h as f32 / height,
            bg_color: WHITE,
        },
    );
    let pixel_w = u32::from(pixmap.width());
    let pixel_h = u32::from(pixmap.height());
    if pixel_w == 0 || pixel_h == 0 {
        return Err(failed("the page drew nothing"));
    }
    let pixels = usize::try_from(pixel_w)
        .ok()
        .and_then(|w| usize::try_from(pixel_h).ok()?.checked_mul(w))
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| failed("the page is too large"))?;
    let mut rgba = Vec::with_capacity(pixels);
    for pixel in pixmap.data() {
        rgba.extend(straight(*pixel));
    }
    Ok(arke_core::thumbs::Thumbnail {
        width: pixel_w,
        height: pixel_h,
        rgba,
    })
}

fn sane_points(width: f32, height: f32) -> Option<(f32, f32)> {
    let ok = |value: f32| value.is_finite() && (1.0..=1.0e6).contains(&value);
    ok(width).then_some((width, height)).filter(|_| ok(height))
}

fn straight(pixel: PremulRgba8) -> [u8; 4] {
    let PremulRgba8 { r, g, b, a } = pixel;
    if a == 0 || a == 255 {
        return [r, g, b, a];
    }
    let lift = |channel: u8| {
        let value = (u32::from(channel) * 255 + u32::from(a) / 2) / u32::from(a);
        u8::try_from(value.min(255)).unwrap_or(255)
    };
    [lift(r), lift(g), lift(b), a]
}

fn interpreter() -> InterpreterSettings {
    static SETTINGS: OnceLock<InterpreterSettings> = OnceLock::new();
    SETTINGS.get_or_init(interpreter_settings).clone()
}

fn interpreter_settings() -> InterpreterSettings {
    let bundled: FontData = Arc::new(BundledFont(PRETENDARD_JP));
    InterpreterSettings {
        font_resolver: Arc::new(move |query: &FontQuery| match query {
            FontQuery::Standard(font) => Some(font.get_font_data()),
            FontQuery::Fallback(fallback) => {
                if is_cjk(fallback) {
                    Some((Arc::clone(&bundled), 0))
                } else {
                    Some(fallback.pick_standard_font().get_font_data())
                }
            }
        }),
        ..Default::default()
    }
}

/// Missing CID fonts for the CJK character collections. Pretendard JP covers Hangul and Japanese,
/// and the same face also stands in for simplified and traditional Chinese.
fn is_cjk(query: &FallbackFontQuery) -> bool {
    matches!(
        query.character_collection.as_ref().map(|cc| &cc.family),
        Some(
            CidFamily::AdobeKorea1
                | CidFamily::AdobeJapan1
                | CidFamily::AdobeGB1
                | CidFamily::AdobeCNS1
        )
    )
}

fn cells_of(page: &Page<'_>) -> Vec<PdfTextCell> {
    let (width, height) = page.render_dimensions();
    let Some((width, height)) = sane_points(width, height) else {
        return Vec::new();
    };
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        page.initial_transform(true).to_kurbo(),
        Rect::new(0.0, 0.0, f64::from(width), f64::from(height)),
        &cache,
        page.xref(),
        interpreter(),
    );
    let mut device = TextDevice::default();
    interpret_page(page, &mut context, &mut device);
    finish(device.raw, width, height)
}

// --- glyph runs to cells (rpdf's model; see the module note) --------------------

struct RawCell {
    ch: char,
    rect: [f64; 4],
    baseline: f64,
    origin_x: f64,
    em: f64,
    order: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RunKey {
    a: i32,
    b: i32,
    e: i32,
    f: i32,
    last_e: i32,
    last_f: i32,
    len: u32,
    code: u32,
}

#[derive(Default)]
struct TextDevice {
    raw: Vec<RawCell>,
    order: u32,
    last: Option<RunKey>,
    chars: Vec<char>,
    /// Opacity of each transparency group around the glyphs being drawn. A group at 0
    /// hides everything inside it, however the glyphs themselves are painted.
    groups: Vec<f32>,
}

impl Device<'_> for TextDevice {
    fn draw_path(&mut self, _path: &BezPath, _props: DrawProps<'_>, _mode: &DrawMode) {}

    fn push_clip_path(&mut self, _clip: &ClipPath) {}

    fn push_transparency_group(
        &mut self,
        opacity: f32,
        _mask: Option<SoftMask<'_>>,
        _blend: BlendMode,
        _isolated: bool,
        _knockout: bool,
    ) {
        self.groups.push(opacity);
    }

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, '_>, props: DrawProps<'_>, _mode: &DrawMode) {
        // Glyphs nobody can see (zero-alpha paint, a fully transparent group) are not
        // text to select or find. Invisible-mode glyphs (Tr 3) stay: that is the OCR
        // layer over a scanned page, the only text such a page has.
        if paint_invisible(&props.paint) || self.groups.iter().any(|opacity| *opacity <= 0.0) {
            return;
        }
        self.absorb(run, props.transform);
    }

    fn draw_image(&mut self, _image: Image<'_, '_>, _props: ImageDrawProps<'_>) {}

    fn pop_clip(&mut self) {}

    fn pop_transparency_group(&mut self) {
        self.groups.pop();
    }
}

/// Whether `paint` puts nothing on the page: a solid color at zero alpha. A pattern
/// cannot be judged this cheaply and is taken as visible.
fn paint_invisible(paint: &Paint<'_>) -> bool {
    matches!(paint, Paint::Color(color) if color.to_rgba().components()[3] <= 0.0)
}

impl TextDevice {
    fn absorb(&mut self, run: &GlyphRun<'_, '_>, placed: Affine) {
        let glyphs = run.glyphs();
        if glyphs.is_empty() {
            return;
        }
        if self.raw.len() >= MAX_CELLS {
            return;
        }
        let key = run_key(glyphs, placed);
        // Fill and stroke of the same run arrive twice, with the same geometry.
        if self.last == Some(key) {
            return;
        }
        self.last = Some(key);
        for (index, glyph) in glyphs.iter().enumerate() {
            if self.raw.len() >= MAX_CELLS {
                return;
            }
            self.absorb_glyph(glyphs, index, glyph, placed);
        }
    }

    fn absorb_glyph(
        &mut self,
        glyphs: &[hayro::hayro_interpret::font::PositionedGlyph<'_>],
        index: usize,
        glyph: &hayro::hayro_interpret::font::PositionedGlyph<'_>,
        placed: Affine,
    ) {
        let transform = placed * glyph.transform();
        let [a, b, c, d, e, f] = transform.as_coeffs();
        if !e.is_finite() || !f.is_finite() {
            return;
        }
        let Some(em) = em_size(a, b, c, d) else {
            return;
        };
        let advance = advance_of(glyph, glyphs, index, placed);
        self.chars.clear();
        push_chars(glyph, &mut self.chars);
        if self.chars.is_empty() {
            return;
        }
        let count = self.chars.len() as f64;
        for (piece, &ch) in self.chars.iter().enumerate() {
            if self.raw.len() >= MAX_CELLS {
                return;
            }
            let x0 = advance * piece as f64 / count;
            let x1 = advance * (piece + 1) as f64 / count;
            let order = self.order;
            self.order += 1;
            self.raw.push(RawCell {
                ch,
                rect: glyph_rect(&transform, x0, x1),
                baseline: f,
                origin_x: e,
                em,
                order,
            });
        }
    }
}

fn run_key(glyphs: &[hayro::hayro_interpret::font::PositionedGlyph<'_>], placed: Affine) -> RunKey {
    let first = placed * glyphs[0].transform();
    let last = placed * glyphs[glyphs.len() - 1].transform();
    let [a, b, _, _, e, f] = first.as_coeffs();
    let [_, _, _, _, last_e, last_f] = last.as_coeffs();
    RunKey {
        a: quant(a),
        b: quant(b),
        e: quant(e),
        f: quant(f),
        last_e: quant(last_e),
        last_f: quant(last_f),
        len: u32::try_from(glyphs.len()).unwrap_or(u32::MAX),
        code: glyphs[0].char_code(),
    }
}

fn quant(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let scaled = (value * 64.0).clamp(f64::from(i32::MIN / 2), f64::from(i32::MAX / 2));
    scaled as i32
}

fn em_size(a: f64, b: f64, c: f64, d: f64) -> Option<f64> {
    let mut em = 1000.0 * (c * c + d * d).sqrt();
    if em <= 0.05 || !em.is_finite() {
        em = 1000.0 * (a * a + b * b).sqrt();
    }
    (em.is_finite() && em > 0.05).then_some(em)
}

fn advance_of(
    glyph: &hayro::hayro_interpret::font::PositionedGlyph<'_>,
    glyphs: &[hayro::hayro_interpret::font::PositionedGlyph<'_>],
    index: usize,
    placed: Affine,
) -> f64 {
    let transform = placed * glyph.transform();
    let [a, b, _, _, e, f] = transform.as_coeffs();
    let written = match &**glyph {
        Glyph::Outline(outline) => outline.advance_width().map_or(0.0, f64::from),
        Glyph::Type3(type3) => type3.advance_width().map_or(0.0, f64::from),
    };
    if written.is_finite() && written > 0.0 {
        return written;
    }
    glyphs
        .get(index + 1)
        .and_then(|next| {
            let [_, _, _, _, next_e, next_f] = (placed * next.transform()).as_coeffs();
            let axis = a * a + b * b;
            if axis <= 1e-12 {
                return None;
            }
            let units = ((next_e - e) * a + (next_f - f) * b) / axis;
            (units > 0.0 && units < 8000.0).then_some(units)
        })
        .unwrap_or(500.0)
}

/// Box of the glyph slice `x0..x1` (glyph units, 1000 per em), covering the ascender and descender.
fn glyph_rect(transform: &Affine, x0: f64, x1: f64) -> [f64; 4] {
    const DESCENT: f64 = -220.0;
    const ASCENT: f64 = 820.0;
    let [a, b, c, d, e, f] = transform.as_coeffs();
    let point = |x: f64, y: f64| (a * x + c * y + e, b * x + d * y + f);
    let corners = [
        point(x0, DESCENT),
        point(x1, DESCENT),
        point(x0, ASCENT),
        point(x1, ASCENT),
    ];
    let (min_x, max_x) = span(corners.map(|corner| corner.0));
    let (min_y, max_y) = span(corners.map(|corner| corner.1));
    [min_x, min_y, max_x, max_y]
}

fn span(values: [f64; 4]) -> (f64, f64) {
    let mut min = values[0];
    let mut max = values[0];
    for value in values {
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

fn push_chars(glyph: &Glyph<'_>, out: &mut Vec<char>) {
    push_mapped(glyph.as_unicode().as_ref(), glyph.char_code(), out);
}

/// The characters one glyph stands for, at most [`MAX_CHARS_PER_GLYPH`] of them.
fn push_mapped(mapped: Option<&BfString>, code: u32, out: &mut Vec<char>) {
    match mapped {
        Some(BfString::Char(ch)) => push_printable(out, *ch),
        Some(BfString::String(text)) => {
            for ch in text.chars().take(MAX_CHARS_PER_GLYPH) {
                push_printable(out, ch);
            }
        }
        None => {
            if let Some(ch) = latin_fallback(code) {
                push_printable(out, ch);
            }
        }
    }
    out.truncate(MAX_CHARS_PER_GLYPH);
}

fn push_printable(out: &mut Vec<char>, ch: char) {
    if ch == '\t' {
        out.push(' ');
    } else if ch != '\u{00AD}' && !ch.is_control() {
        out.push(ch);
    }
}

/// Character codes that are already Latin-1 stay usable when a font has no Unicode map.
fn latin_fallback(code: u32) -> Option<char> {
    if code == 0xA0 {
        return Some(' ');
    }
    if (0x20..=0x7E).contains(&code) || (0xA1..=0xFF).contains(&code) {
        char::from_u32(code)
    } else {
        None
    }
}

struct Line {
    baseline: f64,
    em: f64,
    cells: Vec<RawCell>,
}

fn finish(mut raw: Vec<RawCell>, width: f32, height: f32) -> Vec<PdfTextCell> {
    raw.retain(|cell| {
        cell.rect.iter().all(|value| value.is_finite())
            && cell.rect[2] > cell.rect[0]
            && cell.rect[3] > cell.rect[1]
            && cell.em > 0.05
            // Wholly outside the page box: clipped away when drawn, so not text on
            // the page to select or find. Partly outside stays (a bleed, a descender).
            && cell.rect[2] > 0.0
            && cell.rect[0] < f64::from(width)
            && cell.rect[3] > 0.0
            && cell.rect[1] < f64::from(height)
    });
    raw.sort_by(|a, b| {
        a.baseline
            .total_cmp(&b.baseline)
            .then(a.origin_x.total_cmp(&b.origin_x))
            .then(a.order.cmp(&b.order))
    });
    let lines = cluster_lines(raw);
    let mut cells = Vec::new();
    let line_count = lines.len();
    for (line_index, mut line) in lines.into_iter().enumerate() {
        line.cells.sort_by(|a, b| {
            a.origin_x
                .total_cmp(&b.origin_x)
                .then(a.rect[0].total_cmp(&b.rect[0]))
                .then(a.order.cmp(&b.order))
        });
        push_line(
            &mut cells,
            &line.cells,
            u32::try_from(line_index).unwrap_or(u32::MAX),
        );
        if line_index + 1 < line_count {
            push_break(&mut cells, u32::try_from(line_index).unwrap_or(u32::MAX));
        }
    }
    normalize(&mut cells, width, height);
    cells.truncate(MAX_CELLS);
    cells
}

fn cluster_lines(raw: Vec<RawCell>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for cell in raw {
        let joins = lines.last().is_some_and(|line| {
            let tolerance = 0.42 * (line.em + cell.em) * 0.5;
            let ratio = cell.em / line.em;
            (cell.baseline - line.baseline).abs() <= tolerance && (0.4..=2.5).contains(&ratio)
        });
        if joins {
            let Some(line) = lines.last_mut() else {
                continue;
            };
            line.em = line.em.max(cell.em);
            line.cells.push(cell);
        } else {
            lines.push(Line {
                baseline: cell.baseline,
                em: cell.em,
                cells: vec![cell],
            });
        }
    }
    lines
}

fn push_line(cells: &mut Vec<PdfTextCell>, line: &[RawCell], line_id: u32) {
    let mut previous: Option<&RawCell> = None;
    for cell in line {
        if let Some(prev) = previous {
            let gap = cell.rect[0] - prev.rect[2];
            let em = f64::midpoint(prev.em, cell.em);
            if gap > 0.22 * em
                && !prev.ch.is_whitespace()
                && !cell.ch.is_whitespace()
                && prev.rect[2] < cell.rect[0]
            {
                cells.push(PdfTextCell {
                    ch: ' ',
                    rect: rect_f32([
                        prev.rect[2],
                        prev.rect[1].min(cell.rect[1]),
                        cell.rect[0],
                        prev.rect[3].max(cell.rect[3]),
                    ]),
                    line: line_id,
                });
            }
        }
        cells.push(PdfTextCell {
            ch: cell.ch,
            rect: rect_f32(cell.rect),
            line: line_id,
        });
        previous = Some(cell);
    }
}

fn push_break(cells: &mut Vec<PdfTextCell>, line_id: u32) {
    let end_x = cells.last().map_or(0.0, |cell| cell.rect[2]);
    let y = cells.last().map_or(0.0, |cell| cell.rect[3]);
    cells.push(PdfTextCell {
        ch: '\n',
        rect: [end_x, y, end_x, y],
        line: line_id,
    });
}

fn rect_f32(rect: [f64; 4]) -> [f32; 4] {
    rect.map(|value| if value.is_finite() { value as f32 } else { 0.0 })
}

fn normalize(cells: &mut [PdfTextCell], width: f32, height: f32) {
    let width = width.max(1.0);
    let height = height.max(1.0);
    for cell in cells {
        let spans = [width, height, width, height];
        for (index, span) in spans.into_iter().enumerate() {
            let value = cell.rect[index] / span;
            cell.rect[index] = if value.is_finite() {
                value.clamp(-0.25, 1.25)
            } else {
                0.0
            };
        }
    }
}

fn vertical(y: f32, y0: f32, y1: f32) -> f32 {
    if y < y0 {
        y0 - y
    } else if y > y1 {
        y - y1
    } else {
        0.0
    }
}

fn horizontal(x: f32, x0: f32, x1: f32) -> f32 {
    if x < x0 {
        x0 - x
    } else if x > x1 {
        x - x1
    } else {
        0.0
    }
}

struct Band {
    y0: f32,
    y1: f32,
    first: usize,
    last: usize,
}

fn line_bands(cells: &[PdfTextCell]) -> Vec<Band> {
    let mut bands: Vec<Band> = Vec::new();
    let mut current: Option<u32> = None;
    for (index, cell) in cells.iter().enumerate() {
        if cell.ch == '\n' {
            continue;
        }
        if current == Some(cell.line)
            && let Some(band) = bands.last_mut()
        {
            band.y0 = band.y0.min(cell.rect[1]);
            band.y1 = band.y1.max(cell.rect[3]);
            band.last = index;
        } else {
            bands.push(Band {
                y0: cell.rect[1],
                y1: cell.rect[3],
                first: index,
                last: index,
            });
            current = Some(cell.line);
        }
    }
    bands
}

fn bounds_while(
    cells: &[PdfTextCell],
    index: u32,
    keep: impl Fn(&PdfTextCell) -> bool,
) -> (u32, u32) {
    let Some(len) = cells.len().checked_sub(0).filter(|_| !cells.is_empty()) else {
        return (0, 0);
    };
    let index = (index as usize).min(len - 1);
    if !keep(&cells[index]) {
        let at = u32::try_from(index).unwrap_or(0);
        return (at, at);
    }
    let line = cells[index].line;
    let mut start = index;
    while start > 0 && cells[start - 1].line == line && keep(&cells[start - 1]) {
        start -= 1;
    }
    let mut end = index;
    while end + 1 < len && cells[end + 1].line == line && keep(&cells[end + 1]) {
        end += 1;
    }
    (
        u32::try_from(start).unwrap_or(0),
        u32::try_from(end).unwrap_or(0),
    )
}

fn grow(rect: &mut [f32; 4], next: [f32; 4]) {
    rect[0] = rect[0].min(next[0]);
    rect[1] = rect[1].min(next[1]);
    rect[2] = rect[2].max(next[2]);
    rect[3] = rect[3].max(next[3]);
}

fn fold_query(query: &str) -> Vec<char> {
    let mut out = Vec::new();
    let mut pending_space = false;
    for ch in query.chars() {
        if ch == '\u{00AD}' {
            continue;
        }
        if ch.is_whitespace() {
            pending_space |= !out.is_empty();
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        fold_char(ch, &mut out);
    }
    out
}

fn haystack(cells: &[PdfTextCell]) -> (Vec<char>, Vec<u32>) {
    let mut hay = Vec::new();
    let mut map = Vec::new();
    let mut pending: Option<u32> = None;
    let mut skip_space = false;
    for (index, cell) in cells.iter().enumerate() {
        let Some(index_u) = u32::try_from(index).ok() else {
            break;
        };
        if cell.ch == '\u{00AD}' {
            continue;
        }
        if is_break_hyphen(cell.ch) && hyphen_ends_line(cells, index) {
            skip_space = true;
            continue;
        }
        if cell.ch == '\n' || cell.ch.is_whitespace() {
            if !hay.is_empty() && pending.is_none() {
                pending = Some(index_u);
            }
            continue;
        }
        if let Some(space_at) = pending.take() {
            if skip_space {
                skip_space = false;
            } else {
                hay.push(' ');
                map.push(space_at);
            }
        }
        let before = hay.len();
        fold_char(cell.ch, &mut hay);
        for _ in before..hay.len() {
            map.push(index_u);
        }
    }
    (hay, map)
}

fn fold_char(ch: char, out: &mut Vec<char>) {
    match ch {
        'ﬀ' => out.extend(['f', 'f']),
        'ﬁ' => out.extend(['f', 'i']),
        'ﬂ' => out.extend(['f', 'l']),
        'ﬃ' => out.extend(['f', 'f', 'i']),
        'ﬄ' => out.extend(['f', 'f', 'l']),
        'ﬅ' | 'ﬆ' => out.extend(['s', 't']),
        'ß' => out.extend(['s', 's']),
        _ => out.extend(ch.to_lowercase()),
    }
}

fn is_break_hyphen(ch: char) -> bool {
    matches!(ch, '-' | '\u{2010}' | '\u{2011}')
}

fn hyphen_ends_line(cells: &[PdfTextCell], index: usize) -> bool {
    let line = cells[index].line;
    for cell in &cells[index + 1..] {
        if cell.ch == '\n' || cell.line != line {
            return true;
        }
        if !cell.ch.is_whitespace() {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use super::*;

    #[test]
    fn pages_fit_the_box() {
        assert_eq!(fit_page(595., 842., (1000, 500)), (353, 500));
        assert_eq!(fit_page(842., 595., (400, 1000)), (400, 283));
        assert_eq!(fit_page(0., 0., (0, 0)), (1, 1));
        assert_eq!(fit_page(10., 20., (100_000, 100_000)), (2048, MAX_SIDE));
    }

    #[test]
    fn export_sizes_follow_the_dpi_up_to_600() {
        // A4 in points.
        assert_eq!(export_size(595.28, 841.89, 150), Some((1240, 1754)));
        assert_eq!(export_size(595.28, 841.89, 200), Some((1654, 2339)));
        assert_eq!(export_size(595.28, 841.89, 300), Some((2480, 3508)));
        assert_eq!(export_size(595.28, 841.89, 600), Some((4961, 7016)));
        // Past 600 clamps to 600; a huge page at 600 is refused, not shrunk.
        assert_eq!(export_size(595.28, 841.89, 1200), Some((4961, 7016)));
        assert_eq!(export_size(2384., 3370., 600), None);
        assert_eq!(export_size(0., 0., 300), None);
    }

    #[test]
    fn an_exported_page_is_drawn_at_the_dpi() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.pdf");
        std::fs::write(&path, standard_pdf("Hello Tetra")).unwrap();
        // The fixture page is 300x200 points: 600 dpi is 2500x1667 pixels.
        let rendered = render_export_file(&path, 0, 600).unwrap();
        assert_eq!(rendered.pages, 1);
        assert_eq!((rendered.image.width, rendered.image.height), (2500, 1667));
        assert!(ink(&rendered.image) > 20);
    }

    #[test]
    fn pretendard_is_the_truetype_face() {
        assert!(PRETENDARD_JP.len() > 1_000_000);
        assert_eq!(&PRETENDARD_JP[..4], &[0x00, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn garbage_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.pdf");
        std::fs::write(&path, b"this is not a pdf").unwrap();
        assert!(render_file(&path, 0, (200, 200)).is_err());
        assert!(extract_file(&path).is_err());
    }

    #[test]
    fn cells_stop_at_the_cap() {
        let mut raw = Vec::new();
        for index in 0..MAX_CELLS + 40 {
            let x = f64::from(u32::try_from(index).unwrap()) * 0.01;
            raw.push(RawCell {
                ch: 'a',
                rect: [x, 0.0, x + 0.005, 1.0],
                baseline: 1.0,
                origin_x: x,
                em: 10.0,
                order: u32::try_from(index).unwrap(),
            });
        }
        assert_eq!(finish(raw, 1000.0, 1000.0).len(), MAX_CELLS);
    }

    #[test]
    fn selection_keeps_line_breaks_and_trims_line_ends() {
        let cells = sample_cells();
        assert_eq!(selected_text(&cells, 0, 16), "Hello world\nagain");
        assert_eq!(selected_text(&cells, 6, 16), "world\nagain");
        assert_eq!(word_bounds(&cells, 1), (0, 4));
        assert_eq!(line_bounds(&cells, 1), (0, 10));
        let rects = range_rects(&cells, 0, 4);
        assert_eq!(rects.len(), 1);
        assert!(hit_test(&cells, 0.02, 0.05).is_some());
    }

    #[test]
    fn search_ignores_case_and_line_breaks() {
        let page = Arc::<[PdfTextCell]>::from(sample_cells());
        let hits = search(&[Arc::clone(&page)], "WORLD   again");
        assert_eq!(
            hits,
            vec![PdfHit {
                page: 0,
                start: 6,
                end: 16
            }]
        );
        assert!(search(&[page], "missing").is_empty());
    }

    #[test]
    fn search_stops_at_the_hit_cap() {
        let cells: Vec<PdfTextCell> = (0..MAX_HITS + 500)
            .map(|index| PdfTextCell {
                ch: 'a',
                rect: [
                    index as f32 * 0.001,
                    0.0,
                    index as f32 * 0.001 + 0.0005,
                    0.1,
                ],
                line: 0,
            })
            .collect();
        let page = Arc::<[PdfTextCell]>::from(cells);
        assert_eq!(search(&[page], "a").len(), MAX_HITS);
    }

    #[test]
    fn a_glyph_expands_to_bounded_characters() {
        let mut out = Vec::new();
        push_mapped(Some(&BfString::String("x".repeat(10_000))), 0, &mut out);
        assert_eq!(out.len(), MAX_CHARS_PER_GLYPH);
        // A real ligature expansion passes whole.
        let mut out = Vec::new();
        push_mapped(Some(&BfString::String("ffi".into())), 0, &mut out);
        assert_eq!(out, ['f', 'f', 'i']);
    }

    #[test]
    fn reads_are_capped_and_regular_files_only() {
        assert_eq!(
            read_capped(std::io::Cursor::new(vec![7u8; 10]), 10)
                .unwrap()
                .len(),
            10
        );
        assert!(read_capped(std::io::Cursor::new(vec![7u8; 11]), 10).is_err());
        let dir = tempfile::tempdir().unwrap();
        // A directory is not a regular file, whatever its metadata length says.
        assert!(read_limited(dir.path()).is_err());
        // Past the byte limit, refused from the metadata before any read.
        let big = dir.path().join("big.pdf");
        std::fs::File::create(&big)
            .unwrap()
            .set_len(MAX_BYTES as u64 + 1)
            .unwrap();
        assert!(read_limited(&big).is_err());
    }

    #[test]
    fn page_counts_are_believed_only_within_bounds() {
        assert_eq!(sane_page_count(0), None);
        assert_eq!(sane_page_count(1), Some(1));
        assert_eq!(
            sane_page_count(MAX_REPORTED_PAGES),
            Some(MAX_REPORTED_PAGES)
        );
        assert_eq!(sane_page_count(MAX_REPORTED_PAGES + 1), None);
        assert_eq!(sane_page_count(u32::MAX), None);
    }

    #[test]
    fn zero_alpha_paint_is_invisible() {
        use hayro::hayro_interpret::color::{AlphaColor, Color};
        assert!(paint_invisible(&Paint::Color(Color::from_rgba(
            AlphaColor::TRANSPARENT
        ))));
        assert!(!paint_invisible(&Paint::Color(Color::from_rgba(
            AlphaColor::BLACK
        ))));
    }

    #[test]
    fn cells_wholly_off_the_page_are_dropped() {
        let cell = |x: f64, y: f64, order: u32| RawCell {
            ch: 'a',
            rect: [x, y, x + 5.0, y + 5.0],
            baseline: y + 5.0,
            origin_x: x,
            em: 10.0,
            order,
        };
        // On the page, partly off its right edge, wholly past it, wholly above it.
        let raw = vec![
            cell(293.0, 10.0, 0),
            cell(298.0, 10.0, 1),
            cell(400.0, 10.0, 2),
            cell(10.0, -50.0, 3),
        ];
        assert_eq!(finish(raw, 300.0, 200.0).len(), 2);
    }

    fn sample_cells() -> Vec<PdfTextCell> {
        let mut cells = Vec::new();
        for (index, ch) in "Hello world".chars().enumerate() {
            let x = index as f32 * 0.02;
            cells.push(PdfTextCell {
                ch,
                rect: [x, 0.0, x + 0.015, 0.1],
                line: 0,
            });
        }
        cells.push(PdfTextCell {
            ch: '\n',
            rect: [0.22, 0.1, 0.22, 0.1],
            line: 0,
        });
        for (index, ch) in "again".chars().enumerate() {
            let x = index as f32 * 0.02;
            cells.push(PdfTextCell {
                ch,
                rect: [x, 0.2, x + 0.015, 0.3],
                line: 1,
            });
        }
        cells
    }

    #[test]
    fn a_standard_font_page_draws_and_reads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hello.pdf");
        std::fs::write(&path, standard_pdf("Hello Tetra")).unwrap();
        let rendered = render_file(&path, 0, (400, 400)).unwrap();
        assert_eq!(rendered.pages, 1);
        assert!(rendered.image.width > 1 && rendered.image.height > 1);
        assert!(ink(&rendered.image) > 20, "the page should carry the text");
        let text: String = rendered.text.iter().map(|cell| cell.ch).collect();
        assert!(text.contains("Hello"), "{text}");
        assert!(text.contains("Tetra"), "{text}");
        let extract = extract_file(&path).unwrap();
        assert!(!extract.truncated);
        let pages = extract.pages;
        assert_eq!(pages.len(), 1);
        let again: String = pages[0].iter().map(|cell| cell.ch).collect();
        assert_eq!(again, text);
        let hits = search(&pages, "tetra");
        assert_eq!(hits.len(), 1);
        assert_eq!(
            selected_text(&pages[0], hits[0].start, hits[0].end),
            "Tetra"
        );
    }

    #[test]
    fn unembedded_cjk_uses_pretendard() {
        let cases = [
            ("UniKS-UTF16-H", "Korea1", "D55CAE00", "한글"),
            ("KSCms-UHC-H", "Korea1", "C7D1B1DB", "한글"),
            ("UniJIS-UTF16-H", "Japan1", "304265E5", "あ日"),
            ("90ms-RKSJ-H", "Japan1", "82A093FA", "あ日"),
        ];
        for (encoding, ordering, bytes, expected) in cases {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("cjk.pdf");
            std::fs::write(&path, cjk_pdf(encoding, ordering, bytes)).unwrap();
            let rendered = render_file(&path, 0, (300, 300)).unwrap();
            let text: String = rendered.text.iter().map(|cell| cell.ch).collect();
            assert!(
                text.contains(expected),
                "{encoding} extracted {text:?}, want {expected}"
            );
            assert!(
                ink(&rendered.image) > 20,
                "{encoding} drew no glyphs ({})",
                ink(&rendered.image)
            );
        }
    }

    #[test]
    fn an_embedded_cid_font_draws_the_face() {
        let hangul = glyph_id(PRETENDARD_JP, '한').expect("Pretendard has 한");
        let kana = glyph_id(PRETENDARD_JP, 'あ').expect("Pretendard has あ");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("embedded.pdf");
        std::fs::write(&path, embedded_pdf(&[(hangul, '한'), (kana, 'あ')])).unwrap();
        let rendered = render_file(&path, 0, (300, 300)).unwrap();
        let text: String = rendered.text.iter().map(|cell| cell.ch).collect();
        assert!(text.contains('한'), "{text}");
        assert!(text.contains('あ'), "{text}");
        assert!(ink(&rendered.image) > 20);
    }

    fn ink(image: &arke_core::thumbs::Thumbnail) -> usize {
        image
            .rgba
            .chunks(4)
            .filter(|pixel| pixel.len() == 4 && pixel[..3].iter().any(|channel| *channel < 250))
            .count()
    }

    fn standard_pdf(text: &str) -> Vec<u8> {
        let body = format!("BT /F1 24 Tf 72 120 Td ({text}) Tj ET\n");
        let content = stream(body.as_bytes());
        document(&[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] \
              /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
                .to_vec(),
            content,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        ])
    }

    fn cjk_pdf(encoding: &str, ordering: &str, hex: &str) -> Vec<u8> {
        let body = format!("BT /F1 36 Tf 72 700 Td <{hex}> Tj ET\n");
        let descendant = format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /PretendardJP-Regular \
             /CIDSystemInfo << /Registry (Adobe) /Ordering ({ordering}) /Supplement 0 >> \
             /FontDescriptor << /Type /FontDescriptor /FontName /PretendardJP-Regular \
             /Flags 4 /FontBBox [-100 -200 1200 1000] /ItalicAngle 0 /Ascent 800 \
             /Descent -200 /CapHeight 700 /StemV 80 >> /DW 1000 >>"
        );
        let font = format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /PretendardJP-Regular \
             /Encoding /{encoding} /DescendantFonts [6 0 R] >>"
        );
        document(&[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
              /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
                .to_vec(),
            stream(body.as_bytes()),
            font.into_bytes(),
            descendant.into_bytes(),
        ])
    }

    fn embedded_pdf(chars: &[(u16, char)]) -> Vec<u8> {
        let mut shown = String::new();
        let mut mapping = String::from("begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
        let _ = writeln!(mapping, "{} beginbfchar", chars.len());
        for &(gid, ch) in chars {
            let mut encoded = [0; 2];
            let bytes = ch.encode_utf16(&mut encoded);
            let mut utf = String::new();
            for unit in bytes {
                let _ = write!(utf, "{unit:04X}");
            }
            let _ = writeln!(shown, "<{gid:04X}> Tj");
            let _ = writeln!(mapping, "<{gid:04X}> <{utf}>");
        }
        mapping.push_str("endbfchar\n");
        let content = format!("BT /F1 48 Tf 72 640 Td {shown}ET\n");
        let to_unicode = format!(
            "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
             /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
             /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 {mapping}endcmap\n\
             CMapName currentdict /CMap defineresource pop\nend\nend\n"
        );
        let descriptor = b"<< /Type /FontDescriptor /FontName /PretendardJP-Regular /Flags 4 \
             /FontBBox [-100 -200 1200 1000] /ItalicAngle 0 /Ascent 800 /Descent -200 \
             /CapHeight 700 /StemV 80 /FontFile2 8 0 R >>"
            .to_vec();
        let descendant = b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /PretendardJP-Regular \
             /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
             /FontDescriptor 7 0 R /DW 1000 >>"
            .to_vec();
        let font = b"<< /Type /Font /Subtype /Type0 /BaseFont /PretendardJP-Regular \
             /Encoding /Identity-H /DescendantFonts [6 0 R] /ToUnicode 9 0 R >>"
            .to_vec();
        document(&[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
              /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>"
                .to_vec(),
            stream(content.as_bytes()),
            font,
            descendant,
            descriptor,
            stream(PRETENDARD_JP),
            stream(to_unicode.as_bytes()),
        ])
    }

    fn stream(data: &[u8]) -> Vec<u8> {
        let mut out = format!("<< /Length {} >>\nstream\n", data.len()).into_bytes();
        out.extend_from_slice(data);
        out.extend_from_slice(b"\nendstream");
        out
    }

    fn document(objects: &[Vec<u8>]) -> Vec<u8> {
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::new();
        for (index, body) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend(format!("{} 0 obj\n", index + 1).into_bytes());
            out.extend_from_slice(body);
            out.extend_from_slice(b"\nendobj\n");
        }
        let xref = out.len();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).into_bytes());
        for offset in offsets {
            out.extend(format!("{offset:010} 00000 n \n").into_bytes());
        }
        out.extend(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
                objects.len() + 1
            )
            .into_bytes(),
        );
        out
    }

    /// Glyph id of `ch` in a TrueType face (cmap format 12, else format 4).
    fn glyph_id(font: &[u8], ch: char) -> Option<u16> {
        let cmap = table(font, *b"cmap")?;
        let tables = u16::from_be_bytes(cmap.get(2..4)?.try_into().ok()?) as usize;
        let mut format4 = None;
        let mut format12 = None;
        for index in 0..tables {
            let record = cmap.get(4 + index * 8..12 + index * 8)?;
            let platform = u16::from_be_bytes(record[0..2].try_into().ok()?);
            let encoding = u16::from_be_bytes(record[2..4].try_into().ok()?);
            let offset = u32::from_be_bytes(record[4..8].try_into().ok()?) as usize;
            let sub = cmap.get(offset..)?;
            let format = u16::from_be_bytes(sub.get(0..2)?.try_into().ok()?);
            if format == 12 && (platform == 0 || platform == 3) {
                format12 = Some(sub);
            } else if format == 4 && (platform == 0 || platform == 3) {
                format4 = Some(sub);
            }
            let _ = encoding;
        }
        if let Some(sub) = format12 {
            return glyph_format12(sub, u32::from(ch));
        }
        glyph_format4(format4?, u32::from(ch))
    }

    fn table(font: &[u8], tag: [u8; 4]) -> Option<&[u8]> {
        let count = u16::from_be_bytes(font.get(4..6)?.try_into().ok()?) as usize;
        for index in 0..count {
            let entry = font.get(12 + index * 16..28 + index * 16)?;
            if entry[0..4] == tag {
                let offset = u32::from_be_bytes(entry[8..12].try_into().ok()?) as usize;
                let length = u32::from_be_bytes(entry[12..16].try_into().ok()?) as usize;
                return font.get(offset..offset + length);
            }
        }
        None
    }

    fn glyph_format12(sub: &[u8], code: u32) -> Option<u16> {
        let groups = u32::from_be_bytes(sub.get(12..16)?.try_into().ok()?) as usize;
        for index in 0..groups {
            let group = sub.get(16 + index * 12..28 + index * 12)?;
            let start = u32::from_be_bytes(group[0..4].try_into().ok()?);
            let end = u32::from_be_bytes(group[4..8].try_into().ok()?);
            let glyph = u32::from_be_bytes(group[8..12].try_into().ok()?);
            if (start..=end).contains(&code) {
                return u16::try_from(glyph + (code - start)).ok();
            }
        }
        None
    }

    fn glyph_format4(sub: &[u8], code: u32) -> Option<u16> {
        let code = u16::try_from(code).ok()?;
        let seg_x2 = u16::from_be_bytes(sub.get(6..8)?.try_into().ok()?) as usize;
        let segs = seg_x2 / 2;
        let ends_at = 14;
        let starts_at = ends_at + seg_x2 + 2;
        let deltas_at = starts_at + seg_x2;
        let offsets_at = deltas_at + seg_x2;
        for index in 0..segs {
            let end = be_u16(sub, ends_at + index * 2)?;
            let start = be_u16(sub, starts_at + index * 2)?;
            if code < start || code > end {
                continue;
            }
            let delta = be_u16(sub, deltas_at + index * 2)?.cast_signed();
            let offset = be_u16(sub, offsets_at + index * 2)?;
            let glyph = if offset == 0 {
                code.wrapping_add(delta as u16)
            } else {
                let at = offsets_at + index * 2 + offset as usize + (code - start) as usize * 2;
                let id = be_u16(sub, at)?;
                if id == 0 {
                    0
                } else {
                    id.wrapping_add(delta as u16)
                }
            };
            return Some(glyph);
        }
        None
    }

    fn be_u16(bytes: &[u8], at: usize) -> Option<u16> {
        Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
    }
}

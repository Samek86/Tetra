//! Preview inline-code chips.
//!
//! Ported from PoitoMark2 (same author, GPL-3.0-only); see THIRD_PARTY_NOTICES.md.
//!
//! The current app draws `` `code` `` as a rounded box: 0.93em, padding
//! `0.05em 0.4em` (em is the code font size), 4px corners, and a 1px border.
//! GPUI text runs can only paint a tight rectangle, so code is measured and
//! placed as its own chip inside the paragraph line.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use arke_core::markdown::InlineSpan;
use gpui::{
    App, BorderStyle, Bounds, Hsla, Pixels, Point, ShapedLine, SharedString, TextAlign, TextRun,
    Window, point, px, quad, size,
};

/// `font-size: 0.93em` relative to the surrounding text.
pub const INLINE_CODE_FONT_SCALE: f32 = 0.93;
/// Horizontal padding in em of the code font (`padding: 0.05em 0.4em`).
pub const INLINE_CODE_PAD_X_EM: f32 = 0.4;
/// Vertical padding in em of the code font.
pub const INLINE_CODE_PAD_Y_EM: f32 = 0.05;
pub const INLINE_CODE_RADIUS: f32 = 4.0;
pub const INLINE_CODE_BORDER: f32 = 1.0;

#[derive(Clone, Debug)]
pub struct InlineCodeChrome {
    pub font_size: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub radius: f32,
    pub border: f32,
    pub content_height: f32,
}

/// Chip metrics for a body font size. Padding em is the code element's own
/// font size, matching CSS.
///
/// `content_height` is one em of the code font. CSS `line-height` is leading
/// outside the background, so the chip is not a full body line. Layout grows
/// the box to the shaped ascent and descent when the glyphs need it.
pub fn inline_code_chrome(body_size: f32) -> InlineCodeChrome {
    let font_size = body_size * INLINE_CODE_FONT_SCALE;
    InlineCodeChrome {
        font_size,
        pad_x: font_size * INLINE_CODE_PAD_X_EM,
        pad_y: font_size * INLINE_CODE_PAD_Y_EM,
        radius: INLINE_CODE_RADIUS,
        border: INLINE_CODE_BORDER,
        content_height: font_size,
    }
}

#[derive(Clone, Debug)]
pub struct FlowSegment {
    pub start: usize,
    pub text: String,
    pub code: bool,
    /// `==highlight==`. Drawn as a padded chip; the run background stays clear.
    pub mark: bool,
    pub runs: Vec<TextRun>,
}

#[derive(Clone, Debug)]
pub struct FlowParams {
    pub body_size: f32,
    pub line_height_ratio: f32,
    pub fill: Hsla,
    pub border_color: Hsla,
    /// Highlight chip fill. Padding is `0.08em 0.25em` of the body size.
    /// The yellow box hugs the glyphs the way an inline-code chip does.
    pub mark_fill: Hsla,
}

#[derive(Clone, Debug)]
pub struct FlowLink {
    pub range: Range<usize>,
    pub destination: String,
    pub wiki: bool,
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub struct ChipSnapshot {
    pub x: f32,
    pub width: f32,
    pub text_width: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub radius: f32,
    pub border: f32,
    pub content_height: f32,
    pub height: f32,
    pub line: usize,
}

#[derive(Clone)]
struct ChipGeom {
    pad_x: Pixels,
    pad_y: Pixels,
    border: Pixels,
    radius: Pixels,
    content_height: Pixels,
    /// `None` uses the flow's code fill.
    fill: Option<Hsla>,
}

struct MarkChrome {
    pad_x: f32,
    pad_y: f32,
    radius: f32,
    content_height: f32,
}

fn mark_chrome(body_size: f32) -> MarkChrome {
    MarkChrome {
        pad_x: body_size * 0.25,
        pad_y: body_size * 0.08,
        radius: 3.0,
        // One em. Line-height leading stays outside the yellow, same as the
        // inline-code chip. Layout grows this to the shaped glyphs.
        content_height: body_size,
    }
}

#[derive(Clone)]
struct Fragment {
    start: usize,
    x: Pixels,
    width: Pixels,
    shaped: ShapedLine,
    chip: Option<ChipGeom>,
}

#[derive(Clone)]
struct VisualLine {
    fragments: Vec<Fragment>,
    height: Pixels,
}

#[derive(Clone)]
pub struct BuiltFlow {
    lines: Vec<VisualLine>,
    height: Pixels,
    fill: Hsla,
    border_color: Hsla,
}

impl BuiltFlow {
    pub fn height(&self) -> Pixels {
        self.height
    }
}

#[cfg(test)]
impl BuiltFlow {
    pub fn chips(&self) -> Vec<ChipSnapshot> {
        let mut chips = Vec::new();
        for (line, visual) in self.lines.iter().enumerate() {
            for fragment in &visual.fragments {
                let Some(chip) = &fragment.chip else {
                    continue;
                };
                let text_width = fragment.width.as_f32()
                    - chip.pad_x.as_f32() * 2.0
                    - chip.border.as_f32() * 2.0;
                let content_height = chip.content_height.as_f32();
                let height =
                    content_height + chip.pad_y.as_f32() * 2.0 + chip.border.as_f32() * 2.0;
                chips.push(ChipSnapshot {
                    x: fragment.x.as_f32(),
                    width: fragment.width.as_f32(),
                    text_width,
                    pad_x: chip.pad_x.as_f32(),
                    pad_y: chip.pad_y.as_f32(),
                    radius: chip.radius.as_f32(),
                    border: chip.border.as_f32(),
                    content_height,
                    height,
                    line,
                });
            }
        }
        chips
    }
}

struct HitRegion {
    bounds: Bounds<Pixels>,
    start: usize,
    text_origin_x: Pixels,
    shaped: ShapedLine,
}

impl HitRegion {
    fn offset_at(&self, position: Point<Pixels>) -> usize {
        let local_x = (position.x - self.text_origin_x).max(px(0.));
        let index = self
            .shaped
            .closest_index_for_x(local_x)
            .min(self.shaped.len());
        self.start + floor_char_boundary(self.shaped.text.as_ref(), index)
    }
}

/// Hit map filled when the flow is painted. Clicks read the last paint.
pub struct FlowHits {
    regions: RefCell<Vec<HitRegion>>,
    links: Vec<FlowLink>,
}

impl FlowHits {
    pub fn new(links: Vec<FlowLink>) -> Rc<Self> {
        Rc::new(Self {
            regions: RefCell::new(Vec::new()),
            links,
        })
    }

    pub fn offset_at(&self, position: Point<Pixels>) -> Option<usize> {
        let regions = self.regions.borrow();
        if regions.is_empty() {
            return None;
        }
        let mut nearest: Option<((i64, i64), usize)> = None;
        for region in regions.iter() {
            let distance = bounds_distance(region.bounds, position);
            let offset = region.offset_at(position);
            if distance == (0, 0) {
                return Some(offset);
            }
            if nearest.is_none_or(|(best, _)| distance < best) {
                nearest = Some((distance, offset));
            }
        }
        nearest.map(|(_, offset)| offset)
    }

    /// Distance from `position` to the nearest painted fragment; `None` before
    /// the flow is painted.
    pub fn distance_at(&self, position: Point<Pixels>) -> Option<(i64, i64)> {
        let regions = self.regions.borrow();
        regions
            .iter()
            .map(|region| bounds_distance(region.bounds, position))
            .min()
    }

    pub fn link_at(&self, position: Point<Pixels>) -> Option<(String, bool)> {
        let offset = self.offset_at(position)?;
        self.links.iter().find_map(|link| {
            link.range
                .contains(&offset)
                .then(|| (link.destination.clone(), link.wiki))
        })
    }

    /// Full link range when the pointer is inside a painted fragment.
    /// Hovering any fragment of an `<a>` underlines the whole link.
    pub fn link_range_at(&self, position: Point<Pixels>) -> Option<Range<usize>> {
        let regions = self.regions.borrow();
        let region = regions
            .iter()
            .find(|region| bounds_distance(region.bounds, position) == (0, 0))?;
        let offset = region.offset_at(position);
        self.links
            .iter()
            .find(|link| link.range.contains(&offset))
            .map(|link| link.range.clone())
    }

    fn set_regions(&self, regions: Vec<HitRegion>) {
        *self.regions.borrow_mut() = regions;
    }
}

/// Groups styled runs into text segments and code chips. Empty spans are
/// skipped, matching the run builder.
pub fn segments_for_spans(spans: &[InlineSpan], runs: &[TextRun]) -> Vec<FlowSegment> {
    let mut segments = Vec::new();
    let mut offset = 0usize;
    let mut text_start = 0usize;
    let mut text = String::new();
    let mut text_runs = Vec::new();
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        let end = offset + span.text.len();
        let slice = slice_runs(runs, offset..end);
        if span.style.code || span.style.highlight {
            flush_text(&mut segments, &mut text, &mut text_runs, text_start);
            let mark = span.style.highlight && !span.style.code;
            let runs = if mark {
                slice
                    .into_iter()
                    .map(|run| TextRun {
                        background_color: None,
                        ..run
                    })
                    .collect()
            } else {
                slice
            };
            segments.push(FlowSegment {
                start: offset,
                text: span.text.clone(),
                code: span.style.code,
                mark,
                runs,
            });
        } else {
            if text.is_empty() {
                text_start = offset;
            }
            text.push_str(&span.text);
            text_runs.extend(slice);
        }
        offset = end;
    }
    flush_text(&mut segments, &mut text, &mut text_runs, text_start);
    segments
}

fn flush_text(
    segments: &mut Vec<FlowSegment>,
    text: &mut String,
    runs: &mut Vec<TextRun>,
    start: usize,
) {
    if text.is_empty() {
        return;
    }
    segments.push(FlowSegment {
        start,
        text: std::mem::take(text),
        code: false,
        mark: false,
        runs: std::mem::take(runs),
    });
}

pub fn layout_inline_flow(
    segments: &[FlowSegment],
    max_width: Pixels,
    params: &FlowParams,
    window: &mut Window,
) -> BuiltFlow {
    let max_width = max_width.max(px(1.));
    let chrome = inline_code_chrome(params.body_size);
    let mark = mark_chrome(params.body_size);
    let body_height = px(params.body_size * params.line_height_ratio);
    let mut flow = BuiltFlow {
        lines: Vec::new(),
        height: px(0.),
        fill: params.fill,
        border_color: params.border_color,
    };
    let mut line = VisualLine {
        fragments: Vec::new(),
        height: body_height,
    };
    let mut x = px(0.);

    for segment in segments {
        for (index, range) in line_ranges(&segment.text).into_iter().enumerate() {
            if index > 0 {
                finish_line(&mut line, &mut flow, body_height);
                x = px(0.);
            }
            if range.is_empty() {
                continue;
            }
            let piece = &segment.text[range.clone()];
            let runs = normalize_runs(slice_runs(&segment.runs, range.clone()), piece.len());
            let font_size = if segment.code {
                px(chrome.font_size)
            } else {
                px(params.body_size)
            };
            let mut rest = shape_unwrapped(piece, font_size, &runs, window);
            let mut byte = segment.start + range.start;
            let mut guard = piece.len() + 2;
            while !rest.text.is_empty() && guard > 0 {
                guard -= 1;
                let extra = if segment.code {
                    px(chrome.pad_x * 2.0 + chrome.border * 2.0)
                } else if segment.mark {
                    px(mark.pad_x * 2.0)
                } else {
                    px(0.)
                };
                let room = (max_width - x).max(px(0.));
                let text_room = (room - extra).max(px(0.));
                let mut end = if text_room > px(0.5) {
                    prefix_end_with(rest.text.as_ref(), text_room, |index| {
                        rest.x_for_index(index)
                    })
                } else {
                    0
                };
                if end == 0 {
                    if x > px(0.5) {
                        finish_line(&mut line, &mut flow, body_height);
                        x = px(0.);
                        continue;
                    }
                    end = first_char_end(rest.text.as_ref());
                    if end == 0 {
                        break;
                    }
                }
                let take_all = end >= rest.len();
                let head = if take_all {
                    std::mem::take(&mut rest)
                } else {
                    let (head, tail) = rest.split_at(end);
                    rest = tail;
                    head
                };
                place_fragment(
                    &mut line,
                    &mut x,
                    &mut byte,
                    &PlacedRun {
                        code: segment.code,
                        mark: segment.mark,
                        chrome: &chrome,
                        mark_chrome: &mark,
                        mark_fill: params.mark_fill,
                        body_height,
                    },
                    head,
                );
                if take_all {
                    break;
                }
            }
        }
    }
    finish_line(&mut line, &mut flow, body_height);
    flow
}

/// Selection quads and the hover-only link underline painted over a flow.
#[derive(Clone, Default)]
pub struct FlowOverlay {
    pub selection: Option<Range<usize>>,
    pub selection_color: Hsla,
    pub link: Option<Range<usize>>,
    pub link_color: Hsla,
}

#[expect(
    clippy::too_many_lines,
    reason = "ported from PoitoMark2 render.rs; kept close to the original"
)]
pub fn paint_inline_flow(
    flow: &BuiltFlow,
    origin: Point<Pixels>,
    hits: &FlowHits,
    overlay: &FlowOverlay,
    window: &mut Window,
    cx: &mut App,
) {
    let mut regions = Vec::new();
    let mut y = origin.y;
    for visual in &flow.lines {
        for fragment in &visual.fragments {
            if let Some(chip) = &fragment.chip {
                let chip_height = chip.content_height + chip.pad_y * 2.0 + chip.border * 2.0;
                let top = y + (visual.height - chip_height) / 2.0;
                let bounds = Bounds::new(
                    point(origin.x + fragment.x, top),
                    size(fragment.width, chip_height),
                );
                window.paint_quad(quad(
                    bounds,
                    chip.radius,
                    chip.fill.unwrap_or(flow.fill),
                    chip.border,
                    flow.border_color,
                    BorderStyle::Solid,
                ));
                let text_origin = point(
                    bounds.left() + chip.border + chip.pad_x,
                    top + chip.border + chip.pad_y,
                );
                paint_flow_selection(
                    overlay,
                    fragment.start,
                    &fragment.shaped,
                    text_origin,
                    chip.content_height,
                    window,
                );
                let _ = fragment.shaped.paint_background(
                    text_origin,
                    chip.content_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                let _ = fragment.shaped.paint(
                    text_origin,
                    chip.content_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                paint_flow_link(
                    overlay,
                    fragment.start,
                    &fragment.shaped,
                    text_origin,
                    chip.content_height,
                    window,
                );
                regions.push(HitRegion {
                    bounds,
                    start: fragment.start,
                    text_origin_x: text_origin.x,
                    shaped: fragment.shaped.clone(),
                });
            } else {
                let text_origin = point(origin.x + fragment.x, y);
                paint_flow_selection(
                    overlay,
                    fragment.start,
                    &fragment.shaped,
                    text_origin,
                    visual.height,
                    window,
                );
                let _ = fragment.shaped.paint_background(
                    text_origin,
                    visual.height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                let _ = fragment.shaped.paint(
                    text_origin,
                    visual.height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                paint_flow_link(
                    overlay,
                    fragment.start,
                    &fragment.shaped,
                    text_origin,
                    visual.height,
                    window,
                );
                regions.push(HitRegion {
                    bounds: Bounds::new(text_origin, size(fragment.width, visual.height)),
                    start: fragment.start,
                    text_origin_x: text_origin.x,
                    shaped: fragment.shaped.clone(),
                });
            }
        }
        y += visual.height;
    }
    hits.set_regions(regions);
}

fn shaped_x(shaped: &ShapedLine, index: usize) -> Pixels {
    if index == 0 {
        return px(0.);
    }
    if index >= shaped.len() {
        return shaped.width();
    }
    // Glyph positions live on the line layout. The cursor reports the pen x
    // at a byte boundary without exposing that layout.
    let index = floor_char_boundary(&shaped.text, index);
    if index == 0 || shaped.len() != shaped.text.len() {
        return if index == 0 { px(0.) } else { shaped.width() };
    }
    let mut cursor = shaped.cursor();
    cursor.take_until(index);
    cursor.x_offset()
}

fn paint_flow_selection(
    overlay: &FlowOverlay,
    fragment_start: usize,
    shaped: &ShapedLine,
    origin: Point<Pixels>,
    height: Pixels,
    window: &mut Window,
) {
    let Some(range) = overlay.selection.clone() else {
        return;
    };
    let fragment_end = fragment_start + shaped.len();
    let from = range.start.max(fragment_start);
    let to = range.end.min(fragment_end);
    if from >= to {
        return;
    }
    let x0 = shaped_x(shaped, from - fragment_start);
    let x1 = shaped_x(shaped, to - fragment_start);
    if x1 <= x0 {
        return;
    }
    window.paint_quad(quad(
        Bounds::new(point(origin.x + x0, origin.y), size(x1 - x0, height)),
        px(0.),
        overlay.selection_color,
        px(0.),
        overlay.selection_color,
        BorderStyle::Solid,
    ));
}

fn paint_flow_link(
    overlay: &FlowOverlay,
    fragment_start: usize,
    shaped: &ShapedLine,
    origin: Point<Pixels>,
    height: Pixels,
    window: &mut Window,
) {
    let Some(range) = overlay.link.clone() else {
        return;
    };
    let fragment_end = fragment_start + shaped.len();
    let from = range.start.max(fragment_start);
    let to = range.end.min(fragment_end);
    if from >= to {
        return;
    }
    let x0 = shaped_x(shaped, from - fragment_start);
    let x1 = shaped_x(shaped, to - fragment_start);
    if x1 <= x0 {
        return;
    }
    let y = origin.y + height - px(1.);
    window.paint_quad(quad(
        Bounds::new(point(origin.x + x0, y), size(x1 - x0, px(1.))),
        px(0.),
        overlay.link_color,
        px(0.),
        overlay.link_color,
        BorderStyle::Solid,
    ));
}

struct PlacedRun<'a> {
    code: bool,
    mark: bool,
    chrome: &'a InlineCodeChrome,
    mark_chrome: &'a MarkChrome,
    mark_fill: Hsla,
    body_height: Pixels,
}

fn place_fragment(
    line: &mut VisualLine,
    x: &mut Pixels,
    byte: &mut usize,
    placed: &PlacedRun<'_>,
    head: ShapedLine,
) {
    let text_width = head.width();
    let (width, chip) = if placed.code {
        let pad_x = px(placed.chrome.pad_x);
        let pad_y = px(placed.chrome.pad_y);
        let border = px(placed.chrome.border);
        // The border hugs the glyphs. A 1.7 line box left a tall empty chip.
        let content_height = (head.ascent + head.descent).max(px(placed.chrome.content_height));
        let width = text_width + pad_x * 2.0 + border * 2.0;
        let outer = content_height + pad_y * 2.0 + border * 2.0;
        if outer > line.height {
            line.height = outer;
        }
        (
            width,
            Some(ChipGeom {
                pad_x,
                pad_y,
                border,
                radius: px(placed.chrome.radius),
                content_height,
                fill: None,
            }),
        )
    } else if placed.mark {
        let pad_x = px(placed.mark_chrome.pad_x);
        let pad_y = px(placed.mark_chrome.pad_y);
        // Same rule as inline code: the fill covers the glyphs, not the 1.7 line.
        let content_height =
            (head.ascent + head.descent).max(px(placed.mark_chrome.content_height));
        let width = text_width + pad_x * 2.0;
        let outer = content_height + pad_y * 2.0;
        if outer > line.height {
            line.height = outer;
        }
        (
            width,
            Some(ChipGeom {
                pad_x,
                pad_y,
                border: px(0.),
                radius: px(placed.mark_chrome.radius),
                content_height,
                fill: Some(placed.mark_fill),
            }),
        )
    } else {
        if placed.body_height > line.height {
            line.height = placed.body_height;
        }
        (text_width, None)
    };
    let len = head.text.len();
    line.fragments.push(Fragment {
        start: *byte,
        x: *x,
        width,
        shaped: head,
        chip,
    });
    *x += width;
    *byte += len;
}

fn finish_line(line: &mut VisualLine, flow: &mut BuiltFlow, body_height: Pixels) {
    if line.fragments.is_empty() {
        line.height = body_height;
    }
    flow.height += line.height;
    flow.lines.push(std::mem::replace(
        line,
        VisualLine {
            fragments: Vec::new(),
            height: body_height,
        },
    ));
}

fn shape_unwrapped(
    text: &str,
    font_size: Pixels,
    runs: &[TextRun],
    window: &mut Window,
) -> ShapedLine {
    window
        .text_system()
        .shape_line(SharedString::from(text.to_owned()), font_size, runs, None)
}

fn slice_runs(runs: &[TextRun], range: Range<usize>) -> Vec<TextRun> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for run in runs {
        let start = offset;
        let end = offset + run.len;
        let from = range.start.max(start);
        let to = range.end.min(end);
        if from < to {
            out.push(TextRun {
                len: to - from,
                ..run.clone()
            });
        }
        offset = end;
        if offset >= range.end {
            break;
        }
    }
    out
}

fn normalize_runs(mut runs: Vec<TextRun>, len: usize) -> Vec<TextRun> {
    let sum: usize = runs.iter().map(|run| run.len).sum();
    if sum == len {
        return runs;
    }
    if sum > len {
        let mut kept = Vec::new();
        let mut left = len;
        for mut run in runs {
            if left == 0 {
                break;
            }
            if run.len > left {
                run.len = left;
            }
            left -= run.len;
            if run.len > 0 {
                kept.push(run);
            }
        }
        return kept;
    }
    let pad = len - sum;
    if let Some(last) = runs.last_mut() {
        last.len += pad;
    } else {
        runs.push(TextRun {
            len,
            ..TextRun::default()
        });
    }
    runs
}

/// Largest char boundary whose shaped x fits in `room`. Prefers the last
/// whitespace when the whole string does not fit.
fn prefix_end_with(text: &str, room: Pixels, x_at: impl Fn(usize) -> Pixels) -> usize {
    let limit = room + px(0.25);
    let mut best = 0usize;
    let mut last_space = 0usize;
    for (index, ch) in text.char_indices() {
        let next = index + ch.len_utf8();
        if x_at(next) <= limit {
            best = next;
            if ch.is_whitespace() {
                last_space = next;
            }
        } else {
            break;
        }
    }
    if best < text.len() && last_space > 0 {
        last_space
    } else {
        best
    }
}

/// Line slices with newline bytes removed. A trailing break does not add an
/// extra empty line; a break in the middle does.
fn line_ranges(text: &str) -> Vec<Range<usize>> {
    if text.is_empty() {
        return vec![Range { start: 0, end: 0 }];
    }
    let bytes = text.as_bytes();
    let mut ranges = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] == b'\n' {
            ranges.push(start..index);
            index += 1;
            start = index;
        } else if bytes[index] == b'\r' {
            ranges.push(start..index);
            index += 1;
            if index < bytes.len() && bytes[index] == b'\n' {
                index += 1;
            }
            start = index;
        } else {
            index += 1;
        }
    }
    if start < text.len() || ranges.is_empty() {
        ranges.push(start..text.len());
    }
    ranges
}

fn first_char_end(text: &str) -> usize {
    text.chars().next().map_or(0, char::len_utf8)
}

fn floor_char_boundary(text: &str, index: usize) -> usize {
    let mut index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

/// Distance as `(dy, dx)`: vertical distance decides first, so a drag to the
/// bottom-right corner lands in the last line, not the widest one above it.
fn bounds_distance(bounds: Bounds<Pixels>, position: Point<Pixels>) -> (i64, i64) {
    let dx = if position.x < bounds.left() {
        bounds.left() - position.x
    } else if position.x > bounds.right() {
        position.x - bounds.right()
    } else {
        px(0.)
    };
    let dy = if position.y < bounds.top() {
        bounds.top() - position.y
    } else if position.y > bounds.bottom() {
        position.y - bounds.bottom()
    } else {
        px(0.)
    };
    (dy.as_f32().abs() as i64, dx.as_f32().abs() as i64)
}

#[cfg(test)]
mod tests {
    use super::super::theme;
    use super::*;
    use arke_core::markdown::{InlineSpan, InlineStyle};

    fn close(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 0.001
    }

    fn span(text: &str, code: bool) -> InlineSpan {
        InlineSpan {
            text: text.to_owned(),
            style: InlineStyle {
                code,
                ..InlineStyle::default()
            },
        }
    }

    fn run(len: usize) -> TextRun {
        TextRun {
            len,
            ..TextRun::default()
        }
    }

    #[test]
    fn chrome_uses_the_code_font_em() {
        let chrome = inline_code_chrome(16.0);
        assert!(close(chrome.font_size, 14.88));
        assert!(close(chrome.pad_x, 14.88 * 0.4));
        assert!(close(chrome.pad_y, 14.88 * 0.05));
        assert!(close(chrome.radius, 4.0));
        assert!(close(chrome.border, 1.0));
        assert!(close(chrome.content_height, 14.88));
    }

    #[test]
    fn prefix_wraps_on_a_space_and_keeps_a_fitting_word() {
        let width = |index: usize| px(index as f32 * 10.0);
        assert_eq!(prefix_end_with("hello world", px(50.), width), 5);
        assert_eq!(prefix_end_with("hello world", px(80.), width), 6);
        assert_eq!(prefix_end_with("hello world", px(200.), width), 11);
        assert_eq!(prefix_end_with("hello world", px(0.), width), 0);
    }

    #[test]
    fn line_ranges_drop_break_bytes_and_keep_blank_lines() {
        assert_eq!(line_ranges(""), vec![Range { start: 0, end: 0 }]);
        assert_eq!(line_ranges("\n"), vec![Range { start: 0, end: 0 }]);
        assert_eq!(line_ranges("a\n"), vec![0..1]);
        assert_eq!(line_ranges("a\n\nb"), vec![0..1, 2..2, 3..4]);
        assert_eq!(line_ranges("a\r\nb"), vec![0..1, 3..4]);
    }

    #[test]
    fn segments_group_text_and_isolate_code() {
        let spans = vec![
            span("say ", false),
            span("", false),
            span("hello", true),
            span(" ", false),
            span("world", true),
        ];
        let runs = vec![run(4), run(5), run(1), run(5)];
        let segments = segments_for_spans(&spans, &runs);
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[0].text, "say ");
        assert!(!segments[0].code);
        assert_eq!(segments[0].runs[0].len, 4);
        assert_eq!(segments[1].text, "hello");
        assert!(segments[1].code);
        assert_eq!(segments[1].start, 4);
        assert_eq!(segments[2].text, " ");
        assert!(!segments[2].code);
        assert_eq!(segments[3].text, "world");
        assert!(segments[3].code);
        assert!(!segments[3].mark);
        assert_eq!(segments[3].start, 10);
    }

    #[test]
    fn segments_isolate_highlight_and_clear_its_background() {
        let spans = vec![
            span("say ", false),
            InlineSpan {
                text: "hi".to_owned(),
                style: InlineStyle {
                    highlight: true,
                    ..InlineStyle::default()
                },
            },
            span(" there", false),
        ];
        let light = theme::Theme::light(16.0);
        let runs = vec![
            run(4),
            TextRun {
                len: 2,
                background_color: Some(gpui::rgb(light.highlight_mark).into()),
                ..TextRun::default()
            },
            run(6),
        ];
        let segments = segments_for_spans(&spans, &runs);
        assert_eq!(segments.len(), 3);
        assert!(!segments[0].mark);
        assert!(segments[1].mark);
        assert!(!segments[1].code);
        assert_eq!(segments[1].text, "hi");
        assert!(segments[1].runs[0].background_color.is_none());
        assert!(!segments[2].mark);
    }

    #[gpui::test]
    fn hello_chip_width_includes_padding_and_border(cx: &mut gpui::TestAppContext) {
        let cx = cx.add_empty_window();
        let light = theme::Theme::light(16.0);
        let chips = cx.update(|window, _app| {
            let text = "hello";
            let segment = FlowSegment {
                start: 0,
                text: text.to_owned(),
                code: true,
                mark: false,
                runs: vec![TextRun {
                    len: text.len(),
                    font: gpui::font("Pretendard JP Variable"),
                    color: gpui::rgb(light.inline_code).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
            };
            let params = FlowParams {
                body_size: 16.0,
                line_height_ratio: 1.7,
                fill: gpui::rgb(light.code_background).into(),
                border_color: gpui::rgb(light.border).into(),
                mark_fill: gpui::rgb(light.highlight_mark).into(),
            };
            layout_inline_flow(&[segment], px(420.), &params, window).chips()
        });
        assert_eq!(chips.len(), 1);
        let chip = &chips[0];
        let chrome = inline_code_chrome(16.0);
        let expected = chip.text_width + chrome.pad_x * 2.0 + chrome.border * 2.0;
        assert!(
            (chip.width - expected).abs() < 0.05,
            "width {} text {} expected {expected}",
            chip.width,
            chip.text_width
        );
        assert!(close(chip.x, 0.0));
        assert!(close(chip.pad_x, 16.0 * 0.93 * 0.4));
        assert!(close(chip.pad_y, 16.0 * 0.93 * 0.05));
        assert!(close(chip.radius, 4.0));
        assert!(close(chip.border, 1.0));
        assert_eq!(chip.line, 0);
        let em = 16.0 * 0.93;
        assert!(
            chip.content_height + 0.05 >= em,
            "text box {} should cover the em {em}",
            chip.content_height
        );
        assert!(
            chip.content_height < em * 1.4,
            "text box {} should stay near the glyphs, not the 1.7 line",
            chip.content_height
        );
        let outer = chip.content_height + chrome.pad_y * 2.0 + chrome.border * 2.0;
        assert!(
            (chip.height - outer).abs() < 0.05,
            "outer height {} expected {outer}",
            chip.height
        );
        assert!(
            chip.height < 16.0 * 1.7,
            "chip {} should be shorter than the body line",
            chip.height
        );
    }

    #[gpui::test]
    fn highlight_chip_is_as_short_as_inline_code(cx: &mut gpui::TestAppContext) {
        let cx = cx.add_empty_window();
        let (mark, code) = cx.update(|window, _app| {
            let light = theme::Theme::light(16.0);
            let params = FlowParams {
                body_size: 16.0,
                line_height_ratio: 1.7,
                fill: gpui::rgb(light.code_background).into(),
                border_color: gpui::rgb(light.border).into(),
                mark_fill: gpui::rgb(light.highlight_mark).into(),
            };
            let face = gpui::font("Pretendard JP Variable");
            let segment = |text: &str, mark: bool| FlowSegment {
                start: 0,
                text: text.to_owned(),
                code: !mark,
                mark,
                runs: vec![TextRun {
                    len: text.len(),
                    font: face.clone(),
                    color: gpui::rgb(light.text).into(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
            };
            let marked =
                layout_inline_flow(&[segment("highlight", true)], px(420.), &params, window);
            let coded =
                layout_inline_flow(&[segment("highlight", false)], px(420.), &params, window);
            (marked.chips(), coded.chips())
        });
        assert_eq!(mark.len(), 1);
        assert_eq!(code.len(), 1);
        let mark = &mark[0];
        let code = &code[0];
        assert!(close(mark.pad_x, 16.0 * 0.25));
        assert!(close(mark.pad_y, 16.0 * 0.08));
        assert!(close(mark.radius, 3.0));
        assert!(close(mark.border, 0.0));
        assert!(
            mark.content_height + 0.05 >= 16.0,
            "text box {} should cover one em",
            mark.content_height
        );
        assert!(
            mark.content_height < 16.0 * 1.4,
            "text box {} should stay near the glyphs, not the 1.7 line",
            mark.content_height
        );
        let outer = mark.content_height + 16.0 * 0.08 * 2.0;
        assert!(
            (mark.height - outer).abs() < 0.05,
            "outer height {} expected {outer}",
            mark.height
        );
        assert!(
            mark.height < 16.0 * 1.7,
            "highlight {} should be shorter than the body line",
            mark.height
        );
        assert!(
            mark.height < code.height * 1.35,
            "highlight {} should stay near the code chip {}",
            mark.height,
            code.height
        );
    }
}

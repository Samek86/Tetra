//! Markdown layout in PoitoMark2's view-mode style (metrics and light/dark colors adapted from
//! PoitoMark2, the same author's Markdown app; see THIRD_PARTY_NOTICES.md), on Tetra's Pretendard
//! JP. Used by the preview pane, Quick Look and Tetra's Markdown viewer window, so a document
//! looks the same on every surface. Links open with Ctrl+click. The text of each block can be
//! selected and copied (`preview/select.rs`).

use std::cell::Cell;
use std::sync::Arc;

use arke_core::markdown::{Align, Block, Doc, Inline, Item, Style};
use gpui::{
    AnyElement, App, FontStyle, FontWeight, InteractiveText, ObjectFit, SharedString,
    StrikethroughStyle, StyledText, TextRun, UnderlineStyle, div, img, prelude::*, px, svg,
};
use rust_i18n::t;

use super::preview::{MdImage, MdImages, TextSelect, select_runs, text_piece};
use crate::assets::Icon;
use crate::theme::{self, UiFont as _};

/// One Markdown document, with the pictures read from its folder (#554), its text selectable on
/// `select`'s surface. `large` is Quick Look: bigger text and more room between blocks.
pub(super) fn markdown(
    doc: &Doc,
    images: &MdImages,
    large: bool,
    select: &TextSelect,
) -> AnyElement {
    markdown_at(doc, images, large, 1., select)
}

/// [`markdown`] with its text scaled by `zoom` (Quick Look's Ctrl+wheel).
pub(super) fn markdown_at(
    doc: &Doc,
    images: &MdImages,
    large: bool,
    zoom: f32,
    select: &TextSelect,
) -> AnyElement {
    markdown_find(doc, images, large, zoom, select, None, 0)
}

/// [`markdown_at`] with find matches highlighted: `query` (already trimmed, non-empty) paints
/// every match, the `current`-th one stronger. Matches in code blocks are not counted.
pub(crate) fn markdown_find(
    doc: &Doc,
    images: &MdImages,
    large: bool,
    zoom: f32,
    select: &TextSelect,
    query: Option<&str>,
    current: usize,
) -> AnyElement {
    let layout = Layout {
        images,
        large,
        zoom,
        // PoitoMark2's preview size is 16; the narrow pane keeps the same proportions at 14.
        body: px(if large { 16. } else { 14. }) * zoom,
        next_id: Cell::new(0),
        select,
        find: query.map(str::to_lowercase),
        find_current: current,
        find_seen: Cell::new(0),
    };
    div()
        .flex()
        .flex_col()
        .ui_font()
        .text_size(layout.body)
        .line_height(gpui::relative(1.7))
        .text_color(palette().text)
        .children(
            doc.blocks
                .iter()
                .enumerate()
                .map(|(ix, b)| layout.block(b, Tone::Normal, ix == 0)),
        )
        .into_any_element()
}

/// How many find matches [`markdown_find`] would paint for `query`.
pub(crate) fn count_matches(doc: &Doc, query: &str) -> usize {
    fn in_inline(inline: &Inline, query: &str) -> usize {
        match_ranges(&inline.text, query).len()
    }
    fn in_block(block: &Block, query: &str) -> usize {
        match block {
            Block::Heading { text, .. } | Block::Paragraph(text) => in_inline(text, query),
            Block::Quote(blocks) => blocks.iter().map(|b| in_block(b, query)).sum(),
            Block::List { items, .. } => items
                .iter()
                .flat_map(|item| &item.blocks)
                .map(|b| in_block(b, query))
                .sum(),
            Block::Table { head, rows, .. } => head
                .iter()
                .chain(rows.iter().flatten())
                .map(|cell| in_inline(cell, query))
                .sum(),
            Block::Code { .. } | Block::Rule => 0,
        }
    }
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return 0;
    }
    doc.blocks.iter().map(|b| in_block(b, &query)).sum()
}

/// Case-insensitive match ranges of `query` (already lowercased) in `text`, on char boundaries.
fn match_ranges(text: &str, query: &str) -> Vec<std::ops::Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    let lower = text.to_lowercase();
    // Lowercasing can change byte lengths; only trust offsets when it did not.
    if lower.len() != text.len() {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut at = 0;
    while let Some(found) = lower[at..].find(query) {
        let start = at + found;
        ranges.push(start..start + query.len());
        at = start + query.len();
    }
    ranges
}

/// PoitoMark2's view colors, light and dark. Computed at render time so a theme switch
/// repaints the document with the other palette.
struct Palette {
    text: gpui::Rgba,
    quote: gpui::Rgba,
    subtle: gpui::Rgba,
    border: gpui::Rgba,
    code_bg: gpui::Rgba,
    quote_bg: gpui::Rgba,
    zebra: gpui::Rgba,
    surface: gpui::Rgba,
    link: gpui::Rgba,
    bold: gpui::Rgba,
    italic: gpui::Rgba,
    inline_code: gpui::Rgba,
    marker: gpui::Rgba,
    headings: [gpui::Rgba; 6],
}

/// A PoitoMark2 palette color by value; the palette itself is the design token here.
fn c(v: u32) -> gpui::Rgba {
    gpui::rgb(v)
}

/// The page card behind a Markdown document: white in the light theme, PoitoMark2's
/// near-black in the dark one.
pub(crate) fn page_surface() -> gpui::Rgba {
    palette().surface
}

fn palette() -> Palette {
    if theme::is_dark() {
        Palette {
            text: c(0xe6edf3),
            quote: c(0x8b949e),
            subtle: c(0x8b949e),
            border: c(0x30363d),
            code_bg: c(0x161b22),
            quote_bg: c(0x161b22),
            zebra: c(0x161b22),
            surface: c(0x0d1117),
            link: c(0x58a6ff),
            bold: c(0xff7b72),
            italic: c(0xe3b341),
            inline_code: c(0x79c0ff),
            marker: c(0xd2a8ff),
            headings: [
                c(0xf0f6fc),
                c(0x58a6ff),
                c(0x56d364),
                c(0xe3b341),
                c(0xd2a8ff),
                c(0xff7b72),
            ],
        }
    } else {
        Palette {
            text: c(0x1e2a2e),
            quote: c(0x57606a),
            subtle: c(0x58666d),
            border: c(0xd6dee2),
            code_bg: c(0xf6f8fa),
            quote_bg: c(0xf4f6f7),
            zebra: c(0xf4f6f7),
            surface: c(0xffffff),
            link: c(0x0969da),
            bold: c(0xb44a4a),
            italic: c(0x9a6700),
            inline_code: c(0x6b5b95),
            marker: c(0x8250df),
            headings: [
                c(0x1a1a1a),
                c(0x0969da),
                c(0x1f883d),
                c(0x9a6700),
                c(0x8250df),
                c(0xcf222e),
            ],
        }
    }
}

/// Text color of a block: quotes are muted.
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Normal,
    /// Inside a list item: same color, tighter paragraph gap (PoitoMark2 0.3em).
    Listed,
    Quoted,
    /// A heading's own color, by level index; bold/italic inside keep it.
    Heading(usize),
    /// A table header cell: white on the accent.
    Header,
}

impl Tone {
    fn color(self) -> gpui::Rgba {
        match self {
            Self::Normal | Self::Listed => palette().text,
            Self::Quoted => palette().quote,
            Self::Heading(ix) => palette().headings[ix],
            Self::Header => theme::on_signal(),
        }
    }
}

struct Layout<'a> {
    /// Pictures read from the file's folder, by source; any other image shows its description.
    images: &'a MdImages,
    large: bool,
    /// Text scale; `body` already includes it
    zoom: f32,
    body: gpui::Pixels,
    /// Ids for text with links (each needs its own).
    next_id: Cell<usize>,
    /// Where the text's pieces are kept for selecting and copying.
    select: &'a TextSelect,
    /// Lowercased find query, when the viewer's find bar is open.
    find: Option<String>,
    find_current: usize,
    find_seen: Cell<usize>,
}

impl Layout<'_> {
    fn block(&self, block: &Block, tone: Tone, first: bool) -> AnyElement {
        // PoitoMark2 gaps: a paragraph leaves 1em under it; headings carry their own margins.
        let gap = self.body;
        match block {
            Block::Heading { level, text } => self.heading(*level, text, first),
            Block::Paragraph(text) => div()
                .mb(match tone {
                    Tone::Quoted => self.body * 0.4,
                    Tone::Listed => self.body * 0.3,
                    _ => gap,
                })
                .child(self.text(text, FontWeight::NORMAL, tone))
                .into_any_element(),
            Block::Quote(blocks) => {
                let pal = palette();
                div()
                    .mb(gap)
                    .px(px(16.) * self.zoom)
                    .py(px(12.) * self.zoom)
                    .bg(pal.quote_bg)
                    .rounded(theme::r_8() * self.zoom)
                    .border_l(px(3.) * self.zoom)
                    .border_color(theme::signal())
                    .flex()
                    .flex_col()
                    .children(
                        blocks
                            .iter()
                            .enumerate()
                            .map(|(ix, b)| self.block(b, Tone::Quoted, ix == 0)),
                    )
                    .into_any_element()
            }
            Block::List { start, items } => div()
                .mb(gap)
                .child(self.list(*start, items, tone, 0))
                .into_any_element(),
            Block::Code { lang, text, marks } => div()
                .mt(px(18.) * self.zoom)
                .mb(px(18.) * self.zoom)
                .child(self.code(lang, text, marks))
                .into_any_element(),
            Block::Rule => div()
                .my(px(if self.large { 52. } else { 26. }) * self.zoom)
                .h(px(2.))
                .bg(palette().border)
                .into_any_element(),
            Block::Table { aligns, head, rows } => div()
                .mb(px(20.) * self.zoom)
                .child(self.table(aligns, head, rows))
                .into_any_element(),
        }
    }

    /// PoitoMark2 headings: colored per level, 1.6em above (none for a leading h1-h3),
    /// 0.5em below, h1/h2 ruled underneath.
    fn heading(&self, level: u8, text: &Inline, first: bool) -> AnyElement {
        const FACTORS: [f32; 6] = [1.75, 1.4, 1.2, 1.05, 1.0, 0.95];
        let ix = usize::from(level.clamp(1, 6) - 1);
        let size = self.body * FACTORS[ix];
        let pal = palette();
        div()
            .when(!(first && level <= 3), |d| d.mt(size * 1.6))
            .mb(size * 0.5)
            .when(level <= 2, |d| {
                d.pb(size * 0.3).border_b_1().border_color(pal.border)
            })
            .text_size(size)
            .line_height(gpui::relative(1.35))
            .text_color(pal.headings[ix])
            .child(self.text(text, FontWeight::BOLD, Tone::Heading(ix)))
            .into_any_element()
    }

    fn list(&self, start: Option<u64>, items: &[Item], tone: Tone, depth: usize) -> AnyElement {
        let pal = palette();
        let gutter = self.body * 1.6;
        div()
            .flex()
            .flex_col()
            .children(items.iter().enumerate().map(|(ix, item)| {
                let last = ix + 1 == items.len();
                let marker = match (item.task, start) {
                    (Some(done), _) => task_box(done, self.body),
                    (None, Some(first)) => div()
                        .w(gutter)
                        .flex_none()
                        .text_color(pal.marker)
                        .child(format!("{}.", first + ix as u64))
                        .into_any_element(),
                    (None, None) => div()
                        .w(gutter)
                        .flex_none()
                        .text_color(pal.marker)
                        .child("•")
                        .into_any_element(),
                };
                div()
                    .flex()
                    .items_start()
                    .pl(self.body * 1.6 * depth as f32)
                    .when(!last, |d| d.mb(self.body * 0.05))
                    .child(marker)
                    .child(div().flex_1().min_w_0().flex().flex_col().children(
                        item.blocks.iter().enumerate().map(|(bi, b)| {
                            match b {
                                // Nested lists indent by depth instead of a block gap.
                                Block::List { start, items } => {
                                    self.list(*start, items, tone, depth + 1)
                                }
                                _ => self.block(
                                    b,
                                    if tone == Tone::Quoted {
                                        tone
                                    } else {
                                        Tone::Listed
                                    },
                                    bi == 0,
                                ),
                            }
                        }),
                    ))
            }))
            .into_any_element()
    }

    /// PoitoMark2 code card: radius 10, language label, 20px sides, highlighted code.
    fn code(
        &self,
        lang: &str,
        text: &str,
        marks: &[(std::ops::Range<usize>, arke_core::highlight::Token)],
    ) -> AnyElement {
        let pal = palette();
        let highlights = marks
            .iter()
            .map(|(range, token)| {
                (
                    range.clone(),
                    gpui::HighlightStyle {
                        color: Some(theme::code_color(*token).into()),
                        ..gpui::HighlightStyle::default()
                    },
                )
            })
            .collect();
        div()
            .rounded(px(10.) * self.zoom)
            .border_1()
            .border_color(pal.border)
            .bg(pal.code_bg)
            .px(px(20.) * self.zoom)
            .pt(px(18.) * self.zoom)
            .pb(px(12.) * self.zoom)
            .when(!lang.is_empty(), |d| {
                d.child(
                    div()
                        .mb(px(8.) * self.zoom)
                        .text_size(self.body * 0.72)
                        .text_color(pal.subtle)
                        .child(lang.to_owned()),
                )
            })
            .child(
                div()
                    .font_family(theme::mono_font())
                    .text_size(self.body * 0.95)
                    .line_height(gpui::relative(1.3))
                    .child(text_piece(
                        self.select,
                        SharedString::from(text.to_owned()),
                        highlights,
                    )),
            )
            .into_any_element()
    }

    /// PoitoMark2 table: accent header row with white text, zebra body rows, radius 8.
    fn table(&self, aligns: &[Align], head: &[Inline], rows: &[Vec<Inline>]) -> AnyElement {
        let pal = palette();
        let row = |cells: &[Inline], header: bool, zebra: bool| {
            div()
                .flex()
                .when(header, |d| d.bg(theme::signal()))
                .when(!header && zebra, |d| d.bg(pal.zebra))
                .when(!header && !zebra, |d| d.bg(pal.surface))
                .children(cells.iter().enumerate().map(|(ix, cell)| {
                    let align = aligns.get(ix).copied().unwrap_or(Align::None);
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(px(12.) * self.zoom)
                        .py(px(8.) * self.zoom)
                        .when(align == Align::Center, gpui::Styled::text_center)
                        .when(align == Align::Right, gpui::Styled::text_right)
                        .when(ix > 0, |d| d.border_l_1().border_color(pal.border))
                        .child(self.text(
                            cell,
                            if header {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            },
                            if header { Tone::Header } else { Tone::Normal },
                        ))
                }))
        };
        div()
            .rounded(px(8.) * self.zoom)
            .border_1()
            .border_color(pal.border)
            .overflow_hidden()
            .child(row(head, true, false))
            .children(rows.iter().enumerate().map(|(ix, cells)| {
                row(cells, false, ix % 2 == 1)
                    .border_t_1()
                    .border_color(pal.border)
            }))
            .into_any_element()
    }

    /// Inline text; a picture that was read from the file's folder (#554) is drawn where its
    /// description was, ending the line it is in. Pictures alone in a paragraph (badges, a row of
    /// screenshots) sit side by side and wrap. Without a picture shown this is [`Self::text_plain`].
    fn text(&self, inline: &Inline, weight: FontWeight, tone: Tone) -> AnyElement {
        let mut shown = inline
            .images
            .iter()
            .filter(|image| self.images.contains_key(&image.src))
            .peekable();
        if shown.peek().is_none() {
            return self.text_plain(inline, weight, tone);
        }
        let mut parts = Vec::new();
        let mut only_pictures = true;
        let mut at = 0;
        for image in shown {
            let before = inline.slice(at..image.range.start);
            if !before.is_blank() {
                only_pictures = false;
                parts.push(self.text_plain(&before, weight, tone));
            }
            if let Some(picture) = self.images.get(&image.src) {
                parts.push(self.picture(picture));
            }
            at = image.range.end;
        }
        let after = inline.slice(at..inline.text.len());
        if !after.is_blank() {
            only_pictures = false;
            parts.push(self.text_plain(&after, weight, tone));
        }
        div()
            .flex()
            .gap(theme::s_8())
            .when(only_pictures, |d| d.flex_row().flex_wrap().items_start())
            .when(!only_pictures, gpui::Styled::flex_col)
            .children(parts)
            .into_any_element()
    }

    /// A picture at its own size, at most as wide as the page.
    fn picture(&self, picture: &MdImage) -> AnyElement {
        let ratio = picture.width as f32 / (picture.height as f32).max(1.);
        div()
            .w_full()
            .max_w(px(picture.width as f32) * self.zoom)
            .rounded(theme::r_4())
            .overflow_hidden()
            .child(
                img(Arc::clone(&picture.image))
                    .w_full()
                    .aspect_ratio(ratio)
                    .object_fit(ObjectFit::Contain),
            )
            .into_any_element()
    }

    /// Inline text in runs: bold, italic, struck, code on a wash, links underlined in the accent
    /// color (Ctrl+click opens them; a tooltip says so). A piece of the selectable text: the
    /// text on each side of a picture is one of its own.
    fn text_plain(&self, inline: &Inline, weight: FontWeight, tone: Tone) -> AnyElement {
        // Find matches in this piece, in document order; the current one paints stronger.
        let matches: Vec<(std::ops::Range<usize>, bool)> = match &self.find {
            Some(query) => match_ranges(&inline.text, query)
                .into_iter()
                .map(|range| {
                    let seen = self.find_seen.get();
                    self.find_seen.set(seen + 1);
                    (range, seen == self.find_current)
                })
                .collect(),
            None => Vec::new(),
        };
        let mut runs = Vec::with_capacity(inline.runs.len());
        let mut link_ranges = Vec::new();
        let mut link_targets = Vec::new();
        let mut at = 0;
        for run in &inline.runs {
            let style = run.style;
            // Split the run at find-match boundaries inside it.
            let end = at + run.len;
            let mut cuts = vec![at, end];
            for (range, _) in &matches {
                if range.start > at && range.start < end {
                    cuts.push(range.start);
                }
                if range.end > at && range.end < end {
                    cuts.push(range.end);
                }
            }
            cuts.sort_unstable();
            cuts.dedup();
            for pair in cuts.windows(2) {
                let (seg_at, seg_end) = (pair[0], pair[1]);
                if seg_end <= seg_at {
                    continue;
                }
                let mut piece = text_run(seg_end - seg_at, style, weight, tone);
                if let Some((_, current)) = matches
                    .iter()
                    .find(|(range, _)| range.start <= seg_at && seg_end <= range.end)
                {
                    piece.background_color =
                        Some(c(if *current { 0xffb340 } else { 0xffe066 }).into());
                    piece.color = c(0x1e2a2e).into();
                }
                runs.push(piece);
            }
            if let Some(link) = style.link
                && let Some(url) = inline.links.get(link)
            {
                link_ranges.push(at..at + run.len);
                link_targets.push(url.clone());
            }
            at = end;
        }
        let text = SharedString::from(inline.text.clone());
        let piece = self.select.piece(&text);
        let selected = self.select.range_in(piece, &text);
        let styled = StyledText::new(text.clone()).with_runs(select_runs(runs, selected));
        let probe = self.select.probe(piece, text, styled.layout().clone());
        if link_ranges.is_empty() {
            return div()
                .relative()
                .child(styled)
                .child(probe)
                .into_any_element();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let targets = std::rc::Rc::new(link_targets);
        let ranges = link_ranges.clone();
        let tips = std::rc::Rc::clone(&targets);
        let linked = InteractiveText::new(("md-text", id), styled)
            .on_click(link_ranges, move |ix, window, cx| {
                if window.modifiers().control
                    && let Some(url) = targets.get(ix)
                {
                    open_link(url, cx);
                }
            })
            .tooltip(move |at, _, cx| {
                let ix = ranges.iter().position(|r| r.contains(&at))?;
                let url = tips.get(ix)?;
                let tip = t!("preview.md_link_tip", url = url).into_owned();
                Some(cx.new(|_| crate::workspace::Tooltip(tip.into())).into())
            });
        div()
            .relative()
            .child(linked)
            .child(probe)
            .into_any_element()
    }
}

fn text_run(len: usize, style: Style, weight: FontWeight, tone: Tone) -> TextRun {
    let pal = palette();
    let mut font = theme::ui_font_at(if style.strong {
        FontWeight::BOLD
    } else {
        weight
    });
    if style.code {
        font.family = theme::mono_font();
    }
    if style.emph {
        font.style = FontStyle::Italic;
    }
    // PoitoMark2 colors bold and italic text; headings and table headers keep their own.
    let plain = matches!(tone, Tone::Normal | Tone::Quoted);
    let color = if style.link.is_some() {
        pal.link
    } else if style.code && plain {
        pal.inline_code
    } else if style.strong && plain {
        pal.bold
    } else if style.emph && plain {
        pal.italic
    } else if style.image {
        pal.subtle
    } else {
        tone.color()
    };
    TextRun {
        len,
        font,
        color: color.into(),
        background_color: style.code.then(|| pal.code_bg.into()),
        underline: style.link.map(|_| UnderlineStyle {
            thickness: px(1.),
            color: Some(pal.link.into()),
            wavy: false,
        }),
        strikethrough: style.strike.then(|| StrikethroughStyle {
            thickness: px(1.),
            color: Some(color.into()),
        }),
    }
}

/// PoitoMark2 task box: 1.375em, radius 3, accent edge; checked fills with the accent.
/// Read-only in Tetra (no toggle).
fn task_box(done: bool, body: gpui::Pixels) -> AnyElement {
    let size = body * 1.375;
    div()
        .mt(body * 0.15)
        .ml(body * -0.2)
        .mr(px(8.))
        .size(size)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(3.))
        .border_1()
        .border_color(theme::signal())
        .when(done, |d| d.bg(theme::signal()))
        .when(!done, |d| d.bg(palette().surface))
        .when(done, |d| {
            d.child(
                svg()
                    .path(Icon::Check.path())
                    .size(size * 0.72)
                    .text_color(theme::on_signal()),
            )
        })
        .into_any_element()
}

/// Opens web and mail links in the default program; other targets (relative paths, `file:`) are
/// left alone.
fn open_link(url: &str, cx: &mut App) {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:")
    {
        crate::workspace::update_page::open_url(url, cx);
    }
}

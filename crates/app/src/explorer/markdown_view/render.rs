//! Block renderer ported from PoitoMark2's `crates/app/src/render.rs` (GPL-3.0-only; see
//! THIRD_PARTY_NOTICES.md), keeping the original function names and structure so later
//! PoitoMark2 changes can be followed by diff. Tetra is read-only, so the port drops the
//! editing shell (inline editor, table edit button, task toggling writes), the block
//! virtualization list, Mermaid rendering (no merman dependency; a mermaid fence shows as
//! a code block, PoitoMark2's own pending/failed fallback) and syntect highlighting
//! (Tetra's simple highlighter with PoitoMark2's GitHub-light/Coldark-dark token colors).
//! Callbacks that went to `PoitoMarkApp` go to [`MdState`], the clipboard, or
//! [`open_link`]. Images are Tetra's folder-local pictures only (no remote loading).

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use arke_core::markdown::{
    Block, BlockKind, CalloutKind, CellAlign, Doc, InlineContent, InlineSpan, InlineStyle,
    TaskMarker, contains_box_drawing, find_matches, language_display_name, table_cell_source,
    task_markers,
};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, BoxShadow, Element, ElementId, FontWeight,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, MouseButton, Pixels, SharedString,
    Style, StyledText, Window, div, font, img, prelude::*, px, relative, rgb, rgba, size, svg,
};

use super::MdState;
use super::inline_flow::{self, BuiltFlow, FlowHits, FlowLink, FlowOverlay, FlowParams};
use super::theme;
use crate::assets::Icon;
use crate::explorer::preview::{MdImages, TextSelect};

/// Find state for the viewer window: the query, which match is current (document order,
/// code blocks excluded), and how many matches have been painted so far this frame.
pub(crate) struct FindState {
    pub(crate) query: String,
    pub(crate) current: usize,
    pub(crate) seen: Cell<usize>,
}

/// Everything a block render needs. PoitoMark2's `PreviewContext` minus the app entity,
/// caches and editing state; `images`/`select`/`state` are Tetra's surface plumbing.
#[derive(Clone)]
struct PreviewContext<'a> {
    theme: &'a theme::Theme,
    images: &'a MdImages,
    state: &'a MdState,
    select: &'a TextSelect,
    source: &'a str,
    task_markers: &'a [TaskMarker],
    block_source: Range<usize>,
    block_index: usize,
    find: Option<&'a FindState>,
    blocks: &'a [Block],
    text_counter: Rc<Cell<usize>>,
    /// Quote text uses the quote color and a tighter paragraph gap.
    in_quote: bool,
    /// Last paragraph inside a quote drops its bottom margin.
    suppress_block_margin: bool,
}

impl PreviewContext<'_> {
    fn for_block(&self, block_source: Range<usize>) -> Self {
        Self {
            block_source,
            ..self.clone()
        }
    }

    fn next_text_index(&self) -> usize {
        let index = self.text_counter.get();
        self.text_counter.set(index + 1);
        index
    }
}

/// The whole document: every block in order, folded headings hiding what follows them.
/// (PoitoMark2 virtualizes this with a `gpui::list`; Tetra draws the element tree, as its
/// other previews do.)
pub(crate) fn document(
    doc: &Doc,
    images: &MdImages,
    state: &MdState,
    select: &TextSelect,
    theme: &theme::Theme,
    find: Option<&FindState>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let markers = task_markers(&doc.source);
    let toc_entries = extract_toc(&doc.blocks);
    let mut column = div()
        .w_full()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .font_family(theme.preview_font_family.clone())
        .text_size(px(theme.preview_font_size))
        .line_height(relative(theme::BODY_LINE_HEIGHT))
        .text_color(rgb(theme.text));
    for (index, block) in doc.blocks.iter().enumerate() {
        if hidden_by_heading(&doc.blocks, state, index) {
            continue;
        }
        let context = PreviewContext {
            theme,
            images,
            state,
            select,
            source: &doc.source,
            task_markers: &markers,
            block_source: block.source.clone(),
            block_index: index,
            find,
            blocks: &doc.blocks,
            text_counter: Rc::new(Cell::new(0)),
            in_quote: false,
            suppress_block_margin: false,
        };
        column = column.child(render_block_at(
            block,
            index == 0,
            &context,
            &toc_entries,
            window,
            cx,
        ));
    }
    column.into_any_element()
}

/// One entry of an embedded `[TOC]` block (PoitoMark2's `toc::extract_toc`, reduced to
/// what the renderer needs).
struct TocEntry {
    level: u8,
    title: String,
}

fn extract_toc(blocks: &[Block]) -> Vec<TocEntry> {
    blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::Heading { level, spans } => Some(TocEntry {
                level: *level,
                title: InlineSpan::plain_text(spans),
            }),
            _ => None,
        })
        .collect()
}

fn hidden_by_heading(blocks: &[Block], state: &MdState, index: usize) -> bool {
    let mut limit: Option<u8> = None;
    for (ordinal, block) in blocks.iter().enumerate() {
        if ordinal > index {
            break;
        }
        if let BlockKind::Heading { level, .. } = &block.kind {
            if limit.is_some_and(|until| *level <= until) {
                limit = None;
            }
            if ordinal == index {
                return limit.is_some();
            }
            if state.heading_collapsed(ordinal) {
                limit = Some(*level);
            }
        } else if ordinal == index {
            return limit.is_some();
        }
    }
    false
}

pub fn hr_sample(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 }
}

const HR_SLICES: usize = 8;

fn hr_color(color: u32, alpha: f32) -> gpui::Rgba {
    let mut color = rgb(color);
    color.a = alpha.clamp(0.0, 1.0);
    color
}

/// `.code-wrapper` / box drawing: `margin: 20px 0 16px`.
const CODE_BLOCK_MARGIN_TOP: f32 = 20.;
const CODE_BLOCK_MARGIN_BOTTOM: f32 = 16.;
/// Callout and a rendered Mermaid frame use the same vertical margin.
const CALLOUT_MARGIN_Y: f32 = 18.;
/// Thematic break: half the old 52px vertical margin, which left a large
/// blank band above and below the rule in the preview.
const HR_MARGIN_Y: f32 = 26.;
/// Table wrapper: `margin: 20px 0` collapsed to the bottom in this layout.
const TABLE_MARGIN_BOTTOM: f32 = 20.;
const EMBEDDED_TOC_MARGIN_BOTTOM: f32 = 16.;

/// One em, the gap under a paragraph, quote, image, or a list that just ended.
fn block_gap(theme: &theme::Theme) -> f32 {
    theme.preview_font_size
}

fn paragraph_margin(theme: &theme::Theme, in_quote: bool, suppress: bool) -> f32 {
    if suppress {
        0.
    } else if in_quote {
        theme.preview_font_size * 0.4
    } else {
        block_gap(theme)
    }
}

fn list_gap(theme: &theme::Theme, following_list_item: bool) -> f32 {
    if following_list_item {
        theme.list_item_margin()
    } else {
        block_gap(theme)
    }
}

fn next_is_list_item(context: &PreviewContext<'_>) -> bool {
    context
        .blocks
        .get(context.block_index + 1)
        .is_some_and(|block| {
            matches!(
                block.kind,
                BlockKind::ListItem { .. } | BlockKind::TaskItem { .. }
            )
        })
}

fn render_horizontal_rule(context: &PreviewContext<'_>) -> gpui::Div {
    let mut rule = div()
        .w_full()
        .h(px(2.))
        .my(px(HR_MARGIN_Y))
        .flex()
        .flex_row();
    for index in 0..HR_SLICES {
        let t = (index as f32 + 0.5) / HR_SLICES as f32;
        rule = rule.child(
            div()
                .flex_1()
                .h_full()
                .bg(hr_color(context.theme.border, hr_sample(t))),
        );
    }
    rule
}

/// Renders one top-level block.
fn render_block_at(
    block: &Block,
    is_first: bool,
    context: &PreviewContext<'_>,
    toc_entries: &[TocEntry],
    window: &Window,
    cx: &App,
) -> gpui::Div {
    div().w_full().min_w(px(0.)).child(render_block_inner(
        block,
        is_first,
        context,
        toc_entries,
        window,
        cx,
    ))
}

fn render_embedded_toc(context: &PreviewContext<'_>, entries: &[TocEntry]) -> gpui::Div {
    div()
        .debug_selector(|| "embedded-toc".to_owned())
        .w_full()
        .mb(px(EMBEDDED_TOC_MARGIN_BOTTOM))
        .p(px(12.))
        .rounded(px(8.))
        .border_1()
        .border_color(rgb(context.theme.border))
        .bg(rgb(context.theme.surface_subtle))
        .child(
            div()
                .mb(px(8.))
                .font_family(context.theme.preview_font_family.clone())
                .text_size(px(theme::FONT_NORMAL))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(context.theme.text))
                .child(t!("markdown.toc").into_owned()),
        )
        .children(entries.iter().enumerate().map(|(index, entry)| {
            let indent = 4.0 + f32::from(entry.level.saturating_sub(1)) * 16.0;
            div()
                .id(("embedded-toc-entry", index))
                .debug_selector(move || format!("embedded-toc-entry-{index}"))
                .w_full()
                .min_h(px(24.))
                .flex()
                .items_center()
                .pl(px(indent))
                .rounded(px(4.))
                .font_family(context.theme.preview_font_family.clone())
                .font_weight(theme::preview_body_weight())
                .text_size(px(context.theme.preview_font_size * 0.9))
                .text_color(rgb(context.theme.link))
                .hover(|this| this.bg(rgb(context.theme.hover_bg)))
                .child(entry.title.clone())
        }))
}

fn render_block_inner(
    block: &Block,
    is_first: bool,
    context: &PreviewContext<'_>,
    toc_entries: &[TocEntry],
    window: &Window,
    cx: &App,
) -> gpui::Div {
    if arke_core::markdown::is_embedded_toc(block) {
        return render_embedded_toc(context, toc_entries);
    }
    match &block.kind {
        BlockKind::Heading { level, spans } => render_heading(*level, spans, is_first, context),
        BlockKind::Paragraph { spans } => {
            let margin = paragraph_margin(
                context.theme,
                context.in_quote,
                context.suppress_block_margin,
            );
            let ink = if context.in_quote {
                context.theme.quote
            } else {
                context.theme.text
            };
            div()
                .w_full()
                .min_w(px(0.))
                .mb(px(margin))
                .child(inline_view(
                    spans,
                    ink,
                    theme::preview_body_weight(),
                    context.theme.preview_font_size,
                    theme::BODY_LINE_HEIGHT,
                    context,
                ))
        }
        BlockKind::ListItem {
            depth,
            number,
            spans,
        } => render_list_item(*depth, *number, spans, context),
        BlockKind::TaskItem {
            depth,
            checked,
            spans,
        } => render_task_item(*depth, *checked, spans, context),
        BlockKind::Quote { children } => render_quote(children, context, toc_entries, window, cx),
        BlockKind::Callout {
            kind,
            title,
            body,
            foldable,
            collapsed,
        } => render_callout(*kind, title, body, *foldable, *collapsed, context),
        BlockKind::Code { language, text } => {
            render_code(language.as_deref(), text, context, window)
        }
        // No merman in Tetra: a mermaid fence shows as a code block, which is
        // PoitoMark2's own pending/failed fallback.
        BlockKind::Mermaid { text } => render_code(Some("mermaid"), text, context, window),
        BlockKind::Image {
            alt,
            dest,
            max_width,
        } => render_image_block(alt, dest, *max_width, context),
        BlockKind::Table {
            headers,
            alignments,
            rows,
        } => render_table(headers, alignments, rows, context, window),
        BlockKind::ThematicBreak => render_horizontal_rule(context),
    }
}

fn heading_size(level: u8, theme: &theme::Theme) -> f32 {
    theme.heading_size(level)
}

fn heading_color(level: u8, theme: &theme::Theme) -> u32 {
    theme.heading_color(level)
}

/// Vertical margins in pixels. Inventory 12 §2.1: 1.6em above, 0.5em below,
/// and no top margin on a leading h1-h3.
fn heading_margins(level: u8, is_first: bool, theme: &theme::Theme) -> (f32, f32) {
    let size = heading_size(level, theme);
    let top = if is_first && level <= 3 {
        0.
    } else {
        size * theme::HEADING_MARGIN_TOP_EM
    };
    (top, size * theme::HEADING_MARGIN_BOTTOM_EM)
}

fn render_heading(
    level: u8,
    spans: &InlineContent,
    is_first: bool,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let size = heading_size(level, context.theme);
    let color = heading_color(level, context.theme);
    let (margin_top, margin_bottom) = heading_margins(level, is_first, context.theme);
    let collapsed = context.state.heading_collapsed(context.block_index);
    let state = context.state.clone();
    let block_index = context.block_index;
    let heading = div()
        .w_full()
        .mt(px(margin_top))
        .mb(px(margin_bottom))
        .text_size(px(size))
        .line_height(relative(theme::HEADING_LINE_HEIGHT))
        .text_color(rgb(color))
        .flex()
        .flex_row()
        .items_start()
        .child({
            let fold_color = if collapsed {
                context.theme.accent
            } else {
                context.theme.subtle_text
            };
            let hover_bg = context.theme.surface_subtle;
            // PoitoMark2's ChevronDown; Tetra's chevron-right turned a quarter
            // turn is the same glyph, unturned when collapsed.
            let mut glyph = svg()
                .path(Icon::ChevronRight.path())
                .size(px(size * 0.95))
                .flex_none()
                .text_color(rgb(fold_color));
            if !collapsed {
                glyph = glyph.with_transformation(gpui::Transformation::rotate(gpui::radians(
                    std::f32::consts::FRAC_PI_2,
                )));
            }
            div()
                .id(("heading-fold", block_index))
                .flex_none()
                .w(px(size * 1.15))
                .h(px(size * 1.15))
                .mr(px(size * 0.4))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .opacity(if collapsed { 1. } else { 0.85 })
                .cursor_pointer()
                .hover(move |this| this.bg(rgb(hover_bg)).opacity(1.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    state.toggle_heading(block_index);
                    window.refresh();
                })
                .child(glyph)
        })
        .child(div().flex_1().min_w(px(0.)).child(inline_view(
            spans,
            color,
            FontWeight::BOLD,
            size,
            theme::HEADING_LINE_HEIGHT,
            context,
        )));

    if level <= 2 {
        heading
            .pb(px(size * theme::HEADING_BORDER_PADDING_EM))
            .border_b_1()
            .border_color(rgb(context.theme.border))
    } else {
        heading
    }
}

fn render_list_item(
    depth: u8,
    number: Option<u64>,
    spans: &InlineContent,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let marker = match number {
        Some(number) => format!("{number}."),
        None => "•".to_string(),
    };
    let gutter = context.theme.preview_font_size * 1.6;
    list_row(
        depth,
        div()
            .flex_none()
            .w(px(gutter))
            .font_family(context.theme.preview_font_family.clone())
            .font_weight(theme::preview_body_weight())
            .text_size(px(context.theme.preview_font_size))
            .line_height(relative(theme::BODY_LINE_HEIGHT))
            .text_color(rgb(context.theme.marker))
            .child(marker),
        spans,
        context,
    )
}

/// Bold check. Stroke 3.25 is heavier than the Lucide check (stroke 2), and
/// the path stays inside the view box so the round caps are not clipped.
const TASK_CHECK_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3.25" stroke-linecap="round" stroke-linejoin="round"><path d="M6.2 12.6 10.2 16.6 17.8 8"/></svg>"#;

fn task_checkbox(checked: bool, box_size: f32, border: u32, fill: u32, mark: u32) -> gpui::Div {
    let icon = (box_size * 0.72).max(1.);
    // The mark is always in the tree. A text "✓" appears and disappears, and
    // its line box can grow the row; that zeroed the list height and pulled
    // the following blocks up over the hole.
    div()
        .debug_selector(|| "task-checkbox".to_owned())
        .flex_none()
        .w(px(box_size))
        .h(px(box_size))
        .min_w(px(box_size))
        .max_w(px(box_size))
        .min_h(px(box_size))
        .max_h(px(box_size))
        .overflow_hidden()
        .rounded(px(3.))
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(fill))
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .data(TASK_CHECK_SVG)
                .size(px(icon))
                .flex_none()
                .text_color(rgb(mark))
                .opacity(if checked { 1. } else { 0. }),
        )
}

fn render_task_item(
    depth: u8,
    checked: bool,
    spans: &InlineContent,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    // Read-only in Tetra: the box is drawn, not toggled (no file write).
    let box_size = context.theme.preview_font_size * 1.375;
    let checkbox = task_checkbox(
        checked,
        box_size,
        context.theme.accent,
        if checked {
            context.theme.accent
        } else {
            0xffffff
        },
        0xffffff,
    )
    .mt(px(context.theme.preview_font_size * 0.15))
    .ml(px(context.theme.preview_font_size * -0.2))
    .mr(px(8.));
    list_row(depth, checkbox, spans, context)
}

fn list_row(
    depth: u8,
    marker: impl IntoElement,
    spans: &InlineContent,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_start()
        .mb(px(list_item_bottom(context)))
        .pl(px(f32::from(depth) * context.theme.preview_font_size * 1.6))
        .child(marker)
        .child(div().flex_1().min_w(px(0.)).child(inline_view(
            spans,
            if context.in_quote {
                context.theme.quote
            } else {
                context.theme.text
            },
            theme::preview_body_weight(),
            context.theme.preview_font_size,
            theme::BODY_LINE_HEIGHT,
            context,
        )))
}

fn list_item_bottom(context: &PreviewContext<'_>) -> f32 {
    list_gap(context.theme, next_is_list_item(context))
}

fn quote_box(context: &PreviewContext<'_>) -> gpui::Div {
    div()
        .w_auto()
        .self_start()
        .min_w(px(0.))
        .max_w_full()
        .mb(px(block_gap(context.theme)))
        .pl(px(theme::QUOTE_PADDING_X))
        .pr(px(theme::QUOTE_PADDING_X))
        .py(px(theme::QUOTE_PADDING_Y))
        .bg(rgb(context.theme.surface_subtle))
        .rounded_r(px(theme::QUOTE_RADIUS))
}

fn render_quote(
    children: &[Block],
    context: &PreviewContext<'_>,
    toc_entries: &[TocEntry],
    window: &Window,
    cx: &App,
) -> gpui::Div {
    quote_box(context)
        .border_l_3()
        .border_color(rgb(context.theme.accent))
        .children(children.iter().enumerate().map(|(index, child)| {
            let mut child_context = context.for_block(child.source.clone());
            child_context.in_quote = true;
            child_context.suppress_block_margin =
                index + 1 == children.len() && matches!(child.kind, BlockKind::Paragraph { .. });
            render_block_inner(child, index == 0, &child_context, toc_entries, window, cx)
        }))
}

fn render_callout(
    kind: CalloutKind,
    title: &str,
    body: &InlineContent,
    foldable: bool,
    collapsed: bool,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let accent = match kind {
        CalloutKind::Note => 0x0969da,
        CalloutKind::Tip => 0x2da44e,
        CalloutKind::Important => 0x8250df,
        CalloutKind::Warning => 0xd29922,
        CalloutKind::Caution => 0xcf222e,
    };
    let collapsed = context
        .state
        .callout_collapsed(context.block_index, collapsed);
    let state = context.state.clone();
    let block_index = context.block_index;
    div()
        .w_full()
        .min_w(px(0.))
        .my(px(CALLOUT_MARGIN_Y))
        .px(px(18.))
        .py(px(14.))
        .rounded(px(8.))
        .bg(rgb(context.theme.surface_subtle))
        .border_l_5()
        .border_color(rgb(accent))
        .child(
            div()
                .mb(px(6.))
                .flex()
                .flex_row()
                .items_center()
                .when(foldable, |title_row| {
                    title_row.child(
                        div()
                            .id(("callout-fold", context.block_source.start))
                            .ml(px(6.))
                            .cursor_pointer()
                            .child(if collapsed { "▸" } else { "▾" })
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                state.toggle_callout(block_index, collapsed);
                                window.refresh();
                            }),
                    )
                })
                .child(div().flex_1().min_w(px(0.)).child(inline_view(
                    &[InlineSpan {
                        text: title.to_string(),
                        style: InlineStyle::default(),
                    }],
                    context.theme.text,
                    FontWeight::BOLD,
                    context.theme.preview_font_size,
                    theme::BODY_LINE_HEIGHT,
                    context,
                ))),
        )
        .when(!collapsed, |callout| {
            callout.child(inline_view(
                body,
                context.theme.text,
                theme::preview_body_weight(),
                context.theme.preview_font_size,
                theme::BODY_LINE_HEIGHT,
                context,
            ))
        })
}

fn render_code(
    language: Option<&str>,
    text: &str,
    context: &PreviewContext<'_>,
    window: &Window,
) -> gpui::Div {
    if language.is_some_and(|language| language.eq_ignore_ascii_case("box-drawing-diagram")) {
        return render_box_drawing(text, context, window);
    }
    let label = code_block_label(language);
    let spans = highlight_spans(language, text, context.theme.is_dark);
    // A fence full of box drawing used to wrap at spaces once the column was
    // narrower than the line, so the right border dropped onto the next row.
    // Each source line stays one row and the block scrolls sideways.
    if contains_box_drawing(text) {
        let face = preview_face(
            context.theme.code_font_family.clone(),
            theme::preview_body_weight(),
            false,
        );
        let width = unwrapped_text_width(text, context.theme.code_font_size(), &face, window);
        let body = nowrap_source_lines(
            &spans,
            width,
            context.theme.code_font_size() * theme::CODE_LINE_HEIGHT,
            context,
        );
        return code_block_shell(Some(label.as_str()), text, context, true, None, true, body);
    }
    let width = code_block_width(text, context, window);
    code_block_shell(
        Some(label.as_str()),
        text,
        context,
        false,
        Some(width),
        false,
        highlighted_code(&spans, context, true),
    )
}

/// Box drawing is a full-width nowrap scroller. The original diagram wrapper
/// has no language chip and no copy button.
///
/// The scrollport is the column width. An auto-sized line is stretched to that
/// width and then clipped, which breaks the frame. The inner box is the
/// longest line, so a diagram wider than the column scrolls instead of wrapping.
fn render_box_drawing(text: &str, context: &PreviewContext<'_>, window: &Window) -> gpui::Div {
    let spans = highlight_spans(Some("box-drawing-diagram"), text, context.theme.is_dark);
    let face = preview_face(
        context.theme.code_font_family.clone(),
        theme::preview_body_weight(),
        false,
    );
    let text_width = unwrapped_text_width(text, context.theme.code_font_size(), &face, window);
    let diagram = nowrap_source_lines(
        &spans,
        text_width,
        context.theme.code_font_size() * theme::BOX_LINE_HEIGHT,
        context,
    );
    let code = div()
        .id(("box-drawing", context.block_index))
        .w_full()
        .min_w(px(0.))
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(context.theme.border))
        .bg(rgb(context.theme.code_background))
        .px(px(theme::CODE_PADDING_X))
        .py(px(theme::BOX_PADDING_Y))
        .font_family("MS Gothic")
        .text_size(px(context.theme.code_font_size()))
        .line_height(relative(theme::BOX_LINE_HEIGHT))
        .text_color(rgb(context.theme.text))
        .whitespace_nowrap()
        .overflow_x_scroll()
        .debug_selector(|| "code-block".to_owned())
        .child(diagram);
    div()
        .w_full()
        .min_w(px(0.))
        .mt(px(CODE_BLOCK_MARGIN_TOP))
        .mb(px(CODE_BLOCK_MARGIN_BOTTOM))
        .child(code)
}

/// `.code-wrapper` plus the absolute label and the 30px copy button.
/// The wrapper itself has no border, so `top: 0` is the outer top of `pre`.
fn code_block_shell(
    label: Option<&str>,
    text: &str,
    context: &PreviewContext<'_>,
    full_width: bool,
    width: Option<f32>,
    scroll_x: bool,
    body: impl IntoElement,
) -> gpui::Div {
    let group = format!("code-{}", context.block_index);
    let pre = div()
        .w_full()
        .min_w(px(0.))
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(context.theme.border))
        .bg(rgb(context.theme.code_background))
        .px(px(theme::CODE_PADDING_X))
        .pt(px(theme::CODE_PADDING_TOP))
        .pb(px(theme::CODE_PADDING_BOTTOM))
        .font_family(context.theme.code_font_family.clone())
        .text_size(px(context.theme.code_font_size()))
        .line_height(relative(theme::CODE_LINE_HEIGHT))
        .text_color(rgb(context.theme.text))
        .debug_selector(|| "code-block".to_owned());
    // Scroll state lives on a stateful element, so the id comes before
    // `overflow_x_scroll`. A plain div cannot scroll.
    let pre = if scroll_x {
        pre.id(("code-lines", context.block_index))
            .overflow_x_scroll()
            .whitespace_nowrap()
            .child(body)
            .into_any_element()
    } else {
        pre.child(body).into_any_element()
    };
    let mut shell = div()
        .relative()
        .group(group.clone())
        .min_w(px(0.))
        .mt(px(CODE_BLOCK_MARGIN_TOP))
        .mb(px(CODE_BLOCK_MARGIN_BOTTOM))
        .child(pre);
    shell = if full_width {
        shell.w_full()
    } else if let Some(width) = width {
        shell.w(px(width)).max_w_full()
    } else {
        shell.w_full()
    };
    if let Some(label) = label.filter(|label| !label.is_empty()) {
        shell = shell.child(code_lang_chip(label, context));
    }
    shell.child(code_copy_button(text, group, context))
}

/// Border-box height of `.code-lang-label`: 0.72em, line-height 1.7, 2px
/// padding, and a 1px border. `translateY(-50%)` is half of that.
fn code_label_block_height(body_size: f32) -> f32 {
    let font = body_size * 0.72;
    font * theme::CODE_LABEL_LINE_HEIGHT
        + theme::CODE_LABEL_PAD_Y * 2.
        + theme::CODE_LABEL_BORDER * 2.
}

fn code_lang_chip(label: &str, context: &PreviewContext<'_>) -> gpui::Div {
    let (label_fill, label_text) = code_label_colors(context.theme);
    let height = code_label_block_height(context.theme.preview_font_size);
    div()
        .absolute()
        .top(px(-height / 2.))
        .left(px(theme::CODE_LABEL_LEFT))
        .h(px(height))
        .debug_selector(|| "code-chip".to_owned())
        .flex()
        .flex_row()
        .items_center()
        .px(px(theme::CODE_LABEL_PAD_X))
        .py(px(theme::CODE_LABEL_PAD_Y))
        .rounded(px(theme::CODE_LABEL_RADIUS))
        .border_1()
        .border_color(rgb(context.theme.border))
        .bg(rgb(label_fill))
        .font_family(context.theme.preview_font_family.clone())
        .text_size(px(context.theme.code_label_size()))
        .line_height(relative(theme::CODE_LABEL_LINE_HEIGHT))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(label_text))
        .child(tracked_label(label))
}

/// CSS `letter-spacing: 0.5px` and `text-transform: uppercase`.
fn tracked_label(label: &str) -> gpui::Div {
    let shown = label.to_uppercase();
    let mut row = div()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .gap(px(theme::CODE_LABEL_TRACKING))
        .children(shown.chars().map(|ch| {
            let piece = if ch == ' ' {
                "\u{00a0}".to_owned()
            } else {
                ch.to_string()
            };
            div().child(piece)
        }));
    if label.eq_ignore_ascii_case("plain text") {
        row = row.debug_selector(|| "code-chip-plain".to_owned());
    }
    row
}

/// Empty fences and the plain-text aliases use the original display name.
fn code_block_label(language: Option<&str>) -> String {
    match language
        .map(str::trim)
        .filter(|language| !language.is_empty())
    {
        Some(language) => language_display_name(language),
        None => "Plain Text".to_owned(),
    }
}

/// Original `.code-lang-label`: light `#e7edf3` / dark `#21262d`.
fn code_label_colors(theme: &theme::Theme) -> (u32, u32) {
    if theme.is_dark {
        (0x21262d, 0x8b949e)
    } else {
        (0xe7edf3, 0x57606a)
    }
}

fn code_copy_button(
    text: &str,
    group: String,
    context: &PreviewContext<'_>,
) -> gpui::Stateful<gpui::Div> {
    let copy_text = text.to_owned();
    let accent = context.theme.accent;
    let border = context.theme.border;
    let fill = context.theme.surface_subtle;
    let ink = context.theme.subtle_text;
    // The glyph paints its own color. The button's text color does not reach it,
    // so the icon listens to this group and turns white with the accent fill.
    let button_group = format!("code-copy-btn-{}", context.block_index);
    div()
        .id(("code-copy", context.block_index))
        .group(button_group.clone())
        .absolute()
        .top(px(theme::CODE_COPY_INSET))
        .right(px(theme::CODE_COPY_INSET))
        .w(px(theme::CODE_COPY_SIZE))
        .h(px(theme::CODE_COPY_SIZE))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme::CODE_LABEL_RADIUS))
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(fill))
        .text_color(rgb(ink))
        .opacity(0.)
        .cursor_pointer()
        .debug_selector(|| "code-copy".to_owned())
        .group_hover(group, |style| style.opacity(1.))
        .hover(move |style| {
            style
                .opacity(1.)
                .bg(rgb(accent))
                .border_color(rgb(accent))
                .text_color(rgb(0xffffff))
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(copy_text.clone()));
        })
        .child(code_copy_icon(button_group, ink))
}

/// 15px copy glyph. Idle ink matches `.copy-btn`; hover of the button is white,
/// the same `color: #fff` as the export stylesheet.
fn code_copy_icon(group: String, ink: u32) -> gpui::Svg {
    svg()
        .path(Icon::Copy.path())
        .size(px(theme::CODE_COPY_ICON))
        .flex_shrink_0()
        .text_color(rgb(ink))
        .group_hover(group, |style| style.text_color(rgb(0xffffff)))
        .debug_selector(|| "code-copy-icon".to_owned())
}

/// Border-box width: longest line plus the code padding and border, at least
/// 140px. The label and the copy button are out of flow.
fn code_block_width(text: &str, context: &PreviewContext<'_>, window: &Window) -> f32 {
    let code_face = preview_face(
        context.theme.code_font_family.clone(),
        theme::preview_body_weight(),
        false,
    );
    let text_width = text
        .split('\n')
        .map(|line| line_width(line, context.theme.code_font_size(), &code_face, window))
        .fold(0.0_f32, f32::max);
    let chrome = theme::CODE_PADDING_X * 2. + theme::CODE_LABEL_BORDER * 2.;
    (text_width + chrome).max(theme::CODE_MIN_WIDTH)
}

/// One horizontal row per source line. A box-drawing line is not a paragraph,
/// so a space in the middle must not start another row.
fn nowrap_source_lines(
    spans: &[HighlightSpan],
    text_width: f32,
    row_height: f32,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let text_width = text_width.max(1.);
    let row_height = row_height.max(1.);
    let mut column = div()
        .w(px(text_width))
        .min_w(px(text_width))
        .debug_selector(|| "box-drawing-content".to_owned());
    for line in split_highlight_lines(spans) {
        let mut row = div()
            .w(px(text_width))
            .min_w(px(text_width))
            .h(px(row_height))
            .min_h(px(row_height))
            .max_h(px(row_height))
            .whitespace_nowrap()
            .overflow_hidden();
        if line.iter().any(|span| !span.text.is_empty()) {
            row = row.child(highlighted_code(&line, context, false));
        }
        column = column.child(row);
    }
    column
}

/// Splits highlighted text on source newlines. A final newline does not add
/// a blank row; a blank line in the middle stays an empty row.
fn split_highlight_lines(spans: &[HighlightSpan]) -> Vec<Vec<HighlightSpan>> {
    let ended_with_break = spans
        .last()
        .is_some_and(|span| span.text.ends_with('\n') || span.text.ends_with("\r\n"));
    let mut lines = Vec::new();
    let mut current = Vec::new();
    for span in spans {
        let mut rest = span.text.as_str();
        while let Some(index) = rest.find('\n') {
            push_highlight_piece(&mut current, &rest[..index], span);
            lines.push(std::mem::take(&mut current));
            rest = &rest[index + 1..];
        }
        push_highlight_piece(&mut current, rest, span);
    }
    lines.push(current);
    if ended_with_break && lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    if lines.is_empty() {
        lines.push(Vec::new());
    }
    lines
}

fn push_highlight_piece(line: &mut Vec<HighlightSpan>, piece: &str, span: &HighlightSpan) {
    let piece = piece.strip_suffix('\r').unwrap_or(piece);
    if piece.is_empty() {
        return;
    }
    line.push(HighlightSpan {
        text: piece.to_owned(),
        color: span.color,
        bold: span.bold,
        italic: span.italic,
        underline: span.underline,
    });
}

/// Longest source line, plus a pixel so a subpixel shortfall cannot wrap the
/// last glyph. The runs paint the code face, so the width uses that face too.
fn unwrapped_text_width(text: &str, font_size: f32, face: &gpui::Font, window: &Window) -> f32 {
    text.split('\n')
        .map(|line| line_width(line, font_size, face, window))
        .fold(0.0_f32, f32::max)
        .ceil()
        + 1.
}

fn line_width(text: &str, font_size: f32, face: &gpui::Font, window: &Window) -> f32 {
    if text.is_empty() || font_size <= 0.0 {
        return 0.;
    }
    let run = gpui::TextRun {
        len: text.len(),
        font: face.clone(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            px(font_size),
            std::slice::from_ref(&run),
            None,
        )
        .width
        .as_f32()
}

/// View face. `weight` is the run's base; callers pass bold for headings and
/// semibold for table headers. Body text uses [`theme::preview_body_weight()`].
fn preview_face(family: impl Into<SharedString>, weight: FontWeight, italic: bool) -> gpui::Font {
    let mut face = font(family);
    face.weight = weight;
    if italic {
        face = face.italic();
    }
    face
}

/// One highlighted code span, PoitoMark2's `highlight::HighlightSpan` shape. Tetra does
/// not take syntect; spans come from Tetra's simple highlighter colored with
/// PoitoMark2's syntect themes (GitHub light / Coldark Dark), plus a function-name pass
/// so `main()` reads the way syntect paints it.
struct HighlightSpan {
    text: String,
    color: u32,
    bold: bool,
    italic: bool,
    underline: bool,
}

#[expect(
    clippy::too_many_lines,
    reason = "ported from PoitoMark2 render.rs; kept close to the original"
)]
fn highlight_spans(language: Option<&str>, text: &str, dark: bool) -> Vec<HighlightSpan> {
    let plain = if dark { 0xe6edf3 } else { 0x24292f };
    let ext =
        language
            .map(str::trim)
            .map(|language| match language.to_ascii_lowercase().as_str() {
                "rust" => "rs".to_owned(),
                "c#" | "csharp" => "cs".to_owned(),
                "c++" => "cpp".to_owned(),
                "javascript" => "js".to_owned(),
                "typescript" => "ts".to_owned(),
                "python" => "py".to_owned(),
                "shell" | "zsh" => "sh".to_owned(),
                "powershell" => "ps1".to_owned(),
                "ruby" => "rb".to_owned(),
                "kotlin" => "kt".to_owned(),
                other => other.to_owned(),
            });
    let Some(lang) = ext.as_deref().and_then(arke_core::highlight::lang_for) else {
        return vec![HighlightSpan {
            text: text.to_owned(),
            color: plain,
            bold: false,
            italic: false,
            underline: false,
        }];
    };
    let color = |token: arke_core::highlight::Token| -> u32 {
        use arke_core::highlight::Token;
        if dark {
            // Coldark Dark.
            match token {
                Token::Comment => 0x8b949e,
                Token::String => 0xa5d6a7,
                Token::Number => 0xf78c6c,
                Token::Keyword => 0xffab70,
            }
        } else {
            // GitHub light.
            match token {
                Token::Comment => 0x6a737d,
                Token::String => 0x032f62,
                Token::Number => 0x005cc5,
                Token::Keyword => 0xd73a49,
            }
        }
    };
    let function = if dark { 0xd2a8ff } else { 0x6f42c1 };
    let mut marks: Vec<(Range<usize>, u32)> = arke_core::highlight::highlight(text, lang)
        .into_iter()
        .map(|(range, token)| (range, color(token)))
        .collect();
    // Function names: an identifier directly before `(` that no token claimed.
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at].is_ascii_alphabetic() || bytes[at] == b'_' {
            let start = at;
            while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_') {
                at += 1;
            }
            let mut next = at;
            if next < bytes.len() && bytes[next] == b'!' {
                next += 1;
            }
            if next < bytes.len()
                && bytes[next] == b'('
                && !marks
                    .iter()
                    .any(|(range, _)| range.start < at && start < range.end)
            {
                marks.push((start..at, function));
            }
        } else {
            at += 1;
        }
    }
    marks.sort_by_key(|(range, _)| range.start);
    let mut spans = Vec::new();
    let mut cursor = 0;
    for (range, mark_color) in marks {
        if range.start < cursor || range.end > text.len() {
            continue;
        }
        if cursor < range.start {
            spans.push(HighlightSpan {
                text: text[cursor..range.start].to_owned(),
                color: plain,
                bold: false,
                italic: false,
                underline: false,
            });
        }
        spans.push(HighlightSpan {
            text: text[range.clone()].to_owned(),
            color: mark_color,
            bold: false,
            italic: false,
            underline: false,
        });
        cursor = range.end;
    }
    if cursor < text.len() {
        spans.push(HighlightSpan {
            text: text[cursor..].to_owned(),
            color: plain,
            bold: false,
            italic: false,
            underline: false,
        });
    }
    if spans.is_empty() {
        spans.push(HighlightSpan {
            text: String::new(),
            color: plain,
            bold: false,
            italic: false,
            underline: false,
        });
    }
    spans
}

fn highlighted_code(
    spans: &[HighlightSpan],
    context: &PreviewContext<'_>,
    wrap: bool,
) -> AnyElement {
    let _ = context.next_text_index();
    let text: String = spans.iter().map(|span| span.text.as_str()).collect();
    let mut runs = Vec::with_capacity(spans.len());
    for span in spans {
        let face = preview_face(
            context.theme.code_font_family.clone(),
            if span.bold {
                FontWeight::BOLD
            } else {
                theme::preview_body_weight()
            },
            span.italic,
        );
        runs.push(gpui::TextRun {
            len: span.text.len(),
            font: face,
            color: rgb(span.color).into(),
            background_color: None,
            underline: span.underline.then_some(gpui::UnderlineStyle {
                color: Some(rgb(span.color).into()),
                thickness: px(1.),
                wavy: false,
            }),
            strikethrough: None,
        });
    }
    // Selection: Tetra's piece model. The piece is registered with its flow hit map so
    // a press or drag maps back to a byte offset.
    let piece = context.select.piece(&SharedString::from(text.clone()));
    let selection = context.select.range_in(piece, &text);
    if let Some(range) = selection {
        runs = apply_selection_to_runs(runs, range, rgb(context.theme.selection_bg).into());
    }
    let hits = FlowHits::new(Vec::new());
    context
        .select
        .register_flow(piece, SharedString::from(text.clone()), Rc::clone(&hits));
    if wrap {
        let measured = Rc::new(RefCell::new(None));
        return InlineFlowElement {
            segments: vec![inline_flow::FlowSegment {
                start: 0,
                text,
                code: false,
                mark: false,
                runs,
            }],
            params: FlowParams {
                body_size: context.theme.code_font_size(),
                line_height_ratio: theme::CODE_LINE_HEIGHT,
                fill: rgb(context.theme.code_background).into(),
                border_color: rgb(context.theme.border).into(),
                mark_fill: rgb(context.theme.highlight_mark).into(),
            },
            hits,
            measured,
            overlay: FlowOverlay::default(),
        }
        .into_any_element();
    }
    let styled = StyledText::new(text).with_runs(runs);
    let id = ElementId::from(format!("preview-code-{}-{}", context.block_index, piece));
    div().id(id).child(styled).into_any_element()
}

fn apply_selection_to_runs(
    runs: Vec<gpui::TextRun>,
    range: Range<usize>,
    color: gpui::Hsla,
) -> Vec<gpui::TextRun> {
    let mut out = Vec::with_capacity(runs.len() + 2);
    let mut offset = 0usize;
    for run in runs {
        let start = offset;
        let end = offset + run.len;
        let from = range.start.max(start);
        let to = range.end.min(end);
        if from < to {
            if from > start {
                out.push(gpui::TextRun {
                    len: from - start,
                    ..run.clone()
                });
            }
            out.push(gpui::TextRun {
                len: to - from,
                background_color: Some(color),
                ..run.clone()
            });
            if to < end {
                out.push(gpui::TextRun {
                    len: end - to,
                    ..run
                });
            }
        } else {
            out.push(run);
        }
        offset = end;
    }
    out
}

/// The custom element that lays out and paints one inline flow (PoitoMark2's
/// `InlineFlowElement`, without the text registry: Tetra registers the flow's hit map
/// with its selection surface when the element is built).
struct InlineFlowElement {
    segments: Vec<inline_flow::FlowSegment>,
    params: FlowParams,
    hits: Rc<FlowHits>,
    measured: Rc<RefCell<Option<(Pixels, BuiltFlow)>>>,
    overlay: FlowOverlay,
}

impl InlineFlowElement {
    fn flow_for(&self, width: Pixels, window: &mut Window) -> BuiltFlow {
        let width = width.max(px(1.));
        {
            let slot = self.measured.borrow();
            if let Some((stored, flow)) = slot.as_ref()
                && (stored.as_f32() - width.as_f32()).abs() < 0.5
            {
                return flow.clone();
            }
        }
        let flow = inline_flow::layout_inline_flow(&self.segments, width, &self.params, window);
        *self.measured.borrow_mut() = Some((width, flow.clone()));
        flow
    }
}

impl Element for InlineFlowElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let measured = Rc::clone(&self.measured);
        let segments = self.segments.clone();
        let params = self.params.clone();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let layout = window.request_measured_layout(style, move |known, available, window, _cx| {
            let width = known
                .width
                .or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                })
                .unwrap_or(px(800.))
                .max(px(1.));
            let cached = {
                let slot = measured.borrow();
                slot.as_ref().and_then(|(stored, flow)| {
                    ((stored.as_f32() - width.as_f32()).abs() < 0.5).then(|| flow.clone())
                })
            };
            let flow = cached.unwrap_or_else(|| {
                let flow = inline_flow::layout_inline_flow(&segments, width, &params, window);
                *measured.borrow_mut() = Some((width, flow.clone()));
                flow
            });
            size(width, flow.height().max(px(1.)))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _state: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let flow = self.flow_for(bounds.size.width, window);
        inline_flow::paint_inline_flow(&flow, bounds.origin, &self.hits, &self.overlay, window, cx);
    }
}

fn render_image_block(
    alt: &str,
    dest: &str,
    max_width: Option<u32>,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let _ = context.next_text_index();
    let wrapper = div().w_full().mb(px(block_gap(context.theme)));
    // Tetra reads folder-local pictures only; a remote or missing one shows its
    // description, as PoitoMark2's missing-image fallback does.
    let Some(picture) = context.images.get(dest) else {
        return wrapper.child(missing_image_alt(alt, context.theme));
    };
    let ratio = picture.width as f32 / (picture.height as f32).max(1.);
    let cap = max_width.map_or(f32::INFINITY, |width| width as f32);
    let width = (picture.width as f32).min(cap);
    wrapper.child(
        image_frame(context).w(px(width)).max_w_full().child(
            img(Arc::clone(&picture.image))
                .id(("preview-image", context.block_index))
                .debug_selector(|| "preview-image".to_owned())
                .w_full()
                .max_w_full()
                .aspect_ratio(ratio)
                .rounded(px(8.)),
        ),
    )
}

/// Shadow box around a preview image. Width stays `auto` so the caller can
/// set a content width (`fit-content`) without the column stretching it.
fn image_frame(context: &PreviewContext<'_>) -> gpui::Div {
    let shadow = if context.theme.is_dark {
        rgba(0x00000066)
    } else {
        rgba(0x1f23281a)
    };
    let index = context.block_index;
    div()
        .debug_selector(move || format!("preview-image-box-{index}"))
        .self_start()
        .w_auto()
        .rounded(px(8.))
        .shadow(vec![
            BoxShadow::new(px(0.), px(2.), shadow.into()).blur_radius(px(12.)),
        ])
}

fn missing_image_alt(alt: &str, theme: &theme::Theme) -> gpui::Div {
    div()
        .px(px(8.))
        .py(px(4.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(theme.border))
        .font_family(theme.preview_font_family.clone())
        .font_weight(theme::preview_body_weight())
        .text_size(px(theme.preview_font_size))
        .line_height(relative(theme::BODY_LINE_HEIGHT))
        .text_color(rgb(theme.subtle_text))
        .child(alt.to_owned())
}

/// Horizontal cell padding from the original stylesheet (`padding: 6px 16px`).
const TABLE_CELL_PAD_X: f32 = 16.;

/// Border-box width of one column: the widest unwrapped line, the 16px
/// padding on each side, and the 1px rule on the right (the last column
/// omits that rule). Explicit `<br>` breaks are separate lines, so they do
/// not widen the column.
fn table_column_boxes(
    headers: &[InlineContent],
    rows: &[Vec<InlineContent>],
    context: &PreviewContext<'_>,
    window: &Window,
) -> Vec<f32> {
    let column_count = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    let mut text = vec![0.0_f32; column_count];
    let consider = |text: &mut [f32], index: usize, cell: &InlineContent, header: bool| {
        if let Some(slot) = text.get_mut(index) {
            *slot = slot.max(cell_text_width(cell, header, context, window));
        }
    };
    for (index, cell) in headers.iter().enumerate() {
        consider(&mut text, index, cell, true);
    }
    for row in rows {
        for (index, cell) in row.iter().enumerate() {
            consider(&mut text, index, cell, false);
        }
    }
    text.into_iter()
        .enumerate()
        .map(|(index, width)| {
            let border = if index + 1 == column_count { 0. } else { 1. };
            width.ceil() + TABLE_CELL_PAD_X * 2. + border
        })
        .collect()
}

/// Widest unwrapped line in a cell, measured with the same faces the preview
/// paints. A flat `0.6em` per character made full-width text wrap while the
/// column still had room.
fn cell_text_width(
    spans: &[InlineSpan],
    header: bool,
    context: &PreviewContext<'_>,
    window: &Window,
) -> f32 {
    let base_weight = if header {
        FontWeight::SEMIBOLD
    } else {
        theme::preview_body_weight()
    };
    let body_size = context.theme.preview_font_size;
    let mut line = 0.0_f32;
    let mut widest = 0.0_f32;
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        let code = span.style.code;
        let size = if code {
            body_size * inline_flow::INLINE_CODE_FONT_SCALE
        } else {
            body_size
        };
        let face = preview_face(
            if code {
                context.theme.code_font_family.clone()
            } else {
                context.theme.preview_font_family.clone()
            },
            if span.style.bold {
                FontWeight::BOLD
            } else {
                base_weight
            },
            span.style.italic,
        );
        for (index, part) in span.text.split('\n').enumerate() {
            if index > 0 {
                widest = widest.max(line);
                line = 0.;
            }
            if part.is_empty() {
                continue;
            }
            line += line_width(part, size, &face, window);
            if code {
                let chrome = inline_flow::inline_code_chrome(body_size);
                line += chrome.pad_x * 2. + chrome.border * 2.;
            } else if span.style.highlight {
                line += body_size * 0.25 * 2.;
            }
        }
    }
    widest.max(line)
}

const TABLE_RADIUS: f32 = 8.;
const TABLE_CORNER_CELL_RADIUS: f32 = 7.;
/// PoitoMark2's table edit chip sits half above the header; its wrapper keeps
/// this top padding. Tetra has no table editor, but the spacing stays so the
/// table lands where PoitoMark2 puts it.
const TABLE_EDIT_PAD_TOP: f32 = 14.;

fn table_header_container(accent: u32) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .w_full()
        .min_w(px(0.))
        .rounded_tl(px(TABLE_CORNER_CELL_RADIUS))
        .rounded_tr(px(TABLE_CORNER_CELL_RADIUS))
        .bg(rgb(accent))
}

fn render_table(
    headers: &[InlineContent],
    alignments: &[CellAlign],
    rows: &[Vec<InlineContent>],
    context: &PreviewContext<'_>,
    window: &Window,
) -> gpui::Div {
    let widths = table_column_boxes(headers, rows, context, window);
    // The frame's 1px border sits outside the cells. The anchor prefers the
    // content width and stops at the parent, which is the original
    // max-content / `.table-fill` switch.
    let table_width: f32 = widths.iter().sum::<f32>() + 2.;

    // The header paints its own rounded top corners. Relying on the outer
    // container's clip alone lets the accent background bleed past the border
    // arc on some GPUs. The outer surface fills the 1px ring between the 7px
    // cell radius and the 8px table radius.
    let header_row = table_header_container(context.theme.accent).children(
        headers.iter().enumerate().map(|(index, cell)| {
            table_cell(
                cell,
                context,
                TableCellLayout {
                    header: true,
                    width: widths.get(index).copied().unwrap_or(TABLE_CELL_PAD_X * 2.),
                    align: alignments.get(index).copied().unwrap_or(CellAlign::Left),
                    row: None,
                    column: index,
                    last_column: index + 1 == headers.len(),
                    last_row: rows.is_empty(),
                },
            )
        }),
    );

    let last_row = rows.len().saturating_sub(1);
    let body_rows = rows.iter().enumerate().map(|(row_index, row)| {
        div()
            .flex()
            .flex_row()
            .w_full()
            .min_w(px(0.))
            .when(row_index == last_row, |this| {
                this.rounded_bl(px(TABLE_CORNER_CELL_RADIUS))
                    .rounded_br(px(TABLE_CORNER_CELL_RADIUS))
            })
            .bg(if row_index % 2 == 1 {
                rgb(context.theme.surface_subtle)
            } else {
                rgb(context.theme.surface)
            })
            .children(row.iter().enumerate().map(|(column, cell)| {
                table_cell(
                    cell,
                    context,
                    TableCellLayout {
                        header: false,
                        width: widths.get(column).copied().unwrap_or(TABLE_CELL_PAD_X * 2.),
                        align: alignments.get(column).copied().unwrap_or(CellAlign::Left),
                        row: Some(row_index),
                        column,
                        last_column: column + 1 == row.len(),
                        last_row: row_index == last_row,
                    },
                )
            }))
    });

    let table = div()
        .w_full()
        .min_w(px(0.))
        .rounded(px(TABLE_RADIUS))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(context.theme.border))
        .bg(rgb(context.theme.surface))
        .debug_selector(|| "table-frame".to_owned())
        .child(header_row)
        .children(body_rows);
    let scroller = div()
        .id(("table-scroll", context.block_index))
        .w_full()
        .min_w(px(0.))
        .overflow_x_scroll()
        .child(table);
    let anchor = div()
        .relative()
        .w(px(table_width))
        .max_w_full()
        .min_w(px(0.))
        .pt(px(TABLE_EDIT_PAD_TOP))
        .debug_selector(|| "table-edit-anchor".to_owned())
        .child(scroller);
    div().w_full().mb(px(TABLE_MARGIN_BOTTOM)).child(anchor)
}

struct TableCellLayout {
    header: bool,
    width: f32,
    align: CellAlign,
    row: Option<usize>,
    column: usize,
    last_column: bool,
    last_row: bool,
}

fn table_cell(
    spans: &InlineContent,
    context: &PreviewContext<'_>,
    layout: TableCellLayout,
) -> gpui::Stateful<gpui::Div> {
    let TableCellLayout {
        header,
        width,
        align,
        row,
        column,
        last_column,
        last_row,
    } = layout;
    let base_color = if header { 0xffffff } else { context.theme.text };
    let cell_id = context
        .block_source
        .start
        .saturating_mul(1_000_000)
        .saturating_add(row.unwrap_or(999).saturating_mul(1000))
        .saturating_add(column);
    // Basis is the unwrapped content width. `flex_shrink` shares a short
    // parent in that same proportion, which is `.table-fill`. `min_w(0)` lets
    // a long token break instead of forcing the wrapper to scroll.
    let mut cell = div()
        .id(("table-cell", cell_id))
        .flex_grow(0.)
        .flex_shrink(1.)
        .flex_basis(px(width))
        .min_w(px(0.))
        .px(px(TABLE_CELL_PAD_X))
        .py(px(6.))
        .text_size(px(context.theme.preview_font_size))
        .text_color(rgb(base_color))
        .text_align(match align {
            CellAlign::Left => gpui::TextAlign::Left,
            CellAlign::Center => gpui::TextAlign::Center,
            CellAlign::Right => gpui::TextAlign::Right,
        });
    let grid: gpui::Hsla = if header {
        rgba(0xffffff55).into()
    } else {
        rgb(context.theme.border).into()
    };
    if !last_column {
        cell = cell.border_r_1().border_color(grid);
    }
    if !last_row {
        cell = cell.border_b_1().border_color(grid);
    }

    let cell_source = table_cell_source(context.source, context.block_source.clone(), row, column);
    let task = cell_source.as_ref().and_then(|cell_source| {
        task_marker_in(context.task_markers, cell_source.range.clone())
            .map(|(_, marker)| (marker, cell_source.clone()))
    });

    let mut cell_spans = spans.clone();
    let mut checkbox: Option<AnyElement> = None;
    if let Some((marker, cell_source)) = task
        && marker.range.start == cell_source.range.start
    {
        cell_spans = strip_leading_chars(&cell_spans, 3);
        let box_size = context.theme.preview_font_size * 1.375;
        let border = if header {
            0xffffff
        } else {
            context.theme.accent
        };
        let fill = if marker.checked { border } else { 0xffffff };
        let mark = if header {
            context.theme.accent
        } else {
            0xffffff
        };
        let visual = task_checkbox(marker.checked, box_size, border, fill, mark)
            .mt(px(context.theme.preview_font_size * 0.1))
            .mr(px(8.));
        checkbox = Some(visual.into_any_element());
    }

    let cell_context = cell_source
        .as_ref()
        .map(|cell_source| context.for_block(cell_source.range.clone()));
    let inner = inline_view(
        &cell_spans,
        base_color,
        if header {
            FontWeight::SEMIBOLD
        } else {
            theme::preview_body_weight()
        },
        context.theme.preview_font_size,
        theme::BODY_LINE_HEIGHT,
        cell_context.as_ref().unwrap_or(context),
    );
    if let Some(checkbox) = checkbox {
        cell = cell.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_start()
                .child(checkbox)
                .child(div().flex_1().min_w(px(0.)).child(inner)),
        );
    } else {
        cell = cell.child(inner);
    }
    cell
}

fn strip_leading_chars(spans: &[InlineSpan], count: usize) -> Vec<InlineSpan> {
    let mut remaining = count;
    let mut out = Vec::new();
    for span in spans {
        if remaining == 0 {
            out.push(span.clone());
            continue;
        }
        let chars = span.text.chars().count();
        if remaining >= chars {
            remaining -= chars;
            continue;
        }
        let byte = span
            .text
            .char_indices()
            .nth(remaining)
            .map_or(span.text.len(), |(index, _)| index);
        let mut span = span.clone();
        let tail = span.text.split_off(byte);
        span.text = tail;
        out.push(span);
        remaining = 0;
    }
    out
}

fn task_marker_in(markers: &[TaskMarker], range: Range<usize>) -> Option<(usize, TaskMarker)> {
    markers
        .iter()
        .cloned()
        .enumerate()
        .find(|(_, marker)| marker.range.start >= range.start && marker.range.start < range.end)
}

#[expect(
    clippy::too_many_lines,
    reason = "ported from PoitoMark2 render.rs; kept close to the original"
)]
fn inline_view(
    spans: &[InlineSpan],
    base_color: u32,
    base_weight: FontWeight,
    text_size: f32,
    line_height: f32,
    context: &PreviewContext<'_>,
) -> gpui::Div {
    let local_index = context.next_text_index();
    let text = InlineSpan::plain_text(spans);
    let container = div()
        .w_full()
        .min_w(px(0.))
        .text_size(px(text_size))
        .line_height(relative(line_height))
        .text_color(rgb(base_color));

    if text.is_empty() {
        return container;
    }

    let use_chips = spans
        .iter()
        .any(|span| span.style.code && !span.text.is_empty());
    let mut runs = Vec::new();
    let mut link_ranges = Vec::new();
    let mut links = Vec::new();
    let mut offset = 0usize;
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        let style = &span.style;
        let face = preview_face(
            if style.code {
                context.theme.code_font_family.clone()
            } else {
                context.theme.preview_font_family.clone()
            },
            if style.bold {
                FontWeight::BOLD
            } else {
                base_weight
            },
            style.italic,
        );
        let color = if style.code {
            context.theme.inline_code
        } else if style.link.is_some() {
            context.theme.link
        } else if style.bold {
            context.theme.bold
        } else if style.italic {
            context.theme.italic
        } else {
            base_color
        };
        let underline = None;
        let strikethrough = style.strikethrough.then_some(gpui::StrikethroughStyle {
            color: Some(rgb(color).into()),
            thickness: px(1.),
        });
        if let Some(destination) = &style.link {
            link_ranges.push(offset..offset + span.text.len());
            links.push((destination.clone(), style.wiki_link));
        }
        offset += span.text.len();
        runs.push(gpui::TextRun {
            len: span.text.len(),
            font: face,
            color: rgb(color).into(),
            background_color: if style.code && !use_chips {
                Some(rgb(context.theme.code_background).into())
            } else {
                None
            },
            underline,
            strikethrough,
        });
    }

    if let Some(find) = context.find
        && !find.query.is_empty()
    {
        apply_find_highlights(&text, &mut runs, find);
    }

    // Selection: Tetra's piece model, registered with the flow's hit map.
    let piece = context.select.piece(&SharedString::from(text.clone()));
    let selection = context.select.range_in(piece, &text);
    let link_hot = context.state.link_hot().and_then(|(block, local, range)| {
        (block == context.block_index && local == local_index).then_some(range)
    });

    let flow_links = link_ranges
        .iter()
        .zip(links.iter())
        .map(|(range, (destination, wiki))| FlowLink {
            range: range.clone(),
            destination: destination.clone(),
            wiki: *wiki,
        })
        .collect();
    let hits = FlowHits::new(flow_links);
    context
        .select
        .register_flow(piece, SharedString::from(text.clone()), Rc::clone(&hits));
    let hits_for_click = Rc::clone(&hits);
    let hits_for_hover = Rc::clone(&hits);
    let state = context.state.clone();
    let block_index = context.block_index;
    let flow_id = context
        .block_index
        .saturating_mul(1_000_003)
        .saturating_add(local_index);
    let measured = Rc::new(RefCell::new(None));
    container.child(
        div()
            .id(("inline-flow", flow_id))
            .w_full()
            .min_w(px(0.))
            .when(use_chips, |flow| {
                flow.debug_selector(|| "inline-code".to_owned())
            })
            .on_click(move |event, _window, cx| {
                if event.click_count() != 1 {
                    return;
                }
                let Some((destination, wiki)) = hits_for_click.link_at(event.position()) else {
                    return;
                };
                if open_link(&destination, wiki, cx) {
                    cx.stop_propagation();
                }
            })
            .on_mouse_move(move |event, window, _cx| {
                // Hovering a link underlines the whole link (PoitoMark2); the
                // underline is painted by the flow overlay on the next frame.
                let hot = hits_for_hover
                    .link_range_at(event.position)
                    .map(|range| (block_index, local_index, range));
                if state.set_link_hot(hot) {
                    window.refresh();
                }
            })
            .child(InlineFlowElement {
                segments: inline_flow::segments_for_spans(spans, &runs),
                params: FlowParams {
                    body_size: text_size,
                    line_height_ratio: line_height,
                    fill: rgb(context.theme.code_background).into(),
                    border_color: rgb(context.theme.border).into(),
                    mark_fill: rgb(context.theme.highlight_mark).into(),
                },
                hits,
                measured,
                overlay: FlowOverlay {
                    selection,
                    selection_color: rgb(context.theme.selection_bg).into(),
                    link: link_hot,
                    link_color: rgb(context.theme.link).into(),
                },
            }),
    )
}

/// Whether a link destination is safe to hand to the system opener: no
/// whitespace, control characters or quotes anywhere in it. A destination
/// can carry those (`<https://example.test/a b>`, an HTML `href`), and the
/// opener's command line would read them as argument breaks rather than as
/// part of one address.
fn link_destination_ok(destination: &str) -> bool {
    !destination
        .chars()
        .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '"')
}

/// Opens web and mail links in the default program; wiki links and relative
/// targets are left alone in Tetra. Whether the click was taken.
fn open_link(destination: &str, wiki: bool, cx: &mut App) -> bool {
    if wiki || !link_destination_ok(destination) {
        return false;
    }
    let lower = destination.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:")
    {
        crate::workspace::update_page::open_url(destination, cx);
        return true;
    }
    false
}

fn apply_find_highlights(text: &str, runs: &mut Vec<gpui::TextRun>, find: &FindState) {
    let matches = find_matches(text, &find.query, false);
    if matches.is_empty() {
        return;
    }
    // Document-order index of each match in this piece, for the current one.
    let base = find.seen.get();
    find.seen.set(base + matches.len());
    let current = find
        .current
        .checked_sub(base)
        .filter(|index| *index < matches.len());

    let mut highlighted = Vec::with_capacity(runs.len() + matches.len() * 2);
    let mut run_start = 0usize;
    for run in runs.drain(..) {
        let run_end = run_start + run.len;
        let mut boundaries = vec![run_start, run_end];
        for found in &matches {
            if found.start > run_start && found.start < run_end {
                boundaries.push(found.start);
            }
            if found.end > run_start && found.end < run_end {
                boundaries.push(found.end);
            }
        }
        boundaries.sort_unstable();
        boundaries.dedup();
        for boundary in boundaries.windows(2) {
            let (start, end) = (boundary[0], boundary[1]);
            if start == end {
                continue;
            }
            let mut segment = run.clone();
            segment.len = end - start;
            if let Some(index) = matches
                .iter()
                .position(|found| found.start <= start && found.end >= end)
            {
                segment.background_color = Some(if current == Some(index) {
                    rgba(0xff8c_00bf).into()
                } else {
                    rgba(0xffd5_0073).into()
                });
            }
            highlighted.push(segment);
        }
        run_start = run_end;
    }
    *runs = highlighted;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_destinations_with_breaks_or_quotes_are_refused() {
        for ok in [
            "https://example.test/a?b=c&d=e#frag",
            "http://example.test/%20encoded",
            "mailto:someone@example.test",
            "https://example.test/it's-fine",
        ] {
            assert!(link_destination_ok(ok), "{ok}");
        }
        for refused in [
            "https://example.test/a b",
            "https://example.test/a\tb",
            "https://example.test/a\nb",
            "https://example.test/a\rb",
            " https://example.test/",
            "https://example.test/\u{7f}",
            "https://example.test/\u{a0}",
            "\"https://example.test/\"",
            "https://example.test/\" -oProxyCommand=evil",
        ] {
            assert!(!link_destination_ok(refused), "{refused:?}");
        }
    }

    #[test]
    fn hr_sample_is_a_triangle() {
        assert_eq!(hr_sample(0.), 0.);
        assert_eq!(hr_sample(0.5), 1.);
        assert_eq!(hr_sample(1.), 0.);
    }

    #[test]
    fn code_label_defaults_to_plain_text() {
        assert_eq!(code_block_label(None), "Plain Text");
        assert_eq!(code_block_label(Some("rust")), "Rust");
    }

    #[test]
    fn highlight_paints_keyword_function_and_string() {
        let spans = highlight_spans(
            Some("rust"),
            "fn main() {\n    println!(\"Hello\");\n}\n",
            false,
        );
        let color_of = |text: &str| {
            spans
                .iter()
                .find(|span| span.text == text)
                .map(|span| span.color)
        };
        assert_eq!(color_of("fn"), Some(0xd73a49));
        assert_eq!(color_of("main"), Some(0x6f42c1));
        assert_eq!(color_of("\"Hello\""), Some(0x032f62));
    }
}

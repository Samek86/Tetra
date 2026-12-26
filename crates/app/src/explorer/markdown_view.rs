//! Markdown in PoitoMark2's view mode, ported from PoitoMark2 (the same author's Markdown
//! app, GPL-3.0-only; see THIRD_PARTY_NOTICES.md): the parser is
//! `arke_core::markdown` (PoitoMark2's `crates/markdown` core), the block renderer is
//! [`render`] (PoitoMark2's `render.rs`, read-only), inline text goes through
//! [`inline_flow`] (PoitoMark2's chip layout engine) and the metrics/palettes are
//! [`theme`] (PoitoMark2's `theme.rs` preview part). The one substitution is the font:
//! Tetra's Pretendard JP instead of PoitoMark2's bundled UDEV Gothic.
//!
//! The preview pane, Quick Look and Tetra's Markdown viewer window all draw through here,
//! so a document looks the same on every surface. Text can be selected and copied
//! (`preview/select.rs`); heading and callout folds and the hovered link live in
//! [`MdState`], one per surface.

#[expect(
    unreachable_pub,
    reason = "ported modules keep PoitoMark2's pub API for diffing"
)]
pub(crate) mod inline_flow;
#[expect(
    unreachable_pub,
    reason = "ported modules keep PoitoMark2's pub API for diffing"
)]
pub(crate) mod render;
#[expect(
    unreachable_pub,
    reason = "ported modules keep PoitoMark2's pub API for diffing"
)]
pub(crate) mod theme;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use arke_core::markdown::{BlockKind, Doc, InlineSpan};
use gpui::{AnyElement, App, BoxShadow, Window, div, prelude::*, px, rgba};

use super::preview::{MdImages, TextSelect};
use crate::theme as ui_theme;

/// Per-surface view state of a Markdown document: folded headings and callouts, and the
/// link under the pointer (underlined while hovered, as in PoitoMark2). Reset when the
/// document changes, keyed by a hash of its source.
#[derive(Clone, Default)]
pub(crate) struct MdState(Rc<RefCell<MdStateInner>>);

#[derive(Default)]
struct MdStateInner {
    doc_key: u64,
    collapsed_headings: HashSet<usize>,
    /// Callout fold overrides by block index; absent means the parser's initial state.
    callout_collapsed: HashMap<usize, bool>,
    /// `(block, local, byte range)` of the link under the pointer.
    link_hot: Option<(usize, usize, Range<usize>)>,
}

impl MdState {
    fn sync_doc(&self, doc: &Doc) {
        let key = doc_key(doc);
        let mut inner = self.0.borrow_mut();
        if inner.doc_key != key {
            *inner = MdStateInner {
                doc_key: key,
                ..Default::default()
            };
        }
    }

    pub(crate) fn heading_collapsed(&self, block: usize) -> bool {
        self.0.borrow().collapsed_headings.contains(&block)
    }

    pub(crate) fn toggle_heading(&self, block: usize) {
        let mut inner = self.0.borrow_mut();
        if !inner.collapsed_headings.remove(&block) {
            inner.collapsed_headings.insert(block);
        }
    }

    pub(crate) fn callout_collapsed(&self, block: usize, initial: bool) -> bool {
        self.0
            .borrow()
            .callout_collapsed
            .get(&block)
            .copied()
            .unwrap_or(initial)
    }

    pub(crate) fn toggle_callout(&self, block: usize, initial: bool) {
        let now = self.callout_collapsed(block, initial);
        self.0.borrow_mut().callout_collapsed.insert(block, !now);
    }

    pub(crate) fn link_hot(&self) -> Option<(usize, usize, Range<usize>)> {
        self.0.borrow().link_hot.clone()
    }

    /// Records the hovered link; whether it changed (the surface then repaints).
    pub(crate) fn set_link_hot(&self, hot: Option<(usize, usize, Range<usize>)>) -> bool {
        let mut inner = self.0.borrow_mut();
        if inner.link_hot == hot {
            return false;
        }
        inner.link_hot = hot;
        true
    }
}

fn doc_key(doc: &Doc) -> u64 {
    // FNV-1a over the source; only used to notice a document change.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in doc.source.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// PoitoMark2's preview theme for Tetra's current light/dark mode at `zoom`
/// (zoom scales the font only, as in PoitoMark2; fixed-pixel metrics stay).
pub(crate) fn preview_theme(zoom: f32) -> theme::Theme {
    let size = 16. * zoom;
    if ui_theme::is_dark() {
        theme::Theme::dark(size)
    } else {
        theme::Theme::light(size)
    }
}

/// The page surface behind a Markdown document (PoitoMark2's `surface`).
pub(crate) fn page_surface() -> gpui::Rgba {
    gpui::rgb(preview_theme(1.).surface)
}

/// One Markdown document at PoitoMark2's 16px body size.
pub(super) fn markdown(
    doc: &Doc,
    images: &MdImages,
    state: &MdState,
    select: &TextSelect,
    window: &Window,
    cx: &App,
) -> AnyElement {
    markdown_at(doc, images, state, select, 1., window, cx)
}

/// [`markdown`] with its font scaled by `zoom` (Quick Look's and the viewer's Ctrl+wheel).
pub(super) fn markdown_at(
    doc: &Doc,
    images: &MdImages,
    state: &MdState,
    select: &TextSelect,
    zoom: f32,
    window: &Window,
    cx: &App,
) -> AnyElement {
    markdown_find(doc, images, state, select, zoom, None, 0, window, cx)
}

/// [`markdown_at`] with find matches highlighted: `query` (already trimmed, non-empty)
/// paints every match, the `current`-th one stronger. Matches in code blocks are not
/// counted.
#[expect(
    clippy::too_many_arguments,
    reason = "the viewer's find state rides along with the document, images, view state and selection"
)]
pub(crate) fn markdown_find(
    doc: &Doc,
    images: &MdImages,
    state: &MdState,
    select: &TextSelect,
    zoom: f32,
    query: Option<&str>,
    current: usize,
    window: &Window,
    cx: &App,
) -> AnyElement {
    state.sync_doc(doc);
    let theme = preview_theme(zoom);
    let find = query.map(|query| render::FindState {
        query: query.to_owned(),
        current,
        seen: std::cell::Cell::new(0),
    });
    render::document(
        doc,
        images,
        state,
        select,
        &theme,
        find.as_ref(),
        window,
        cx,
    )
}

/// PoitoMark2's page column, as its `preview_full_width` setting draws it: full width is
/// left-aligned with 32px side padding and 24px on top; limited width is the centered
/// 840px card (32px top margin, 24px container padding, 36×32 card padding, radius 10,
/// light shadow). Either way the document's 200px end slack sits in the bottom padding.
/// Used by Quick Look and the viewer window; the narrow preview pane draws the document
/// full-width instead.
pub(crate) fn page_column(content: AnyElement, full_width: bool) -> AnyElement {
    let theme = preview_theme(1.);
    if full_width {
        return div()
            .w_full()
            .px(px(theme::PREVIEW_PADDING_X))
            .pt(px(theme::PREVIEW_PADDING_Y))
            .pb(px(theme::BODY_END_PAD))
            .bg(gpui::rgb(theme.surface))
            .child(content)
            .into_any_element();
    }
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(gpui::rgb(theme.surface))
        .child(
            div()
                .w(px(theme::PREVIEW_COLUMN_MAX))
                .max_w_full()
                .min_w(px(0.))
                .pt(px(theme::PREVIEW_CONTAINER_MARGIN_Y))
                .px(px(theme::PREVIEW_CONTAINER_PAD_X))
                .child(
                    div()
                        .px(px(theme::PREVIEW_CARD_PAD_X))
                        .pt(px(theme::PREVIEW_CARD_PAD_Y))
                        .pb(px(theme::PREVIEW_CARD_PAD_Y + theme::BODY_END_PAD))
                        .rounded(px(theme::PREVIEW_CARD_RADIUS))
                        .bg(gpui::rgb(theme.surface))
                        .shadow(vec![
                            BoxShadow::new(px(0.), px(2.), rgba(theme::PREVIEW_CARD_SHADOW).into())
                                .blur_radius(px(8.)),
                        ])
                        .child(content),
                ),
        )
        .into_any_element()
}

/// How many find matches [`markdown_find`] would paint for `query`.
pub(crate) fn count_matches(doc: &Doc, query: &str) -> usize {
    fn in_spans(spans: &[InlineSpan], query: &str) -> usize {
        arke_core::markdown::find_matches(&InlineSpan::plain_text(spans), query, false).len()
    }
    fn in_block(block: &arke_core::markdown::Block, query: &str) -> usize {
        match &block.kind {
            BlockKind::Heading { spans, .. }
            | BlockKind::Paragraph { spans }
            | BlockKind::ListItem { spans, .. }
            | BlockKind::TaskItem { spans, .. } => in_spans(spans, query),
            BlockKind::Quote { children } => {
                children.iter().map(|child| in_block(child, query)).sum()
            }
            BlockKind::Callout { title, body, .. } => {
                arke_core::markdown::find_matches(title, query, false).len() + in_spans(body, query)
            }
            BlockKind::Table { headers, rows, .. } => headers
                .iter()
                .chain(rows.iter().flatten())
                .map(|cell| in_spans(cell, query))
                .sum(),
            BlockKind::Code { .. }
            | BlockKind::Mermaid { .. }
            | BlockKind::Image { .. }
            | BlockKind::ThematicBreak => 0,
        }
    }
    let query = query.trim();
    if query.is_empty() {
        return 0;
    }
    doc.blocks.iter().map(|block| in_block(block, query)).sum()
}

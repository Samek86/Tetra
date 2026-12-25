//! Dual pane tools on each pane: the synchronized browsing and compare toggles next to the split
//! button, the badges a folder comparison puts on items, and the "N differ · Select" chip.
//!
//! The comparison itself is `arke_core::compare`, run by `Workspace` (it sees both panes); a pane
//! only shows the marks it was handed and drops them when it moves to another folder.

use std::collections::HashMap;
use std::sync::Arc;

use arke_core::compare::Mark;
use gpui::{ClickEvent, Context, div, prelude::*, svg};
use rust_i18n::t;

use super::toolbar::ToolbarStop as _;
use super::{Explorer, ExplorerEvent};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::theme::{self, UiFont as _};
use crate::workspace::TooltipBelowExt as _;

/// Marks for one pane, by item name.
pub(crate) type Marks = Arc<HashMap<Arc<str>, Mark>>;

impl Explorer {
    /// Shows (or clears) the marks of a folder comparison.
    pub(crate) fn set_compare(&mut self, marks: Option<Marks>, cx: &mut Context<Self>) {
        self.compare = marks;
        cx.notify();
    }

    /// Selects every item the comparison marked, cursor on the first one in list order.
    pub(crate) fn select_compared(&mut self, cx: &mut Context<Self>) {
        let (Some(marks), Some(view)) = (self.compare.clone(), self.view()) else {
            return;
        };
        let marked: Vec<(usize, Arc<str>)> = view
            .iter()
            .enumerate()
            .filter(|(_, e)| marks.contains_key(&e.name))
            .map(|(ix, e)| (ix, Arc::clone(&e.name)))
            .collect();
        let first = marked.first().cloned();
        self.selection
            .select_names(marked.into_iter().map(|(_, name)| name));
        if let Some((ix, name)) = first {
            self.selection.set_cursor_name(Some(name));
            self.cursor = Some(ix);
            self.scroll_to_index(ix, gpui::ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    /// Context bar chip while comparing: how many items differ here, and a button that selects
    /// them in both panes. `None` outside a comparison.
    pub(super) fn render_compare_chip(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.pane.comparing {
            return None;
        }
        let count = self.compare.as_ref().map_or(0, |m| m.len());
        let text = if self.compare.is_none() {
            t!("compare.working").into_owned()
        } else if count == 0 {
            t!("compare.same").into_owned()
        } else {
            tn!("compare.differ", count).into_owned()
        };
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(theme::s_4())
                .text_size(theme::fs_12())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::s_6())
                        .px(theme::s_6())
                        .h(theme::h_ctl_sm())
                        .text_color(theme::text_muted())
                        .child(
                            svg()
                                .path(Icon::Compare.path())
                                .size(theme::icon())
                                .flex_none()
                                .text_color(theme::diff_changed()),
                        )
                        .child(text),
                )
                .when(count > 0, |d| {
                    d.child(
                        div()
                            .id("compare-select")
                            .a11y_button(t!("compare.select_tip"))
                            .h(theme::h_ctl_sm())
                            .px(theme::s_8())
                            .flex()
                            .items_center()
                            .rounded(theme::r_8())
                            .cursor_pointer()
                            .text_color(theme::text())
                            .hover(|s| s.bg(theme::wash_strong()))
                            .child(t!("compare.select").into_owned())
                            .tooltip_below(t!("compare.select_tip").into_owned())
                            .toolbar_button(
                                "compare-select",
                                cx.listener(|_, _: &ClickEvent, _, cx| {
                                    cx.emit(ExplorerEvent::SelectDifferences);
                                }),
                            ),
                    )
                }),
        )
    }

    /// The comparison mark of an item, if any.
    pub(super) fn compare_mark(&self, name: &str) -> Option<Mark> {
        self.compare.as_ref()?.get(name).copied()
    }
}

/// The words of [`compare_badge`]'s label for `mark`.
pub(super) fn compare_label(mark: Mark) -> String {
    match mark {
        Mark::Unique => t!("compare.only_here"),
        Mark::Newer => t!("compare.newer"),
        Mark::Older => t!("compare.older"),
        Mark::Differs => t!("compare.differs"),
    }
    .into_owned()
}

/// The short label on a compared item: "Only here", "Newer", "Older" or "Differs", always text
/// (never color alone), tinted blue for one-sided items and amber for changed ones.
pub(super) fn compare_badge(mark: Option<Mark>) -> Option<impl IntoElement> {
    let mark = mark?;
    let (text, color) = (
        compare_label(mark),
        match mark {
            Mark::Unique => theme::diff_unique(),
            Mark::Newer | Mark::Older | Mark::Differs => theme::diff_changed(),
        },
    );
    Some(
        div()
            .flex_none()
            .px(theme::s_4())
            .rounded(theme::r_4())
            .bg(theme::diff_wash(color))
            .ui_font()
            .text_size(theme::fs_11())
            .font_weight(theme::FW_STRONG)
            .text_color(color)
            .child(text),
    )
}

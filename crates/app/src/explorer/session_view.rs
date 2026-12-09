//! What a pane of the last session keeps of itself: view, sort, the selected name and how far
//! the list was scrolled. Written by `workspace/session_save.rs` and put back when the folder
//! lists (`events.rs`).

use std::sync::Arc;

use arke_core::{SortKey, SortSpec};
use gpui::{Context, ScrollStrategy, point, px};

use super::{Explorer, IconSize, ViewMode};
use crate::settings::{PaneView, SortBy};

/// A scroll of less than this, in logical pixels, is the top of the list.
const SCROLL_TOP: f32 = 8.;

impl Explorer {
    /// How this pane differs from `defaults` (sort, view, icon size), plus a selection and a
    /// scroll position.
    pub(crate) fn session_pane(&self, defaults: (SortSpec, ViewMode, IconSize)) -> PaneView {
        let (def_sort, def_view, def_icons) = defaults;
        let mut saved = PaneView::default();
        if self.view_mode != def_view {
            saved.view = Some(self.view_mode);
        }
        if self.icons.size != def_icons {
            saved.icons = Some(self.icons.size);
        }
        let sort = self.sort;
        if sort.column != def_sort.column
            || sort.ascending != def_sort.ascending
            || sort.then != def_sort.then
        {
            saved.sort_by = Some(SortBy::from_column(sort.column));
            saved.descending = !sort.ascending;
            saved.then_by = sort
                .then
                .into_iter()
                .flatten()
                .map(|key| crate::settings::SortStep {
                    by: SortBy::from_column(key.column),
                    descending: !key.ascending,
                })
                .collect();
        }
        if let Some(name) = self.selection.cursor() {
            saved.selected = Some(name.to_string());
        } else if let Some(name) = self.selection.names().next() {
            saved.selected = Some(name.to_string());
        }
        let y = scroll_down(self);
        if y >= SCROLL_TOP {
            saved.scroll_y = Some(y.round());
            if self.view_mode == ViewMode::Details
                && let Some(entries) = self.view()
            {
                let row = f32::from(self.row_height()).max(1.);
                let ix = (y / row).floor().max(0.) as usize;
                if let Some(entry) = entries.get(ix.min(entries.len().saturating_sub(1))) {
                    saved.anchor = Some(entry.name.to_string());
                }
            }
        }
        saved
    }

    /// Scroll down the list, in logical pixels. Zero at the top.
    pub(crate) fn session_scroll(&self) -> f32 {
        scroll_down(self)
    }

    /// Shows a saved view and sort without recording them as the user's choice for the folder.
    pub(super) fn apply_session_chrome(&mut self, saved: &PaneView, cx: &mut Context<Self>) {
        if let Some(mode) = saved.view
            && self.view_mode != mode
        {
            self.set_view_mode(mode, cx);
        }
        if let Some(size) = saved.icons {
            self.set_icon_size(size);
        }
        if let Some(by) = saved.sort_by {
            let mut spec = SortSpec::by(by.column(), !saved.descending, self.sort.mixed)
                .with_always_first(self.sort.always_first);
            for (slot, step) in spec.then.iter_mut().zip(saved.then_by.iter()) {
                *slot = Some(SortKey {
                    column: step.by.column(),
                    ascending: !step.descending,
                });
            }
            if self.sort.column != spec.column
                || self.sort.ascending != spec.ascending
                || self.sort.then != spec.then
            {
                self.apply_sort(spec, cx);
            }
        }
    }

    /// The restored folder listed. Put its view back, and once the list is complete its selection
    /// and scroll too. A complete list is no longer waiting on a missing-folder fallback.
    pub(super) fn restored_listing(&mut self, complete: bool, cx: &mut Context<Self>) {
        if !(self.saved_view.is_some() || self.fallback_missing) {
            return;
        }
        if let Some(saved) = self.saved_view.clone() {
            self.apply_session_chrome(&saved, cx);
            if complete {
                self.apply_session_place(&saved);
                self.saved_view = None;
            }
        }
        if complete {
            self.fallback_missing = false;
            self.session_fallback
                .store(false, std::sync::atomic::Ordering::Release);
        }
    }

    /// Selects the saved item and puts the list back where it was. The folder is listed.
    pub(super) fn apply_session_place(&mut self, saved: &PaneView) {
        if let Some(name) = &saved.selected {
            self.selection.select_name(Arc::from(name.as_str()));
            self.scroll_to_cursor = None;
            if let Some(view) = self.view() {
                self.cursor = self.selection.cursor_index(&view, None);
            }
        }
        if let Some(anchor) = &saved.anchor
            && let Some(view) = self.view()
            && let Some(ix) = view.iter().position(|entry| entry.name.as_ref() == anchor)
        {
            self.scroll.scroll_to_item_strict(ix, ScrollStrategy::Top);
            return;
        }
        if let Some(y) = saved.scroll_y.filter(|y| *y >= SCROLL_TOP) {
            if self.view_mode == ViewMode::Details {
                let row = f32::from(self.row_height()).max(1.);
                let ix = (y / row).floor().max(0.) as usize;
                self.scroll.scroll_to_item_strict(ix, ScrollStrategy::Top);
            } else {
                let handle = self.scroll.0.borrow().base_handle.clone();
                handle.set_offset(point(px(0.), px(-y)));
            }
        }
    }
}

fn scroll_down(explorer: &Explorer) -> f32 {
    -f32::from(explorer.scroll.0.borrow().base_handle.offset().y)
}

//! The sidebar's dividers: the favorites column's right edge, dragged to resize it, to
//! collapse it to its column of icons and open it again (#772), or double-clicked back to its
//! default width, and the tab, folder tree and bookmarks tree columns' edges. Each drag moves
//! its column as the pointer moves.

use gpui::{Context, MouseDownEvent, MouseMoveEvent, Pixels, Window, div, prelude::*, px};

use super::Workspace;
use crate::settings::SettingsStore;
use crate::splitter::{DragEnd, Splitter};
use crate::theme;

impl Workspace {
    /// Saves the sidebar width the drag ended on (if one was under way).
    pub(crate) fn finish_sidebar_drag(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.dividers.sidebar) {
            log::debug!(target: "arke::splitter", "sidebar-edge: no drag under way");
            return;
        }
        let width = theme::sidebar_base();
        log::debug!(target: "arke::splitter", "sidebar-edge: drag ended, width {width} saved");
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.sidebar_width = width, cx));
        cx.notify();
    }

    /// Double-click on the sidebar edge: back to the default width.
    pub(crate) fn reset_sidebar_width(cx: &mut Context<Self>) {
        theme::set_sidebar_base(0.);
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.sidebar_width = 0., cx));
        cx.notify();
    }

    /// Drag handle on the sidebar's right edge: the full sidebar's, or the column of icons' it
    /// collapses to (#772), which is dragged open; not while the full sidebar is open over the
    /// column.
    pub(super) fn render_sidebar_edge(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        // Vertical tabs replace this column with the tab column, which has its own edge.
        if theme::tab_column_open() {
            return None;
        }
        let collapsed = theme::sidebar_collapsed();
        // The collapsed rail has no edge to drag (Tetra): it opens from its button.
        if collapsed {
            return None;
        }
        let at = if collapsed {
            theme::rail_w()
        } else {
            theme::sidebar_full_width()
        };
        let hit = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(theme::bookmarks_bar_left_width() + at - px(4.))
            .w(px(8.));
        let line = div().h_full().w(px(2.)).mx_auto();
        Some(
            Splitter::new("sidebar-edge", gpui::CursorStyle::ResizeColumn)
                .dragging(self.dividers.sidebar)
                .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.dividers.sidebar = true;
                    this.dividers.sidebar_from = theme::sidebar_base();
                    log::debug!(target: "arke::splitter", "sidebar-edge: dragging");
                    cx.notify();
                }))
                .on_double_click(cx.listener(|_, _: &MouseDownEvent, _, cx| {
                    Self::reset_sidebar_width(cx);
                }))
                .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                    this.drag_sidebar_edge(e.position.x, window, cx);
                }))
                .on_end(cx.listener(|this, _: &DragEnd, _, cx| this.finish_sidebar_drag(cx)))
                .render(hit, line)
                .into_any_element(),
        )
    }

    /// Saves the tab column width the drag ended on (if one was under way).
    pub(crate) fn finish_tab_column_drag(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.dividers.tab_column) {
            return;
        }
        let width = theme::tab_column_base();
        SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.tab_column_width = width, cx));
        cx.notify();
    }

    /// Double-click on the tab column's edge: back to the default width.
    pub(crate) fn reset_tab_column_width(cx: &mut Context<Self>) {
        theme::set_tab_column_base(0.);
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.tab_column_width = 0., cx));
        cx.notify();
    }

    /// Drag handle on the tab column's right edge. Hidden when the column is (horizontal tabs, or
    /// the sidebar collapsed), and while it is narrowed to its icons: the width it would drag is
    /// the one it expands back to.
    pub(super) fn render_tab_column_edge(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !theme::tab_column_open() || theme::tab_column_collapsed() {
            return None;
        }
        let left = theme::bookmarks_bar_left_width() + theme::tab_column_width() - theme::s_4();
        let hit = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(left)
            .w(theme::s_8());
        let line = div().h_full().w(px(2.)).mx_auto();
        Some(
            Splitter::new("tab-column-edge", gpui::CursorStyle::ResizeColumn)
                .dragging(self.dividers.tab_column)
                .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.dividers.tab_column = true;
                    cx.notify();
                }))
                .on_double_click(cx.listener(|_, _: &MouseDownEvent, _, cx| {
                    Self::reset_tab_column_width(cx);
                }))
                .on_drag(cx.listener(|_, e: &MouseMoveEvent, _, cx| {
                    let left = f32::from(theme::bookmarks_bar_left_width());
                    let base = (f32::from(e.position.x) - left) * 100. / theme::scale_pct() as f32;
                    if theme::set_tab_column_base(base) {
                        cx.notify();
                    }
                }))
                .on_end(cx.listener(|this, _: &DragEnd, _, cx| this.finish_tab_column_drag(cx)))
                .render(hit, line)
                .into_any_element(),
        )
    }

    /// Saves the folder tree column width the drag ended on (if one was under way).
    pub(crate) fn finish_folder_tree_drag(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.dividers.folder_tree) {
            return;
        }
        let width = theme::folder_tree_base();
        SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.folder_tree_width = width, cx));
        cx.notify();
    }

    /// Double-click on the folder tree column's edge: back to the default width.
    pub(crate) fn reset_folder_tree_width(cx: &mut Context<Self>) {
        theme::set_folder_tree_base(0.);
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.folder_tree_width = 0., cx));
        cx.notify();
    }

    /// Drag handle on the folder tree column's right edge. The column starts after the left
    /// column, so the pointer's x is measured from there.
    pub(super) fn render_folder_tree_edge(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if !theme::folder_tree_open() {
            return None;
        }
        let hit = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(theme::columns_width() - theme::s_4())
            .w(theme::s_8());
        let line = div().h_full().w(px(2.)).mx_auto();
        Some(
            Splitter::new("folder-tree-edge", gpui::CursorStyle::ResizeColumn)
                .dragging(self.dividers.folder_tree)
                .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.dividers.folder_tree = true;
                    cx.notify();
                }))
                .on_double_click(cx.listener(|_, _: &MouseDownEvent, _, cx| {
                    Self::reset_folder_tree_width(cx);
                }))
                .on_drag(cx.listener(|_, e: &MouseMoveEvent, _, cx| {
                    let left =
                        f32::from(theme::bookmarks_bar_left_width() + theme::left_column_width());
                    let base = (f32::from(e.position.x) - left) * 100. / theme::scale_pct() as f32;
                    if theme::set_folder_tree_base(base) {
                        cx.notify();
                    }
                }))
                .on_end(cx.listener(|this, _: &DragEnd, _, cx| this.finish_folder_tree_drag(cx)))
                .render(hit, line)
                .into_any_element(),
        )
    }
}
impl Workspace {
    /// Saves the bookmarks tree width the drag ended on (if one was under way).
    pub(crate) fn finish_bookmarks_bar_drag(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.dividers.bookmarks_bar) {
            return;
        }
        let width = theme::bookmarks_bar_base();
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.bookmarks_bar_width = width, cx);
        });
        cx.notify();
    }

    /// Double-click on the bookmarks tree's edge: back to the default width.
    pub(crate) fn reset_bookmarks_bar_width(cx: &mut Context<Self>) {
        theme::set_bookmarks_bar_base(0.);
        SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.bookmarks_bar_width = 0., cx));
        cx.notify();
    }

    /// Drag handle on the bookmarks tree's outer edge: its right edge on the left, its left
    /// edge on the right. It is over the columns, so it starts under the title row, as the
    /// tree does.
    pub(super) fn render_bookmarks_bar_edge(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let left = theme::bookmarks_bar_left_width();
        let right = theme::bookmarks_bar_right_width();
        if left <= px(0.) && right <= px(0.) {
            return None;
        }
        let width = theme::bookmarks_bar_width();
        // On the right, the file basket's right panel is outside this tree, so the
        // tree's edge is that panel's width in from the window's edge.
        let basket = self.basket_right_panel_width(cx);
        let hit = if left > px(0.) {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(width - theme::s_4())
                .w(theme::s_8())
        } else {
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(width + basket - theme::s_4())
                .w(theme::s_8())
        };
        let line = div().h_full().w(px(2.)).mx_auto();
        Some(
            Splitter::new("bookmarks-bar-edge", gpui::CursorStyle::ResizeColumn)
                .dragging(self.dividers.bookmarks_bar)
                .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.dividers.bookmarks_bar = true;
                    cx.notify();
                }))
                .on_double_click(cx.listener(|_, _: &MouseDownEvent, _, cx| {
                    Self::reset_bookmarks_bar_width(cx);
                }))
                .on_drag(cx.listener(move |_, e: &MouseMoveEvent, window, cx| {
                    let x = f32::from(e.position.x);
                    let base = if left > px(0.) {
                        x * 100. / theme::scale_pct() as f32
                    } else {
                        (f32::from(window.viewport_size().width) - x - f32::from(basket)) * 100.
                            / theme::scale_pct() as f32
                    };
                    if theme::set_bookmarks_bar_base(base) {
                        cx.notify();
                    }
                }))
                .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                    this.finish_bookmarks_bar_drag(cx);
                }))
                .render(hit, line)
                .into_any_element(),
        )
    }

    /// The sidebar's edge dragged to `x`: the sidebar takes that width, within its limits.
    /// Past halfway down to the column of icons it collapses to the column, keeping the width
    /// it had when the drag began; the column's edge dragged past the same point expands it
    /// again, as wide as the pointer is (#772). `x` is measured from the bookmarks tree's
    /// right edge when that tree is on the left.
    fn drag_sidebar_edge(&mut self, x: Pixels, window: &mut Window, cx: &mut Context<Self>) {
        let left = f32::from(theme::bookmarks_bar_left_width());
        let base = (f32::from(x) - left) * 100. / theme::scale_pct() as f32;
        let collapse = base < theme::SIDEBAR_COLLAPSE_BELOW;
        if collapse != theme::sidebar_collapsed() {
            log::debug!(
                target: "arke::splitter",
                "sidebar-edge: {} at {base}",
                if collapse { "collapses" } else { "expands" }
            );
            if collapse {
                theme::set_sidebar_base(self.dividers.sidebar_from);
            }
            self.collapse_sidebar(collapse, false, window, cx);
            if !collapse {
                // The setting just changed applies the saved width again: give it the
                // pointer's, which the drag's end saves anyway.
                theme::set_sidebar_base(base);
                let width = theme::sidebar_base();
                SettingsStore::global(cx).update(cx, |s, cx| {
                    s.update(|st| st.sidebar_width = width, cx);
                });
            }
        }
        if !collapse && theme::set_sidebar_base(base) {
            cx.notify();
        }
    }
}

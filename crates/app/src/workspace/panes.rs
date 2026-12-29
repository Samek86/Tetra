//! One to four panes: splitting a tab, merging two, the column-row layout, and drawing the area
//! under the title row with the dividers between the panes and their shared preview.

use std::path::{Path, PathBuf};
use std::time::Instant;

use gpui::{
    AnyElement, Context, DragMoveEvent, MouseDownEvent, MouseMoveEvent, Window, div, prelude::*, px,
};

use super::title_bar::ContentLayout;
use super::{DraggedTab, Workspace};
use crate::explorer::PaneInfo;
use crate::splitter::{DragEnd, Splitter};
use crate::theme;

/// Narrowest a pane may be dragged, in logical pixels before scaling.
fn pane_min_w() -> gpui::Pixels {
    crate::theme::scaled_px(160.)
}

/// Shortest a pane may be dragged.
fn pane_min_h() -> gpui::Pixels {
    crate::theme::scaled_px(120.)
}

/// A pane that came from a tab dragged into this one (`pane_drag::drop_tab_merge`): what that
/// tab had of its own, so closing the split gives it back (#1300). Tetra holds up to four
/// panes, so a tab can carry several of these.
pub(super) struct Merged {
    /// The dragged tab's id and its pane.
    pub(super) id: u64,
    pub(super) side: gpui::EntityId,
    pub(super) pinned: bool,
    pub(super) name: Option<String>,
    pub(super) color: Option<u32>,
    /// The split tab took its pin (and name) from the dragged tab.
    pub(super) carried: bool,
}

impl Merged {
    /// The split tab was pinned or unpinned since: that is the choice for the tab left after
    /// closing the split, and the dragged tab comes back without a pin.
    pub(super) fn repinned(&mut self) {
        // Tetra keeps a tab's name and color when its lock is cleared, so only the pin goes.
        self.pinned = false;
        self.carried = false;
    }
}

impl Workspace {
    /// Opens `path` in a new column to the right of the active pane. In a pinned (locked) tab that
    /// side isn't kept: it opens on the tab's own folder, so kept there it could never show another
    /// one (#1366).
    pub(crate) fn split(
        &mut self,
        tab_ix: usize,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let pane = self.tabs.get(tab_ix).map_or(0, |tab| tab.active_pane);
        self.split_from(tab_ix, pane, path, false, window, cx);
    }

    /// Opens `path` beside pane `pane`: a new column to its right, or a row under it when
    /// `below`. Nothing happens at four panes, four columns, or four rows in that column.
    pub(super) fn split_from(
        &mut self,
        tab_ix: usize,
        pane: usize,
        path: PathBuf,
        below: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        if pane >= tab.panes.len() {
            return;
        }
        let Some(plan) = (if below {
            super::grid::split_below
        } else {
            super::grid::split_right
        })(&tab.grid, pane) else {
            return;
        };
        let fresh = self.make_pane(path, None, Instant::now(), window, cx);
        if !below {
            self.split_cue.0 = Some(fresh.view.entity_id());
            self.split_cue.1.fire();
        }
        self.apply_rearrange(tab_ix, plan, Some(fresh));
        self.drop_pair_tools(tab_ix, cx);
        self.active = tab_ix;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Reorders the panes of tab `tab_ix` by `moved.perm` (`perm[new] = old`).
    pub(super) fn apply_perm(&mut self, tab_ix: usize, moved: super::grid::MoveDrop) {
        let Some(tab) = self.tabs.get_mut(tab_ix) else {
            return;
        };
        let mut old: Vec<Option<super::Pane>> = std::mem::take(&mut tab.panes)
            .into_iter()
            .map(Some)
            .collect();
        let mut panes = Vec::with_capacity(moved.perm.len());
        for old_ix in &moved.perm {
            if let Some(pane) = old.get_mut(*old_ix).and_then(Option::take) {
                panes.push(pane);
            }
        }
        tab.panes = panes;
        tab.grid = moved.grid;
        let last = tab.panes.len().saturating_sub(1);
        tab.active_pane = moved.focus.min(last);
    }

    /// Puts `plan` onto tab `tab_ix`. `fresh` fills the one new slot.
    pub(super) fn apply_rearrange(
        &mut self,
        tab_ix: usize,
        plan: super::grid::Rearrange,
        fresh: Option<super::Pane>,
    ) {
        let Some(tab) = self.tabs.get_mut(tab_ix) else {
            return;
        };
        let mut old: Vec<Option<super::Pane>> = std::mem::take(&mut tab.panes)
            .into_iter()
            .map(Some)
            .collect();
        let mut fresh = fresh;
        let mut panes = Vec::with_capacity(plan.slots.len());
        for slot in &plan.slots {
            let pane = match slot {
                Some(old_ix) => old.get_mut(*old_ix).and_then(Option::take),
                None => fresh.take(),
            };
            if let Some(pane) = pane {
                panes.push(pane);
            }
        }
        tab.panes = panes;
        tab.grid = plan.grid;
        let last = tab.panes.len().saturating_sub(1);
        tab.active_pane = plan.focus.min(last);
    }

    /// Sync and compare belong to a tab of exactly two panes.
    pub(super) fn drop_pair_tools(&mut self, tab_ix: usize, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get_mut(tab_ix) else {
            return;
        };
        if tab.is_pair() {
            return;
        }
        tab.synced = false;
        if tab.compare.take().is_some() {
            for pane in &tab.panes {
                pane.view
                    .update(cx, |explorer, cx| explorer.set_compare(None, cx));
            }
        }
    }

    /// Closes every pane but `keep`. Each closed folder comes back with Ctrl+Shift+T as its own
    /// tab. Splitting and closing over and over doesn't pile up tabs (#796). Panes that came
    /// from tabs dragged in come apart into those tabs instead (#1300).
    pub(super) fn unsplit(
        &mut self,
        tab_ix: usize,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        if tab.panes.len() <= 1 {
            return;
        }
        if !tab.merged.is_empty() {
            self.take_apart(tab_ix, keep, window, cx);
            return;
        }
        let mut keep = keep.min(tab.panes.len() - 1);
        let mut side = self.tabs[tab_ix].panes.len();
        while side > 0 {
            side -= 1;
            if side == keep {
                continue;
            }
            self.close_pane(tab_ix, side, window, cx);
            if side < keep {
                keep -= 1;
            }
        }
    }

    /// Takes tab `tab_ix` apart: every pane that came from a dragged tab is that tab once
    /// more, right after this one, with its id, pin, name and color. Pane `keep` is the one
    /// shown after; the tab's own other panes close as in [`Self::unsplit`], unless `keep`
    /// itself came from a dragged tab, in which case they stay together as this tab.
    fn take_apart(
        &mut self,
        tab_ix: usize,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = &self.tabs[tab_ix];
        let keep = keep.min(tab.panes.len() - 1);
        let shown = tab.panes[keep].view.entity_id();
        let merged_sides: Vec<gpui::EntityId> = tab.merged.iter().map(|m| m.side).collect();
        if !merged_sides.contains(&shown) {
            // Close this tab's own panes but `keep`; dragged-in panes become tabs below.
            while let Some(side) = self.tabs[tab_ix].panes.iter().position(|pane| {
                let id = pane.view.entity_id();
                id != shown && !merged_sides.contains(&id)
            }) {
                self.close_pane(tab_ix, side, window, cx);
            }
        }
        let merged = std::mem::take(&mut self.tabs[tab_ix].merged);
        let mut back_tabs = Vec::new();
        for record in merged {
            let tab = &mut self.tabs[tab_ix];
            let Some(side) = tab
                .panes
                .iter()
                .position(|pane| pane.view.entity_id() == record.side)
            else {
                continue;
            };
            if tab.panes.len() <= 1 {
                // Nothing else is left in this tab: it is the dragged tab again.
                tab.id = record.id;
                tab.pinned = record.pinned;
                tab.name = record.name;
                tab.color = record.color;
                continue;
            }
            let Some(plan) = super::grid::close_pane(&tab.grid, side) else {
                continue;
            };
            let pane = tab.panes.remove(side);
            tab.grid = plan.grid;
            tab.active_pane = tab.active_pane.min(tab.panes.len() - 1);
            if record.carried {
                tab.pinned = false;
                tab.name = None;
            }
            let mut back = super::Tab::new(pane);
            back.id = record.id;
            back.pinned = record.pinned;
            back.name = record.name;
            back.color = record.color;
            back_tabs.push(back);
        }
        let tab = &mut self.tabs[tab_ix];
        tab.synced = false;
        if tab.compare.take().is_some() {
            for pane in &tab.panes {
                pane.view.update(cx, |e, cx| e.set_compare(None, cx));
            }
            for back in &back_tabs {
                back.panes[0]
                    .view
                    .update(cx, |e, cx| e.set_compare(None, cx));
            }
        }
        // New tabs take their share again.
        self.release_tab_widths();
        for (offset, back) in back_tabs.into_iter().enumerate() {
            self.tabs.insert(tab_ix + 1 + offset, back);
        }
        self.keep_pins_first();
        self.active = self
            .tabs
            .iter()
            .position(|t| t.panes.iter().any(|p| p.view.entity_id() == shown))
            .unwrap_or(0);
        if let Some(tab) = self.tabs.get_mut(self.active)
            && let Some(pane) = tab.panes.iter().position(|p| p.view.entity_id() == shown)
        {
            tab.active_pane = pane;
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Before paint, gives each pane its layout info (split, active, the other side's folder).
    /// A pane showing Home has no folder to preview or to send items to (#1031).
    pub(super) fn sync_panes(&mut self, cx: &mut Context<Self>) {
        let tab = &self.tabs[self.active];
        let split = tab.is_split();
        let pair = tab.is_pair();
        let heights = tab.grid.heights.clone();
        let colr = tab.grid.colr.clone();
        // A pane showing Home (#1031) has no folder in sight to preview or to send items to.
        let home: Vec<bool> = tab
            .panes
            .iter()
            .map(|pane| self.home_of(pane.view.entity_id()).is_some())
            .collect();
        // One preview for the tab, at the right of the whole grid, following the active pane.
        // A pane in the column view previews in its own last column instead (#806). None while
        // the active pane shows Home: there is no folder to preview.
        let active = tab.view().read(cx);
        let active_is_home = home.get(tab.active_pane).copied().unwrap_or(false);
        let shared = if split
            && !active_is_home
            && active.display.preview_pane
            && !active.columns_active()
        {
            let mut mins = vec![px(0.); heights.len().max(1)];
            let mut wants = vec![px(0.); heights.len().max(1)];
            for (i, pane) in tab.panes.iter().enumerate() {
                let (column, _) = super::grid::slot(&heights, i);
                let view = pane.view.read(cx);
                if let Some(min) = mins.get_mut(column) {
                    *min = (*min).max(view.bare_list_width());
                }
                if let Some(want) = wants.get_mut(column) {
                    *want = (*want).max(view.comfy_list_width());
                }
            }
            crate::explorer::shared_preview(
                self.last_viewport_width,
                self.panes_width_hint(),
                &colr,
                &mins,
                &wants,
                crate::prefs::preview_width(),
            )
        } else {
            None
        };
        let reserve = shared.map_or(px(0.), crate::explorer::SharedPreview::reserve);
        // Home's pane has no folder, so it is not a copy target and not the other side of a sync
        // or a comparison.
        let paths: Vec<Option<PathBuf>> = tab
            .panes
            .iter()
            .enumerate()
            .map(|(i, pane)| {
                if home.get(i).copied().unwrap_or(false) {
                    None
                } else {
                    pane.view.read(cx).current_path().map(Path::to_path_buf)
                }
            })
            .collect();
        let last = tab.panes.len() - 1;
        let active_pane = tab.active_pane;
        for (i, pane) in tab.panes.iter().enumerate() {
            let (column, _) = super::grid::slot(&heights, i);
            // Peer, sync and compare only for a pair whose other pane is a folder (#1031).
            let peer_folder = pair && !home.get(1 - i).copied().unwrap_or(false);
            let info = PaneInfo {
                split,
                active: i == active_pane,
                peer: if peer_folder {
                    paths[1 - i].clone()
                } else {
                    None
                },
                synced: peer_folder && tab.synced,
                syncable: peer_folder,
                comparing: peer_folder && tab.compare.is_some(),
                pair_toggles: pair && i == last,
                is_pair: pair,
                number: i + 1,
                pinned: tab.pinned,
                can_split: last + 1 < super::grid::MAX_PANES,
                bar_slot: match i.cmp(&active_pane) {
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Less => (i + 1) as u8,
                    std::cmp::Ordering::Greater => i as u8,
                },
                share: colr.get(column).copied().unwrap_or(1.),
                reserve,
                trailing: false,
                preview_host: shared.filter(|_| i == active_pane),
            };
            pane.view.update(cx, |e, cx| e.set_pane_info(info, cx));
        }
        self.shared_preview = shared;
        self.note_panes_drawn(cx);
    }

    /// The preview beside `views`, the two panes of a split sharing the width equally, following
    /// the side `in_use`: one preview for the tab, at its right end. A side in the column view
    /// previews in its own last column instead, so none is drawn then (#806). Nor beside Home.
    pub(super) fn preview_beside(
        &self,
        views: [&gpui::Entity<crate::explorer::Explorer>; 2],
        in_use: usize,
        cx: &gpui::App,
    ) -> Option<crate::explorer::SharedPreview> {
        let host = views[in_use];
        let followed = host.read(cx);
        if !followed.display.preview_pane
            || followed.columns_active()
            || self.home_of(host.entity_id()).is_some()
        {
            return None;
        }
        crate::explorer::shared_preview(
            self.last_viewport_width,
            self.panes_width_hint(),
            &[0.5, 0.5],
            &views.map(|view| view.read(cx).bare_list_width()),
            &views.map(|view| view.read(cx).comfy_list_width()),
            crate::prefs::preview_width(),
        )
    }

    /// The room the shared preview takes at the right end of the panes, its gap included.
    pub(super) fn preview_reserve(&self) -> gpui::Pixels {
        self.shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve)
    }

    /// Tells the panes that came to the front since the last frame, and the ones now behind
    /// another tab, so what those keep up to date waits until they are back.
    fn note_panes_drawn(&mut self, cx: &mut Context<Self>) {
        let panes = &self.tabs[self.active].panes;
        let same = panes.len() == self.panes_drawn.len()
            && panes
                .iter()
                .zip(&self.panes_drawn)
                .all(|(pane, drawn)| pane.view.entity_id() == drawn.entity_id());
        if same {
            return;
        }
        let now: Vec<_> = panes.iter().map(|pane| pane.view.clone()).collect();
        let before = std::mem::replace(
            &mut self.panes_drawn,
            now.iter().map(gpui::Entity::downgrade).collect(),
        );
        for view in before.iter().filter_map(gpui::WeakEntity::upgrade) {
            if !now.contains(&view) && self.locate(&view).is_some() {
                view.update(cx, |explorer, cx| explorer.set_tab_behind(true, cx));
            }
        }
        for view in now {
            view.update(cx, |explorer, cx| explorer.set_tab_behind(false, cx));
        }
    }

    /// A column divider moved. Only the two columns it stands between change, and only when
    /// both can still be at least [`pane_min_w`].
    fn drag_column(&mut self, boundary: usize, x: gpui::Pixels, cx: &mut Context<Self>) {
        let reserve = self
            .shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let width = (self.panes_width_hint() - reserve).max(px(1.));
        let Some(colr) = self.tabs[self.active].grid.colr.get(boundary).copied() else {
            return;
        };
        let Some(next) = self.tabs[self.active].grid.colr.get(boundary + 1).copied() else {
            return;
        };
        let before: f32 = self.tabs[self.active].grid.colr[..boundary].iter().sum();
        let pair_px = width * (colr + next);
        let min = pane_min_w();
        if pair_px < min * 2. {
            return;
        }
        let share = (x - theme::columns_width() - width * before) / pair_px;
        super::grid::set_pair_share(
            &mut self.tabs[self.active].grid.colr,
            boundary,
            share,
            min / pair_px,
        );
        cx.notify();
    }

    /// A row divider moved. Only the two rows it stands between change, and only when both can
    /// still be at least [`pane_min_h`].
    fn drag_row(
        &mut self,
        column: usize,
        upper: usize,
        y: gpui::Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some((here, next, before)) = (|| {
            let rows = self.tabs.get(self.active)?.grid.rowr.get(column)?;
            Some((
                *rows.get(upper)?,
                *rows.get(upper + 1)?,
                rows[..upper].iter().sum::<f32>(),
            ))
        })() else {
            return;
        };
        let height = (window.viewport_size().height - Self::top_rows_height(cx)).max(px(1.));
        let pair_px = height * (here + next);
        let min = pane_min_h();
        if pair_px < min * 2. {
            return;
        }
        let share = (y - Self::top_rows_height(cx) - height * before) / pair_px;
        super::grid::set_pair_share(
            &mut self.tabs[self.active].grid.rowr[column],
            upper,
            share,
            min / pair_px,
        );
        cx.notify();
    }

    /// The tab's panes, split at the title row: the active pane draws the content's title
    /// segment (toolbar, search box), with its own search box; it spans both panes of a split,
    /// so splitting doesn't move it. With the tabs in the title bar the segment has the tabs
    /// (`title_bar.rs`), and the search is in each pane's path box.
    /// A pane showing Home has Home's title segment while it is the active one (#1031).
    pub(super) fn render_panes(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> ContentLayout {
        let (title, caption) = if Self::tabs_in_title(cx) {
            self.render_title_tabs(window, cx)
        } else if let Some(title) = self.home_title_row(window, cx) {
            (title, self.separate_caption(true, window, cx))
        } else {
            let caption = self.separate_caption(false, window, cx);
            let gear = caption.is_none().then(|| self.settings_gear(cx));
            let view = self.active_view().clone();
            let layout = self.title_layout.clone();
            let row = view.update(cx, |e, cx| e.render_title_row(&layout, gear, window, cx));
            // Without the sidebar's column (`theme::sidebar_gone`), the segment starts with
            // an empty drag area, unless the left-hand bookmarks tree already starts the
            // title row.
            let title = if theme::sidebar_gone() && !Self::bookmarks_tree_left(cx) {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h_full()
                    .w_full()
                    .child(Self::window_lead(cx))
                    .child(div().flex_1().min_w_0().h_full().child(row))
                    .into_any_element()
            } else {
                row
            };
            (title, caption)
        };
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .when(Self::tabs_in_title(cx), |column| {
                column.child(self.render_command_row(window, cx))
            })
            .children(self.tab_strip_under_bar(window, cx))
            .when(Self::bookmarks_bar_shown(cx), |column| {
                column.child(self.render_bookmarks_bar(window, cx))
            })
            .child(self.render_pane_area(window, cx))
            .into_any_element();
        ContentLayout::new(title, caption, body)
    }

    fn render_pane_area(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let count = self.tabs[self.active].panes.len();
        {
            let mut slots = self.pane_slots.borrow_mut();
            if slots.len() > count {
                slots.truncate(count);
            }
        }
        let tab = &self.tabs[self.active];
        // While the layout editor is open a split tab shows every pane, the others faded
        // (`edit_layout.rs`): one pane bar is arranged for all of them, and each draws it.
        if !tab.is_split() {
            return div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(self.note_pane(0))
                .child(tab.view().clone())
                .into_any_element();
        }
        let heights = tab.grid.heights.clone();
        let colr = tab.grid.colr.clone();
        let rowr = tab.grid.rowr.clone();
        let views: Vec<_> = tab.panes.iter().map(|pane| pane.view.clone()).collect();
        let columns = self.pane_columns(window, &heights, &colr, &rowr, &views, cx);
        let gap = theme::paper_gap();
        let preview = self.shared_preview.and_then(|shared| {
            let host = self.tabs[self.active].view().clone();
            let drawn = host.update(cx, |explorer, cx| {
                explorer.render_shared_preview(window, cx)
            })?;
            Some(
                div()
                    .h_full()
                    .w(shared.reserve())
                    .flex_none()
                    .flex()
                    .justify_end()
                    .pr(gap)
                    .pb(gap)
                    .child(div().w(shared.width).h_full().child(drawn)),
            )
        });
        div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .children(columns)
            .children(preview)
            .into_any_element()
    }

    /// One column of panes for each entry of `heights`, with a divider between columns.
    /// A pane showing Home draws that page in its cell; the others keep their folders (#1031).
    fn pane_columns(
        &self,
        window: &mut Window,
        heights: &[usize],
        colr: &[f32],
        rowr: &[Vec<f32>],
        views: &[gpui::Entity<crate::explorer::Explorer>],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut slot = 0;
        let mut columns: Vec<AnyElement> = Vec::new();
        for (column, &rows) in heights.iter().enumerate() {
            if column > 0 {
                columns.push(self.column_splitter(column - 1, cx));
            }
            let mut cells: Vec<AnyElement> = Vec::new();
            for row in 0..rows {
                if row > 0 {
                    cells.push(self.row_splitter(column, row - 1, cx));
                }
                let share = rowr
                    .get(column)
                    .and_then(|shares| shares.get(row))
                    .copied()
                    .unwrap_or(1.);
                let pane_ix = slot;
                let inner = views.get(pane_ix).cloned().map(|view| {
                    let shown = self
                        .render_home_side(pane_ix, window, cx)
                        .unwrap_or_else(|| view.clone().into_any_element());
                    if self.split_cue.0 == Some(view.entity_id()) {
                        self.split_cue
                            .1
                            .slide(
                                div().size_full().child(shown),
                                window,
                                crate::motion::ease_out,
                                crate::motion::SLIDE_LG,
                                0.,
                            )
                            .into_any_element()
                    } else {
                        shown
                    }
                });
                cells.push(
                    div()
                        .relative()
                        .min_h_0()
                        .min_w_0()
                        .flex_grow(share)
                        .flex_basis(px(0.))
                        .child(self.note_pane(pane_ix))
                        .children(inner)
                        .into_any_element(),
                );
                slot += 1;
            }
            let grow = colr.get(column).copied().unwrap_or(1.);
            columns.push(
                div()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .flex_grow(grow)
                    .flex_basis(px(0.))
                    .children(cells)
                    .into_any_element(),
            );
        }
        columns
    }

    /// The divider between column `boundary` and the next one. The first one keeps the id the
    /// two-pane tests look up.
    fn column_splitter(&self, boundary: usize, cx: &mut Context<Self>) -> AnyElement {
        let gap = theme::paper_gap();
        let hit = div()
            .absolute()
            .top_0()
            .bottom(gap)
            .left(-gap / 2. - theme::s_6())
            .w(theme::s_12())
            .flex()
            .items_center()
            .justify_center();
        let pill = div()
            .w(crate::theme::scaled_px(3.))
            .h(theme::s_32() + theme::s_8())
            .rounded(theme::R_FULL)
            .bg(theme::line_strong());
        let id: gpui::ElementId = if boundary == 0 {
            "pane-gutter".into()
        } else {
            ("pane-col", boundary).into()
        };
        let handle = Splitter::new(id, gpui::CursorStyle::ResizeColumn)
            .round(true)
            .dragging(self.pane_drag_at == Some((false, boundary, 0)))
            .on_start(cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                this.dividers.panes = true;
                this.pane_drag_at = Some((false, boundary, 0));
                cx.notify();
            }))
            .on_double_click(cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                super::grid::equalize_columns(&mut this.tabs[this.active].grid, boundary);
                cx.notify();
            }))
            .on_drag(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                this.drag_column(boundary, e.position.x, cx);
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                this.pane_drag_at = None;
                if std::mem::take(&mut this.dividers.panes) {
                    cx.notify();
                }
            }))
            .render(hit, pill);
        div()
            .relative()
            .w(px(0.))
            .h_full()
            .child(handle)
            .into_any_element()
    }

    /// The divider between row `upper` and the next one in `column`.
    fn row_splitter(&self, column: usize, upper: usize, cx: &mut Context<Self>) -> AnyElement {
        let gap = theme::paper_gap();
        let hit = div()
            .absolute()
            .left_0()
            .right_0()
            .top(-gap / 2. - theme::s_6())
            .h(theme::s_12())
            .flex()
            .items_center()
            .justify_center();
        let pill = div()
            .h(crate::theme::scaled_px(3.))
            .w(theme::s_32() + theme::s_8())
            .rounded(theme::R_FULL)
            .bg(theme::line_strong());
        let handle = Splitter::new(
            ("pane-row", column * 4 + upper),
            gpui::CursorStyle::ResizeRow,
        )
        .round(true)
        .dragging(self.pane_drag_at == Some((true, column, upper)))
        .on_start(cx.listener(move |this, _: &MouseDownEvent, _, cx| {
            this.dividers.pane_rows = true;
            this.pane_drag_at = Some((true, column, upper));
            cx.notify();
        }))
        .on_double_click(cx.listener(move |this, _: &MouseDownEvent, _, cx| {
            super::grid::equalize_rows(&mut this.tabs[this.active].grid, column, upper);
            cx.notify();
        }))
        .on_drag(cx.listener(move |this, e: &MouseMoveEvent, window, cx| {
            this.drag_row(column, upper, e.position.y, window, cx);
        }))
        .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
            this.pane_drag_at = None;
            if std::mem::take(&mut this.dividers.pane_rows) {
                cx.notify();
            }
        }))
        .render(hit, pill);
        div()
            .relative()
            .h(px(0.))
            .w_full()
            .child(handle)
            .into_any_element()
    }

    /// While a single-pane tab is dragged over the content, an edge of a pane docks it there.
    /// The centre, a tab that already has several panes, and a full tab do not.
    pub(super) fn render_split_drop_zone(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let from = self.tab_drag.tab?;
        if from == self.active
            || self.tabs.get(from).is_none_or(|tab| tab.panes.len() != 1)
            || self.tabs[self.active].panes.len() >= super::grid::MAX_PANES
        {
            return None;
        }
        Some(
            div()
                .id("split-drop-zone")
                .debug_selector(|| "split-drop-zone".to_owned())
                .absolute()
                .top(Self::top_rows_height(cx))
                .bottom_0()
                .left(theme::columns_width())
                .right(theme::bookmarks_bar_right_width())
                .on_drag_move(cx.listener(
                    move |this, e: &DragMoveEvent<DraggedTab>, _: &mut Window, cx| {
                        this.move_tab_merge(from, e.event.position, cx);
                    },
                ))
                .on_drop(cx.listener(|this, _: &DraggedTab, window, cx| {
                    this.drop_tab_merge(window, cx);
                }))
                .children(self.tab_merge_tint(cx))
                .into_any_element(),
        )
    }

    /// Content area width (right of the sidebar), from the last painted viewport width.
    fn panes_width_hint(&self) -> gpui::Pixels {
        self.last_viewport_width - theme::columns_width() - theme::bookmarks_bar_right_width()
    }

    /// Tab `tab_ix` is already open on `paths[0]`. Opens the rest, up to four, and sets `grid`.
    pub(super) fn adopt_grid(
        &mut self,
        tab_ix: usize,
        paths: &[PathBuf],
        grid: super::grid::Grid,
        active: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        let have = tab.panes.len();
        let want = paths.len().clamp(1, super::grid::MAX_PANES);
        for path in paths.iter().take(want).skip(have) {
            let pane = self.make_pane(path.clone(), None, Instant::now(), window, cx);
            self.tabs[tab_ix].panes.push(pane);
        }
        let Some(tab) = self.tabs.get_mut(tab_ix) else {
            return;
        };
        if tab.panes.len() > want {
            tab.panes.truncate(want);
        }
        tab.grid = if grid.panes() == tab.panes.len() {
            grid
        } else {
            super::grid::from_saved(tab.panes.len(), tab.pair_ratio(), &[], &[], &[])
        };
        tab.active_pane = active.min(tab.panes.len().saturating_sub(1));
    }
}

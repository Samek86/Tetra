//! Tabs: opening, switching, closing and reopening them (Ctrl+Shift+T), pinning and reordering
//! them, and opening the folders clicked in the sidebar.

use std::path::{Path, PathBuf};
use std::time::Instant;

use arke_core::{History, NavKind, NavPage};
use gpui::{App, Context, Entity, Focusable, KeyDownEvent, Window};

use super::{CloseTab, NewTab, NewWindow, NextTab, PrevTab, ReopenClosedTab, Tab, Workspace, home};
use crate::explorer::Explorer;
use crate::settings::SettingsStore;

/// Closed tabs remembered for Ctrl+Shift+T.
const CLOSED_TABS_MAX: usize = 20;

/// What a pane takes with it when its tab comes back, reopened or in another window.
pub(super) struct KeptPane {
    pub(super) path: PathBuf,
    /// Where Back and Forward go from it.
    history: History,
    /// The page it was on, over `path`.
    page: Option<NavPage>,
}

impl KeptPane {
    /// `None` for a pane that shows no folder.
    pub(super) fn of(view: &Explorer) -> Option<Self> {
        Some(Self {
            path: view.display_path()?.to_path_buf(),
            history: view.history.clone(),
            page: view.page(),
        })
    }
}

/// A closed tab: its panes, its index, and which pane was active.
pub(super) struct ClosedTab {
    panes: Vec<KeptPane>,
    at: usize,
    active_pane: usize,
    grid: super::grid::Grid,
    pinned: bool,
    /// Soft row tint, restored with the tab.
    color: Option<u32>,
    /// The name a pinned tab was given.
    name: Option<String>,
    synced: bool,
    /// What each pane was searched for, which runs again when the tab comes back (#1174).
    searches: Vec<Option<crate::settings::SessionSearch>>,
    /// The page the tab showed, which it comes back showing (#660).
    page: Option<ClosedPage>,
    /// It was the tab shown.
    shown: bool,
}

/// A page a closed tab was showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClosedPage {
    Home,
    Settings,
    Recycle,
}

/// Where the item at `ix` ends up after moving an item from `from` to `to`.
const fn index_after_move(ix: usize, from: usize, to: usize) -> usize {
    if ix == from {
        to
    } else if from < ix && ix <= to {
        ix - 1
    } else if to <= ix && ix < from {
        ix + 1
    } else {
        ix
    }
}

impl Workspace {
    /// Inserts a new tab at `at`. Background tabs do not take focus.
    pub(crate) fn open_tab(
        &mut self,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert_tab(path, at, activate, window, cx);
    }

    /// "Open in new tab" and the like: with one tab per folder (a setting, on by default), a tab
    /// already showing `path` comes forward instead of a second one opening. Asked for in the
    /// background (middle click), that tab stays where it is: a run of middle clicks isn't
    /// interrupted. Duplicate tab and New tab here always open one ([`Self::open_tab`]).
    pub(crate) fn open_folder_tab(
        &mut self,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::one_tab_per_folder(cx)
            && let Some((tab, pane)) = self.tab_showing(&path, cx)
        {
            if activate {
                self.activate_pane(tab, pane, window, cx);
            } else {
                // In the background nothing would seem to happen: the tab on it flashes.
                self.flash_tab(tab, cx);
            }
            return;
        }
        self.open_tab(path, at, activate, window, cx);
    }

    /// Opens `path` in a new tab from the content of tab `opener`: it goes right after that tab,
    /// and later ones opened in the background from it go after the earlier ones, in the order
    /// they were opened. Anything not opened from a tab's content goes at the end instead.
    pub(crate) fn open_child_tab(
        &mut self,
        opener: usize,
        path: PathBuf,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(opener_id) = self.tabs.get(opener).map(|t| t.id) else {
            return;
        };
        let at = self.child_slot(opener, opener_id);
        let before = self.tabs.len();
        self.open_folder_tab(path, at, activate, window, cx);
        if self.tabs.len() > before {
            self.opener_run = if activate {
                None
            } else {
                self.tabs
                    .get(at.clamp(self.pinned_count(), self.tabs.len() - 1))
                    .map(|t| (opener_id, t.id))
            };
        }
    }

    /// Several selected folders opened in tabs from tab `opener` (no names to select then), or
    /// "Open file location in new tab" on search results there (#487, #695): each of
    /// `folders` opens in a tab after the opener (in the order given, a folder some tab already
    /// shows comes forward instead, as with any new tab), with its names selected. The first
    /// folder's tab ends up in front. The folder the results were searched in (`source` shows it
    /// under the results) leaves the search in place instead: a tab on it beside the search
    /// would show nothing new.
    pub(super) fn open_locations(
        &mut self,
        source: &Entity<Explorer>,
        opener: usize,
        folders: &[(PathBuf, Vec<std::sync::Arc<str>>)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (dir, names) in folders {
            let searched = source
                .read(cx)
                .display_path()
                .is_some_and(|here| crate::explorer::same_folder(here, dir));
            if searched {
                source.update(cx, |explorer, cx| {
                    explorer.navigate_selecting_all(dir.clone(), NavKind::New, names.clone(), cx);
                });
                continue;
            }
            // In the background, so each lands after the one before it.
            self.open_child_tab(opener, dir.clone(), false, window, cx);
            if let Some((tab, pane)) = self.tab_showing(dir, cx) {
                let view = self.tabs[tab].panes[pane].view.clone();
                view.update(cx, |explorer, cx| {
                    explorer.select_in_folder(dir, names.clone(), cx);
                });
            }
        }
        if let Some((dir, _)) = folders.first()
            && let Some((tab, pane)) = self.tab_showing(dir, cx)
        {
            self.activate_pane(tab, pane, window, cx);
        }
    }

    /// Where the next tab opened from tab `opener` goes: after the last one of its run.
    fn child_slot(&self, opener: usize, opener_id: u64) -> usize {
        if opener == self.active
            && let Some((run_opener, last)) = self.opener_run
            && run_opener == opener_id
            && let Some(last_ix) = self.tabs.iter().position(|t| t.id == last)
            && last_ix > opener
        {
            return last_ix + 1;
        }
        opener + 1
    }

    pub(super) fn flash_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(id) = self.tabs.get(ix).map(|t| t.id) else {
            return;
        };
        let serial = self.tab_flash.map_or(0, |(_, s)| s.wrapping_add(1));
        self.tab_flash = Some((id, serial));
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn tab_flash_for_test(&self, ix: usize) -> Option<u32> {
        self.tab_flash(ix)
    }

    /// The flash serial of tab `ix`, if it is flashing.
    pub(super) fn tab_flash(&self, ix: usize) -> Option<u32> {
        let id = self.tabs.get(ix)?.id;
        self.tab_flash
            .filter(|&(flashing, _)| flashing == id)
            .map(|(_, serial)| serial)
    }

    pub(super) fn one_tab_per_folder(cx: &App) -> bool {
        cx.try_global::<crate::settings::GlobalSettings>()
            .is_some_and(|g| g.0.read(cx).settings.one_tab_per_folder)
    }

    /// The tab (and side of it) showing `path`, with no page over it.
    pub(crate) fn tab_showing(&self, path: &Path, cx: &App) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(t, tab)| {
            tab.panes
                .iter()
                .position(|pane| {
                    self.page_title(pane.view.entity_id()).is_none() && {
                        let view = pane.view.read(cx);
                        view.display_path()
                            .is_some_and(|p| crate::explorer::same_folder(p, path))
                            // A folder shortcut asked for again (#1891): the tab that went
                            // through it shows its target.
                            || view.reached_through(path)
                    }
                })
                .map(|pane| (t, pane))
        })
    }

    /// [`Self::open_tab`], returning where the tab went: new tabs never go among the pinned ones.
    pub(super) fn insert_tab(
        &mut self,
        path: PathBuf,
        at: usize,
        activate: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> usize {
        let pane = self.make_pane(path, None, Instant::now(), window, cx);
        // A new tab takes its share again.
        self.release_tab_widths();
        let at = at.clamp(self.pinned_count(), self.tabs.len());
        self.tabs.insert(at, Tab::new(pane));
        if activate {
            self.activate(at, window, cx);
        } else {
            if at <= self.active {
                self.active += 1;
            }
            // Explorer::new focuses its own list; give focus back to the active tab.
            self.focus_active(window, cx);
        }
        cx.notify();
        at
    }

    /// A drag rested on the tab `id` (`spring.rs`), or ended without a drop after one did: it
    /// comes to the front. Returns the tab that was in front, if it changed.
    pub(crate) fn spring_activate(
        &mut self,
        id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        let ix = self.tabs.iter().position(|t| t.id == id)?;
        if ix == self.active {
            return None;
        }
        let was = self.tabs.get(self.active).map(|t| t.id);
        self.activate(ix, window, cx);
        was
    }

    pub(crate) fn activate(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix < self.tabs.len() {
            if ix != self.active {
                self.opener_run = None;
            }
            self.active = ix;
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    pub(super) fn activate_pane(
        &mut self,
        tab_ix: usize,
        pane_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get_mut(tab_ix) else {
            return;
        };
        if pane_ix < tab.panes.len() {
            tab.active_pane = pane_ix;
            self.active = tab_ix;
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    /// Focuses what the active tab shows: its page (Home, Settings, the Recycle Bin) when one
    /// covers the list, otherwise the list. A hidden list can't take keys, so with the list focused
    /// under a page, shortcuts such as Ctrl+W did nothing.
    /// The active tab's content changed (Back or Forward between a folder and Home, a folder
    /// opened from the Recycle Bin) with the keyboard on what was there: the keyboard goes to
    /// what is shown now, or it would be left on something no longer drawn (#795).
    pub(super) fn keys_follow_content(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self
            .page_focus(cx)
            .unwrap_or_else(|| self.active_view().read(cx).focus_handle(cx));
        if let Some(before) = self.content_keys.replace(now.clone())
            && before != now
            && before.is_focused(window)
        {
            window.focus(&now, cx);
        }
    }

    pub(super) fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note_active(cx);
        let focus = self
            .page_focus(cx)
            .unwrap_or_else(|| self.active_view().read(cx).focus_handle(cx));
        window.focus(&focus, cx);
    }

    /// A tab closed with the mouse (its close button, a middle click). On the horizontal strip
    /// the tabs left keep their widths until the pointer leaves the strip (#488), so the next
    /// tab's close button comes under the pointer.
    pub(crate) fn close_tab_with_mouse(
        &mut self,
        ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::horizontal_tabs(cx) && self.tabs.len() > 1 {
            self.hold_tab_widths(ix);
        }
        self.close_tab(ix, window, cx);
    }

    /// Closes a tab (both panes in dual pane). Closing the last tab closes the window.
    pub(crate) fn close_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            // By default the last tab closes the window, like File Explorer and browsers (#98).
            // The session keeps it, Home included, for the next start. The setting can keep the
            // window and show Home instead (#253, #255).
            if SettingsStore::global(cx).read(cx).settings.last_tab
                == crate::settings::LastTabAction::Home
            {
                // Already on Home: there is nothing left to close.
                if !self.home_open() {
                    self.remember_closed(ix, cx);
                    self.open_home_fresh(false, true, window, cx);
                }
                return;
            }
            window.remove_window();
            return;
        }
        self.remember_closed(ix, cx);
        // Dropping the tab stops its directory service, watchers and searches.
        self.tabs.remove(ix);
        if self.active > ix || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1);
        }
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Records a tab about to close, for Ctrl+Shift+T.
    pub(super) fn remember_closed(&mut self, ix: usize, cx: &App) {
        if let Some(closed) = self.closed_tab(ix, cx) {
            self.push_closed(closed);
        }
    }

    /// Tab `ix` as Ctrl+Shift+T reopens it.
    fn closed_tab(&self, ix: usize, cx: &App) -> Option<ClosedTab> {
        let tab = self.tabs.get(ix)?;
        let shown: Vec<Option<KeptPane>> = tab
            .panes
            .iter()
            .map(|p| KeptPane::of(p.view.read(cx)))
            .collect();
        let kept: Vec<bool> = shown.iter().map(Option::is_some).collect();
        let panes: Vec<KeptPane> = shown.into_iter().flatten().collect();
        if panes.is_empty() {
            return None;
        }
        let page = match self.tab_page(ix) {
            Some(crate::settings::SessionPage::Settings) => Some(ClosedPage::Settings),
            Some(crate::settings::SessionPage::Recycle) => Some(ClosedPage::Recycle),
            None => self.tab_has_home(ix).then_some(ClosedPage::Home),
        };
        let grid = super::grid::kept_layout(&tab.grid, &kept);
        Some(ClosedTab {
            page,
            active_pane: super::grid::remapped_active(&kept, tab.active_pane),
            grid,
            pinned: tab.pinned,
            color: tab.color,
            name: tab.name.clone(),
            synced: tab.synced,
            panes,
            searches: tab.searches(cx),
            at: ix,
            shown: ix == self.active,
        })
    }

    /// Adds a closed tab as the newest, letting the oldest go past [`CLOSED_TABS_MAX`].
    fn push_closed(&mut self, closed: ClosedTab) {
        if self.closed.len() >= CLOSED_TABS_MAX {
            self.closed.remove(0);
        }
        self.closed.push(closed);
    }

    /// Ctrl+Shift+T: reopens the most recently closed tab.
    pub(super) fn reopen_closed_tab(
        &mut self,
        _: &ReopenClosedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut shown = None;
        let mut reopened = Vec::new();
        if let Some(closed) = self.closed.pop() {
            let was_shown = closed.shown;
            reopened.extend(self.reopen(closed, window, cx));
            if was_shown {
                shown = self.tabs.get(self.active).map(|t| t.id);
            }
        }
        let shown = shown.and_then(|id| self.tabs.iter().position(|t| t.id == id));
        if let Some(ix) = shown.filter(|&ix| ix != self.active) {
            self.activate(ix, window, cx);
        }
        // After the switches to them, so that Back goes through their folders first.
        self.note_kept_histories(&reopened, cx);
    }

    /// Tab search rows for the closed tabs, newest first: index in `self.closed`, label.
    pub(super) fn closed_tab_rows(&self) -> Vec<(usize, String)> {
        self.closed
            .iter()
            .enumerate()
            .rev()
            .map(|(ix, closed)| {
                let label = closed
                    .name
                    .clone()
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| {
                        closed
                            .panes
                            .get(closed.active_pane)
                            .or_else(|| closed.panes.first())
                            .map_or_default(|pane| pane.path.display().to_string())
                    });
                (ix, label)
            })
            .collect()
    }

    /// Reopens the closed tab at `index` in `self.closed` (tab search).
    pub(super) fn reopen_closed_at(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if index < self.closed.len() {
            let closed = self.closed.remove(index);
            if let Some(id) = self.reopen(closed, window, cx) {
                self.note_kept_histories(&[id], cx);
            }
        }
    }

    /// Reopens `closed` at its old index, with both panes if it was split, and shows it.
    /// Gives the panes of tab `ix` what `panes` kept, and with `show_homes` draws Home again
    /// over those that were on it. The caller says which pane is active afterwards.
    pub(super) fn restore_panes(
        &mut self,
        ix: usize,
        panes: Vec<KeptPane>,
        show_homes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(ix) else {
            return;
        };
        let mut homes = Vec::new();
        for (side, (pane, kept)) in tab.panes.iter().zip(panes).enumerate() {
            if kept.page == Some(NavPage::Home) {
                homes.push(side);
            }
            pane.view.update(cx, |e, cx| {
                e.history = kept.history;
                e.set_page(kept.page);
                cx.notify();
            });
        }
        if show_homes {
            for side in homes {
                self.activate_pane(ix, side, window, cx);
                self.open_home_fresh(false, false, window, cx);
            }
        }
    }

    fn reopen(
        &mut self,
        closed: ClosedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<u64> {
        // Settings and the Recycle Bin exist once: when one is open in another tab, that tab
        // comes forward instead of a second copy.
        let existing = match closed.page {
            Some(ClosedPage::Settings) => self.pages.settings.as_ref().map(|p| p.owner.clone()),
            Some(ClosedPage::Recycle) => self.pages.recycle.as_ref().map(|p| p.owner.clone()),
            _ => None,
        };
        if self.go_to_page(existing.as_ref(), window, cx) {
            return None;
        }
        let mut paths = closed.panes.iter().map(|pane| pane.path.clone());
        let first = paths.next()?;
        let mut rest = vec![first.clone()];
        rest.extend(paths);
        let had_home = closed.panes.iter().any(|p| p.page == Some(NavPage::Home));
        let bin_side = closed
            .panes
            .iter()
            .position(|p| p.page == Some(NavPage::RecycleBin));
        let mut at = self.insert_tab(first, closed.at, true, window, cx);
        if let Some(tab) = self.tabs.get_mut(at) {
            tab.color = closed.color;
            tab.name.clone_from(&closed.name);
        }
        if closed.pinned {
            // Back among the pinned tabs, where it was.
            self.tabs[at].pinned = true;
            at = self.move_tab(at, closed.at, cx);
            self.active = at;
        }
        self.adopt_grid(at, &rest, closed.grid, closed.active_pane, window, cx);
        if let Some(tab) = self.tabs.get_mut(at) {
            tab.synced = closed.synced && tab.is_pair();
            tab.keep_searches(&closed.searches, cx);
        }
        let id = self.tabs.get(at)?.id;
        // A page tab comes back as that page (#660), in its place.
        self.restore_panes(at, closed.panes, closed.page.is_some(), window, cx);
        self.activate_pane(at, closed.active_pane, window, cx);
        match closed.page {
            // Unless a pane said so itself, and has it back already.
            Some(ClosedPage::Home) if !had_home => self.open_home_fresh(false, false, window, cx),
            Some(ClosedPage::Home) | None => {}
            Some(ClosedPage::Settings) => self.show_settings(window, cx),
            Some(ClosedPage::Recycle) => {
                if let Some(side) = bin_side {
                    self.activate_pane(at, side, window, cx);
                }
                self.show_recycle(true, window, cx);
                let view = self.active_view().clone();
                if view.update(cx, |e, _| {
                    e.enter_page(arke_core::NavPage::RecycleBin, true)
                }) {
                    self.note_navigation(view.entity_id(), cx);
                }
            }
        }
        Some(id)
    }

    /// Tab context menu "Duplicate": opens a tab on the same folder next to it.
    pub(crate) fn duplicate_tab(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self
            .tabs
            .get(ix)
            .and_then(|t| t.view().read(cx).display_path().map(Path::to_path_buf))
        else {
            return;
        };
        self.open_tab(path, ix + 1, true, window, cx);
    }

    /// Tab context menu "Close other tabs": keeps only `keep`. Closed tabs can be restored with Ctrl+Shift+T.
    pub(crate) fn close_other_tabs(
        &mut self,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(id) = self.tabs.get(keep).map(|t| t.id) else {
            return;
        };
        self.close_unpinned_except(Some(id), window, cx);
    }

    /// Tab context menu "Close all tabs": closes every tab that isn't pinned. With nothing
    /// pinned, one tab on the home folder stays so the window doesn't close.
    pub(crate) fn close_all_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pinned_count() == 0 {
            let at = self.tabs.len();
            let at = self.insert_tab(home(), at, false, window, cx);
            let id = self.tabs[at].id;
            self.close_unpinned_except(Some(id), window, cx);
        } else {
            self.close_unpinned_except(None, window, cx);
        }
    }

    /// Tab context menu "Close tabs to the right" ("below" in the vertical list, #457): closes
    /// the tabs after `from` that aren't pinned. Closed tabs can be restored with Ctrl+Shift+T.
    pub(crate) fn close_tabs_after(
        &mut self,
        from: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(keep) = self.tabs.get(from).map(|t| t.id) else {
            return;
        };
        let doomed: Vec<u64> = self
            .tabs
            .iter()
            .skip(from + 1)
            .filter(|t| !t.pinned)
            .map(|t| t.id)
            .collect();
        self.close_tabs_by_id(&doomed, Some(keep), window, cx);
    }

    /// The tabs "Close duplicate tabs" closes (#440): those showing a folder another tab before
    /// them shows. Of the tabs on one folder the first stays; but a pinned one, and the active
    /// tab, always stay (and then the ones that are not either go). The same folder spelled
    /// differently (`C:\Work`, `c:\work\`) counts as one. A split tab, and a tab with a page
    /// over its folder, neither count nor close.
    pub(crate) fn duplicate_tabs(&self, cx: &App) -> Vec<u64> {
        let keys: Vec<Option<String>> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(ix, tab)| {
                if tab.is_split()
                    || self.page_title(tab.view().entity_id()).is_some()
                    || self.tab_has_home(ix)
                {
                    return None;
                }
                tab.view().read(cx).display_path().map(arke_core::path::key)
            })
            .collect();
        let stays = |ix: usize, tab: &Tab| tab.pinned || ix == self.active;
        let mut held: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for (ix, tab) in self.tabs.iter().enumerate() {
            if let Some(key) = &keys[ix]
                && stays(ix, tab)
            {
                held.insert(key);
            }
        }
        let mut doomed = Vec::new();
        for (ix, tab) in self.tabs.iter().enumerate() {
            let Some(key) = &keys[ix] else {
                continue;
            };
            if stays(ix, tab) {
                continue;
            }
            if held.contains(key.as_str()) || !held.insert(key) {
                doomed.push(tab.id);
            }
        }
        doomed
    }

    /// Tab context menu "Close duplicate tabs" (#440).
    pub(crate) fn close_duplicate_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doomed = self.duplicate_tabs(cx);
        self.close_tabs_by_id(&doomed, None, window, cx);
    }

    /// Closes every unpinned tab except the one with id `keep`. They can be restored with
    /// Ctrl+Shift+T. The active tab stays active if it's still open, else the kept one is.
    fn close_unpinned_except(
        &mut self,
        keep: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let doomed: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| Some(t.id) != keep)
            .map(|t| t.id)
            .collect();
        self.close_tabs_by_id(&doomed, keep, window, cx);
    }

    /// Closes the unpinned tabs among `doomed` (ids). The active tab stays active if it's still
    /// open, else the tab `fallback` is (or the first). Closed tabs can be restored with
    /// Ctrl+Shift+T.
    fn close_tabs_by_id(
        &mut self,
        doomed: &[u64],
        fallback: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .tabs
            .iter()
            .any(|t| !t.pinned && doomed.contains(&t.id))
        {
            return;
        }
        let active_id = self.tabs[self.active].id;
        // Close from the back so indices stay valid; the first closed is restored last.
        for ix in (0..self.tabs.len()).rev() {
            let tab = &self.tabs[ix];
            if !tab.pinned && doomed.contains(&tab.id) {
                self.remember_closed(ix, cx);
                self.tabs.remove(ix);
            }
        }
        self.active = self
            .tabs
            .iter()
            .position(|t| t.id == active_id)
            .or_else(|| self.tabs.iter().position(|t| Some(t.id) == fallback))
            .unwrap_or(0);
        self.focus_active(window, cx);
        cx.notify();
    }

    /// How many tabs are pinned (they are the first ones).
    pub(super) fn pinned_count(&self) -> usize {
        self.tabs.iter().take_while(|t| t.pinned).count()
    }

    /// Pins or unpins a tab. Pinning moves it to the end of the pinned tabs, unpinning to just
    /// after them.
    pub(crate) fn toggle_pin(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get_mut(ix) else {
            return;
        };
        tab.pinned = !tab.pinned;
        for merged in &mut tab.merged {
            merged.repinned();
        }
        // The flag is already flipped: the count now includes (or leaves out) this tab.
        let pinned = self.tabs.iter().filter(|t| t.pinned).count();
        let to = if self.tabs[ix].pinned {
            pinned - 1
        } else {
            pinned
        };
        self.move_tab(ix, to, cx);
        cx.notify();
    }

    /// Sets a tab's row tint. `None` clears it. Anything outside the preset list is ignored.
    pub(crate) fn set_tab_color(&mut self, ix: usize, color: Option<u32>, cx: &mut Context<Self>) {
        if color.is_some_and(|c| !crate::theme::TAB_TINTS.contains(&c)) {
            return;
        }
        let Some(tab) = self.tabs.get_mut(ix) else {
            return;
        };
        if tab.color == color {
            return;
        }
        tab.color = color;
        cx.notify();
    }

    /// Restores the rule that pinned tabs come first (after loading a session or a workspace
    /// that broke it, e.g. a hand-edited file). Keeps the active tab active.
    pub(super) fn keep_pins_first(&mut self) {
        let active_id = self.tabs.get(self.active).map(|t| t.id);
        self.tabs.sort_by_key(|t| !t.pinned);
        self.active = self
            .tabs
            .iter()
            .position(|t| Some(t.id) == active_id)
            .unwrap_or(0);
    }

    /// Opens a new tab on the current folder without going through Ctrl+T.
    pub(super) fn new_tab(&mut self, _: &NewTab, window: &mut Window, cx: &mut Context<Self>) {
        let path = self.current_dir(cx);
        let at = self.tabs.len();
        self.open_tab(path, at, true, window, cx);
    }

    /// Ctrl+N. With one window allowed, a new tab in this window (on a page, on the folder under
    /// it, or Home when the page has none). Otherwise another window on this tab's folder. On a
    /// page there is no folder to show, and none on a server or in an archive (the menu offers no new window for
    /// one there), so that window starts where any new window does.
    pub(super) fn new_window(
        &mut self,
        _: &NewWindow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if SettingsStore::global(cx).read(cx).settings.single_window {
            let path = self.current_dir(cx);
            let at = self.tabs.len();
            self.open_tab(path, at, true, window, cx);
            return;
        }
        crate::instance::open_new_window(self.new_window_folder(cx));
    }

    fn new_window_folder(&self, cx: &App) -> Option<PathBuf> {
        if self.page_shown() {
            return None;
        }
        self.active_view()
            .read(cx)
            .display_path()
            .filter(|path| !arke_core::site::off_disk(path))
            .map(Path::to_path_buf)
    }

    pub(super) fn current_dir(&self, cx: &App) -> PathBuf {
        self.active_view()
            .read(cx)
            .display_path()
            .map_or_else(home, Path::to_path_buf)
    }

    /// Ctrl+W: in split view closes only the active side, the other staying on as the tab's
    /// one pane; otherwise closes the tab.
    pub(super) fn close_active(
        &mut self,
        _: &CloseTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_side(self.active, window, cx);
    }

    /// The × at the right end of a pane's address bar: that pane when the tab is split,
    /// the tab itself when it is the tab's only pane. A locked tab stays, as with Ctrl+W.
    pub(super) fn close_pane_or_tab(
        &mut self,
        tab_ix: usize,
        pane_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        if tab.panes.len() > 1 {
            self.close_pane(tab_ix, pane_ix, window, cx);
        } else if !tab.pinned {
            self.close_tab(tab_ix, window, cx);
        }
    }

    /// Closes the active side of a split tab (Ctrl+Shift+T brings it back as a tab of its own),
    /// or the tab itself when it isn't split.
    pub(crate) fn close_side(
        &mut self,
        tab_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        if !tab.is_split() {
            // A locked tab stays. Ctrl+W and Ctrl+F4 both come through here.
            if !tab.pinned {
                self.close_tab(tab_ix, window, cx);
            }
            return;
        }
        self.close_pane(tab_ix, tab.active_pane, window, cx);
    }

    /// Closes pane `side` of tab `tab_ix`. The closed folder comes back with Ctrl+Shift+T as a
    /// tab of its own. The keyboard stays on the pane that was active, or moves to the neighbour
    /// when that pane was the one closed.
    pub(super) fn close_pane(
        &mut self,
        tab_ix: usize,
        side: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        if side >= tab.panes.len() || tab.panes.len() <= 1 {
            return;
        }
        let Some(plan) = super::grid::close_pane(&tab.grid, side) else {
            return;
        };
        let was = tab.active_pane;
        let focus = if was == side {
            plan.focus
        } else {
            plan.slots
                .iter()
                .position(|slot| *slot == Some(was))
                .unwrap_or(plan.focus)
        };
        if let Some(kept) = KeptPane::of(tab.panes[side].view.read(cx)) {
            // Reopens next to the tab, on the side it was on.
            self.push_closed(ClosedTab {
                panes: vec![kept],
                at: tab_ix + side,
                active_pane: 0,
                grid: super::grid::Grid::single(),
                pinned: false,
                color: None,
                name: None,
                synced: false,
                searches: self.tabs[tab_ix].panes[side]
                    .view
                    .read(cx)
                    .stored_search()
                    .map_or_else(Vec::new, |search| vec![Some(search)]),
                page: None,
                shown: false,
            });
        }
        let closed_id = self.tabs[tab_ix].panes[side].view.entity_id();
        self.apply_rearrange(tab_ix, plan, None);
        if let Some(tab) = self.tabs.get_mut(tab_ix) {
            tab.active_pane = focus.min(tab.panes.len().saturating_sub(1));
            tab.merged.retain(|merged| merged.side != closed_id);
        }
        self.drop_pair_tools(tab_ix, cx);
        self.active = tab_ix;
        self.focus_active(window, cx);
        cx.notify();
    }

    pub(super) fn next_tab(&mut self, _: &NextTab, window: &mut Window, cx: &mut Context<Self>) {
        let ix = (self.active + 1) % self.tabs.len();
        self.activate(ix, window, cx);
    }

    pub(super) fn prev_tab(&mut self, _: &PrevTab, window: &mut Window, cx: &mut Context<Self>) {
        let ix = (self.active + self.tabs.len() - 1) % self.tabs.len();
        self.activate(ix, window, cx);
    }

    /// The pane that sits wholly to one side of the active pane and overlaps it.
    fn focus_neighbour(&mut self, dx: i32, dy: i32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if tab.panes.len() < 2 {
            return;
        }
        let cells = super::grid::cells(&tab.grid, 1000., 1000.);
        let Some(next) = super::grid::neighbour(&cells, tab.active_pane, dx, dy) else {
            return;
        };
        self.activate_pane(self.active, next, window, cx);
    }

    /// Ctrl+1..8 switches to tab N, Ctrl+9 to the last tab, as in browsers.
    /// Ctrl+Alt+1..4 focuses that pane. Alt+Shift+arrows focuses the neighbour.
    pub(super) fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        let mods = &ks.modifiers;
        if mods.control && mods.alt && !mods.shift {
            if let Ok(n) = ks.key.parse::<usize>()
                && (1..=4).contains(&n)
            {
                self.activate_pane(self.active, n - 1, window, cx);
                cx.stop_propagation();
            }
            return;
        }
        if mods.alt && mods.shift && !mods.control {
            let (dx, dy) = match ks.key.as_str() {
                "left" => (-1, 0),
                "right" => (1, 0),
                "up" => (0, -1),
                "down" => (0, 1),
                _ => return,
            };
            self.focus_neighbour(dx, dy, window, cx);
            cx.stop_propagation();
            return;
        }
        if !mods.control || mods.alt || mods.shift {
            return;
        }
        let Ok(n) = ks.key.parse::<usize>() else {
            return;
        };
        let ix = match n {
            1..=8 => n - 1,
            9 => self.tabs.len() - 1,
            _ => return,
        };
        self.activate(ix, window, cx);
        cx.stop_propagation();
    }

    pub(super) fn navigate_active(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A page over the tab gives way, even when the folder clicked is the one under it (#98);
        // the tab stays.
        self.drop_shown_page();
        let view = self.active_view().clone();
        view.update(cx, |e, cx| e.navigate(path, NavKind::New, cx));
        self.focus_active(window, cx);
    }

    /// Middle click on a folder in the sidebar: a new tab in the background, in front with Ctrl
    /// (#591).
    pub(super) fn open_middle_clicked(
        &mut self,
        path: PathBuf,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_favorite_file(&path, cx) {
            return;
        }
        let at = self.tabs.len();
        self.open_folder_tab(path, at, modifiers.control, window, cx);
    }

    /// A favorite that is a file (#348): opened with its program, as a double-click in the list
    /// opens it, from its row, the column of icons or the keyboard. Returns whether `path` was
    /// one.
    pub(super) fn open_favorite_file(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> bool {
        if !crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .is_favorite_file(path)
        {
            return false;
        }
        self.open_with_shell(path.to_path_buf(), cx);
        true
    }

    /// A click on a folder in the sidebar: opens it here, or with Ctrl in a new tab, in the
    /// background or with Shift too in front, as a link in a browser (#291).
    pub(super) fn open_clicked(
        &mut self,
        path: PathBuf,
        modifiers: gpui::Modifiers,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_favorite_file(&path, cx) {
            return;
        }
        if modifiers.control {
            let at = self.tabs.len();
            self.open_folder_tab(path, at, modifiers.shift, window, cx);
        } else {
            self.navigate_active(path, window, cx);
        }
    }

    /// Where tab `from` may go when asked to move to `to`: pinned tabs stay among the pinned
    /// ones and the others below them.
    pub(super) fn clamp_move(&self, from: usize, to: usize) -> usize {
        let pinned = self.tabs.iter().filter(|t| t.pinned).count();
        let to = to.min(self.tabs.len().saturating_sub(1));
        if self.tabs.get(from).is_some_and(|t| t.pinned) {
            to.min(pinned.saturating_sub(1))
        } else {
            to.max(pinned)
        }
    }

    /// Moves tab `from` to position `to` (after it when dragging down, before it when dragging up),
    /// kept on its side of the pinned tabs. Returns where it went. The active tab stays the same
    /// tab regardless of reordering.
    pub(super) fn move_tab(&mut self, from: usize, to: usize, cx: &mut Context<Self>) -> usize {
        if from >= self.tabs.len() {
            return from;
        }
        let to = self.clamp_move(from, to);
        if from == to {
            return from;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        self.active = index_after_move(self.active, from, to);
        cx.notify();
        to
    }
}

#[cfg(test)]
mod tab_order_tests {
    use super::index_after_move;

    // Check against an actual move: every item's computed index must match.
    #[test]
    fn indices_follow_the_moved_tab() {
        for len in 1..6 {
            for from in 0..len {
                for to in 0..len {
                    let mut order: Vec<usize> = (0..len).collect();
                    let moved = order.remove(from);
                    order.insert(to, moved);
                    for ix in 0..len {
                        assert_eq!(
                            order[index_after_move(ix, from, to)],
                            ix,
                            "len {len} from {from} to {to} ix {ix}"
                        );
                    }
                }
            }
        }
    }
}

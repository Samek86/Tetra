//! A window's start: the last session's tabs and the start location, once settings are read.

use std::path::Path;
use std::time::Instant;

use arke_core::NavKind;
use gpui::{App, Context, Entity, Window};

use super::{Startup, Tab, Workspace};
use crate::explorer::{Explorer, StartClock};
use crate::settings::SettingsStore;

impl Workspace {
    /// Restores the last session. The first tab is already open on the first pane of `session.tabs[0]`.
    pub(super) fn restore_session(
        &mut self,
        session: &crate::settings::Session,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.restore_tabs(session, true, window, cx);
        self.active = session.active.min(self.tabs.len() - 1);
        self.keep_pins_first();
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Restores the last session's tabs before the tabs open now, which stay in front: the
    /// window was opened on a folder before the settings were read.
    pub(crate) fn restore_session_before(
        &mut self,
        session: &crate::settings::Session,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let kept = self.active_view().entity_id();
        let showing = self
            .active_view()
            .read(cx)
            .display_path()
            .map(Path::to_path_buf);
        let on_page = (
            self.tab_has_home(self.active),
            self.tab_page(self.active),
        );
        // The folder or page asked for is open already: no second tab of it, except for one that
        // was left showing a search there. A page is the same over any folder, and a tab on a page
        // isn't one on the folder under it (#2604).
        let mut session = session.clone();
        if let Some(path) = showing
            && let Some(ix) = session.tabs.iter().position(|t| {
                t.panes.len() == 1
                    && (t.home, t.page) == on_page
                    && (on_page != (false, None) || t.panes[0] == path)
                    && t.searches.is_empty()
            })
        {
            let saved = session.tabs.remove(ix);
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.pinned |= saved.pinned;
                if tab.color.is_none() {
                    tab.color = saved.color;
                }
                if tab.name.is_none() {
                    tab.name = saved.name;
                }
            }
        }
        let _ids = self.restore_tabs(&session, false, window, cx);
        self.keep_pins_first();
        self.active = self
            .tabs
            .iter()
            .position(|t| t.panes.iter().any(|p| p.view.entity_id() == kept))
            .unwrap_or(0);
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Opens `session`'s tabs: from the first tab on when `reuse_first` (it is open already on
    /// the session's first folder), else as new tabs before the ones open now. Returns the id of
    /// the tab made for each of the session's tabs.
    fn restore_tabs(
        &mut self,
        session: &crate::settings::Session,
        reuse_first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Option<u64>> {
        let was = self.restoring.replace(true);
        let mut next = 0;
        let mut ids = Vec::with_capacity(session.tabs.len());
        for (ix, saved) in session.tabs.iter().enumerate() {
            let Some(first) = saved.panes.first() else {
                ids.push(None);
                continue;
            };
            let tab_ix = if ix == 0 && reuse_first {
                0
            } else {
                let at = if reuse_first { self.tabs.len() } else { next };
                self.insert_tab(first.clone(), at, false, window, cx)
            };
            next = tab_ix + 1;
            self.adopt_grid(
                tab_ix,
                &saved.panes,
                super::grid::from_saved(
                    saved.panes.len(),
                    saved.ratio,
                    &saved.heights,
                    &saved.colr,
                    &saved.rowr,
                ),
                saved.active_pane,
                window,
                cx,
            );
            if let Some(tab) = self.tabs.get_mut(tab_ix) {
                tab.pinned = saved.pinned;
                tab.color = saved.color;
                tab.name.clone_from(&saved.name);
                tab.synced = saved.synced && tab.is_pair();
                tab.keep_searches(&saved.searches, cx);
            }
            self.mark_restored_panes(tab_ix, saved, cx);
            ids.push(self.tabs.get(tab_ix).map(|t| t.id));
            if saved.home {
                // Home over its folder, as it was left; back shows the folder.
                self.active = tab_ix;
                self.open_home_fresh(false, false, window, cx);
            }
            // Settings and the Recycle Bin were tabs of their own: they come back as such, in
            // their place (#598).
            match saved.page {
                Some(crate::settings::SessionPage::Settings) => {
                    self.active = tab_ix;
                    self.show_settings(window, cx);
                }
                Some(crate::settings::SessionPage::Recycle) => {
                    self.active = tab_ix;
                    self.show_recycle(true, window, cx);
                    let view = self.active_view().clone();
                    if view.update(cx, |e, _| {
                        e.enter_page(arke_core::NavPage::RecycleBin, true)
                    }) {
                        self.note_navigation(view.entity_id(), cx);
                    }
                }
                None => {}
            }
        }
        self.restoring.set(was);
        ids
    }

    /// Each pane of a restored tab keeps the view it had, and a folder that is gone falls back.
    fn mark_restored_panes(
        &mut self,
        tab_ix: usize,
        saved: &crate::settings::SessionTab,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix) else {
            return;
        };
        let panes: Vec<_> = tab.panes.iter().map(|pane| pane.view.clone()).collect();
        for (n, pane) in panes.into_iter().enumerate() {
            let view = saved.views.get(n).cloned().filter(|view| !view.is_blank());
            pane.update(cx, |explorer, cx| explorer.mark_session_restore(view, cx));
        }
    }

    /// A restored folder and every parent of it are gone. A sibling pane's folder stays in the
    /// split; otherwise the tab shows Home and is kept.
    pub(super) fn session_folder_gone(
        &mut self,
        source: &Entity<crate::explorer::Explorer>,
        tab_ix: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let failed = source.read(cx).display_path().map(Path::to_path_buf);
        let sibling = self.tabs.get(tab_ix).and_then(|tab| {
            tab.panes.iter().find_map(|pane| {
                if pane.view.entity_id() == source.entity_id() {
                    return None;
                }
                let path = pane.view.read(cx).display_path()?.to_path_buf();
                (failed.as_deref() != Some(path.as_path())).then_some(path)
            })
        });
        if let Some(path) = sibling {
            source.update(cx, |explorer, cx| explorer.retarget_missing(path, cx));
            return;
        }
        let was = self.active;
        self.active = tab_ix;
        self.open_home_fresh(false, true, window, cx);
        if was != tab_ix && was < self.tabs.len() {
            self.active = was;
            self.focus_active(window, cx);
        }
    }

    /// Settings loaded: if no path was given and the start location is the last session, switch once.
    pub(super) fn start_from_settings(
        &mut self,
        store: &Entity<SettingsStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.startup == Startup::Done {
            return;
        }
        let store = store.read(cx);
        if !store.loaded {
            return;
        }
        let startup = std::mem::replace(&mut self.startup, Startup::Done);
        let start = crate::update::start_location(store.settings.start_location);
        crate::update::start_handled();
        // The last session, as read with the settings: a copy, so nothing holds it while the tabs
        // open (they save themselves into it).
        let last = store.state.get().clone();
        if let Some(place) = self.place_from_settings(startup, start, &store.settings, &last, cx) {
            crate::window_place::move_to_place(window, place, cx);
        }
        if startup == Startup::AroundAsked {
            // Opened on a folder before the settings were read: the last session comes back
            // around it, as when they are read in time (`open_explorer_window`).
            if other_explorer_windows(cx) {
                return;
            }
            if start != crate::settings::StartLocation::LastSession {
                // Only the pinned tabs come back, in front of the folder asked for.
                let pinned = last.last_pinned_tabs();
                if !pinned.tabs.is_empty() {
                    self.restore_session_before(&pinned, window, cx);
                }
                return;
            }
            let others = last.windows_to_restore(store.settings.single_window);
            let single_window = store.settings.single_window;
            if others.is_empty() {
                return;
            }
            // This window takes the one used last, with the folder in front.
            let took = single_window.then_some(0);
            if single_window {
                self.restore_session_before(&others[0].session, window, cx);
            }
            if others.len() > usize::from(single_window) {
                let services = self.services.clone();
                let handle = window.window_handle();
                cx.defer(move |cx| {
                    crate::app_windows::open_session_windows(cx, &services, others, took, handle);
                });
            }
            return;
        }
        // Pinned tabs come back whatever the start location is; with the last tabs they are part
        // of the session, and another open window has them already.
        let mut pinned = None;
        if start != crate::settings::StartLocation::LastSession && !other_explorer_windows(cx) {
            pinned = Some(last.last_pinned_tabs()).filter(|s| !s.tabs.is_empty());
        }
        match start {
            crate::settings::StartLocation::Home => {}
            crate::settings::StartLocation::HomePage => self.open_home_as(false, true, window, cx),
            crate::settings::StartLocation::LastFolder => {
                if let Some(last) = store.last_session_folder.clone() {
                    self.active_view()
                        .update(cx, |v, cx| v.navigate(last, NavKind::New, cx));
                }
            }
            crate::settings::StartLocation::LastSession => {
                // The last tabs are already open in another window (restoring them again would
                // duplicate them): a new window starts on Home instead (#178).
                if other_explorer_windows(cx) {
                    self.open_home_as(false, true, window, cx);
                    return;
                }
                // This window takes the first in the taskbar; the others open beside it (#1730).
                let others = last.windows_to_restore(store.settings.single_window);
                let took = crate::settings::SessionWindow::first_in_taskbar(&others);
                let Some(first) = others.get(took).and_then(|w| w.first_folder()).cloned() else {
                    return;
                };
                self.active_view()
                    .update(cx, |v, cx| v.navigate(first, NavKind::New, cx));
                self.restore_session(&others[took].session, window, cx);
                if others.len() > 1 {
                    let services = self.services.clone();
                    let handle = window.window_handle();
                    let took = Some(took);
                    cx.defer(move |cx| {
                        crate::app_windows::open_session_windows(
                            cx, &services, others, took, handle,
                        );
                    });
                }
            }
        }
        // The start tab is in place (Home page, last folder...): the pinned tabs go in front of it
        // and it stays the active one.
        if let Some(pinned) = pinned {
            self.restore_session_before(&pinned, window, cx);
        }
    }

    /// Where the only window goes once the settings are read: to the place of the session's window
    /// it takes the tabs of, or where the last window was when it opened before they said so.
    /// `None` leaves it: it opened there (`open_explorer_window`), or another one is open.
    fn place_from_settings(
        &self,
        startup: Startup,
        start: crate::settings::StartLocation,
        settings: &crate::settings::Settings,
        last: &crate::session_state::SessionState,
        cx: &App,
    ) -> Option<crate::settings::WindowPlace> {
        if other_explorer_windows(cx) {
            return None;
        }
        // Opened on a folder, it takes the window used last in single window mode only; else the
        // first in the taskbar (`start_from_settings`).
        let takes_tabs = start == crate::settings::StartLocation::LastSession
            && (startup == Startup::Default || settings.single_window);
        let windows = last.last_windows();
        let took = if settings.single_window {
            0
        } else if startup == Startup::Default {
            crate::settings::SessionWindow::first_in_taskbar(&windows)
        } else {
            0
        };
        let front = windows.into_iter().nth(took).filter(|_| takes_tabs);
        front
            .and_then(|w| w.place)
            .or_else(|| last.window.clone().filter(|_| self.opened_before_settings))
    }

    /// [`Self::place_from_settings`] for a window opened on a folder (`asked`) or not.
    #[cfg(test)]
    pub(crate) fn place_on_reading(
        &self,
        asked: bool,
        start: crate::settings::StartLocation,
        settings: &crate::settings::Settings,
        last: &crate::session_state::SessionState,
        cx: &App,
    ) -> Option<crate::settings::WindowPlace> {
        let startup = if asked {
            Startup::AroundAsked
        } else {
            Startup::Default
        };
        self.place_from_settings(startup, start, settings, last, cx)
    }

    /// The first window, opened on a folder before the settings were read: once they are, the last
    /// session may come back around it.
    pub(crate) fn restore_session_when_read(&mut self) {
        if self.startup == Startup::Done {
            self.startup = Startup::AroundAsked;
        }
    }

    /// A window opened on a folder asked for (on the command line, by another program): a first
    /// run's welcome page goes beside it, not over it. Call before the window's first frame.
    pub(crate) const fn mark_opened_on_folder(&mut self) {
        self.opened_on_folder = true;
    }

    /// The window's first frame has the folder's list if that is in by now: it was started before
    /// the window was there (`explorer/ahead.rs`). Call before the window's first frame.
    pub(crate) fn list_in_first_frame(&self, cx: &mut Context<Self>) {
        self.active_view().update(cx, Explorer::list_in_first_frame);
    }

    /// A window the resident process opened on request: time its start from `received`, when
    /// the request arrived. Call before the window's first frame.
    pub(crate) const fn time_from_request(&mut self, received: Instant) {
        self.start_clock = StartClock::Request(received);
    }

    /// The window's first frame shows the active tab's panes: the active one takes the window's
    /// start timing. A page on top (Home, Settings) means no folder's start is timed.
    pub(super) fn hand_start_clock(&self, clock: StartClock, cx: &mut Context<Self>) {
        if clock == StartClock::Untimed {
            return;
        }
        if let Some(view) = self.tabs.get(self.active).map(Tab::view) {
            view.update(cx, |pane, _| pane.time_start(clock));
        }
    }
}

/// Whether another Arke window is open besides this one. Menus open in windows of their own
/// (`popup.rs`), so not every window counts.
fn other_explorer_windows(cx: &App) -> bool {
    cx.windows()
        .iter()
        .filter(|w| w.downcast::<Workspace>().is_some())
        .count()
        > 1
}

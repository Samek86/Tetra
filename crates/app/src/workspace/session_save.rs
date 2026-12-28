//! Saving a window: its tabs in the session whenever they change, beside every other open
//! window's (`session.rs`), and its place as it moves or is resized; both in memory, written at
//! the moments `session_state.rs` names. Restoring them is in `workspace.rs` (`restore_tabs`,
//! `start_from_settings`).

use std::path::{Path, PathBuf};

use gpui::{App, Context, Subscription, Window};

use super::{Startup, Workspace};
use crate::settings::{KeepsUnknownKeys, SettingsStore};

/// What a window saves of itself: its tabs in the session, again only when they change, and its
/// place as it changes.
pub(super) struct SessionSave {
    /// Last session saved to the session state; only saved again when it changes.
    saved: Option<crate::settings::Session>,
    /// The order the window opened in, which keeps its place in the taskbar when the session
    /// comes back (#1730).
    number: u64,
    /// Follows the window's moves and resizes.
    _bounds: Subscription,
    /// Scroll position, saved once it stops moving so a drag does not rewrite the session each frame.
    scroll_task: Option<gpui::Task<()>>,
    /// Scroll positions the pending save will write. The same ones on the next frame leave the
    /// timer alone, so it can fire.
    scroll_pending: Option<Vec<i32>>,
}

impl SessionSave {
    /// For a window that is opening.
    pub(super) fn new(bounds: Subscription, cx: &mut App) -> Self {
        Self {
            saved: None,
            number: crate::session::number_window(cx),
            _bounds: bounds,
            scroll_task: None,
            scroll_pending: None,
        }
    }
}

impl Workspace {
    /// The Settings or Recycle Bin page tab `ix` shows, which it comes back as (#598).
    pub(super) fn tab_page(&self, ix: usize) -> Option<crate::settings::SessionPage> {
        use crate::settings::SessionPage;
        let here = |owner: &super::pages::Owner| self.tab_of(owner) == Some(ix);
        if self.pages.settings.as_ref().is_some_and(|p| here(&p.owner)) {
            Some(SessionPage::Settings)
        } else if self.pages.recycle.as_ref().is_some_and(|p| here(&p.owner)) {
            Some(SessionPage::Recycle)
        } else {
            None
        }
    }

    /// Snapshot of this window's tabs for the last session. Panes without a path are skipped.
    pub(crate) fn session_snapshot(&self, cx: &App) -> crate::settings::Session {
        self.snapshot(cx)
    }

    /// This window's tabs.
    fn snapshot(&self, cx: &App) -> crate::settings::Session {
        let mut tabs: Vec<crate::settings::SessionTab> = Vec::with_capacity(self.tabs.len());
        // Which tabs survive, so the active tab is remapped onto them instead of clamped
        // onto a different tab when a pathless one sat before it.
        let mut kept_tabs: Vec<bool> = Vec::with_capacity(self.tabs.len());
        for (ix, tab) in self.tabs.iter().enumerate() {
            let paths: Vec<Option<PathBuf>> = tab
                .panes
                .iter()
                .map(|p| p.view.read(cx).display_path().map(Path::to_path_buf))
                .collect();
            let kept_panes: Vec<bool> = paths.iter().map(Option::is_some).collect();
            let panes: Vec<PathBuf> = paths.into_iter().flatten().collect();
            if panes.is_empty() {
                kept_tabs.push(false);
                continue;
            }
            kept_tabs.push(true);
            let layout = super::grid::kept_layout(&tab.grid, &kept_panes);
            let (ratio, heights, colr, rowr) = super::grid::saved_parts(&layout);
            let views = pane_views(&tab.panes, cx);
            tabs.push(crate::settings::SessionTab {
                expanded: Vec::new(),
                searches: tab.searches(cx),
                active_pane: super::grid::remapped_active(&kept_panes, tab.active_pane),
                ratio,
                heights,
                colr,
                rowr,
                pinned: tab.pinned,
                color: tab.color,
                name: tab.name.clone(),
                synced: tab.synced && panes.len() == 2,
                home: self.tab_has_home(ix),
                page: self.tab_page(ix),
                panes,
                views,
                other: serde_json::Map::new(),
            });
        }
        crate::settings::Session {
            active: super::grid::remapped_active(&kept_tabs, self.active),
            tabs,
            workspace: None,
            other: serde_json::Map::new(),
        }
    }

    /// Whether [`Self::session_snapshot`] would be `saved`, found by walking the tabs instead of
    /// building it: the window asks on every frame, and nearly always nothing changed. Mirrors
    /// the snapshot field by field; a `false` only costs building it.
    pub(super) fn session_matches(&self, saved: &crate::settings::Session, cx: &App) -> bool {
        // How many tabs the snapshot keeps (those with a path), and which ones they are,
        // for the active tab's remapping at the end.
        let mut kept = 0;
        let mut kept_tabs: Vec<bool> = Vec::with_capacity(self.tabs.len());
        for (ix, tab) in self.tabs.iter().enumerate() {
            let saved_tab = saved.tabs.get(kept);
            let mut kept_panes: Vec<bool> = Vec::with_capacity(tab.panes.len());
            let mut panes = 0;
            for pane in &tab.panes {
                let path = pane.view.read(cx).display_path();
                kept_panes.push(path.is_some());
                let Some(path) = path else {
                    continue;
                };
                if saved_tab
                    .and_then(|t| t.panes.get(panes))
                    .map(PathBuf::as_path)
                    != Some(path)
                {
                    return false;
                }
                panes += 1;
            }
            if panes == 0 {
                kept_tabs.push(false);
                continue;
            }
            kept_tabs.push(true);
            let Some(saved_tab) = saved_tab else {
                return false;
            };
            let layout = super::grid::kept_layout(&tab.grid, &kept_panes);
            let (ratio, heights, colr, rowr) = super::grid::saved_parts(&layout);
            // Compared exactly, as the derived `PartialEq` of `SessionTab` does.
            let want = (
                super::grid::remapped_active(&kept_panes, tab.active_pane),
                ratio,
                tab.pinned,
                tab.synced && panes == 2,
                self.tab_has_home(ix),
                self.tab_page(ix),
            );
            let have = (
                saved_tab.active_pane,
                saved_tab.ratio,
                saved_tab.pinned,
                saved_tab.synced,
                saved_tab.home,
                saved_tab.page,
            );
            if saved_tab.heights != heights || saved_tab.colr != colr || saved_tab.rowr != rowr {
                return false;
            }
            let own_name = tab.name.as_deref();
            if saved_tab.panes.len() != panes
                || have != want
                || saved_tab.name.as_deref() != own_name
                || saved_tab.color != tab.color
                || !views_match(&saved_tab.views, &pane_views(&tab.panes, cx))
                || !tab.searches_match(&saved_tab.searches, cx)
            {
                return false;
            }
            kept += 1;
        }
        kept == saved.tabs.len()
            && saved.active == super::grid::remapped_active(&kept_tabs, self.active)
            && saved.workspace.is_none()
    }

    /// Saves this window's tabs in the session whenever they change (open, close, reorder,
    /// navigate), beside every other open window's (`session.rs`). Skipped until settings are
    /// loaded and the startup switch is done, so the previous session is not overwritten.
    pub(super) fn save_session_if_changed(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.startup != Startup::Done || !SettingsStore::global(cx).read(cx).loaded {
            return;
        }
        // Nothing changed (the usual frame): no snapshot is built. A saved session is never
        // empty, so this returns only where the comparison below would.
        if self
            .session
            .saved
            .as_ref()
            .is_some_and(|saved| self.session_matches(saved, cx))
        {
            // Tests run with debug assertions: they check the two agree. Scroll is saved on its
            // own timer, so it is not part of the check.
            debug_assert!(
                self.sessions_agree(cx),
                "session_matches disagrees with session_snapshot"
            );
            let key = self.scroll_key(cx);
            let saved_key = self.session.saved.as_ref().map_or_default(saved_scroll_key);
            if key == saved_key {
                self.session.scroll_pending = None;
            } else if self.session.scroll_pending.as_ref() != Some(&key) {
                self.session.scroll_pending = Some(key);
                self.remember_scroll(window, cx);
            }
            return;
        }
        self.session.scroll_pending = None;
        let snapshot = self.session_snapshot(cx);
        if snapshot.tabs.is_empty() || self.session.saved.as_ref() == Some(&snapshot) {
            return;
        }
        // Where the window is, the first time; moving it saves it again (`remember_bounds`).
        let place = self.session.saved.is_none().then(|| window_place(window));
        self.session.saved = Some(snapshot.clone());
        let id = window.window_handle().window_id();
        let number = self.session.number;
        // Do not update other entities during paint; defer to the end of this cycle.
        cx.defer(move |cx| crate::session::save_tabs(id, number, snapshot, place, cx));
    }

    /// Saves this window's tabs now, without waiting for a frame: quitting right after a tab
    /// opened, closed or moved would otherwise keep the snapshot of the frame before it, and
    /// the change would be gone at the next start. Same gates as
    /// [`Self::save_session_if_changed`], so a window still starting never overwrites the
    /// session it is about to restore.
    pub(crate) fn save_session_now(&mut self, window_id: gpui::WindowId, cx: &mut Context<Self>) {
        if self.startup != Startup::Done || !SettingsStore::global(cx).read(cx).loaded {
            return;
        }
        let snapshot = self.session_snapshot(cx);
        if snapshot.tabs.is_empty() || self.session.saved.as_ref() == Some(&snapshot) {
            return;
        }
        self.session.saved = Some(snapshot.clone());
        let number = self.session.number;
        crate::session::save_tabs(window_id, number, snapshot, None, cx);
    }

    /// [`Self::session_matches`] against [`Self::session_snapshot`] with scroll ignored.
    fn sessions_agree(&self, cx: &App) -> bool {
        let Some(mut saved) = self.session.saved.clone() else {
            return true;
        };
        let mut live = self.session_snapshot(cx);
        strip_scroll(&mut live);
        strip_scroll(&mut saved);
        live == saved
    }

    /// Scroll of each pane that has a path, in coarse steps, so a drag can settle before saving.
    fn scroll_key(&self, cx: &App) -> Vec<i32> {
        self.tabs
            .iter()
            .flat_map(|tab| {
                tab.panes.iter().filter_map(|pane| {
                    let explorer = pane.view.read(cx);
                    explorer
                        .display_path()
                        .map(|_| scroll_bucket(explorer.session_scroll()))
                })
            })
            .collect()
    }

    /// Writes the scroll position 400 ms after it stops changing. The snapshot is taken when the
    /// timer fires, so a tab change in between is what gets saved.
    fn remember_scroll(&mut self, window: &Window, cx: &mut Context<Self>) {
        let id = window.window_handle().window_id();
        self.session.scroll_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.startup != Startup::Done || !SettingsStore::global(cx).read(cx).loaded {
                    return;
                }
                let snapshot = this.session_snapshot(cx);
                if snapshot.tabs.is_empty() || this.session.saved.as_ref() == Some(&snapshot) {
                    this.session.scroll_pending = None;
                    return;
                }
                this.session.saved = Some(snapshot.clone());
                this.session.scroll_pending = None;
                let number = this.session.number;
                crate::session::save_tabs(id, number, snapshot, None, cx);
            });
        }));
    }

    /// Keeps the window's position and size as it moves or is resized: in memory only, written
    /// with the session (`session_state.rs`). It notifies no view, so nothing waits for the move
    /// to settle.
    pub(super) fn remember_bounds(window: &Window, cx: &mut App) {
        let mut place = window_place(window);
        let id = window.window_handle().window_id();
        SettingsStore::global(cx).read(cx).state.change(|st| {
            place.keep_unknown_keys_of(st.window.as_ref());
            st.window = Some(place.clone());
        });
        crate::session::save_place(id, place, cx);
    }
}

/// View, sort and selection of each pane that has a path. Empty when nothing differs from the
/// defaults and nothing is selected or scrolled.
fn pane_views(panes: &[super::Pane], cx: &App) -> Vec<crate::settings::PaneView> {
    let defaults = SettingsStore::try_global(cx).map_or_else(
        || {
            let settings = crate::settings::Settings::default();
            (
                settings.default_sort(),
                settings.default_view,
                settings.default_icon_size,
            )
        },
        |store| {
            let settings = &store.read(cx).settings;
            (
                settings.default_sort(),
                settings.default_view,
                settings.default_icon_size,
            )
        },
    );
    let mut views: Vec<_> = panes
        .iter()
        .map(|pane| pane.view.read(cx))
        .filter(|explorer| explorer.display_path().is_some())
        .map(|explorer| explorer.session_pane(defaults))
        .collect();
    if views.iter().all(crate::settings::PaneView::is_blank) {
        views.clear();
    }
    views
}

/// Whether two saved view lists are the same once scroll is ignored. A missing entry is a pane
/// that matches the defaults.
fn views_match(saved: &[crate::settings::PaneView], live: &[crate::settings::PaneView]) -> bool {
    let n = saved.len().max(live.len());
    (0..n).all(|i| {
        let have = saved
            .get(i)
            .map_or_default(crate::settings::PaneView::without_scroll);
        let want = live
            .get(i)
            .map_or_default(crate::settings::PaneView::without_scroll);
        have == want
    })
}

fn strip_scroll(session: &mut crate::settings::Session) {
    for tab in &mut session.tabs {
        for view in &mut tab.views {
            view.clear_scroll();
        }
        if tab.views.iter().all(crate::settings::PaneView::is_blank) {
            tab.views.clear();
        }
    }
}

fn saved_scroll_key(session: &crate::settings::Session) -> Vec<i32> {
    session
        .tabs
        .iter()
        .flat_map(|tab| {
            (0..tab.panes.len()).map(|n| {
                tab.views
                    .get(n)
                    .and_then(|view| view.scroll_y)
                    .map_or(0, scroll_bucket)
            })
        })
        .collect()
}

/// Coarse scroll position. The top of the list, and anything under 8px, is zero.
fn scroll_bucket(y: f32) -> i32 {
    if y < 8. { 0 } else { (y / 8.).round() as i32 }
}

/// Where `window` is, in logical pixels; when maximized, the size it restores to.
fn window_place(window: &Window) -> crate::settings::WindowPlace {
    let (bounds, maximized) = match window.window_bounds() {
        gpui::WindowBounds::Windowed(b) => (b, false),
        gpui::WindowBounds::Maximized(b) | gpui::WindowBounds::Fullscreen(b) => (b, true),
    };
    crate::settings::WindowPlace {
        x: f32::from(bounds.origin.x),
        y: f32::from(bounds.origin.y),
        width: f32::from(bounds.size.width),
        height: f32::from(bounds.size.height),
        maximized,
        other: serde_json::Map::new(),
    }
}

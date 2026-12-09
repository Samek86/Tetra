//! Saving a window: its tabs in the session whenever they change, beside every other open
//! window's (`session.rs`), and its place once moving or resizing settles. Restoring them is in
//! `workspace.rs` (`restore_tabs`, `start_from_settings`).

use std::path::{Path, PathBuf};

use gpui::{App, Context, Subscription, Window};

use super::{Startup, Workspace};
use crate::settings::{KeepsUnknownKeys, SettingsStore};

/// What a window saves of itself: its tabs in the session, again only when they change, and its
/// place, once moving or resizing settles.
pub(super) struct SessionSave {
    /// Last session saved to settings; only saved again when it changes.
    saved: Option<crate::settings::Session>,
    /// Window position is saved only after moving or resizing settles.
    _bounds: Subscription,
    bounds_task: Option<gpui::Task<()>>,
    /// Scroll position, saved once it stops moving so a drag does not write settings each frame.
    scroll_task: Option<gpui::Task<()>>,
    /// Scroll positions the pending save will write. The same ones on the next frame leave the
    /// timer alone, so it can fire.
    scroll_pending: Option<Vec<i32>>,
}

impl SessionSave {
    pub(super) const fn new(bounds: Subscription) -> Self {
        Self {
            saved: None,
            _bounds: bounds,
            bounds_task: None,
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
        self.snapshot(false, cx)
    }

    /// [`Self::session_snapshot`] with the folders expanded in each pane's Details list, as a
    /// saved workspace keeps them (#760).
    pub(super) fn workspace_snapshot(&self, cx: &App) -> crate::settings::Session {
        self.snapshot(true, cx)
    }

    /// This window's tabs; `expanded`: with each pane's expanded folders.
    fn snapshot(&self, expanded: bool, cx: &App) -> crate::settings::Session {
        let shown = self.saved.shown();
        let mut tabs: Vec<crate::settings::SessionTab> = Vec::with_capacity(self.tabs.len());
        let mut shown_tabs = Vec::new();
        for (ix, tab) in self.tabs.iter().enumerate() {
            let panes: Vec<PathBuf> = tab
                .panes
                .iter()
                .filter_map(|p| p.view.read(cx).display_path().map(Path::to_path_buf))
                .collect();
            if panes.is_empty() {
                continue;
            }
            if shown.is_some_and(|s| s.has(tab.id)) {
                shown_tabs.push(tabs.len());
            }
            // One list per pane kept above (those with a path), none when nothing is expanded.
            let folds: Vec<Vec<String>> = if expanded {
                tab.panes
                    .iter()
                    .map(|p| p.view.read(cx))
                    .filter(|e| e.display_path().is_some())
                    .map(crate::explorer::Explorer::expanded_folders)
                    .collect()
            } else {
                Vec::new()
            };
            let folds = if folds.iter().all(Vec::is_empty) {
                Vec::new()
            } else {
                folds
            };
            let layout = if panes.len() == tab.grid.panes() {
                tab.grid.clone()
            } else {
                super::grid::from_saved(
                    panes.len(),
                    super::grid::legacy_ratio(&tab.grid).unwrap_or(0.5),
                    &[],
                    &[],
                    &[],
                )
            };
            let (ratio, heights, colr, rowr) = super::grid::saved_parts(&layout);
            let views = pane_views(&tab.panes, cx);
            tabs.push(crate::settings::SessionTab {
                expanded: folds,
                active_pane: tab.active_pane.min(panes.len() - 1),
                ratio,
                heights,
                colr,
                rowr,
                pinned: tab.pinned,
                color: tab.color,
                name: tab.name.clone().filter(|_| tab.pinned),
                synced: tab.synced && panes.len() == 2,
                home: self.tab_has_home(ix),
                page: self.tab_page(ix),
                panes,
                views,
                other: serde_json::Map::new(),
            });
        }
        let workspace =
            shown
                .filter(|_| !shown_tabs.is_empty())
                .map(|s| crate::settings::SessionWorkspace {
                    name: s.name().to_owned(),
                    tabs: shown_tabs,
                    other: serde_json::Map::new(),
                });
        crate::settings::Session {
            active: self.active.min(tabs.len().saturating_sub(1)),
            tabs,
            workspace,
            other: serde_json::Map::new(),
        }
    }

    /// Whether [`Self::session_snapshot`] would be `saved`, found by walking the tabs instead of
    /// building it: the window asks on every frame, and nearly always nothing changed. Mirrors
    /// the snapshot field by field; a `false` only costs building it.
    pub(super) fn session_matches(&self, saved: &crate::settings::Session, cx: &App) -> bool {
        let shown = self.saved.shown();
        // How many tabs the snapshot keeps (those with a path), and which came from the shown
        // workspace.
        let mut kept = 0;
        let mut shown_tabs = Vec::new();
        for (ix, tab) in self.tabs.iter().enumerate() {
            let saved_tab = saved.tabs.get(kept);
            let mut panes = 0;
            for (n, path) in tab
                .panes
                .iter()
                .filter_map(|p| p.view.read(cx).display_path())
                .enumerate()
            {
                if saved_tab.and_then(|t| t.panes.get(n)).map(PathBuf::as_path) != Some(path) {
                    return false;
                }
                panes = n + 1;
            }
            if panes == 0 {
                continue;
            }
            let Some(saved_tab) = saved_tab else {
                return false;
            };
            let layout = if panes == tab.grid.panes() {
                tab.grid.clone()
            } else {
                super::grid::from_saved(
                    panes,
                    super::grid::legacy_ratio(&tab.grid).unwrap_or(0.5),
                    &[],
                    &[],
                    &[],
                )
            };
            let (ratio, heights, colr, rowr) = super::grid::saved_parts(&layout);
            // Compared exactly, as the derived `PartialEq` of `SessionTab` does.
            let want = (
                tab.active_pane.min(panes - 1),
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
            let own_name = tab.name.as_deref().filter(|_| tab.pinned);
            if saved_tab.panes.len() != panes
                || have != want
                || saved_tab.name.as_deref() != own_name
                || saved_tab.color != tab.color
                || !views_match(&saved_tab.views, &pane_views(&tab.panes, cx))
            {
                return false;
            }
            if shown.is_some_and(|s| s.has(tab.id)) {
                shown_tabs.push(kept);
            }
            kept += 1;
        }
        let workspace = shown
            .filter(|_| !shown_tabs.is_empty())
            .map(|s| (s.name(), shown_tabs.as_slice()));
        kept == saved.tabs.len()
            && saved.active == self.active.min(kept.saturating_sub(1))
            && saved
                .workspace
                .as_ref()
                .map(|w| (w.name.as_str(), w.tabs.as_slice()))
                == workspace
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
            let saved_key = self
                .session
                .saved
                .as_ref()
                .map(saved_scroll_key)
                .unwrap_or_default();
            if key != saved_key {
                if self.session.scroll_pending.as_ref() != Some(&key) {
                    self.session.scroll_pending = Some(key);
                    self.remember_scroll(window, cx);
                }
            } else {
                self.session.scroll_pending = None;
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
        // Do not update other entities during paint; defer to the end of this cycle.
        cx.defer(move |cx| crate::session::save_tabs(id, snapshot, place, cx));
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
            this.update(cx, |this, cx| {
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
                crate::session::save_tabs(id, snapshot, None, cx);
            })
            .ok();
        }));
    }

    /// Writes window position and size to settings 400 ms after it stops changing, so a drag does
    /// not notify every view on each frame.
    pub(super) fn remember_bounds(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = window_place(window);
        let id = window.window_handle().window_id();
        self.session.bounds_task = Some(cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(400))
                .await;
            cx.update(|cx| {
                SettingsStore::global(cx).update(cx, |s, cx| {
                    s.update(
                        |st| {
                            let mut place = place.clone();
                            place.keep_unknown_keys_of(st.window.as_ref());
                            st.window = Some(place);
                        },
                        cx,
                    );
                });
                crate::session::save_place(id, place, cx);
            });
        }));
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
            .map(crate::settings::PaneView::without_scroll)
            .unwrap_or_default();
        let want = live
            .get(i)
            .map(crate::settings::PaneView::without_scroll)
            .unwrap_or_default();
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
                    .map(scroll_bucket)
                    .unwrap_or(0)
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

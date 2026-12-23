//! Folders pinned to Quick Access in Windows' File Explorer show in the fixed Quick access
//! group (#45), on the favorites bar, in the tree column and on Home. They are not copied into
//! the user's favorites: the group already shows the pins Windows has now, so a copy at the
//! favorites root only duplicated every entry.
//!
//! Reading is one way only: Tetra reads Explorer's pins for the group and never changes them
//! by reading. `Settings::quick_access_seen` remembers the pins as last read, so the settings
//! migrations can tell a root favorite that is only such a copy from one the user added.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use arke_core::path::key;
use gpui::{App, Global};

use crate::settings::{Settings, SettingsStore};
use crate::shell::{Place, Shell};

/// Reads are skipped when the last one ended less than this long ago.
const MIN_GAP: Duration = Duration::from_secs(2);

/// Windows' own folders as last read with the places (Desktop, Downloads, Documents, Pictures,
/// Music, Videos, where Windows has them), for the Favorites heading's "Add back default
/// folders" (#1081), whose menu is built without a window's places.
pub(crate) struct DefaultFolders(Vec<Place>);

impl Global for DefaultFolders {}

/// Notes Windows' own folders among `places`, just read.
pub(crate) fn note_default_folders(places: &[Place], cx: &mut App) {
    use crate::shell::{KnownFolder, PlaceKind};
    let folders: Vec<Place> = places
        .iter()
        .filter(|p| matches!(p.kind, PlaceKind::Folder(kf) if kf != KnownFolder::Profile))
        .cloned()
        .collect();
    if folders.is_empty()
        || cx
            .try_global::<DefaultFolders>()
            .is_some_and(|d| d.0 == folders)
    {
        return;
    }
    cx.set_global(DefaultFolders(folders));
}

/// The default folders that aren't favorites now, which "Add back default folders" lists: none
/// with the default tiles, which are those folders.
pub(crate) fn default_folders_missing(settings: &Settings, cx: &App) -> Vec<Place> {
    if settings.favorites.is_none() {
        return Vec::new();
    }
    cx.try_global::<DefaultFolders>()
        .map_or_else(Vec::new, |d| {
            d.0.iter()
                .filter(|p| !is_favorite(settings, &p.path, &d.0))
                .cloned()
                .collect()
        })
}

/// Whether the folder is already a favorite, in the one tree or among the derived
/// known folders, ignoring case.
pub(crate) fn is_favorite(settings: &Settings, path: &std::path::Path, places: &[Place]) -> bool {
    settings.is_pinned(path, places)
}

/// Remembers what Windows has pinned to Quick Access. Returns whether the settings changed.
///
/// Nothing is added to the favorites, however new a pin is: the fixed Quick access group
/// shows the pins as Windows has them, and a copy at the favorites root would only repeat
/// them there and on Home. A folder the user favorites themselves is untouched, pinned in
/// Windows or not.
pub(crate) fn sync(settings: &mut Settings, windows_pinned: &[PathBuf]) -> bool {
    if settings.quick_access_seen.as_deref() == Some(windows_pinned) {
        return false;
    }
    settings.quick_access_seen = Some(windows_pinned.to_vec());
    true
}

/// When the last read ended, and whether one is running. `again` starts another read when the
/// one in flight finishes (a pin or unpin just asked for a fresh list).
#[derive(Default)]
struct State {
    running: bool,
    finished: Option<Instant>,
    again: bool,
}

impl Global for State {}

/// The last Quick Access pins read from Windows. The bookmarks bar's Quick access group is this
/// list: adding a pin and removing one change Windows, and the next read replaces the list.
pub(crate) struct Pins(Vec<PathBuf>);

impl Global for Pins {}

/// Pins from the last successful read. Empty before that read, and on a system without Quick Access.
pub(crate) fn cached_pins(cx: &App) -> Vec<PathBuf> {
    cx.try_global::<Pins>()
        .map_or_else(Vec::new, |pins| pins.0.clone())
}

/// Reads Explorer's Quick Access pins in the background for the fixed Quick access group.
/// Cheap to call often (on startup and whenever a window is activated): it does nothing while a
/// read is running, within [`MIN_GAP`] of the last one, or before the settings file was read.
pub(crate) fn refresh(shell: &Arc<dyn Shell>, places: Vec<Place>, cx: &mut App) {
    begin(shell, places, false, cx);
}

/// Reads again even within [`MIN_GAP`]. A pin or unpin Tetra just did uses this, so the bar
/// matches Windows without waiting out the gap.
pub(crate) fn refresh_now(shell: &Arc<dyn Shell>, places: Vec<Place>, cx: &mut App) {
    begin(shell, places, true, cx);
}

/// Pins `paths` in Windows and shows them on the bar at once. A later read confirms the list.
pub(crate) fn pin_paths(
    shell: &Arc<dyn Shell>,
    paths: Vec<PathBuf>,
    places: Vec<Place>,
    cx: &mut App,
) {
    change(shell, &paths, true, places, cx);
}

/// Unpins `path` in Windows and drops it from the bar at once.
pub(crate) fn unpin_path(shell: &Arc<dyn Shell>, path: PathBuf, places: Vec<Place>, cx: &mut App) {
    change(shell, &[path], false, places, cx);
}

fn change(shell: &Arc<dyn Shell>, paths: &[PathBuf], pin: bool, places: Vec<Place>, cx: &mut App) {
    if paths.is_empty() {
        return;
    }
    let mut shown = cached_pins(cx);
    if pin {
        for path in paths {
            if !shown.iter().any(|have| key(have) == key(path)) {
                shown.insert(0, path.clone());
            }
        }
    } else {
        shown.retain(|have| !paths.iter().any(|path| key(have) == key(path)));
    }
    cx.set_global(Pins(shown));
    let shell_work = Arc::clone(shell);
    let pending = paths.to_vec();
    let (tx, rx) = flume::bounded::<()>(1);
    crate::explorer::spawn_thread("quick-access-pin", move || {
        for path in &pending {
            let done = if pin {
                shell_work.pin_quick_access(path)
            } else {
                shell_work.unpin_quick_access(path)
            };
            if !done {
                log::warn!(
                    "quick access {} failed for {}",
                    if pin { "pin" } else { "unpin" },
                    path.display()
                );
            }
        }
        let _ = tx.send(());
    });
    // Read back only once Windows has applied the change: reading at once raced the
    // worker and replaced the optimistic list with the old pins, so the add or
    // removal looked like it had not worked.
    let shell = Arc::clone(shell);
    cx.spawn(async move |cx| {
        let _ = rx.recv_async().await;
        cx.update(|cx| refresh_now(&shell, places, cx));
    })
    .detach();
}

fn begin(shell: &Arc<dyn Shell>, places: Vec<Place>, force: bool, cx: &mut App) {
    if !SettingsStore::global(cx).read(cx).loaded {
        return;
    }
    // Before the places are read the default tiles (Desktop, Downloads...) aren't known, and
    // Windows' pins of them would be listed again under their tiles. The read that follows the
    // places (`explorer/events.rs`) does it.
    if places.is_empty() {
        return;
    }
    let state = cx.default_global::<State>();
    if state.running {
        if force {
            state.again = true;
        }
        return;
    }
    if !force && state.finished.is_some_and(|t| t.elapsed() < MIN_GAP) {
        return;
    }
    state.running = true;
    state.again = false;
    // A change of the pins from here on is new to this read (`recent_watch.rs`).
    crate::recent_watch::pins_reading(cx);
    let (tx, rx) = flume::bounded::<Option<Vec<PathBuf>>>(1);
    let worker = Arc::clone(shell);
    crate::explorer::spawn_thread("quick-access", move || {
        let _ = tx.send(worker.quick_access_pinned());
    });
    let shell = Arc::clone(shell);
    cx.spawn(async move |cx| {
        let pinned = rx.recv_async().await.ok().flatten();
        cx.update(|cx| {
            let again = {
                let state = cx.default_global::<State>();
                state.running = false;
                state.finished = Some(Instant::now());
                let again = state.again;
                state.again = false;
                again
            };
            if let Some(pinned) = pinned {
                cx.set_global(Pins(pinned.clone()));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| {
                            if sync(settings, &pinned) {
                                log::info!("synced {} Quick Access pins", pinned.len());
                            }
                        },
                        cx,
                    );
                });
            }
            if again {
                begin(&shell, places, true, cx);
            }
        });
    })
    .detach();
}

/// Reads the pins again now, after a command of Windows' own menu ran (it may have pinned a
/// folder, #1735): the pause after the last read doesn't apply, as the user just did something.
pub(crate) fn refresh_after_command(shell: &Arc<dyn Shell>, places: Vec<Place>, cx: &mut App) {
    // A read that is running started before the command ended: the one asked for here would be
    // dropped, so the caller asks again a little later ([`AFTER_COMMAND_AGAIN`]).
    cx.default_global::<State>().finished = None;
    refresh(shell, places, cx);
}

/// Windows may write a pin a moment after its command returned: the pins are read once more this
/// long after the command.
pub(crate) const AFTER_COMMAND_AGAIN: Duration = Duration::from_millis(1500);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{KnownFolder, PlaceKind};

    fn p(name: &str) -> PathBuf {
        PathBuf::from(r"C:\w").join(name)
    }

    fn places() -> Vec<Place> {
        [
            ("Desktop", KnownFolder::Desktop),
            ("Downloads", KnownFolder::Downloads),
        ]
        .into_iter()
        .map(|(label, kind)| Place {
            label: label.into(),
            path: PathBuf::from(r"C:\Users\me").join(label),
            kind: PlaceKind::Folder(kind),
        })
        .collect()
    }

    /// A sync only notes the pins; the tiles, the list and the tree stay as they were,
    /// however new a pin is. The fixed Quick access group shows the pins themselves.
    #[test]
    fn a_sync_only_notes_the_pins() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[p("a"), p("b")]));
        assert_eq!(
            st.favorites, None,
            "a fresh profile keeps its default tiles"
        );
        assert!(st.pinned.is_empty());
        assert!(st.bookmarks.is_none(), "nothing copied into the tree");
        assert_eq!(st.quick_access_seen, Some(vec![p("a"), p("b")]));
        assert!(
            !sync(&mut st, &[p("a"), p("b")]),
            "unchanged pins, no change"
        );

        // A pin made in Windows after that is noted the same way, not imported.
        assert!(sync(&mut st, &[p("a"), p("b"), p("c")]));
        assert_eq!(st.quick_access_seen, Some(vec![p("a"), p("b"), p("c")]));
        assert!(!st.is_pinned(&p("c"), &places()));
        assert!(st.bookmarks.is_none());
        assert!(st.pinned.is_empty());
    }

    /// Arranged favorites are left alone too, and unpinning in Windows removes nothing:
    /// a favorite the user added themselves stays, a pin only noted never appears.
    #[test]
    fn arranged_favorites_are_left_alone() {
        let mut st = Settings {
            pinned: vec![p("mine")],
            ..Settings::default()
        };
        st.unify_favorites();
        assert!(sync(&mut st, &[]));
        assert!(sync(&mut st, &[p("a"), p("mine")]));
        assert_eq!(st.loose_favorites(), [p("mine")]);
        assert!(!st.is_pinned(&p("a"), &places()));
        // Unpinned in Windows again: the user's favorite stays, the note follows.
        assert!(sync(&mut st, &[]));
        assert_eq!(st.loose_favorites(), [p("mine")]);
        assert_eq!(st.quick_access_seen, Some(Vec::new()));
    }
}

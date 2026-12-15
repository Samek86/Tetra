//! Folders pinned to Quick Access in Windows' File Explorer can become Arke favorites (#45).
//! The bar's Quick access group shows the pins Windows has now.
//!
//! One way only: Arke reads Explorer's pins and never changes them. The first sync only notes
//! what Windows has; a pin made in Windows after that is added to the favorites once. Unpinning
//! in Windows leaves Arke's favorite alone, and a favorite removed in Arke stays removed while
//! the folder is still pinned in Windows (that is what `Settings::quick_access_seen` remembers).

use std::collections::HashSet;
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

/// Whether the folder is already a favorite (on the tiles or in the list), ignoring case.
pub(crate) fn is_favorite(settings: &Settings, path: &std::path::Path, places: &[Place]) -> bool {
    let wanted = key(path);
    settings
        .tiles(places)
        .iter()
        .chain(&settings.pinned)
        .any(|p| key(p) == wanted)
}

/// Adds the folders newly pinned in Windows to the favorites, and remembers what Windows has
/// pinned. Returns whether the settings changed.
///
/// The first sync only records the pins and adds none: a fresh profile starts with the bar's
/// Quick access group, not a copy of it in the favorites. After that, a folder is added when
/// Windows has it pinned, the last sync did not know about it and it is not a favorite yet. It
/// goes to the end of the list under the tiles, not onto them: a dozen pins from File Explorer
/// filled the tiles with rows of folders the user never chose for them (#486). Nothing is ever
/// removed.
pub(crate) fn sync(settings: &mut Settings, windows_pinned: &[PathBuf], places: &[Place]) -> bool {
    if settings.quick_access_seen.is_none() {
        settings.quick_access_seen = Some(windows_pinned.to_vec());
        return true;
    }
    let seen: HashSet<String> = settings
        .quick_access_seen
        .iter()
        .flatten()
        .map(|p| key(p))
        .collect();
    let mut changed = false;
    for path in windows_pinned {
        if seen.contains(&key(path)) || is_favorite(settings, path, places) {
            continue;
        }
        settings.pinned.push(path.clone());
        changed = true;
    }
    if settings.quick_access_seen.as_deref() != Some(windows_pinned) {
        settings.quick_access_seen = Some(windows_pinned.to_vec());
        changed = true;
    }
    changed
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

/// Reads Explorer's Quick Access pins in the background and adds new ones to the favorites.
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
    crate::explorer::spawn_thread("quick-access-pin", move || {
        for path in &pending {
            if pin {
                shell_work.pin_quick_access(path);
            } else {
                shell_work.unpin_quick_access(path);
            }
        }
    });
    refresh_now(shell, places, cx);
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
                            if sync(settings, &pinned, &places) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::FAVORITES_MAX;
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

    /// The first sync only notes the pins; the tiles and the list stay as they were.
    #[test]
    fn first_sync_only_notes_the_pins() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[p("a"), p("b")], &places()));
        assert_eq!(
            st.favorites, None,
            "a fresh profile keeps its default tiles"
        );
        assert!(st.pinned.is_empty());
        assert_eq!(st.quick_access_seen, Some(vec![p("a"), p("b")]));
        assert!(!sync(&mut st, &[p("a"), p("b")], &places()));
    }

    #[test]
    fn default_tiles_and_existing_pins_are_not_doubled() {
        let mut st = Settings {
            pinned: vec![p("listed")],
            ..Settings::default()
        };
        assert!(sync(&mut st, &[], &places()));
        let desktop = PathBuf::from(r"c:\USERS\me\desktop\");
        assert!(sync(&mut st, &[desktop, p("LISTED")], &places()));
        assert_eq!(st.favorites, None, "default tiles stay the defaults");
        assert_eq!(st.pinned, vec![p("listed")]);
    }

    /// The first sync only notes Windows' pins, arranged favorites or not; one pinned later
    /// still comes in.
    #[test]
    fn arranged_favorites_only_take_pins_made_later() {
        let mut st = Settings {
            pinned: vec![p("mine")],
            ..Settings::default()
        };
        assert!(sync(&mut st, &[p("a"), p("b")], &places()));
        assert!(!st.is_pinned(&p("a"), &places()) && !st.is_pinned(&p("b"), &places()));
        assert_eq!(st.quick_access_seen, Some(vec![p("a"), p("b")]));
        assert!(sync(&mut st, &[p("a"), p("b"), p("c")], &places()));
        assert!(st.is_pinned(&p("c"), &places()));
        assert!(!st.is_pinned(&p("a"), &places()));
    }

    #[test]
    fn a_favorite_removed_in_arke_stays_removed() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[], &places()));
        assert!(
            sync(&mut st, &[p("a")], &places()),
            "new after the first sync"
        );
        assert!(st.is_pinned(&p("a"), &places()));
        st.unpin(&p("a"), &places());
        assert!(!sync(&mut st, &[p("a")], &places()));
        assert!(!st.is_pinned(&p("a"), &places()));
    }

    #[test]
    fn a_pin_added_later_is_imported() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[], &places()));
        assert!(sync(&mut st, &[p("a")], &places()));
        assert!(st.is_pinned(&p("a"), &places()));
        assert!(sync(&mut st, &[p("a"), p("b")], &places()));
        assert!(st.is_pinned(&p("b"), &places()));
    }

    #[test]
    fn unpinning_in_windows_keeps_the_favorite() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[], &places()));
        assert!(sync(&mut st, &[p("a")], &places()));
        assert!(sync(&mut st, &[], &places()));
        assert!(st.is_pinned(&p("a"), &places()));
        assert_eq!(st.quick_access_seen, Some(Vec::new()));
        // Pinned again in Windows later: it is new again, so it comes back after being removed.
        st.unpin(&p("a"), &places());
        assert!(sync(&mut st, &[p("a")], &places()));
        assert!(st.is_pinned(&p("a"), &places()));
    }

    #[test]
    fn nothing_changes_when_nothing_is_new() {
        let mut st = Settings::default();
        assert!(sync(&mut st, &[p("a")], &places()));
        assert!(!sync(&mut st, &[p("a")], &places()));
    }

    #[test]
    fn it_goes_to_the_list_with_full_tiles_too() {
        let mut st = Settings {
            favorites: Some((0..FAVORITES_MAX).map(|i| p(&format!("t{i}"))).collect()),
            // Synced before, with nothing pinned in Windows then: "extra" is new.
            quick_access_seen: Some(Vec::new()),
            ..Settings::default()
        };
        assert!(sync(&mut st, &[p("extra")], &places()));
        assert_eq!(st.pinned, vec![p("extra")]);
        assert_eq!(st.tiles(&places()).len(), FAVORITES_MAX);
    }
}

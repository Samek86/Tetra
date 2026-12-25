//! The shelf: files and folders collected from anywhere, to copy or move together later.
//!
//! - Items are paths only; nothing is copied until an action runs ("Copy here", "Move here", or
//!   dragging items out of the shelf).
//! - Items that no longer exist stay listed as missing until removed. Existence is rechecked on a
//!   background thread (on activation, after file operations, when the shelf opens).
//! - Items moved out of the shelf leave it once the move is done; copies stay.
//! - Kept across restarts in `%APPDATA%\Tetra\shelf.json`, read and written on background threads
//!   only (like the folder views; see `folder_views.rs` for why it isn't in `settings.json`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use arke_core::Fs;
use gpui::{App, AppContext, Context, Entity, Global, Task};
use serde::{Deserialize, Serialize};

use crate::folder_views::folder_key;
use crate::settings::KeptJson;

/// A burst of changes becomes one write.
const SAVE_DELAY: Duration = Duration::from_millis(400);
/// Written into the file so a later format can tell old files apart.
const FILE_VERSION: u32 = 1;

/// One item on the shelf.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ShelfItem {
    pub(crate) path: PathBuf,
    #[serde(default)]
    pub(crate) is_dir: bool,
    /// [`folder_key`] of the path, made once: every change to the shelf compares all of them.
    #[serde(skip)]
    key: Arc<str>,
    /// Gone from its folder at the last check (not stored)
    #[serde(skip)]
    pub(crate) missing: bool,
}

impl ShelfItem {
    pub(crate) fn new(path: PathBuf, is_dir: bool) -> Self {
        Self {
            key: folder_key(&path).into(),
            path,
            is_dir,
            missing: false,
        }
    }
}

/// The items themselves, without GPUI or files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Shelf {
    items: Vec<ShelfItem>,
    /// What the file held that this version doesn't understand, written back as it was.
    kept: KeptJson,
}

impl Shelf {
    pub(crate) fn items(&self) -> &[ShelfItem] {
        &self.items
    }

    pub(crate) const fn len(&self) -> usize {
        self.items.len()
    }

    pub(crate) const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn position(&self, path: &Path) -> Option<usize> {
        let key = folder_key(path);
        self.items.iter().position(|i| *i.key == *key)
    }

    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.position(path).is_some()
    }

    /// Adds items in order, skipping ones already there (same path in any case or spelling).
    /// Returns how many were new.
    pub(crate) fn add(&mut self, paths: impl IntoIterator<Item = (PathBuf, bool)>) -> usize {
        let items = paths.into_iter();
        self.append(items.map(|(path, is_dir)| ShelfItem::new(path, is_dir)))
    }

    fn append(&mut self, items: impl IntoIterator<Item = ShelfItem>) -> usize {
        let mut seen: HashSet<Arc<str>> = self.items.iter().map(|i| Arc::clone(&i.key)).collect();
        let before = self.items.len();
        let new = items.into_iter();
        self.items
            .extend(new.filter(|item| seen.insert(Arc::clone(&item.key))));
        self.items.len() - before
    }

    /// Removes one item. Returns whether it was there.
    pub(crate) fn remove(&mut self, path: &Path) -> bool {
        let Some(ix) = self.position(path) else {
            return false;
        };
        self.items.remove(ix);
        true
    }

    pub(crate) fn clear(&mut self) {
        self.items.clear();
        self.kept.clear_entries();
    }

    /// Items renamed in Tetra keep their new name on the shelf (857d7706): each item under a
    /// renamed folder, or renamed itself, moves to where `rebased` says. Returns whether any
    /// moved; an item that lands on one already there leaves, as in [`Self::add`].
    pub(crate) fn follow_renames(&mut self, rebased: impl Fn(&Path) -> Option<PathBuf>) -> bool {
        let mut changed = false;
        for item in &mut self.items {
            if let Some(path) = rebased(&item.path) {
                *item = ShelfItem::new(path, item.is_dir);
                changed = true;
            }
        }
        if changed {
            let mut seen = HashSet::new();
            self.items.retain(|i| seen.insert(Arc::clone(&i.key)));
        }
        changed
    }

    /// Paths of the items that still exist, for copying or moving.
    pub(crate) fn present(&self) -> Vec<PathBuf> {
        self.items
            .iter()
            .filter(|i| !i.missing)
            .map(|i| i.path.clone())
            .collect()
    }

    /// Applies an existence check: `found` holds each checked item's key ([`folder_key`], made by
    /// the checking thread) and `Some(is_dir)` for items that exist. Items in `moved` (moved out
    /// of the shelf) that are gone now leave it. Returns whether anything changed that is stored
    /// in the file.
    ///
    /// Runs on the UI thread, so no item's key is made here: looking items up one by one made
    /// every other item's key again, which took half a second with a full shelf (#1648).
    fn apply_check(&mut self, found: &[(String, Option<bool>)], moved: &HashSet<String>) -> bool {
        let index: HashMap<String, usize> = self
            .items
            .iter()
            .enumerate()
            .map(|(ix, item)| (Arc::clone(&item.key), ix))
            .collect();
        let mut leaves = vec![false; self.items.len()];
        let mut stored_changed = false;
        for (key, state) in found {
            let Some(&ix) = index.get(key.as_str()) else {
                continue;
            };
            if leaves[ix] {
                continue;
            }
            match state {
                None if moved.contains(key) => {
                    leaves[ix] = true;
                    stored_changed = true;
                }
                None => self.items[ix].missing = true,
                Some(is_dir) => {
                    let item = &mut self.items[ix];
                    item.missing = false;
                    stored_changed |= item.is_dir != *is_dir;
                    item.is_dir = *is_dir;
                }
            }
        }
        let mut leaves = leaves.into_iter();
        self.items.retain(|_| !leaves.next().unwrap_or(false));
        stored_changed
    }
}

/// Errors reading or writing the shelf file. Logged, never shown.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ShelfError {
    /// The file exists but could not be read.
    #[error("could not read {}: {source}", .path.display())]
    Read {
        /// The file being read.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },
    /// The file is not a shelf file.
    #[error("{} is not a shelf file: {source}", .path.display())]
    Parse {
        /// The file being read.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: serde_json::Error,
    },
    /// The items could not be serialized.
    #[error("could not encode the shelf: {0}")]
    Encode(#[source] serde_json::Error),
    /// The file could not be written.
    #[error("could not write {}: {source}", .path.display())]
    Write {
        /// The file being written.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },
}

/// Parses the file; items this version can't read (a later version's, a mangled hand edit)
/// are kept as they were and written back, not thrown away.
fn parse(bytes: &[u8], path: &Path) -> Result<Shelf, ShelfError> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|source| ShelfError::Parse {
            path: path.to_path_buf(),
            source,
        })?;
    if !value.is_object() {
        return Err(ShelfError::Parse {
            path: path.to_path_buf(),
            source: <serde_json::Error as serde::de::Error>::custom("not an object"),
        });
    }
    let (entries, mut kept) = KeptJson::split(value, "items", FILE_VERSION);
    let mut items = Vec::new();
    for entry in entries {
        match serde_json::from_value::<ShelfItem>(entry.clone()) {
            Ok(item) => items.push(item),
            Err(_) => kept.skip(&entry),
        }
    }
    let mut shelf = Shelf {
        kept,
        ..Shelf::default()
    };
    shelf.add(items.into_iter().map(|i| (i.path, i.is_dir)));
    Ok(shelf)
}

/// Reads the file; a missing file is an empty shelf. A file that is there but can't be read
/// is copied aside first ([`crate::settings::keep_unreadable_file`]) and counts as empty;
/// when no copy could be made this is an error, and the caller must not save over the file.
pub(crate) fn load(path: &Path) -> Result<Shelf, ShelfError> {
    let unreadable = |err: ShelfError| {
        if crate::settings::keep_unreadable_file(path, "shelf") {
            Ok(Shelf::default())
        } else {
            Err(err)
        }
    };
    match crate::settings::read_retry(path) {
        Ok(bytes) => parse(&bytes, path).or_else(unreadable),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Shelf::default()),
        Err(source) => unreadable(ShelfError::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Writes through a temporary file and a rename.
fn save(path: &Path, shelf: &Shelf) -> Result<(), ShelfError> {
    let write_err = |source| ShelfError::Write {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(write_err)?;
    }
    let items = shelf
        .items
        .iter()
        .filter_map(|item| serde_json::to_value(item).ok())
        .collect();
    let file = shelf.kept.file(FILE_VERSION, "items", items);
    let json = serde_json::to_vec_pretty(&file).map_err(ShelfError::Encode)?;
    let tmp = path.with_extension("json.tmp");
    arke_core::fs::replace_file(path, &tmp, json).map_err(write_err)
}

/// `%APPDATA%\Tetra\shelf.json`, next to the settings.
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::roaming_file("shelf.json")
}

/// The app-wide shelf, shared by every window and tab.
pub(crate) struct ShelfStore {
    shelf: Shelf,
    path: Option<PathBuf>,
    /// The file has been read
    loaded: bool,
    /// Cleared or removed before the file arrived: those changes win over the file
    edited: bool,
    /// Keys of items being moved out; they leave once gone from their old place
    moving: HashSet<String>,
    /// Changed before the file arrived, or since the last save was handed over.
    unsaved: bool,
    writer: Option<flume::Sender<Shelf>>,
    save_task: Option<Task<()>>,
    check_task: Option<Task<()>>,
}

struct GlobalShelf(Entity<ShelfStore>);

impl Global for GlobalShelf {}

impl ShelfStore {
    /// Creates the shelf and reads the file in the background. `None` keeps it in memory only
    /// (tests, benchmarks).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let store = cx.new(|_| Self {
            shelf: Shelf::default(),
            path: path.clone(),
            loaded: path.is_none(),
            edited: false,
            moving: HashSet::new(),
            unsaved: false,
            writer: None,
            save_task: None,
            check_task: None,
        });
        cx.set_global(GlobalShelf(store.clone()));
        let Some(path) = path else {
            return store;
        };
        let (tx, rx) = flume::bounded::<(Shelf, bool)>(1);
        crate::explorer::spawn_thread("shelf-load", move || {
            // An error means the file couldn't be read and no copy could be kept: it must
            // not be saved over this run.
            let loaded = load(&path).map_or_else(
                |err| {
                    log::warn!("{err}");
                    (Shelf::default(), false)
                },
                |shelf| (shelf, true),
            );
            let _ = tx.send(loaded);
        });
        let weak = store.downgrade();
        cx.spawn(async move |cx| {
            let (shelf, keep_saving) = rx.recv_async().await.unwrap_or_default();
            let _ = weak.update(cx, |store, cx| store.finish_loading(shelf, keep_saving, cx));
        })
        .detach();
        store
    }

    /// The app-wide shelf; in memory only if nothing set it up (GPUI tests).
    pub(crate) fn global(cx: &mut App) -> Entity<Self> {
        match cx.try_global::<GlobalShelf>() {
            Some(g) => g.0.clone(),
            None => Self::init(None, cx),
        }
    }

    /// The app-wide shelf if it exists, for read-only use.
    pub(crate) fn global_ref(cx: &App) -> Option<&Self> {
        cx.try_global::<GlobalShelf>().map(|g| g.0.read(cx))
    }

    /// Items added before the file arrived go after the loaded ones; a clear or removal in the
    /// meantime drops the file's items.
    fn finish_loading(&mut self, mut loaded: Shelf, keep_saving: bool, cx: &mut Context<Self>) {
        if !keep_saving {
            self.path = None;
        }
        if self.edited {
            self.shelf.kept = loaded.kept;
        } else {
            loaded.append(self.shelf.items.drain(..));
            self.shelf = loaded;
        }
        self.loaded = true;
        if self.unsaved {
            self.schedule_save(cx);
        }
        cx.notify();
    }

    pub(crate) const fn shelf(&self) -> &Shelf {
        &self.shelf
    }

    /// Adds items; returns how many were new.
    pub(crate) fn add(
        &mut self,
        paths: impl IntoIterator<Item = (PathBuf, bool)>,
        cx: &mut Context<Self>,
    ) -> usize {
        let added = self.shelf.add(paths);
        if added > 0 {
            self.schedule_save(cx);
            cx.notify();
        }
        added
    }

    pub(crate) fn remove(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.shelf.remove(path) {
            self.edited = true;
            self.schedule_save(cx);
            cx.notify();
        }
    }

    /// Tetra renamed items: the shelf follows them to their new names.
    pub(crate) fn follow_renames(
        &mut self,
        rebased: impl Fn(&Path) -> Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if self.shelf.follow_renames(rebased) {
            self.edited = true;
            self.schedule_save(cx);
            cx.notify();
        }
    }

    pub(crate) fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.shelf.is_empty() {
            self.shelf.clear();
            self.edited = true;
            self.schedule_save(cx);
            cx.notify();
        }
    }

    /// These items are being moved somewhere; once the move is done (and they're gone from the
    /// old place) they leave the shelf.
    pub(crate) fn note_moving(&mut self, paths: &[PathBuf]) {
        let held: HashSet<&str> = self.shelf.items.iter().map(|i| &*i.key).collect();
        let moving = paths.iter().map(|p| folder_key(p));
        self.moving
            .extend(moving.filter(|key| held.contains(key.as_str())));
    }

    /// Checks on a background thread which items still exist.
    pub(crate) fn recheck(&mut self, fs: Arc<dyn Fs>, cx: &mut Context<Self>) {
        if self.shelf.is_empty() {
            self.moving.clear();
            return;
        }
        let paths: Vec<PathBuf> = self.shelf.items.iter().map(|i| i.path.clone()).collect();
        let (tx, rx) = flume::bounded(1);
        crate::explorer::spawn_thread("shelf-check", move || {
            // The keys are made here too: they are string work, which the UI thread has no need
            // to do for every item (#1648).
            let found: Vec<(String, Option<bool>)> = paths
                .into_iter()
                .map(|p| {
                    let state = fs.stat(&p).ok().map(|e| e.is_dir_like());
                    (folder_key(&p), state)
                })
                .collect();
            let _ = tx.send(found);
        });
        self.check_task = Some(cx.spawn(async move |this, cx| {
            let Ok(found) = rx.recv_async().await else {
                return;
            };
            let _ = this.update(cx, |store, cx| {
                let moving = store.moving.clone();
                // A check can land while a move is still running: only moves whose items are gone
                // are done; the rest stay pending for a later check.
                let present: HashSet<&str> = found
                    .iter()
                    .filter(|(_, state)| state.is_some())
                    .map(|(key, _)| key.as_str())
                    .collect();
                store.moving.retain(|key| present.contains(key.as_str()));
                let before = store.shelf.clone();
                if store.shelf.apply_check(&found, &moving) {
                    store.edited = true;
                    store.schedule_save(cx);
                }
                if store.shelf != before {
                    cx.notify();
                }
            });
        }));
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if self.path.is_none() {
            return;
        }
        self.unsaved = true;
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |store, _| store.send_to_writer());
        }));
    }

    fn send_to_writer(&mut self) {
        // Not before the file was read: that would overwrite it with only what this start
        // has added. `finish_loading` saves what is waiting.
        if !self.loaded {
            return;
        }
        let Some(path) = self.path.clone() else {
            return;
        };
        let snapshot = self.shelf.clone();
        let writer = self.writer.get_or_insert_with(|| {
            let (tx, rx) = flume::unbounded::<Shelf>();
            crate::explorer::spawn_thread("shelf-save", move || {
                while let Ok(mut shelf) = rx.recv() {
                    while let Ok(newer) = rx.try_recv() {
                        shelf = newer;
                    }
                    // A brief lock or a drive still coming back shouldn't lose the change.
                    for attempt in 0..3 {
                        match save(&path, &shelf) {
                            Ok(()) => break,
                            Err(err) if attempt == 2 => log::warn!("{err}"),
                            Err(_) => std::thread::sleep(Duration::from_secs(1)),
                        }
                    }
                }
            });
            tx
        });
        if writer.send(snapshot).is_err() {
            self.writer = None;
        } else {
            self.unsaved = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    /// What the checking thread hands over for one item.
    fn checked(path: &str, state: Option<bool>) -> (String, Option<bool>) {
        (folder_key(Path::new(path)), state)
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Windows folder names ignore case")]
    fn adds_once_in_order() {
        let mut shelf = Shelf::default();
        assert_eq!(
            shelf.add([(p(r"C:\a\x.txt"), false), (p(r"D:\b"), true)]),
            2
        );
        // Same path in another case or with a trailing separator: not added again.
        assert_eq!(
            shelf.add([
                (p(r"c:\A\X.TXT"), false),
                (p(r"D:\b\"), true),
                (p(r"E:\c"), false)
            ]),
            1
        );
        let paths: Vec<_> = shelf.items().iter().map(|i| i.path.clone()).collect();
        assert_eq!(paths, [p(r"C:\a\x.txt"), p(r"D:\b"), p(r"E:\c")]);
        assert!(shelf.remove(Path::new(r"C:\A\x.txt")));
        assert!(!shelf.remove(Path::new(r"C:\a\x.txt")));
        assert_eq!(shelf.len(), 2);
        shelf.clear();
        assert!(shelf.is_empty());
    }

    /// None is dropped for another: they came off the shelf without a word (#2879).
    #[test]
    fn every_item_stays_however_many_there_are() {
        let mut shelf = Shelf::default();
        shelf.add((0..5000).map(|n| (p(&format!("/f{n}")), false)));
        assert_eq!(shelf.add([(p("/one more"), false)]), 1);
        assert_eq!(shelf.len(), 5001);
        assert_eq!(shelf.items()[0].path, p("/f0"));
    }

    #[test]
    fn missing_items_stay_unless_moved_away() {
        let mut shelf = Shelf::default();
        shelf.add([
            (p(r"C:\kept"), false),
            (p(r"C:\gone"), false),
            (p(r"C:\moved"), false),
            (p(r"C:\now_dir"), false),
        ]);
        let moved: HashSet<String> = [folder_key(Path::new(r"C:\moved"))].into();
        let changed = shelf.apply_check(
            &[
                checked(r"C:\kept", Some(false)),
                checked(r"C:\gone", None),
                checked(r"C:\moved", None),
                checked(r"C:\now_dir", Some(true)),
            ],
            &moved,
        );
        assert!(changed);
        let state: Vec<_> = shelf
            .items()
            .iter()
            .map(|i| (i.path.clone(), i.missing, i.is_dir))
            .collect();
        assert_eq!(
            state,
            [
                (p(r"C:\kept"), false, false),
                (p(r"C:\gone"), true, false),
                (p(r"C:\now_dir"), false, true),
            ]
        );
        assert_eq!(shelf.present(), [p(r"C:\kept"), p(r"C:\now_dir")]);
        // Back again: no longer missing.
        shelf.apply_check(&[checked(r"C:\gone", Some(false))], &HashSet::new());
        assert!(!shelf.items()[1].missing);
    }

    /// #1648: a check of a full shelf took half a second on the UI thread, since every item
    /// looked its place up by making the keys of the others again. The work has to grow with the
    /// items, not with their square.
    #[test]
    fn applying_a_check_makes_no_keys() {
        const COUNT: usize = 300;
        let mut shelf = Shelf::default();
        shelf.add((0..COUNT).map(|n| (p(&format!(r"C:\f{n}")), false)));
        let found: Vec<_> = (0..COUNT)
            .map(|n| checked(&format!(r"C:\f{n}"), Some(n % 2 == 0)))
            .collect();
        crate::folder_views::KEY_CALLS.with(|calls| calls.set(0));
        shelf.apply_check(&found, &HashSet::new());
        let made = crate::folder_views::KEY_CALLS.with(std::cell::Cell::get);
        assert_eq!(made, 0, "the items have theirs");
        assert!(shelf.items()[0].is_dir && !shelf.items()[1].is_dir);
    }

    #[test]
    fn file_round_trip_skips_bad_items() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let file = dir.join("shelf.json");
        let mut shelf = Shelf::default();
        shelf.add([(p(r"C:\a b\c.txt"), false), (p(r"\\nas\share\d"), true)]);
        save(&file, &shelf).unwrap();
        assert_eq!(load(&file).unwrap(), shelf);
        std::fs::write(
            &file,
            br#"{"version":9,"later":true,"items":[{"path":"C:\\ok"},{"nope":1},{"path":"C:\\ok"}]}"#,
        )
        .unwrap();
        let loaded = load(&file).unwrap();
        assert_eq!(loaded.len(), 1, "bad and repeated items are skipped");
        assert!(!loaded.items()[0].is_dir);
        // What this version doesn't understand is written back as it was.
        save(&file, &loaded).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(r#""nope": 1"#), "{text}");
        assert!(text.contains(r#""later": true"#), "{text}");
        assert!(text.contains(r#""version": 9"#), "{text}");
        assert!(load(&dir.join("absent.json")).unwrap().is_empty());
        // A file that can't be read at all is copied aside, not lost to the next save.
        std::fs::write(&file, b"not json").unwrap();
        assert!(load(&file).unwrap().is_empty());
        let copies: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".unreadable-"))
            .collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(std::fs::read(copies[0].path()).unwrap(), b"not json");
    }
}

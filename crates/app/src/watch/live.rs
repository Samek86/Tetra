//! The watch list the window and the watch threads share.
//!
//! A burst is applied here, under the lock, before the thread changes the name it filters on.
//! A rename that would land on a path another row already has leaves the row missing and the
//! filter where it was.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use parking_lot::Mutex;

use super::model::{Book, Row, leaf_name, parent_of};
use super::model::{Burst, ChangeKind, Follow, Status, WatchJson, same_path};

/// One change ready to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Note {
    pub(crate) path: String,
    pub(crate) folder: String,
    pub(crate) file: bool,
    pub(crate) kind: ChangeKind,
    pub(crate) item: String,
}

/// A balloon could not be shown. The window draws a small notice instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Toast {
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) detail: String,
    pub(crate) path: String,
}

struct Hub {
    book: Book,
    next_gen: u64,
    /// `id` to the generation whose thread may still write this row.
    arms: HashMap<u64, u64>,
    notes: Vec<Note>,
    opens: Vec<String>,
    toast: Option<Toast>,
}

/// Shared with the watch threads. The window reads it when [`wake`](Self::wake) fires.
pub(crate) struct Shared {
    inner: Mutex<Hub>,
    wake_tx: flume::Sender<()>,
    /// The balloon showing now. A newer one makes the older query return cancelled.
    balloon: Arc<AtomicU64>,
}

impl Shared {
    pub(crate) fn new(wake_tx: flume::Sender<()>) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(Hub {
                book: Book::new(),
                next_gen: 0,
                arms: HashMap::new(),
                notes: Vec::new(),
                opens: Vec::new(),
                toast: None,
            }),
            wake_tx,
            balloon: Arc::new(AtomicU64::new(0)),
        })
    }

    pub(crate) fn wake(&self) {
        let _ = self.wake_tx.try_send(());
    }

    pub(crate) fn balloon_gen(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.balloon)
    }

    pub(crate) fn next_balloon(&self) -> u64 {
        self.balloon.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub(crate) fn rows(&self) -> Vec<Row> {
        self.inner.lock().book.rows().to_vec()
    }

    pub(crate) fn export(&self) -> Vec<WatchJson> {
        self.inner.lock().book.to_json()
    }

    pub(crate) fn replace_book(&self, book: Book) {
        self.inner.lock().book = book;
    }

    pub(crate) fn merge_saved(&self, rows: &[WatchJson], skip: &[String]) {
        self.inner.lock().book.merge(rows, skip);
    }

    pub(crate) fn ids(&self) -> Vec<u64> {
        self.inner.lock().book.ids()
    }

    /// A new generation for `id`. The previous one stops matching [`gen_live`](Self::gen_live).
    pub(crate) fn bump(&self, id: u64) -> Option<u64> {
        let mut hub = self.inner.lock();
        if hub.book.rows().iter().all(|row| row.id != id) {
            return None;
        }
        hub.next_gen = hub.next_gen.wrapping_add(1);
        let generation = hub.next_gen;
        hub.arms.insert(id, generation);
        drop(hub);
        Some(generation)
    }

    pub(crate) fn clear_arm(&self, id: u64) {
        self.inner.lock().arms.remove(&id);
    }

    pub(crate) fn gen_live(&self, id: u64, generation: u64) -> bool {
        self.inner.lock().arms.get(&id).copied() == Some(generation)
    }

    pub(crate) fn row_snapshot(&self, id: u64) -> Option<(String, bool, bool)> {
        self.inner
            .lock()
            .book
            .rows()
            .iter()
            .find_map(|row| (row.id == id).then(|| (row.path.clone(), row.subfolders, row.file)))
    }

    pub(crate) fn set_paused(&self, id: u64, paused: bool) -> bool {
        let mut hub = self.inner.lock();
        let Some(row) = hub.book.get_mut(id) else {
            return false;
        };
        row.paused = paused;
        if paused {
            row.status = Status::Paused;
        }
        drop(hub);
        true
    }

    pub(crate) fn is_paused(&self, id: u64) -> Option<bool> {
        self.inner
            .lock()
            .book
            .rows()
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.paused)
    }

    pub(crate) fn set_subfolders(&self, id: u64, on: bool) -> bool {
        let mut hub = self.inner.lock();
        let Some(row) = hub.book.get_mut(id) else {
            return false;
        };
        if row.file {
            return false;
        }
        row.subfolders = on;
        drop(hub);
        true
    }

    pub(crate) fn set_status(&self, id: u64, generation: u64, status: Status) {
        let mut hub = self.inner.lock();
        if hub.arms.get(&id).copied() != Some(generation) {
            return;
        }
        if let Some(row) = hub.book.get_mut(id)
            && !row.paused
        {
            row.status = status;
        }
    }

    pub(crate) fn mark_failed_if_watching(&self, id: u64) {
        let mut hub = self.inner.lock();
        if let Some(row) = hub.book.get_mut(id)
            && !row.paused
            && row.status == Status::Watching
        {
            row.status = Status::Failed;
        }
    }

    pub(crate) fn add_folder(&self, path: &str) -> Result<u64, super::model::AddFail> {
        self.inner.lock().book.add(path)
    }

    pub(crate) fn add_file(&self, path: &str) -> Result<u64, super::model::AddFail> {
        self.inner.lock().book.add_file(path)
    }

    pub(crate) fn remove(&self, id: u64) -> Option<String> {
        let mut hub = self.inner.lock();
        let path = hub
            .book
            .rows()
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.path.clone());
        hub.book.remove(id);
        hub.arms.remove(&id);
        path
    }

    pub(crate) fn take_notes(&self) -> Vec<Note> {
        std::mem::take(&mut self.inner.lock().notes)
    }

    pub(crate) fn queue_open(&self, path: String) {
        if path.is_empty() {
            return;
        }
        self.inner.lock().opens.push(path);
        self.wake();
    }

    pub(crate) fn take_opens(&self) -> Vec<String> {
        std::mem::take(&mut self.inner.lock().opens)
    }

    pub(crate) fn set_toast(&self, toast: Toast) {
        self.inner.lock().toast = Some(toast);
        self.wake();
    }

    pub(crate) fn take_toast(&self) -> Option<Toast> {
        self.inner.lock().toast.take()
    }

    /// `Some(leaf)` when a file watch should follow a rename. `None` keeps the current filter.
    pub(crate) fn emit_burst(
        &self,
        id: u64,
        generation: u64,
        burst: Burst,
        item: &str,
        follow: Follow,
    ) -> Option<String> {
        let when = unix_now();
        let built = {
            let mut hub = self.inner.lock();
            if hub.arms.get(&id).copied() != Some(generation) {
                return None;
            }
            let paused = hub
                .book
                .rows()
                .iter()
                .find(|row| row.id == id)
                .is_some_and(|row| row.paused);
            if paused {
                return None;
            }
            let renamed = match &follow {
                Follow::Renamed(new_path) => {
                    let clash = hub
                        .book
                        .rows()
                        .iter()
                        .any(|row| row.id != id && same_path(&row.path, new_path));
                    Some((new_path.clone(), clash))
                }
                Follow::Watching | Follow::Missing => None,
            };
            let row = hub.book.get_mut(id)?;
            let followed = apply_follow(row, &follow, renamed);
            row.last_ms = Some(when);
            row.last_kind = Some(burst.kind);
            if !item.is_empty() {
                row.last_name = Some(item.to_owned());
            }
            let file = row.file;
            let path = row.path.clone();
            let folder = if file { parent_of(&path) } else { path.clone() };
            let shown = if item.is_empty() {
                leaf_name(&path)
            } else {
                item.to_owned()
            };
            drop(hub);
            (
                Note {
                    path,
                    folder,
                    file,
                    kind: burst.kind,
                    item: shown,
                },
                followed,
            )
        };
        self.inner.lock().notes.push(built.0);
        self.wake();
        built.1
    }
}

fn apply_follow(row: &mut Row, follow: &Follow, renamed: Option<(String, bool)>) -> Option<String> {
    match follow {
        Follow::Renamed(_) => {
            let Some((new_path, clash)) = renamed else {
                row.status = Status::Missing;
                return None;
            };
            if clash {
                row.status = Status::Missing;
                None
            } else {
                row.path.clone_from(&new_path);
                row.status = Status::Watching;
                Some(leaf_name(&new_path))
            }
        }
        Follow::Missing => {
            row.status = Status::Missing;
            None
        }
        Follow::Watching => {
            row.status = Status::Watching;
            None
        }
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shared() -> Arc<Shared> {
        let (tx, _rx) = flume::unbounded();
        Shared::new(tx)
    }

    #[test]
    fn a_rename_follows_unless_another_row_has_that_path() {
        let shared = shared();
        let id = shared.add_file(r"C:\Work\a.txt").unwrap();
        let generation = shared.bump(id).unwrap();
        let burst = Burst::start(1, ChangeKind::Renamed);
        let leaf = shared.emit_burst(
            id,
            generation,
            burst,
            "b.txt",
            Follow::Renamed(r"C:\Work\b.txt".into()),
        );
        assert_eq!(leaf.as_deref(), Some("b.txt"));
        let rows = shared.rows();
        assert_eq!(rows[0].path, r"C:\Work\b.txt");
        assert_eq!(rows[0].status, Status::Watching);
        assert_eq!(rows[0].last_kind, Some(ChangeKind::Renamed));
        let notes = shared.take_notes();
        assert_eq!(notes.len(), 1);
        assert!(notes[0].file);
        assert_eq!(notes[0].item, "b.txt");

        let other = shared.add_file(r"C:\Work\c.txt").unwrap();
        let generation = shared.bump(id).unwrap();
        let again = shared.emit_burst(
            id,
            generation,
            burst,
            "c.txt",
            Follow::Renamed(r"C:\Work\c.txt".into()),
        );
        assert!(again.is_none());
        let row = shared.rows().into_iter().find(|row| row.id == id).unwrap();
        assert_eq!(row.status, Status::Missing);
        assert_eq!(row.path, r"C:\Work\b.txt");
        let _ = other;
    }

    #[test]
    fn a_missing_file_stays_listed_and_a_later_event_resumes_it() {
        let shared = shared();
        let id = shared.add_file(r"C:\Work\a.txt").unwrap();
        let generation = shared.bump(id).unwrap();
        let gone = Burst::start(1, ChangeKind::Removed);
        assert!(
            shared
                .emit_burst(id, generation, gone, "a.txt", Follow::Missing)
                .is_none()
        );
        assert_eq!(shared.rows()[0].status, Status::Missing);
        assert_eq!(shared.rows()[0].path, r"C:\Work\a.txt");
        let back = Burst::start(2, ChangeKind::Added);
        shared.emit_burst(id, generation, back, "a.txt", Follow::Watching);
        assert_eq!(shared.rows()[0].status, Status::Watching);
    }

    #[test]
    fn a_stale_generation_and_a_paused_row_are_ignored() {
        let shared = shared();
        let id = shared.add_folder(r"C:\Work").unwrap();
        let generation = shared.bump(id).unwrap();
        shared.set_paused(id, true);
        let burst = Burst::start(1, ChangeKind::Modified);
        assert!(
            shared
                .emit_burst(id, generation, burst, "a.txt", Follow::Watching)
                .is_none()
        );
        assert!(shared.take_notes().is_empty());
        shared.set_paused(id, false);
        let next = shared.bump(id).unwrap();
        assert!(
            shared
                .emit_burst(id, generation, burst, "a.txt", Follow::Watching)
                .is_none()
        );
        shared.emit_burst(id, next, burst, "a.txt", Follow::Watching);
        assert_eq!(shared.take_notes().len(), 1);
    }
}

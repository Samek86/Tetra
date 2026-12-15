//! The watch list for every window: what is watched, and the file it is kept in.
//!
//! The file is `%APPDATA%\Tetra\watches.json`, next to the settings. It is not `settings.json`
//! (that file has its own version). Read and write happen on a background thread.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, Task};
use serde::{Deserialize, Serialize};

use super::live::Shared;
use super::model::{AddFail, Book, MAX_WATCHES, Probe, Row, Status, WatchJson};
use crate::platform::folder_watch::{self, WatchThread};

/// A burst of edits becomes one write.
const SAVE_DELAY: Duration = Duration::from_millis(400);
const FILE_VERSION: u32 = 1;

/// Why a path was not added. The window shows the matching line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Banner {
    NotFolder,
    Missing,
    Dup,
    Limit,
    NotFile,
    FileMissing,
    AlreadyFile,
}

#[derive(Serialize, Deserialize)]
struct StoredFile {
    version: u32,
    watches: Vec<WatchJson>,
}

/// The app-wide list.
pub(crate) struct WatchStore {
    shared: Arc<Shared>,
    path: Option<PathBuf>,
    loaded: bool,
    edited: bool,
    /// Paths removed before the file was read: the file must not put them back.
    removed: Vec<String>,
    banner: Option<Banner>,
    running: Vec<(u64, WatchThread)>,
    window: Option<gpui::WindowHandle<super::window::WatchWindow>>,
    writer: Option<flume::Sender<Vec<WatchJson>>>,
    save_task: Option<Task<()>>,
    rx: flume::Receiver<()>,
}

struct GlobalWatch(Entity<WatchStore>);

impl Global for GlobalWatch {}

impl WatchStore {
    /// Creates the list and reads the file in the background. `None` keeps it in memory only
    /// (tests, benchmarks).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let (tx, rx) = flume::unbounded();
        let shared = Shared::new(tx);
        let store = cx.new(|cx| {
            let store = Self {
                shared,
                path: path.clone(),
                loaded: path.is_none(),
                edited: false,
                removed: Vec::new(),
                banner: None,
                running: Vec::new(),
                window: None,
                writer: None,
                save_task: None,
                rx,
            };
            store.listen(cx);
            store
        });
        cx.set_global(GlobalWatch(store.clone()));
        if let Some(path) = path {
            let (tx, rx) = flume::bounded::<Vec<WatchJson>>(1);
            crate::platform::spawn_thread("watch-load", move || {
                let rows = load(&path).unwrap_or_else(|err| {
                    log::warn!("folder watch: {err}");
                    Vec::new()
                });
                let _ = tx.send(rows);
            });
            let weak = store.downgrade();
            cx.spawn(async move |cx| {
                let Ok(rows) = rx.recv_async().await else {
                    return;
                };
                let _ = weak.update(cx, |store, cx| store.finish_loading(rows, cx));
            })
            .detach();
        }
        store
    }

    /// The app-wide list; in memory only if nothing set it up (GPUI tests).
    pub(crate) fn global(cx: &mut App) -> Entity<Self> {
        match cx.try_global::<GlobalWatch>() {
            Some(global) => global.0.clone(),
            None => Self::init(None, cx),
        }
    }

    pub(crate) fn rows(&self) -> Vec<Row> {
        self.shared.rows()
    }

    pub(crate) const fn banner(&self) -> Option<Banner> {
        self.banner
    }

    pub(crate) fn watching(&self) -> usize {
        self.shared
            .rows()
            .iter()
            .filter(|row| row.status == Status::Watching)
            .count()
    }

    pub(crate) fn remember_window(
        &mut self,
        window: gpui::WindowHandle<super::window::WatchWindow>,
    ) {
        self.window = Some(window);
    }

    pub(crate) fn window(&self) -> Option<gpui::WindowHandle<super::window::WatchWindow>> {
        self.window
    }

    pub(crate) fn clear_window(&mut self) {
        self.window = None;
    }

    /// A folder the buttons already know is a folder, or the active pane.
    pub(crate) fn add_folder(&mut self, path: &str, cx: &mut Context<Self>) {
        self.banner = None;
        match self.shared.add_folder(path) {
            Ok(id) => self.armed(id, cx),
            Err(AddFail::Dup) => self.banner = Some(Banner::Dup),
            Err(AddFail::Limit) => self.banner = Some(Banner::Limit),
            Err(AddFail::Bad) => self.banner = Some(Banner::NotFolder),
        }
        cx.notify();
    }

    /// One file. `probe` was read off the UI thread.
    pub(crate) fn add_probed(
        &mut self,
        path: &str,
        probe: Probe,
        file: bool,
        cx: &mut Context<Self>,
    ) {
        self.banner = None;
        let err = if file {
            match probe {
                Probe::Dir => Some(Banner::NotFile),
                Probe::Missing => Some(Banner::FileMissing),
                Probe::File | Probe::Unknown => None,
            }
        } else {
            match probe {
                Probe::File => Some(Banner::NotFolder),
                Probe::Missing => Some(Banner::Missing),
                Probe::Dir | Probe::Unknown => None,
            }
        };
        if let Some(banner) = err {
            self.banner = Some(banner);
            cx.notify();
            return;
        }
        let added = if file {
            self.shared.add_file(path)
        } else {
            self.shared.add_folder(path)
        };
        match added {
            Ok(id) => self.armed(id, cx),
            Err(AddFail::Dup) => {
                self.banner = Some(if file {
                    Banner::AlreadyFile
                } else {
                    Banner::Dup
                });
            }
            Err(AddFail::Limit) => self.banner = Some(Banner::Limit),
            Err(AddFail::Bad) => {
                self.banner = Some(if file {
                    Banner::NotFile
                } else {
                    Banner::NotFolder
                });
            }
        }
        cx.notify();
    }

    pub(crate) fn toggle_run(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(paused) = self.shared.is_paused(id) else {
            return;
        };
        self.shared.set_paused(id, !paused);
        if paused {
            self.arm(id);
        } else {
            self.halt(id);
        }
        self.changed(cx);
    }

    pub(crate) fn toggle_subfolders(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some((_, on, file)) = self.shared.row_snapshot(id) else {
            return;
        };
        if file {
            return;
        }
        if !self.shared.set_subfolders(id, !on) {
            return;
        }
        if self.shared.is_paused(id) == Some(false) {
            self.arm(id);
        }
        self.changed(cx);
    }

    pub(crate) fn delete(&mut self, id: u64, cx: &mut Context<Self>) {
        self.halt(id);
        if let Some(path) = self.shared.remove(id) {
            self.removed.push(path);
        }
        self.changed(cx);
    }

    fn armed(&mut self, id: u64, cx: &mut Context<Self>) {
        self.arm(id);
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.edited = true;
        self.schedule_save(cx);
        cx.notify();
    }

    fn arm(&mut self, id: u64) {
        self.halt(id);
        if self.shared.is_paused(id) == Some(true) {
            self.shared.set_paused(id, true);
            return;
        }
        let Some((path, subfolders, file)) = self.shared.row_snapshot(id) else {
            return;
        };
        let Some(generation) = self.shared.bump(id) else {
            return;
        };
        let Some(thread) = folder_watch::start(
            Arc::clone(&self.shared),
            id,
            generation,
            path,
            subfolders,
            file,
        ) else {
            self.shared.set_status(id, generation, Status::Failed);
            self.shared.clear_arm(id);
            self.shared.wake();
            return;
        };
        thread.mark_ready();
        self.running.push((id, thread));
    }

    fn halt(&mut self, id: u64) {
        self.shared.clear_arm(id);
        if let Some(pos) = self.running.iter().position(|(have, _)| *have == id) {
            let (_, thread) = self.running.remove(pos);
            thread.halt();
        }
    }

    fn arm_all(&mut self) {
        let ids = self.shared.ids();
        for id in ids {
            self.arm(id);
        }
    }

    fn listen(&self, cx: &mut Context<Self>) {
        let rx = self.rx.clone();
        cx.spawn(async move |this, cx| {
            loop {
                if rx.recv_async().await.is_err() {
                    break;
                }
                while rx.try_recv().is_ok() {}
                if this.update(cx, Self::on_wake).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn on_wake(&mut self, cx: &mut Context<Self>) {
        self.reap();
        let notes = self.shared.take_notes();
        if !notes.is_empty() {
            super::notify::show(&self.shared, &notes);
            self.schedule_save(cx);
        }
        for path in self.shared.take_opens() {
            super::reveal(&path, cx);
        }
        if let Some(toast) = self.shared.take_toast() {
            super::toast::show(toast, cx);
        }
        cx.notify();
    }

    fn reap(&mut self) {
        let done: Vec<u64> = self
            .running
            .iter()
            .filter(|(_, thread)| thread.finished())
            .map(|(id, _)| *id)
            .collect();
        for id in done {
            self.halt(id);
            self.shared.mark_failed_if_watching(id);
        }
    }

    fn finish_loading(&mut self, rows: Vec<WatchJson>, cx: &mut Context<Self>) {
        if self.edited {
            self.shared.merge_saved(&rows, &self.removed);
        } else {
            self.shared.replace_book(Book::from_json(&rows));
        }
        self.loaded = true;
        self.arm_all();
        cx.notify();
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if self.path.is_none() || !self.loaded {
            return;
        }
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |store, _| store.send_to_writer());
        }));
    }

    fn send_to_writer(&mut self) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let rows = self.shared.export();
        let writer = self.writer.get_or_insert_with(|| {
            let (tx, rx) = flume::unbounded::<Vec<WatchJson>>();
            crate::platform::spawn_thread("watch-save", move || {
                while let Ok(mut rows) = rx.recv() {
                    while let Ok(newer) = rx.try_recv() {
                        rows = newer;
                    }
                    if let Err(err) = save(&path, &rows) {
                        log::warn!("folder watch: {err}");
                    }
                }
            });
            tx
        });
        if writer.send(rows).is_err() {
            self.writer = None;
        }
    }
}

/// `%APPDATA%\Tetra\watches.json`, next to the settings.
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::roaming_file("watches.json")
}

fn load(path: &std::path::Path) -> Result<Vec<WatchJson>, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.to_string()),
    };
    let bytes = bytes
        .strip_prefix(&[0xEF, 0xBB, 0xBF])
        .unwrap_or(bytes.as_slice());
    let stored: StoredFile = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
    let _ = stored.version;
    Ok(stored.watches.into_iter().take(MAX_WATCHES).collect())
}

fn save(path: &std::path::Path, rows: &[WatchJson]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    }
    let stored = StoredFile {
        version: FILE_VERSION,
        watches: rows.to_vec(),
    };
    let json = serde_json::to_vec_pretty(&stored).map_err(|err| err.to_string())?;
    let tmp = path.with_extension("json.tmp");
    arke_core::fs::replace_file(path, &tmp, json).map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_list_without_the_file_field_still_loads() {
        let text = r#"{"version":1,"watches":[{"path":"C:\\Work"}]}"#;
        let stored: StoredFile = serde_json::from_str(text).unwrap();
        let book = Book::from_json(&stored.watches);
        assert_eq!(book.rows()[0].path, r"C:\Work");
        assert!(book.rows()[0].subfolders);
        assert!(!book.rows()[0].file);
        assert_eq!(book.rows()[0].status, Status::Watching);
    }
}

//! What the window does when asked: renaming, the attribute check boxes, the quick actions,
//! the checksum and closing.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use arke_core::EntryKind;
use arke_core::takeover::Target;
use gpui::{App, Context, Window};

use super::hash::hash_file;
use super::{CloseProperties, Counting, HashState, Msg, Properties, Tri, is_drive_root};
use crate::explorer::{Explorer, spawn_thread};
use crate::settings::SettingsStore;
use crate::shell::{FileOp, OpOutcome};

impl Properties {
    // ───────────────────────────── Name ─────────────────────────────

    pub(super) fn revert_name(&mut self, cx: &mut Context<Self>) {
        let name = self.name.clone();
        self.name_input
            .update(cx, |input, cx| input.set_text(name, cx));
        self.name_error = None;
        cx.notify();
    }

    /// Renames to what is typed, if that is a change. One rename at a time: Enter and the blur
    /// after it both land here, and a second commit from the same old path could rename
    /// whatever file has since taken that path.
    pub(super) fn commit_name(&mut self, cx: &mut Context<Self>) {
        if self.renaming {
            return;
        }
        let Some(row) = self.single().filter(|r| !is_drive_root(&r.path)) else {
            return;
        };
        let typed = self.name_input.read(cx).text().trim().to_owned();
        if typed.is_empty() || typed == self.name {
            return;
        }
        if let Some(problem) = crate::explorer::commit_problem(&typed) {
            self.name_error = Some(problem.to_string());
            cx.notify();
            return;
        }
        let from = row.path.clone();
        let to = from.with_file_name(&typed);
        let op = FileOp::Rename {
            path: from,
            new_name: typed,
        };
        let busy = row.path.clone();
        let shell = Arc::clone(&self.services.shell);
        let fs = Arc::clone(&self.services.fs);
        let tx = self.tx.clone();
        // Until it reports back — cancelled included — no second commit runs.
        self.renaming = true;
        spawn_thread("properties-rename", move || {
            // A folder being copied into keeps its name until that is done, as in the list.
            if crate::op_queue::is_being_filled(&*fs, &busy) {
                let why = crate::shell::failure_text(&crate::explorer::ops::still_busy(busy));
                let result = Err(why);
                let _ = tx.send(Msg::Renamed { op, to, result });
                return;
            }
            let (result, undo) = shell.file_op_undoable(&op, None);
            let result = match result {
                Ok(OpOutcome::Done) => Some(Ok(undo)),
                // Cancelled in Windows' own dialog (a name that is taken, say): nothing changed.
                Ok(OpOutcome::Cancelled) => None,
                Err(err) => Some(Err(err.to_string())),
            };
            let _ = tx.send(Msg::Renamed { op, to, result });
        });
    }

    // ───────────────────────────── Attributes ─────────────────────────────

    pub(crate) fn attribute(&self, bit: u32) -> Tri {
        let Some(loaded) = self.loaded.as_ref() else {
            return Tri::Off;
        };
        let have = loaded
            .rows
            .iter()
            .filter(|r| r.entry.attributes & bit != 0)
            .count();
        match have {
            0 => Tri::Off,
            n if n == loaded.rows.len() => Tri::On,
            _ => Tri::Mixed,
        }
    }

    /// A click on a check box: on for all unless it is on for all already. With "apply to items
    /// inside" on, folders pass it on to everything in them. A click while the last change is
    /// still running cancels that one: toggles apply in click order, never racing each other
    /// over the same tree.
    pub(super) fn toggle_attribute(&mut self, bit: u32, cx: &mut Context<Self>) {
        let on = self.attribute(bit) != Tri::On;
        let recursive = self.recursive;
        let Some(loaded) = self.loaded.as_mut() else {
            return;
        };
        let before: Vec<u32> = loaded.rows.iter().map(|r| r.entry.attributes).collect();
        let roots: Vec<AttrRoot> = loaded
            .rows
            .iter()
            .map(|r| AttrRoot {
                path: r.path.clone(),
                dir: r.entry.is_dir_like(),
                link: matches!(r.entry.kind, EntryKind::Link { .. }),
            })
            .collect();
        for row in &mut loaded.rows {
            if on {
                row.entry.attributes |= bit;
            } else {
                row.entry.attributes &= !bit;
            }
        }
        self.attr_error = None;
        self.attr_generation += 1;
        let generation = self.attr_generation;
        self.attr_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.attr_cancel = Arc::clone(&cancel);
        let (set, clear) = if on { (bit, 0) } else { (0, bit) };
        let shell = Arc::clone(&self.services.shell);
        let fs = Arc::clone(&self.services.fs);
        let lock = Arc::clone(&self.attr_lock);
        let tx = self.tx.clone();
        spawn_thread("properties-attributes", move || {
            // One change at a time: the cancelled one stops between batches, then this runs.
            let _guard = lock.lock();
            let result = apply_attributes(&*fs, roots, recursive, &cancel, &|paths| {
                shell
                    .set_attributes(paths, set, clear)
                    .map_err(|e| e.to_string())
            });
            let _ = tx.send(Msg::Attribute {
                generation,
                before,
                result,
            });
        });
        cx.notify();
    }

    // ───────────────────────────── Actions ─────────────────────────────

    pub(super) fn stop_counting(&mut self, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::Relaxed);
        self.counting = Counting::Stopped;
        cx.notify();
    }

    /// Windows' "Choose another app" dialog (opens the file with the pick); afterwards the name
    /// is read again.
    pub(super) fn change_app(&mut self, window: &Window) {
        let Some(row) = self.single() else {
            return;
        };
        let path = row.path.clone();
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        let owner = Explorer::owner_from(window);
        spawn_thread("properties-open-with", move || {
            let result = shell
                .choose_app(&path, owner)
                .map(|()| shell.default_app(&path))
                .map_err(|e| e.to_string());
            let _ = tx.send(Msg::App(result));
        });
    }

    /// "Change...": Windows' chooser for the default app of this file type, which opens nothing;
    /// afterwards the name is read again.
    pub(super) fn change_default_app(&mut self, window: &Window) {
        let Some(row) = self.single() else {
            return;
        };
        let path = row.path.clone();
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        let owner = Explorer::owner_from(window);
        spawn_thread("properties-default-app", move || {
            let result = shell
                .set_default_app(&path, owner)
                .map(|()| shell.default_app(&path))
                .map_err(|e| e.to_string());
            let _ = tx.send(Msg::App(result));
        });
    }

    pub(super) fn windows_properties(&self, window: &Window) {
        let paths: Vec<PathBuf> = self.targets.iter().map(|(p, _)| p.clone()).collect();
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        let owner = Explorer::owner_from(window);
        spawn_thread("properties-native", move || {
            let result = shell
                .show_properties(&paths, owner)
                .map_err(|e| e.to_string());
            let _ = tx.send(Msg::Native(result));
        });
    }

    /// Shows `path` in Arke: its folder in the window used last, with the item selected.
    pub(crate) fn reveal(path: &Path, cx: &mut Context<Self>) {
        let (folder, select) = match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => (
                parent.to_path_buf(),
                vec![Arc::<str>::from(name.to_string_lossy().as_ref())],
            ),
            _ => (path.to_path_buf(), Vec::new()),
        };
        cx.defer(move |cx| show_in_arke(folder, select, false, cx));
    }

    /// "Open": a file with its program, a folder or drive in Arke.
    pub(crate) fn open_item(&self, cx: &mut Context<Self>) {
        let Some(row) = self.single() else {
            return;
        };
        let path = row.path.clone();
        if row.entry.is_dir_like() {
            cx.defer(move |cx| show_in_arke(path, Vec::new(), false, cx));
            return;
        }
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        spawn_thread("properties-open", move || {
            let result = shell.open(&path, None).map_err(|e| e.to_string());
            let _ = tx.send(Msg::Action(result));
        });
    }

    /// "Open in new tab": the folder, in a tab of the window used last.
    pub(crate) fn open_in_new_tab(&self, cx: &mut Context<Self>) {
        if let Some(row) = self.single() {
            let path = row.path.clone();
            cx.defer(move |cx| show_in_arke(path, Vec::new(), true, cx));
        }
    }

    /// "Copy path": quoted, one per line, as the menu does.
    pub(crate) fn copy_path(&self) {
        let text = self
            .targets
            .iter()
            .map(|(p, _)| format!("\"{}\"", p.display()))
            .collect::<Vec<_>>()
            .join("\r\n");
        self.copy_text(text);
    }

    pub(super) fn copy_text(&self, text: String) {
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        spawn_thread("properties-copy", move || {
            let result = shell.set_clipboard_text(&text).map_err(|e| e.to_string());
            let _ = tx.send(Msg::Action(result));
        });
    }

    /// Pins the folder (or drive) to the favorites, or takes it off them.
    pub(crate) fn toggle_favorite(&self, cx: &mut Context<Self>) {
        let (Some(row), Some(loaded)) = (self.single(), self.loaded.as_ref()) else {
            return;
        };
        let path = row.path.clone();
        let places = loaded.places.clone();
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |s| {
                    s.toggle_pin(&path, &places);
                },
                cx,
            );
        });
    }

    pub(super) fn is_favorite(&self, cx: &mut App) -> bool {
        let (Some(row), Some(loaded)) = (self.single(), self.loaded.as_ref()) else {
            return false;
        };
        SettingsStore::global(cx)
            .read(cx)
            .settings
            .is_pinned(&row.path, &loaded.places)
    }

    /// Removes the internet mark.
    pub(crate) fn unblock(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.single() else {
            return;
        };
        let path = row.path.clone();
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        self.unblock_error = None;
        spawn_thread("properties-unblock", move || {
            let result = shell.unblock(&path).map_err(|e| e.to_string());
            let _ = tx.send(Msg::Unblocked(result));
        });
        cx.notify();
    }

    /// Starts the SHA-256 of the file. Reads it in pieces, so it can be cancelled.
    pub(crate) fn start_hash(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self
            .single()
            .filter(|r| !r.entry.is_dir_like() && !r.entry.is_cloud_placeholder())
        else {
            return;
        };
        if matches!(self.hash, HashState::Running(_)) {
            return;
        }
        let path = row.path.clone();
        let total = row.entry.size;
        let fs = Arc::clone(&self.services.fs);
        let tx = self.tx.clone();
        self.hash_cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.hash_cancel = Arc::clone(&cancel);
        self.hash = HashState::Running(0);
        spawn_thread("properties-hash", move || {
            let state = match hash_file(&*fs, &path, total, &cancel, &mut |percent| {
                let _ = tx.send(Msg::Hash(HashState::Running(percent)));
            }) {
                Ok(Some(hex)) => HashState::Done(hex),
                // Cancelled: the window already knows.
                Ok(None) => return,
                Err(err) => HashState::Failed(err.to_string()),
            };
            let _ = tx.send(Msg::Hash(state));
        });
        cx.notify();
    }

    pub(crate) fn cancel_hash(&mut self, cx: &mut Context<Self>) {
        self.hash_cancel.store(true, Ordering::Relaxed);
        if matches!(self.hash, HashState::Running(_)) {
            self.hash = HashState::Idle;
        }
        cx.notify();
    }

    pub(super) fn close(
        &mut self,
        _: &CloseProperties,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.close_window(window);
    }

    /// Closes the window; a folder still being counted, and an attribute change still running
    /// over a big tree, stop with it.
    pub(super) fn close_window(&self, window: &mut Window) {
        self.cancel.store(true, Ordering::Relaxed);
        self.hash_cancel.store(true, Ordering::Relaxed);
        self.attr_cancel.store(true, Ordering::Relaxed);
        window.remove_window();
    }
}

/// Brings Arke's window used last to the front on `folder`, with `select` selected; `new_tab`
/// opens it in a tab of its own.
fn show_in_arke(folder: PathBuf, select: Vec<Arc<str>>, new_tab: bool, cx: &mut App) {
    let last = cx
        .try_global::<crate::workspace::LastActiveWindow>()
        .and_then(|l| l.0)
        .and_then(|w| w.downcast::<crate::workspace::Workspace>());
    let window = last.or_else(|| {
        cx.windows()
            .into_iter()
            .rev()
            .find_map(|w| w.downcast::<crate::workspace::Workspace>())
    });
    let Some(window) = window else {
        return;
    };
    let _ = window.update(cx, |workspace, window, cx| {
        if new_tab {
            workspace.open_tab(folder, usize::MAX, true, window, cx);
        } else {
            workspace.open_external(Target::Folder(folder), select, window, cx);
        }
        window.activate_window();
    });
}

/// One item an attribute change starts from.
struct AttrRoot {
    path: PathBuf,
    /// A folder (or a link to one): with "apply to items inside", everything in it follows.
    dir: bool,
    /// A link: a walk from an ancestor folder skips links, so a selected link is never covered
    /// by that ancestor and stays a root of its own.
    link: bool,
}

/// Paths handed to the shell at a time while a tree is walked: a huge tree is applied as it is
/// walked, in batches this size, instead of gathering every path first.
const ATTR_BATCH: usize = 512;

/// The roots with overlaps taken out: the same item twice once, and — when the change reaches
/// inside folders — an item inside a selected folder once, through that folder's walk (a
/// selected link excepted: the walk skips links, so it is set as itself). Without reaching
/// inside, an ancestor and its descendant are both roots: each is set as itself.
fn dedupe_roots(roots: Vec<AttrRoot>, recursive: bool) -> Vec<AttrRoot> {
    // Sorted by path parts, a folder stands before everything in it and its whole subtree is
    // one run (a sibling like `a0` does not split `a` from `a\z`); of the same path, the
    // folder, then the plain item, stands first and is the one kept.
    let mut keyed: Vec<(String, Vec<String>, AttrRoot)> = roots
        .into_iter()
        .map(|root| {
            let key = arke_core::path::key(&root.path);
            let parts = key
                .split(['\\', '/'])
                .map(str::to_owned)
                .collect::<Vec<String>>();
            (key, parts, root)
        })
        .collect();
    keyed.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(b.2.dir.cmp(&a.2.dir))
            .then(a.2.link.cmp(&b.2.link))
    });
    let mut kept: Vec<AttrRoot> = Vec::new();
    // Keys of the kept folders that may still cover what follows, outermost first.
    let mut ancestors: Vec<String> = Vec::new();
    let mut last_key: Option<String> = None;
    for (key, _, root) in keyed {
        if last_key.as_deref() == Some(key.as_str()) {
            continue;
        }
        last_key = Some(key.clone());
        while ancestors
            .last()
            .is_some_and(|ancestor| !arke_core::path::key_within(&key, ancestor))
        {
            ancestors.pop();
        }
        if recursive && !root.link && !ancestors.is_empty() {
            continue;
        }
        if recursive && root.dir {
            ancestors.push(key);
        }
        kept.push(root);
    }
    kept
}

/// Applies `apply` to the roots and, when `recursive`, to everything inside the folders
/// among them (links inside are not followed, as before). The
/// tree is walked and applied in batches of [`ATTR_BATCH`], so a huge tree neither gathers
/// every path in memory nor waits to start; `cancel` stops the walk between batches (what is
/// gathered but not yet applied is dropped). `Ok(true)` when everything was done, `Ok(false)`
/// when cancelled partway. Background thread.
fn apply_attributes(
    fs: &dyn arke_core::Fs,
    roots: Vec<AttrRoot>,
    recursive: bool,
    cancel: &AtomicBool,
    apply: &dyn Fn(&[PathBuf]) -> Result<(), String>,
) -> Result<bool, String> {
    let roots = dedupe_roots(roots, recursive);
    let mut batch: Vec<PathBuf> = Vec::with_capacity(ATTR_BATCH);
    // Applies what is gathered; `false` when cancelled instead.
    let flush = |batch: &mut Vec<PathBuf>| -> Result<bool, String> {
        if cancel.load(Ordering::Relaxed) {
            return Ok(false);
        }
        if !batch.is_empty() {
            apply(batch)?;
            batch.clear();
        }
        Ok(true)
    };
    for root in &roots {
        batch.push(root.path.clone());
        if batch.len() == ATTR_BATCH && !flush(&mut batch)? {
            return Ok(false);
        }
    }
    if recursive {
        for root in roots.iter().filter(|root| root.dir) {
            let mut stack = vec![root.path.clone()];
            while let Some(dir) = stack.pop() {
                if cancel.load(Ordering::Relaxed) {
                    return Ok(false);
                }
                let Ok(entries) = fs.read_dir(&dir) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = dir.join(&*entry.name);
                    match entry.kind {
                        EntryKind::Dir => {
                            stack.push(path.clone());
                            batch.push(path);
                        }
                        EntryKind::File => batch.push(path),
                        EntryKind::Link { .. } => {}
                    }
                    if batch.len() == ATTR_BATCH && !flush(&mut batch)? {
                        return Ok(false);
                    }
                }
            }
        }
    }
    flush(&mut batch)
}

#[cfg(test)]
mod tests {
    use parking_lot::Mutex;

    use arke_core::Entry;
    use arke_core::fake::FakeFs;

    use super::*;

    fn root(path: &str, dir: bool, link: bool) -> AttrRoot {
        AttrRoot {
            path: PathBuf::from(path),
            dir,
            link,
        }
    }

    fn paths(roots: &[AttrRoot]) -> Vec<PathBuf> {
        roots.iter().map(|r| r.path.clone()).collect()
    }

    /// Overlapping roots are set once: an item inside a selected folder comes through the
    /// folder's walk, the same item twice is one root, and a sibling whose name sorts between
    /// the folder and its contents (`/a0` between `/a` and `/a/z`) does not break the cover.
    /// A selected link inside the folder stays: the walk skips links. Without reaching inside,
    /// ancestor and descendant are both set as themselves.
    #[test]
    fn overlapping_roots_are_set_once() {
        let roots = || {
            vec![
                root("/a/z", true, false),
                root("/a", true, false),
                root("/a0", true, false),
                root("/a/f.txt", false, false),
                root("/a", true, false),
                root("/a/link", true, true),
                root("/b.txt", false, false),
            ]
        };
        assert_eq!(
            paths(&dedupe_roots(roots(), true)),
            vec![
                PathBuf::from("/a"),
                PathBuf::from("/a/link"),
                PathBuf::from("/a0"),
                PathBuf::from("/b.txt"),
            ]
        );
        assert_eq!(
            paths(&dedupe_roots(roots(), false)),
            vec![
                PathBuf::from("/a"),
                PathBuf::from("/a/f.txt"),
                PathBuf::from("/a/link"),
                PathBuf::from("/a/z"),
                PathBuf::from("/a0"),
                PathBuf::from("/b.txt"),
            ],
            "only the exact duplicate goes"
        );
    }

    fn entry(name: &str, kind: EntryKind) -> Entry {
        Entry::new(name, kind, 1, None, 0)
    }

    /// A big tree is applied as it is walked, in bounded batches — not gathered whole first —
    /// and an item selected both as itself and through its folder is applied once.
    #[test]
    fn a_tree_is_applied_in_batches_as_it_is_walked() {
        let fs = FakeFs::new();
        let files: Vec<Entry> = (0..ATTR_BATCH + 10)
            .map(|i| entry(&format!("f{i}.txt"), EntryKind::File))
            .collect();
        fs.insert_dir("/r", files);
        let calls: Mutex<Vec<Vec<PathBuf>>> = Mutex::new(Vec::new());
        let cancel = AtomicBool::new(false);
        let done = apply_attributes(
            &*fs,
            vec![root("/r", true, false), root("/r/f0.txt", false, false)],
            true,
            &cancel,
            &|paths| {
                calls.lock().push(paths.to_vec());
                Ok(())
            },
        )
        .unwrap();
        assert!(done);
        let calls = calls.lock();
        assert_eq!(calls.len(), 2, "bounded batches, not one huge call");
        assert_eq!(calls[0].len(), ATTR_BATCH);
        let mut all: Vec<PathBuf> = calls.iter().flatten().cloned().collect();
        drop(calls);
        assert_eq!(all.len(), ATTR_BATCH + 11, "the folder and its files");
        all.sort();
        all.dedup();
        assert_eq!(all.len(), ATTR_BATCH + 11, "nothing applied twice");
    }

    /// Cancelling stops the walk between batches: nothing more is applied, and what was
    /// gathered but not yet applied is dropped. Already cancelled, nothing runs at all.
    #[test]
    fn cancelling_stops_the_walk() {
        let fs = FakeFs::new();
        let files: Vec<Entry> = (0..ATTR_BATCH * 3)
            .map(|i| entry(&format!("f{i}.txt"), EntryKind::File))
            .collect();
        fs.insert_dir("/r", files);
        let cancel = Arc::new(AtomicBool::new(false));
        let calls: Mutex<Vec<usize>> = Mutex::new(Vec::new());
        let stop = Arc::clone(&cancel);
        let done = apply_attributes(
            &*fs,
            vec![root("/r", true, false)],
            true,
            &cancel,
            &|paths| {
                calls.lock().push(paths.len());
                stop.store(true, Ordering::Relaxed);
                Ok(())
            },
        )
        .unwrap();
        assert!(!done, "stopped partway");
        assert_eq!(*calls.lock(), vec![ATTR_BATCH], "one batch, then no more");

        let calls: Mutex<Vec<usize>> = Mutex::new(Vec::new());
        let done = apply_attributes(
            &*fs,
            vec![root("/r", true, false)],
            true,
            &AtomicBool::new(true),
            &|paths| {
                calls.lock().push(paths.len());
                Ok(())
            },
        )
        .unwrap();
        assert!(!done);
        assert!(calls.lock().is_empty(), "nothing applied");
    }
}

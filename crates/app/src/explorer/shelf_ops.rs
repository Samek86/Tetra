//! The tab's side of the shelf (`shelf.rs`): adding the selection, and "Copy here" / "Move here"
//! into the current folder.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{Context, Window};
use rust_i18n::t;

use super::{AddToShelf, Explorer};
use crate::shelf::ShelfStore;

impl Explorer {
    /// Selected items (or search results) with whether each is a folder.
    fn shelf_targets(&self) -> Vec<(PathBuf, bool)> {
        if self.search.mode {
            return self.selected_hit_items();
        }
        let (Some(model), Some(view)) = (self.model.as_ref(), self.view()) else {
            return Vec::new();
        };
        view.iter()
            .filter(|e| self.selection.contains(&e.name))
            .map(|e| (model.path.join(&*e.name), e.is_dir_like()))
            .collect()
    }

    /// "Add to shelf": puts the selection on the shelf (paths only).
    pub(super) fn add_to_shelf(&mut self, _: &AddToShelf, _: &mut Window, cx: &mut Context<Self>) {
        self.add_selection_to_shelf(cx);
    }

    fn add_selection_to_shelf(&mut self, cx: &mut Context<Self>) {
        let targets = self.shelf_targets();
        self.add_paths_to_shelf(targets, cx);
    }

    /// Puts these items on the shelf and says how many were new.
    pub(super) fn add_paths_to_shelf(
        &mut self,
        targets: Vec<(PathBuf, bool)>,
        cx: &mut Context<Self>,
    ) {
        if targets.is_empty() {
            return;
        }
        let count = targets.len();
        let added = ShelfStore::global(cx).update(cx, |s, cx| s.add(targets, cx));
        self.notice.text = Some(if added == 0 {
            tn!("shelf.already", count).into_owned()
        } else {
            tn!("shelf.added", added).into_owned()
        });
        cx.emit(super::ExplorerEvent::ShowShelf);
        cx.notify();
    }

    /// Ctrl+Shift+R and the menu: the live preview for the selection, in list order.
    pub(super) fn start_batch_rename(
        &mut self,
        _: &super::BatchRename,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_batch_rename(cx);
    }

    pub(super) fn open_batch_rename(&mut self, cx: &mut Context<Self>) {
        self.open_batch_rename_preset(None, cx);
    }

    /// [`Self::open_batch_rename`] with a starting pattern (the help-capture hook only).
    pub(super) fn open_batch_rename_preset(
        &mut self,
        template: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        use std::time::UNIX_EPOCH;
        if self.search.mode {
            let hits = self.selected_hit_items();
            let Some(dir) = hits
                .first()
                .and_then(|(path, _)| path.parent().map(std::path::Path::to_path_buf))
            else {
                return;
            };
            if hits
                .iter()
                .any(|(path, _)| path.parent() != Some(dir.as_path()))
            {
                return;
            }
            let sources = hits
                .into_iter()
                .filter_map(|(path, is_dir)| {
                    let name = path.file_name()?.to_string_lossy().into_owned();
                    Some(crate::rename_batch::Source {
                        name,
                        is_dir,
                        modified: None,
                    })
                })
                .collect::<Vec<_>>();
            if sources.is_empty() {
                return;
            }
            crate::rename_batch::open(dir, sources, std::collections::HashSet::new(), template, cx);
            return;
        }
        let sources: Vec<_> = {
            let Some(view) = self.view() else {
                return;
            };
            view.iter()
                .filter(|entry| self.selection.contains(&entry.name))
                .map(|entry| crate::rename_batch::Source {
                    name: entry.name.to_string(),
                    is_dir: entry.is_dir_like(),
                    modified: entry.modified.and_then(|time| {
                        time.duration_since(UNIX_EPOCH)
                            .ok()
                            .and_then(|d| i64::try_from(d.as_secs()).ok())
                    }),
                })
                .collect()
        };
        if sources.is_empty() {
            return;
        }
        let Some(dir) = self.current_path().map(std::path::Path::to_path_buf) else {
            return;
        };
        let existing = self.view().map_or_default(|view| {
            view.iter()
                .map(|entry| entry.name.to_lowercase())
                .collect::<std::collections::HashSet<_>>()
        });
        crate::rename_batch::open(dir, sources, existing, template, cx);
    }

    /// Writes the names the preview accepted. One undo covers the whole batch.
    pub(crate) fn apply_batch_rename(
        &mut self,
        items: Vec<(std::path::PathBuf, String)>,
        cx: &mut Context<Self>,
    ) {
        if items.is_empty() {
            return;
        }
        let dest = items
            .first()
            .and_then(|(path, _)| path.parent().map(std::path::Path::to_path_buf));
        let select: Vec<std::sync::Arc<str>> = items
            .iter()
            .map(|(_, name)| std::sync::Arc::from(name.as_str()))
            .collect();
        let follow = dest.map_or_else(super::ops::OpFollowUp::default, |dir| {
            super::ops::OpFollowUp::select_in(dir, select)
        });
        self.run_op(crate::shell::FileOp::RenameMany { items }, follow, cx);
    }

    /// "Copy here" / "Move here": the shelf's items that still exist into the current folder.
    /// Moved items leave the shelf once the move is done; copies stay for the next folder.
    pub(crate) fn shelf_to_here(&mut self, is_move: bool, cx: &mut Context<Self>) {
        let Some(dest) = self.current_path().map(PathBuf::from) else {
            return;
        };
        let store = ShelfStore::global(cx);
        let paths = store.read(cx).shelf().present();
        // Items already in this folder stay put; the rest go.
        let paths: Vec<PathBuf> = paths
            .into_iter()
            .filter(|p| p.parent() != Some(dest.as_path()) && !dest.starts_with(p))
            .collect();
        if paths.is_empty() {
            self.notice.text = Some(t!("shelf.nothing_to_do").into_owned());
            cx.notify();
            return;
        }
        if is_move {
            store.update(cx, |s, _| s.note_moving(&paths));
        }
        self.run_told_transfer(paths, dest, is_move, cx);
    }

    /// Items dragged onto the Shelf row.
    pub(crate) fn add_dropped_to_shelf(
        &mut self,
        items: Vec<(PathBuf, bool)>,
        cx: &mut Context<Self>,
    ) {
        self.add_paths_to_shelf(items, cx);
    }

    /// Paths dragged from item `ix` (see `drag_paths`) with whether each is a folder. Read from
    /// the list shown, so nested rows of the Details tree (named by relative path) count too.
    pub(crate) fn drag_items(&self, ix: usize) -> Vec<(PathBuf, bool)> {
        if self.search.mode {
            return self.search_drag_items(ix);
        }
        let (Some(model), Some(view)) = (self.model.as_ref(), self.view()) else {
            return Vec::new();
        };
        if !view
            .get(ix)
            .is_some_and(|e| self.selection.contains(&e.name))
        {
            return self.path_at(ix).into_iter().collect();
        }
        view.iter()
            .filter(|e| self.selection.contains(&e.name))
            .map(|e| (model.path.join(&*e.name), e.is_dir_like()))
            .collect()
    }

    /// After a file operation: items on the shelf may have moved or been deleted.
    pub(super) fn recheck_shelf(&self, cx: &mut Context<Self>) {
        let fs = Arc::clone(&self.services.fs);
        ShelfStore::global(cx).update(cx, |s, cx| s.recheck(fs, cx));
    }
}

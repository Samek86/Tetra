//! The folder tree column: a Windows Explorer-style navigation tree beside the panes.
//!
//! One tree for the window, following the active pane's folder: it opens the folders down to it
//! and highlights it, and clicking a folder opens it in the active pane. The column is off by
//! default (Ctrl+Shift+E). Its open folders and listed subfolders are the sidebar's `Tree`, so a
//! folder opened here is open there too.

use gpui::{AnyElement, Context, Window};

use super::Workspace;
use crate::settings::SettingsStore;
use crate::theme;

impl Workspace {
    /// Ctrl+Shift+E: the setting is kept, so the next window starts the same way.
    pub(super) fn toggle_folder_tree(
        &mut self,
        _: &super::ToggleFolderTree,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_shown = SettingsStore::global(cx).read(cx).settings.show_folder_tree;
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| settings.show_folder_tree = !settings.show_folder_tree,
                cx,
            );
        });
        // Hiding the column the keyboard is in gives the keyboard back to the folder.
        if was_shown && self.sidebar.read(cx).panel_focus.is_focused(window) {
            self.focus_active(window, cx);
        }
    }

    /// The tree column between the left column and the panes (`render_body`). The sidebar draws
    /// it: the tree's state, lazy listing, following and row actions are its own.
    pub(super) fn render_folder_tree(&self, cx: &mut Context<Self>) -> AnyElement {
        self.sidebar
            .update(cx, |sidebar, cx| sidebar.folder_tree(cx))
    }

    /// The panel is on: open the tree down to the active pane's folder, whatever `sidebar_follow`
    /// says. Following is the point of the panel, so its own scheduling ignores that setting;
    /// `Sidebar::follow` still leaves folders the user opened alone.
    pub(super) fn schedule_folder_tree_follow(&self, cx: &mut Context<Self>) {
        if !theme::folder_tree_open() {
            return;
        }
        let Some(here) = self.sidebar.read(cx).here(cx) else {
            // A page covers the folder: the tree stays where it was.
            return;
        };
        let places = std::sync::Arc::clone(&self.active_view().read(cx).places);
        self.sidebar.update(cx, |sidebar, cx| {
            sidebar.schedule_panel_follow(here, &places, cx);
        });
    }
}

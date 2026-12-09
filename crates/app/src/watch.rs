//! Folder and file watch (Ctrl+Shift+W).
//!
//! The list is watched only while Tetra is running. There is no tray icon. A change is a shell
//! balloon, the same notice Maguro uses; if that cannot be shown, a small window is.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

pub(crate) mod live;
pub(crate) mod model;
mod notify;
mod store;
mod toast;
pub(crate) mod window;

use std::path::{Path, PathBuf};

use gpui::TitlebarOptions;
use gpui::{
    App, KeyBinding, Window, WindowBounds, WindowOptions, actions, point, prelude::*, px, size,
};

pub(crate) use store::{WatchStore, default_path};

use model::canon_path;
use store::WatchStore as Store;
use window::WatchWindow;

const CONTEXT: &str = "FolderWatch";
const WIDTH: f32 = 760.;
const HEIGHT: f32 = 440.;
const MIN_WIDTH: f32 = 640.;
const MIN_HEIGHT: f32 = 360.;

actions!(folder_watch, [CloseWatch, NextStop, PrevStop]);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", CloseWatch, ctx),
        KeyBinding::new("tab", NextStop, ctx),
        KeyBinding::new("shift-tab", PrevStop, ctx),
    ]);
}

/// A filesystem folder or file. Shell places and remote paths are not.
pub(crate) fn is_watchable(path: &Path) -> bool {
    canon_path(&path.to_string_lossy()).is_some()
}

/// Opens the watch window, or brings it forward when it is already open.
pub(crate) fn open(cx: &mut App) {
    let store = Store::global(cx);
    if let Some(open) = store.read(cx).window()
        && open
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        return;
    }
    let source = cx
        .active_window()
        .and_then(|handle| handle.update(cx, |_, window, _| window.bounds()).ok());
    let origin = source.map_or_else(|| point(px(80.), px(80.)), |bounds| bounds.origin);
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui::Bounds {
                origin,
                size: size(px(WIDTH), px(HEIGHT)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(rust_i18n::t!("watch.title").into()),
                appears_transparent: true,
                ..Default::default()
            }),
            focus: true,
            window_min_size: Some(size(px(MIN_WIDTH), px(MIN_HEIGHT))),
            window_background: if crate::theme::mica() {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            },
            ..Default::default()
        },
        |window, cx| {
            if let Some(hwnd) = crate::shell::window_ref(window) {
                crate::platform::sys::label_app_window(hwnd);
            }
            cx.new(|cx| WatchWindow::new(window, cx))
        },
    );
    match opened {
        Ok(handle) => store.update(cx, |store, _| store.remember_window(handle)),
        Err(err) => log::error!("cannot open the folder watch: {err:#}"),
    }
}

/// A notification click: the folder in a new tab, or the file's folder with the file selected.
pub(crate) fn reveal(path: &str, cx: &mut App) {
    let Some(path) = canon_path(path) else {
        return;
    };
    let rows = Store::global(cx).read(cx).rows();
    let file = rows
        .iter()
        .find(|row| row.file && model::same_path(&row.path, &path));
    let (folder, select) = if let Some(row) = file {
        let folder = model::parent_of(&row.path);
        let name = model::leaf_name(&row.path);
        (folder, Some(name))
    } else {
        (path, None)
    };
    let Some(window) = crate::app_windows::last_window(cx) else {
        return;
    };
    let _ = window.update(cx, |workspace, window, cx| {
        open_in_new_tab(workspace, window, cx, &folder, select);
        window.activate_window();
    });
}

fn open_in_new_tab(
    workspace: &mut crate::workspace::Workspace,
    window: &mut Window,
    cx: &mut gpui::Context<crate::workspace::Workspace>,
    folder: &str,
    select: Option<String>,
) {
    let folder = PathBuf::from(folder);
    workspace.open_tab(folder.clone(), usize::MAX, true, window, cx);
    if let Some(name) = select {
        let view = workspace.active_view().clone();
        view.update(cx, |explorer, cx| {
            explorer.select_in_folder(&folder, vec![std::sync::Arc::<str>::from(name)], cx);
        });
    }
}

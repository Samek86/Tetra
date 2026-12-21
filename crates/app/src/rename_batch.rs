//! Batch rename with a live preview (Ctrl+Shift+R).
//!
//! The list on the right updates as the plan changes. Nothing is renamed until Apply, and a
//! name that collides, is illegal, or would swap with another selected item stays put.

mod model;
mod window;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, actions, point, prelude::*, size,
};

pub(crate) use model::Source;

use window::RenameWindow;

const CONTEXT: &str = "BatchRename";
const WIDTH: f32 = 1024.;
const HEIGHT: f32 = 600.;

actions!(batch_rename, [CloseRename, ApplyRename]);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", CloseRename, ctx),
        KeyBinding::new("ctrl-enter", ApplyRename, ctx),
    ]);
}

struct OpenRename(Option<gpui::WindowHandle<RenameWindow>>);

impl gpui::Global for OpenRename {}

/// Opens the preview for `items` in `dir`. `existing` is every name already in that folder.
/// `template` replaces the starting pattern (the help-capture hook presets one so the preview
/// shows changes; the menu and shortcut pass `None` and start from `{name}` as before).
pub(crate) fn open(
    dir: PathBuf,
    items: Vec<Source>,
    existing: HashSet<String>,
    template: Option<&str>,
    cx: &mut App,
) {
    if items.is_empty() {
        return;
    }
    let template = template.map(str::to_owned);
    let today = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    // A second Ctrl+Shift+R loads the new selection into the window that is already open.
    if let Some(open) = cx.try_global::<OpenRename>().and_then(|slot| slot.0)
        && open
            .update(cx, |view, window, cx| {
                view.load(
                    dir.clone(),
                    items.clone(),
                    existing.clone(),
                    today,
                    template.as_deref(),
                    cx,
                );
                window.activate_window();
            })
            .is_ok()
    {
        return;
    }
    let source = cx
        .active_window()
        .and_then(|handle| handle.update(cx, |_, window, _| window.bounds()).ok());
    let origin = source.map_or_else(
        || point(gpui::px(80.), gpui::px(80.)),
        |bounds| bounds.origin,
    );
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui::Bounds {
                origin,
                size: size(gpui::px(WIDTH), gpui::px(HEIGHT)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(rust_i18n::t!("rename.title").into()),
                appears_transparent: true,
                ..Default::default()
            }),
            focus: true,
            window_min_size: Some(size(gpui::px(820.), gpui::px(480.))),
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
            cx.new(|cx| {
                RenameWindow::new(dir, items, existing, today, template.as_deref(), window, cx)
            })
        },
    );
    match opened {
        Ok(handle) => {
            if cx.try_global::<OpenRename>().is_none() {
                cx.set_global(OpenRename(Some(handle)));
            } else {
                cx.update_global::<OpenRename, _>(|slot, _| slot.0 = Some(handle));
            }
        }
        Err(err) => log::error!("cannot open batch rename: {err:#}"),
    }
}

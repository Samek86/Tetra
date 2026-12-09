//! The folder watch window: it is a dialog from the first frame, and its rows can be paused
//! and removed without opening a system file dialog.

use gpui::Modifiers;

use super::screen::{self, Screen};
use super::*;
use crate::watch::WatchStore;

fn open_watch(
    cx: &mut TestAppContext,
) -> (
    Entity<crate::watch::window::WatchWindow>,
    &mut VisualTestContext,
) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(|cx| {
        crate::watch::bind_keys(cx);
        let store = WatchStore::init(None, cx);
        store.update(cx, |store, cx| store.add_folder(r"C:\Work", cx));
    });
    cx.add_window_view(|window, cx| crate::watch::window::WatchWindow::new(window, cx))
}

/// The window has the keyboard from the start, and a screen reader is told it is in Folder watch.
#[gpui::test]
fn a_screen_reader_is_in_the_watch_from_the_start(cx: &mut TestAppContext) {
    let (_view, cx) = open_watch(cx);
    screen::connect(cx);
    let screen = Screen::read(cx);
    let on = screen.focused().expect("something has the focus");
    assert_eq!(on.json()["aria"]["role"], "Dialog");
    assert_eq!(on.json()["aria"]["label"].as_str(), Some("Folder watch"));
    let labels: Vec<String> = screen.nodes().map(|node| node.label().to_owned()).collect();
    assert!(
        labels.iter().any(|label| label == "Add folder"),
        "{labels:?}"
    );
    assert!(labels.iter().any(|label| label == "Add file"), "{labels:?}");
    assert!(
        labels.iter().any(|label| label == "Add current pane"),
        "{labels:?}"
    );
    assert!(labels.iter().any(|label| label == "Include"), "{labels:?}");
    assert!(
        labels.iter().any(|label| label.contains("watching")),
        "{labels:?}"
    );
    assert!(labels.iter().any(|label| label == "Work"), "{labels:?}");
}

/// Tab reaches the row, Space is not required: the stop and delete buttons change the list.
#[gpui::test]
fn a_row_can_be_stopped_and_deleted(cx: &mut TestAppContext) {
    let (_view, cx) = open_watch(cx);
    let store = cx.update(|_, cx| WatchStore::global(cx));
    let id = cx.update(|_, cx| store.read(cx).rows()[0].id);
    let stop_id: &'static str = Box::leak(format!("watch-run-{id}").into_boxed_str());
    let stop = cx.debug_bounds(stop_id).expect("the stop button is drawn");
    cx.simulate_click(stop.center(), Modifiers::none());
    cx.run_until_parked();
    let paused = cx.update(|_, cx| store.read(cx).rows()[0].paused);
    assert!(paused, "stop pauses the row");
    let delete_id: &'static str = Box::leak(format!("watch-delete-{id}").into_boxed_str());
    let delete = cx
        .debug_bounds(delete_id)
        .expect("the delete button is drawn");
    cx.simulate_click(delete.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.update(|_, cx| store.read(cx).rows().is_empty()));
}

/// Ctrl+Shift+W opens one window, and running the command again does not open a second.
#[gpui::test]
fn ctrl_shift_w_opens_the_watch_window(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    let (_ws, cx) = setup_workspace(cx, fs, r"C:\");
    let before = cx.update(|_, cx| cx.windows().len());
    cx.simulate_keystrokes("ctrl-shift-w");
    cx.run_until_parked();
    let opened = cx.update(|_, cx| cx.windows().len());
    assert_eq!(opened, before + 1);
    cx.dispatch_action(crate::workspace::OpenFolderWatch);
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| cx.windows().len()), opened);
}

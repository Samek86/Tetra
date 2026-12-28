//! GPUI tests for dragging tabs and folders around the sidebar: a tab dragged out of the window
//! becomes a window of its own or moves into another one (`workspace/tabmove.rs`), files dropped
//! on a tab go into its folder (#32), and Esc puts dragged tabs back in their original order.

use gpui::{Modifiers, MouseButton, Point, point, px, size};

use super::*;
use crate::settings::{SettingsStore, TabLayout};

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

fn workspaces(cx: &VisualTestContext) -> Vec<gpui::WindowHandle<Workspace>> {
    cx.windows()
        .into_iter()
        .filter_map(|w| w.downcast::<Workspace>())
        .collect()
}

/// The folder of each tab of `window` (through the app: the test's own window may have closed).
fn tabs_in(
    window: gpui::WindowHandle<Workspace>,
    cx: &mut VisualTestContext,
) -> Vec<Option<PathBuf>> {
    cx.cx.update(|cx| tab_paths(window.read(cx).unwrap(), cx))
}

/// Settings read, with `f` applied (the session is only saved once they are).
fn with_settings(cx: &mut VisualTestContext, f: impl FnOnce(&mut crate::settings::Settings)) {
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |store, cx| {
            f(&mut store.settings);
            store.mark_loaded(cx);
        });
    });
    cx.run_until_parked();
}

/// Opens a tab on each of `paths` after the others and waits for it to list.
fn open_tabs(ws: &Entity<Workspace>, cx: &mut VisualTestContext, paths: &[&str]) {
    for path in paths {
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(p(path), at, true, window, cx);
        });
        let view = ws.update(cx, |ws, _| ws.active_view().clone());
        wait_until(cx, &view, path, loaded(path));
    }
}

/// Presses at `at` and moves a little, so a drag starts.
fn start_drag_at(cx: &mut VisualTestContext, at: Point<gpui::Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        at + point(px(12.), px(1.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    cx.run_until_parked();
    cx.update(|_, cx| assert!(cx.has_active_drag(), "the drag should have started"));
}

fn start_tab_drag(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
        .center();
    start_drag_at(cx, at);
}

/// Starts dragging list row `row` of `view`.
pub(super) fn start_row_drag(cx: &mut VisualTestContext, view: &Entity<Explorer>, row: usize) {
    let (bounds, height) = view.update(cx, |v, _| (v.list_bounds_for_test(), v.row_height()));
    let at = point(
        bounds.left() + px(60.),
        bounds.top() + height * (row as f32 + 0.5),
    );
    start_drag_at(cx, at);
}

pub(super) fn move_to(cx: &mut VisualTestContext, at: Point<gpui::Pixels>) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
}

pub(super) fn release_at(
    cx: &mut VisualTestContext,
    at: Point<gpui::Pixels>,
    modifiers: Modifiers,
) {
    cx.simulate_mouse_move(at, Some(MouseButton::Left), modifiers);
    cx.run_until_parked();
    cx.simulate_mouse_up(at, MouseButton::Left, modifiers);
    cx.run_until_parked();
}

/// A tab dragged out of the window and released becomes a window of its own there, with its
/// history; the session then has both windows. Single window mode (on) doesn't turn it back into a
/// tab. The only tab of a window has nothing to tear off.
#[gpui::test]
fn dragging_a_tab_out_of_the_window_opens_it_in_a_new_window(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    with_settings(cx, |s| assert!(s.single_window, "on by default"));

    // The only tab: dropped outside, nothing happens.
    start_tab_drag(cx, "tab-0");
    release_at(cx, point(px(-40.), px(300.)), Modifiers::none());
    assert_eq!(workspaces(cx).len(), 1);
    assert_eq!(tabs_in(workspaces(cx)[0], cx), [Some(p(r"C:\a"))]);

    // A second tab that went from b to c, so Back leads to b.
    open_tabs(&ws, cx, &[r"C:\b"]);
    let second = ws.update(cx, |ws, _| ws.active_view().clone());
    second.update(cx, |e, cx| e.navigate(p(r"C:\c"), NavKind::New, cx));
    wait_until(cx, &second, "c", loaded(r"C:\c"));
    cx.run_until_parked();

    start_tab_drag(cx, "tab-1");
    release_at(cx, point(px(-40.), px(300.)), Modifiers::none());
    let windows = workspaces(cx);
    assert_eq!(windows.len(), 2, "a window of its own");
    let source = windows[0];
    let torn = windows[1];
    assert_eq!(
        tabs_in(source, cx),
        [Some(p(r"C:\a"))],
        "it left the first window"
    );
    assert_eq!(tabs_in(torn, cx), [Some(p(r"C:\c"))]);
    let back = cx.update(|_, cx| {
        let ws = torn.read(cx).unwrap();
        ws.active_view()
            .read(cx)
            .history
            .back_target()
            .and_then(arke_core::Location::as_folder)
            .map(Path::to_path_buf)
    });
    assert_eq!(back, Some(p(r"C:\b")), "the history came along");

    // Both windows are in the session, each with its own tabs.
    cx.run_until_parked();
    let saved = cx.update(|_, cx| {
        SettingsStore::global(cx)
            .read(cx)
            .state
            .get()
            .session_windows
            .clone()
    });
    let mut firsts: Vec<Vec<PathBuf>> = saved
        .iter()
        .map(|w| w.session.tabs.iter().map(|t| t.panes[0].clone()).collect())
        .collect();
    firsts.sort();
    assert_eq!(firsts, [vec![p(r"C:\a")], vec![p(r"C:\c")]]);
}

/// A tab drag whose release went to another program ends on the next move with no button down:
/// the tab stays in its window, and no window is torn off.
#[gpui::test]
fn a_tab_drag_whose_release_was_lost_tears_off_nothing(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    cx.run_until_parked();

    start_tab_drag(cx, "tab-1");
    move_to(cx, point(px(-40.), px(300.)));
    // Released over another program's window; the next move Arke hears has no button down.
    cx.simulate_mouse_move(point(px(300.), px(300.)), None, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag(), "the drag is over"));
    assert_eq!(ws.update(cx, |ws, _| ws.tab_ghost_shown_for_test()), None);
    assert_eq!(workspaces(cx).len(), 1, "no window torn off");
    assert_eq!(
        tabs_in(workspaces(cx)[0], cx),
        [Some(p(r"C:\a")), Some(p(r"C:\b"))]
    );
}

/// Past the window's edge the drag image inside it stops; the tab is drawn beside the pointer in a
/// window of its own instead, saying what letting go does, and goes when the pointer comes back or
/// the tab is dropped. The only tab has nothing to tear off, so nothing shows for it.
#[gpui::test]
fn a_tab_dragged_past_the_edge_is_drawn_beside_the_pointer(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    let shown = |cx: &mut VisualTestContext| ws.update(cx, |ws, _| ws.tab_ghost_shown_for_test());
    let popups =
        |cx: &mut VisualTestContext| cx.update(|_, cx| crate::popup::open_popups(cx).len());

    start_tab_drag(cx, "tab-0");
    move_to(cx, point(px(-40.), px(300.)));
    assert_eq!(shown(cx), None, "the only tab stays where it is");
    release_at(cx, point(px(-40.), px(300.)), Modifiers::none());

    open_tabs(&ws, cx, &[r"C:\b"]);
    start_tab_drag(cx, "tab-1");
    assert_eq!(shown(cx), None, "inside the window GPUI draws the drag");
    move_to(cx, point(px(-40.), px(300.)));
    assert_eq!(
        shown(cx).as_deref(),
        Some(t!("tabs.drop_new_window").as_ref())
    );
    assert_eq!(popups(cx), 1, "in a window of its own");
    move_to(cx, point(px(-60.), px(320.)));
    assert_eq!(popups(cx), 1, "the same one follows the pointer");

    move_to(cx, point(px(300.), px(300.)));
    assert_eq!(shown(cx), None, "back over the window");
    assert_eq!(popups(cx), 0);

    move_to(cx, point(px(-40.), px(300.)));
    assert!(shown(cx).is_some());
    release_at(cx, point(px(-40.), px(300.)), Modifiers::none());
    assert_eq!(shown(cx), None, "gone once dropped");
    assert_eq!(popups(cx), 0);
    assert_eq!(
        workspaces(cx).len(),
        2,
        "and the tab has a window of its own"
    );
}

/// A tab dropped on another Arke window's tabs moves into it, between the tabs under the cursor;
/// its first window closes with its last tab.
#[gpui::test]
fn dropping_a_tab_on_another_windows_tabs_moves_it_there(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    with_settings(cx, |_| {});
    open_tabs(&ws, cx, &[r"C:\b", r"C:\c"]);
    // Narrow, so there is room for another window beside it.
    cx.simulate_resize(size(px(800.), px(1000.)));
    cx.run_until_parked();

    // c goes to a new window to the right. The tab sits in the column after the favorites,
    // so the cursor has to be that much further right for the new window to clear this one.
    start_tab_drag(cx, "tab-2");
    release_at(
        cx,
        point(px(1100.) + crate::theme::sidebar_full_width(), px(400.)),
        Modifiers::none(),
    );
    let windows = workspaces(cx);
    assert_eq!(windows.len(), 2);
    let (source, other) = (windows[0], windows[1]);
    assert_eq!(tabs_in(other, cx), [Some(p(r"C:\c"))]);
    let origin = other
        .update(cx, |_, window, _| window.bounds().origin)
        .unwrap();
    let mut there = VisualTestContext::from_window(other.into(), &cx.cx);
    there.update(|window, _| window.refresh());
    there.run_until_parked();
    let slot = there
        .debug_bounds("tab-0")
        .expect("the other window's tab should be drawn");
    assert!(origin.x > px(800.), "beside the first window: {origin:?}");

    // b dropped on the left half of c over there: before it. A quarter in, not the middle, where
    // the side is decided and a fraction of a pixel between the windows' coordinates tips it.
    start_tab_drag(cx, "tab-1");
    // The release is in this window's coordinates, read from its place on the screen now.
    let here = source
        .update(cx, |_, window, _| window.bounds().origin)
        .unwrap();
    let over = origin - here + point(slot.left() + slot.size.width / 4., slot.top() + px(3.));
    release_at(cx, over, Modifiers::none());
    assert_eq!(workspaces(cx).len(), 2);
    assert_eq!(tabs_in(source, cx), [Some(p(r"C:\a"))]);
    assert_eq!(tabs_in(other, cx), [Some(p(r"C:\b")), Some(p(r"C:\c"))]);
    assert_eq!(
        cx.update(|_, cx| other.read(cx).unwrap().active),
        0,
        "the moved tab is the active one"
    );

    // The last tab of the first window, dropped on the other one away from its tabs: at the end,
    // and the first window closes.
    start_tab_drag(cx, "tab-0");
    release_at(cx, origin + point(px(700.), px(500.)), Modifiers::none());
    let windows = workspaces(cx);
    assert_eq!(windows.len(), 1, "the emptied window closed");
    assert_eq!(
        tabs_in(windows[0], cx),
        [Some(p(r"C:\b")), Some(p(r"C:\c")), Some(p(r"C:\a"))]
    );
}

/// Files dropped on another tab (#32) go into its folder, as on a folder: moved on the same
/// drive, copied with Ctrl. While they hover, a bar fills under the tab until it comes forward.
fn drop_files_on_a_tab(cx: &mut TestAppContext, layout: TabLayout) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\s", vec![file("a.txt", 1), file("b.txt", 1)]);
    fs.insert_dir(r"C:\t", vec![]);
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\s");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "s", loaded(r"C:\s"));
    with_settings(cx, |s| s.tab_layout = layout);
    open_tabs(&ws, cx, &[r"C:\t"]);
    ws.update_in(cx, |ws, window, cx| ws.activate(0, window, cx));
    cx.run_until_parked();

    // a.txt onto the second tab.
    start_row_drag(cx, &first, 0);
    let tab = cx
        .debug_bounds("tab-1")
        .expect("the second tab should be drawn");
    move_to(cx, tab.center());
    move_to(cx, tab.center() + point(px(2.), px(0.)));
    assert!(
        cx.debug_bounds("spring-bar").is_some(),
        "a bar fills under the tab while files hover"
    );
    release_at(cx, tab.center(), Modifiers::none());
    wait_shell("move", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops()[0],
        FileOp::Move {
            sources: vec![p(r"C:\s\a.txt")],
            dest: p(r"C:\t"),
        }
    );
    // The drop clears the countdown when the drag ends, and the next frame draws no bar.
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("spring-bar").is_none(),
        "gone after the drop"
    );

    // b.txt with Ctrl: copied.
    start_row_drag(cx, &first, 1);
    release_at(cx, tab.center(), Modifiers::control());
    wait_shell("copy", || shell.ops().len() > 1);
    assert_eq!(
        shell.ops()[1],
        FileOp::Copy {
            sources: vec![p(r"C:\s\b.txt")],
            dest: p(r"C:\t"),
        }
    );
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_dropped_on_a_vertical_tab_go_into_its_folder(cx: &mut TestAppContext) {
    drop_files_on_a_tab(cx, TabLayout::Vertical);
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn files_dropped_on_a_horizontal_tab_go_into_its_folder(cx: &mut TestAppContext) {
    drop_files_on_a_tab(cx, TabLayout::Horizontal);
}

// Upstream's favorites-tile, pinned-list and sidebar Recycle Bin drag tests are dropped:
// Tetra moved favorites to the bookmarks bar, so those sidebar drop targets are no longer drawn.

/// Esc while a tab is dragged puts the tabs back in the order they had when it started.
#[gpui::test]
fn esc_puts_dragged_tabs_back(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b", r"C:\c"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b", r"C:\c"]);
    cx.run_until_parked();
    let order = |cx: &mut VisualTestContext| ws.update(cx, |ws, cx| tab_paths(ws, cx));
    let before = order(cx);

    // The first tab past the second one's middle: moved there live.
    start_tab_drag(cx, "tab-0");
    let second = cx.debug_bounds("tab-1").unwrap();
    let past = point(second.right() - px(2.), second.bottom() - px(2.));
    move_to(cx, past);
    move_to(cx, past + point(px(1.), px(0.)));
    assert_ne!(order(cx), before, "reordered while dragged");

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag()));
    assert_eq!(order(cx), before, "back as it was");
}

/// A tab held over the bottom edge of the active pane tints that pane's bottom half, in
/// place: the tint is drawn inside the split drop zone, so its window coordinates must not
/// gain the zone's own offset a second time.
#[gpui::test]
fn the_split_drop_tint_sits_on_the_pane_half_it_names(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "a", loaded(r"C:\a"));
    open_tabs(&ws, cx, &[r"C:\b"]);
    cx.run_until_parked();

    start_tab_drag(cx, "tab-0");
    let zone = cx.debug_bounds("split-drop-zone").expect("the drop zone");
    move_to(cx, point(zone.center().x, zone.bottom() - px(8.)));
    let tint = cx.debug_bounds("split-drop-tint").expect("the tint");
    let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() <= px(2.);
    assert!(
        near(tint.left(), zone.left()),
        "tint {tint:?} zone {zone:?}"
    );
    assert!(
        near(tint.right(), zone.right()),
        "tint {tint:?} zone {zone:?}"
    );
    assert!(
        near(tint.bottom(), zone.bottom()),
        "tint {tint:?} zone {zone:?}"
    );
    assert!(
        near(tint.top(), zone.center().y),
        "the bottom half: tint {tint:?} zone {zone:?}"
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
}

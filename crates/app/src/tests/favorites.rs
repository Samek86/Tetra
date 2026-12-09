//! The favorites tiles left the sidebar. Folders the user pins live on the bookmarks bar.

use gpui::px;

use super::*;

/// A window on `C:\w`.
fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\w", vec![dir("a")]);
    fs.insert_dir(r"C:\w\a", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    cx.run_until_parked();
    (ws, cx)
}

/// The left side is the tab column. Favorite tiles are not drawn there.
#[gpui::test]
fn favorites_live_on_the_bookmarks_bar(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    assert!(cx.debug_bounds("bookmarks-bar").is_some());
    assert!(cx.debug_bounds("bookmark-qa").is_some());
    assert!(cx.debug_bounds("new-tab").is_some());
    assert!(cx.debug_bounds("tile-slot-0").is_none());
    assert!(cx.debug_bounds("sidebar-places-frame").is_none());
}

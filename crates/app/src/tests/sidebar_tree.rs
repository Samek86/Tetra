//! This PC's folder tree left the sidebar. Drives and network places are the 내 PC group
//! on the bookmarks bar.

use gpui::px;

use super::*;

fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\", vec![dir("work")]);
    fs.insert_dir(r"C:\work", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.run_until_parked();
    (ws, cx)
}

/// The sidebar does not draw This PC, and the bookmarks bar has that group.
#[gpui::test]
fn this_pc_is_a_bookmarks_group(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    assert!(cx.debug_bounds("bookmark-pc").is_some());
    assert!(cx.debug_bounds("this-pc-header").is_none());
    assert!(cx.debug_bounds("network-header").is_none());
    assert!(cx.debug_bounds("sidebar work").is_none());
}

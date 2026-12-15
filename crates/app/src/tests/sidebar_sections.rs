//! The vertical tab list, now the whole left side. Favorites, This PC and Network are on
//! the bookmarks bar.

use gpui::{Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, point, px};

use super::*;

fn p(name: &str) -> PathBuf {
    PathBuf::from(r"C:\w").join(name)
}

fn refresh(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let id: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    cx.run_until_parked();
    refresh(cx);
}

/// A window on `C:\w`, with folders the tab list can open.
fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    let mut names: Vec<String> = ["a", "b", "c"].iter().map(|n| (*n).to_owned()).collect();
    names.extend((0..30).map(|i| format!("p{i:02}")));
    fs.insert_dir(r"C:\w", names.iter().map(|n| dir(n)).collect());
    for name in &names {
        fs.insert_dir(p(name), Vec::new());
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    refresh(cx);
    (ws, cx)
}

/// Opens a tab for each of `p00` on, `count` of them, the last one active.
fn open_tabs(ws: &Entity<Workspace>, cx: &mut VisualTestContext, count: usize) {
    for i in 0..count {
        let path = format!(r"C:\w\p{i:02}");
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(PathBuf::from(&path), at, true, window, cx);
        });
        let view = ws.update(cx, |ws, _| ws.active_view().clone());
        wait_until(cx, &view, "load", loaded(&path));
    }
    refresh(cx);
}

/// Tab `ix` is drawn with its whole height inside the vertical tab list.
fn tab_shown(cx: &mut VisualTestContext, ix: usize) -> bool {
    let list = bounds(cx, "sidebar-tabs-frame");
    let id: &'static str = Box::leak(format!("tab-{ix}").into_boxed_str());
    cx.debug_bounds(id)
        .is_some_and(|b| b.top() >= list.top() - px(1.) && b.bottom() <= list.bottom() + px(1.))
}

/// A spot on the tab list's scrollbar, near the bottom.
fn tab_track(cx: &mut VisualTestContext) -> gpui::Point<Pixels> {
    let list = bounds(cx, "sidebar-tabs-frame");
    point(list.right() + px(2.), list.bottom() - px(8.))
}

fn tabs_scroll(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    ws.update(cx, |ws, cx| ws.sidebar().read(cx).tabs_scroll())
}

/// The vertical tabs get a scrollbar once they don't fit. The active tab is scrolled into view
/// each time it changes.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_tab_list_has_a_scrollbar_once_full(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    let at = tab_track(cx);
    click(cx, at);
    assert_eq!(tabs_scroll(&ws, cx), (px(0.), px(0.)));

    open_tabs(&ws, cx, 30);
    let (overflow, offset) = tabs_scroll(&ws, cx);
    assert!(overflow > px(0.), "the tabs don't fit");
    assert!(offset < px(0.), "scrolled down");
    assert!(tab_shown(cx, 30), "to the active tab, the last one");

    ws.update_in(cx, |ws, window, cx| ws.activate(0, window, cx));
    refresh(cx);
    assert!(tab_shown(cx, 0), "back up to the first once it is active");
    assert!(tabs_scroll(&ws, cx).1 > px(-0.5));

    let at = tab_track(cx);
    click(cx, at);
    assert!(tabs_scroll(&ws, cx).1 < px(-40.), "paged down");
    assert!(!tab_shown(cx, 0));
    refresh(cx);
    assert!(!tab_shown(cx, 0), "stays where it was paged to");
}

/// Favorites, This PC and Network are not sections of the left column.
#[gpui::test]
fn places_sections_are_not_in_the_sidebar(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    assert!(cx.debug_bounds("bookmarks-bar").is_some());
    assert!(cx.debug_bounds("this-pc-header").is_none());
    assert!(cx.debug_bounds("network-header").is_none());
    assert!(cx.debug_bounds("sidebar-places-frame").is_none());
}

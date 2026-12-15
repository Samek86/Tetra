//! The window title row spans the whole window (`workspace/render.rs`): the Tetra mark sits
//! over the left-hand bookmarks tree, the Settings gear and window buttons over the
//! right-hand one, and every column — vertical tabs included — starts under the row, the
//! first tab level with the top of the body beside it.

use gpui::{Bounds, Modifiers, MouseButton, Pixels, point, px, size};

use super::*;
use crate::settings::{BookmarksBarPlace, Settings, SettingsStore};

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn change(cx: &mut VisualTestContext, f: impl FnOnce(&mut Settings) + 'static) {
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.update(f, cx)));
    settle(cx);
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn near(a: Pixels, b: Pixels, what: &str) {
    assert!(
        (f32::from(a) - f32::from(b)).abs() <= 1.,
        "{what}: {a:?} vs {b:?}"
    );
}

/// A wide window on a folder, vertical tabs (the default), settled.
fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 3);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\a"));
    cx.simulate_resize(size(px(1400.), px(800.)));
    settle(cx);
    cx
}

/// The title row is the window's full width and height, and the columns start under it.
fn assert_title_row(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let title = bounds(cx, "title-row");
    near(title.left(), px(0.), "title row starts at the window edge");
    near(title.top(), px(0.), "title row at the window top");
    near(title.size.width, px(1400.), "title row spans the window");
    near(title.size.height, px(48.), "title row height");
    title
}

/// The first vertical tab starts level with the top of the body: right under the title row,
/// with no heading band of its own.
fn assert_first_tab_level(cx: &mut VisualTestContext, title: Bounds<Pixels>) {
    let column = bounds(cx, "tab-column");
    near(
        column.top(),
        title.bottom(),
        "tab column under the title row",
    );
    let tab = bounds(cx, "tab-0");
    near(
        tab.top(),
        title.bottom(),
        "first tab level with the body top",
    );
}

#[gpui::test]
fn the_logo_sits_over_the_left_bookmarks_tree(cx: &mut TestAppContext) {
    let cx = open(cx);
    change(cx, |s| {
        s.show_bookmarks_bar = true;
        s.bookmarks_bar_place = BookmarksBarPlace::Left;
        s.bookmarks_bar_width = 300.;
    });

    let title = assert_title_row(cx);
    let tree = bounds(cx, "bookmarks-tree");
    near(tree.left(), px(0.), "tree at the window's left edge");
    near(tree.top(), title.bottom(), "tree under the title row");
    near(tree.size.width, px(300.), "tree width");

    let logo = bounds(cx, "title-logo");
    assert!(
        logo.left() >= tree.left() && logo.right() <= tree.right(),
        "logo over the tree: {logo:?} in {tree:?}"
    );
    assert!(
        logo.top() >= title.top() && logo.bottom() <= title.bottom(),
        "logo in the title row: {logo:?} in {title:?}"
    );
    // No second mark in the tab column's segment.
    assert!(cx.debug_bounds("tabs-header-logo").is_none());

    let column = bounds(cx, "tab-column");
    near(column.left(), tree.right(), "tab column right of the tree");
    assert_first_tab_level(cx, title);

    // Collapsing the tab column keeps the logo over the tree and the icons level with the
    // body; the toggle stays in the title row.
    let toggle = bounds(cx, "tab-column-collapse");
    assert!(
        toggle.top() >= title.top() && toggle.bottom() <= title.bottom(),
        "collapse toggle in the title row: {toggle:?}"
    );
    cx.simulate_click(toggle.center(), Modifiers::default());
    settle(cx);
    let logo = bounds(cx, "title-logo");
    assert!(
        logo.right() <= bounds(cx, "bookmarks-tree").right(),
        "logo still over the tree after collapsing"
    );
    let icon = bounds(cx, "tab-icon-0");
    // The rail's own top padding (`s_8`) below the title row, as before the restructure.
    near(
        icon.top(),
        title.bottom() + px(8.),
        "collapsed tab icon under the title row",
    );
    let toggle = bounds(cx, "tab-column-collapse");
    cx.simulate_click(toggle.center(), Modifiers::default());
    settle(cx);
    assert_first_tab_level(cx, title);
}

#[gpui::test]
fn the_window_buttons_sit_over_the_right_bookmarks_tree(cx: &mut TestAppContext) {
    let cx = open(cx);
    change(cx, |s| {
        s.show_bookmarks_bar = true;
        s.bookmarks_bar_place = BookmarksBarPlace::Right;
        s.bookmarks_bar_width = 300.;
    });

    let title = assert_title_row(cx);
    let tree = bounds(cx, "bookmarks-tree");
    near(tree.right(), px(1400.), "tree at the window's right edge");
    near(tree.top(), title.bottom(), "tree under the title row");
    near(tree.size.width, px(300.), "tree width");

    for selector in ["open-settings", "win-min", "win-max", "win-close"] {
        let button = bounds(cx, selector);
        assert!(
            button.left() >= tree.left() && button.right() <= tree.right(),
            "{selector} over the tree: {button:?} in {tree:?}"
        );
        assert!(
            button.top() >= title.top() && button.bottom() <= title.bottom(),
            "{selector} in the title row: {button:?}"
        );
    }
    near(
        bounds(cx, "win-close").right(),
        px(1400. - 8.),
        "close button at the window edge, past the end gap",
    );
    assert_first_tab_level(cx, title);
}

#[gpui::test]
fn the_top_bookmarks_bar_keeps_the_title_row(cx: &mut TestAppContext) {
    let cx = open(cx);
    change(cx, |s| {
        s.show_bookmarks_bar = true;
        s.bookmarks_bar_place = BookmarksBarPlace::Top;
    });

    let title = assert_title_row(cx);
    assert!(cx.debug_bounds("bookmarks-tree").is_none());
    let bar = bounds(cx, "bookmarks-bar");
    assert!(
        bar.top() >= title.bottom(),
        "bookmarks bar under the title row: {bar:?}"
    );
    // The mark is in the tab column's segment, the window buttons at the right edge.
    let logo = bounds(cx, "tabs-header-logo");
    let column = bounds(cx, "tab-column");
    assert!(
        logo.left() >= column.left() && logo.right() <= column.right(),
        "logo over the tab column: {logo:?} in {column:?}"
    );
    near(
        bounds(cx, "win-close").right(),
        px(1400. - 8.),
        "close button at the window edge",
    );
    assert_first_tab_level(cx, title);
}

/// Dragging the Tetra mark itself moves the window, in every bookmarks placement: over
/// the left-hand tree the mark is the title row's first element, and with the bar on top
/// or the tree on the right it sits in the tab column's heading, whose empty room is the
/// same manual drag area. A re-render between the press and the move (the press itself
/// can cause one) must not lose where the press began.
#[gpui::test]
fn dragging_the_logo_moves_the_window_in_every_bookmarks_placement(cx: &mut TestAppContext) {
    let cx = open(cx);
    for (place, selector) in [
        (BookmarksBarPlace::Top, "tabs-header-logo"),
        (BookmarksBarPlace::Right, "tabs-header-logo"),
        (BookmarksBarPlace::Left, "title-logo-mark"),
    ] {
        change(cx, move |s| {
            s.show_bookmarks_bar = true;
            s.bookmarks_bar_place = place;
            s.bookmarks_bar_width = 300.;
        });
        let logo = bounds(cx, selector);
        // On the mark picture itself, not just the room around it.
        let at = point(logo.right() - px(8.), logo.center().y);
        let before = cx.window_moves();
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        settle(cx);
        cx.simulate_mouse_move(
            point(at.x + px(40.), at.y),
            MouseButton::Left,
            Modifiers::none(),
        );
        cx.simulate_mouse_up(
            point(at.x + px(40.), at.y),
            MouseButton::Left,
            Modifiers::none(),
        );
        assert_eq!(
            cx.window_moves(),
            before + 1,
            "dragging the logo with the bookmarks bar {place:?} moves the window"
        );
    }
}

#[gpui::test]
fn the_folder_tree_starts_under_the_title_row(cx: &mut TestAppContext) {
    let cx = open(cx);
    change(cx, |s| {
        s.show_bookmarks_bar = true;
        s.bookmarks_bar_place = BookmarksBarPlace::Left;
        s.bookmarks_bar_width = 300.;
        s.show_folder_tree = true;
        s.folder_tree_width = 260.;
    });

    let title = assert_title_row(cx);
    let tree = bounds(cx, "folder-tree");
    near(
        tree.top(),
        title.bottom(),
        "folder tree under the title row",
    );
    near(tree.size.width, px(260.), "folder tree width");
    let segment = bounds(cx, "folder-tree-title");
    near(
        segment.left(),
        tree.left(),
        "title segment over the folder tree",
    );
    near(segment.size.width, tree.size.width, "title segment width");
    assert_first_tab_level(cx, title);
}

/// The bookmarks tree's resize handle paints nothing at rest, on either side, and lights
/// up only under the pointer (and while dragged). The resting hairline itself is the tree
/// column's border: light gray on the left, the column background on the right.
#[gpui::test]
fn the_bookmarks_tree_edge_shows_only_under_the_pointer(cx: &mut TestAppContext) {
    let cx = open(cx);
    for place in [BookmarksBarPlace::Left, BookmarksBarPlace::Right] {
        change(cx, move |s| {
            s.show_bookmarks_bar = true;
            s.bookmarks_bar_place = place;
            s.bookmarks_bar_width = 300.;
        });
        let edge = bounds(cx, "bookmarks-bar-edge");
        // Pointer away from the edge: nothing painted over the line.
        cx.simulate_mouse_move(
            point(px(700.), px(400.)),
            None::<MouseButton>,
            Modifiers::none(),
        );
        settle(cx);
        assert_eq!(
            crate::splitter::painted_for_test("bookmarks-bar-edge"),
            Some(None),
            "no line at rest with the bookmarks bar {place:?}"
        );
        // Pointer on the edge: the hover color.
        cx.simulate_mouse_move(
            point(edge.center().x, px(400.)),
            None::<MouseButton>,
            Modifiers::none(),
        );
        settle(cx);
        assert_eq!(
            crate::splitter::painted_for_test("bookmarks-bar-edge"),
            Some(Some(crate::theme::signal_line())),
            "the edge lights up under the pointer with the bookmarks bar {place:?}"
        );
    }
}

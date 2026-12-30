//! The window title row spans the whole window (`workspace/render.rs`): an empty drag area
//! sits over the left-hand bookmarks tree, the Settings gear and window buttons over the
//! right-hand one, and every column — vertical tabs included — starts under the row, the
//! first tab level with the top of the body beside it.

use gpui::{Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, point, px, size};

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

/// The Tetra brand sits at the title row's top-left, and the tab column has no collapse
/// button.
fn brand_at_top_left(cx: &mut VisualTestContext) {
    let mark = bounds(cx, "title-logo-mark");
    assert!(mark.left() < px(60.), "mark at the top-left: {mark:?}");
    assert!(mark.top() < px(48.), "mark in the title row: {mark:?}");
    near(mark.size.width, px(22.), "mark is 22 px");
    for selector in ["tabs-header-logo", "tab-column-collapse"] {
        assert!(
            cx.debug_bounds(selector).is_none(),
            "{selector} is not drawn"
        );
    }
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
fn the_left_bookmarks_tree_title_has_the_brand(cx: &mut TestAppContext) {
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

    let drag = bounds(cx, "title-logo");
    assert!(
        drag.left() >= tree.left() && drag.right() <= tree.right(),
        "empty drag over the tree: {drag:?} in {tree:?}"
    );
    assert!(
        drag.top() >= title.top() && drag.bottom() <= title.bottom(),
        "drag area in the title row: {drag:?} in {title:?}"
    );
    brand_at_top_left(cx);

    let column = bounds(cx, "tab-column");
    near(column.left(), tree.right(), "tab column right of the tree");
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
    brand_at_top_left(cx);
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
    // The tab column's segment is an empty drag area; the window buttons stay at the right edge.
    let drag = bounds(cx, "tabs-header-drag");
    let column = bounds(cx, "tab-column");
    assert!(
        drag.left() >= column.left() && drag.right() <= column.right(),
        "heading drag over the tab column: {drag:?} in {column:?}"
    );
    brand_at_top_left(cx);
    near(
        bounds(cx, "win-close").right(),
        px(1400. - 8.),
        "close button at the window edge",
    );
    assert_first_tab_level(cx, title);
}

/// Dragging the empty title area moves the window, in every bookmarks placement: over
/// the left-hand tree that segment is the title row's first element, and with the bar on
/// top or the tree on the right the tab column's heading is the same manual drag area. A
/// re-render between the press and the move (the press itself can cause one) must not lose
/// where the press began.
#[gpui::test]
fn dragging_the_empty_title_area_moves_the_window_in_every_bookmarks_placement(
    cx: &mut TestAppContext,
) {
    let cx = open(cx);
    for (place, selector) in [
        (BookmarksBarPlace::Top, "tabs-header-drag"),
        (BookmarksBarPlace::Right, "tabs-header-drag"),
        (BookmarksBarPlace::Left, "title-logo"),
    ] {
        change(cx, move |s| {
            s.show_bookmarks_bar = true;
            s.bookmarks_bar_place = place;
            s.bookmarks_bar_width = 300.;
        });
        brand_at_top_left(cx);
        let area = bounds(cx, selector);
        let at = area.center();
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
            "dragging the empty title area with the bookmarks bar {place:?} moves the window"
        );
    }
}

fn double_click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    for click_count in [1, 2] {
        cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position: at,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
        });
    }
    settle(cx);
}

/// A double click on the brand, and on the empty title row beside it, maximizes the
/// window and then restores it, in every placement of the brand: the tab column's
/// heading, the full sidebar's brand row, and over the left-hand bookmarks tree.
/// The empty stretch is the drag area's right end, past the Tetra name.
#[gpui::test]
fn double_clicking_the_brand_or_the_empty_title_row_toggles_maximized(cx: &mut TestAppContext) {
    let cx = open(cx);
    for (place, empty) in [
        (None, "tabs-header-drag"),
        (Some(BookmarksBarPlace::Left), "title-logo"),
    ] {
        if let Some(place) = place {
            change(cx, move |s| {
                s.show_bookmarks_bar = true;
                s.bookmarks_bar_place = place;
                s.bookmarks_bar_width = 300.;
            });
        }
        let mark = bounds(cx, "title-logo-mark").center();
        let area = bounds(cx, empty);
        let beside = point(area.right() - px(4.), area.center().y);
        assert!(!cx.window_maximized(), "starts restored ({empty})");
        double_click(cx, mark);
        assert!(cx.window_maximized(), "double click on the logo maximizes");
        double_click(cx, beside);
        assert!(
            !cx.window_maximized(),
            "double click on the empty title row beside the brand restores ({empty})"
        );
        double_click(cx, beside);
        assert!(
            cx.window_maximized(),
            "double click on the empty title row maximizes ({empty})"
        );
        double_click(cx, mark);
        assert!(
            !cx.window_maximized(),
            "double click on the logo restores ({empty})"
        );
    }

    // The full sidebar's brand row: the brand and the empty stretch after the
    // navigation buttons. The bookmarks tree goes back on top first, or the brand
    // stays over it and the brand row has no logo.
    change(cx, |s| {
        s.bookmarks_bar_place = BookmarksBarPlace::Top;
    });
    places_sidebar(cx);
    settle(cx);
    let mark = bounds(cx, "brand-mark").center();
    let beside = bounds(cx, "brand").center();
    double_click(cx, beside);
    assert!(
        cx.window_maximized(),
        "double click on the brand row's empty stretch maximizes"
    );
    double_click(cx, mark);
    assert!(
        !cx.window_maximized(),
        "double click on the brand row's logo restores"
    );
}

/// The full sidebar's title row starts with the Tetra brand and keeps back, forward,
/// refresh and the sidebar button.
#[gpui::test]
fn the_sidebar_brand_row_has_the_brand(cx: &mut TestAppContext) {
    let cx = open(cx);
    places_sidebar(cx);
    brand_at_top_left(cx);
    for selector in ["back", "forward", "refresh", "sidebar-toggle"] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "{selector} stays in the brand row"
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

/// With the bookmarks tree narrow on the right, the update badge sits left of the search
/// box. On Settings it must not push the box right (past the content segment, where its
/// end is cut off): the box stays where the folder's is, badge before it.
#[gpui::test]
fn the_update_badge_does_not_push_the_settings_search(cx: &mut TestAppContext) {
    rust_i18n::set_locale("en");
    let cx = open(cx);
    change(cx, |s| {
        s.show_bookmarks_bar = true;
        s.bookmarks_bar_place = BookmarksBarPlace::Right;
        s.bookmarks_bar_width = 148.;
    });
    cx.update(|_, cx| {
        crate::update::UpdateState::set_for_test(
            cx,
            crate::update::UpdateState::Available(crate::update::Release {
                version: "99.0.0".into(),
                prerelease: false,
                exe_url: "https://example.test/tetra.exe".into(),
                exe_name: "tetra.exe".into(),
                size: 1,
                sha_url: None,
                sig_url: String::new(),
                notes: String::new(),
                page: "https://example.test/v99".into(),
            }),
        );
    });
    settle(cx);
    let folder = bounds(cx, "filter-box");
    cx.dispatch_action(crate::workspace::OpenSettings);
    settle(cx);
    let search = bounds(cx, "settings-search");
    let content = bounds(cx, "title-content");
    near(
        search.left(),
        folder.left(),
        "settings search where the folder's is",
    );
    near(
        search.size.width,
        folder.size.width,
        "settings search as wide as the folder's",
    );
    assert!(
        search.right() <= content.right() + px(1.),
        "settings search inside the content segment: {search:?} in {content:?}"
    );
}

//! Horizontal tabs, including the title-bar place, draw the title row, then the tab strip as its
//! own row, then the bookmarks bar. The search stays in the title row.

use std::sync::Arc;

use gpui::{Bounds, Modifiers, MouseButton, Pixels, Point, px, size};

use super::*;
use crate::settings::{NavPlace, TabLayout, TabStripPlace};
use crate::theme;
use gpui::Focusable as _;

const DEEP: &str = r"C:\top1\projects\clients\acme\reports";
const OTHER: &str = r"C:\other";

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} drawn"))
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn near(a: Pixels, b: Pixels, within: f32) -> bool {
    (a - b).abs() <= px(within)
}

/// Where the tabs and the navigation group are drawn.
fn place(cx: &mut VisualTestContext, layout: TabLayout, strip: TabStripPlace, nav: NavPlace) {
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.tab_layout = layout;
                    st.tab_strip_place = strip;
                    crate::layout::put_nav_at(st, nav);
                },
                cx,
            );
        });
    });
    settle(cx);
}

/// A window `width` wide on [`DEEP`], in the default layout (tabs in the sidebar).
fn open(
    cx: &mut TestAppContext,
    width: f32,
) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    rust_i18n::set_locale("en");
    let fs = FakeFs::new();
    fs.insert_many(DEEP, 3);
    fs.insert_many(OTHER, 2);
    for i in 0..TABS {
        fs.insert_many(tab_folder(i), 1);
    }
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), DEEP);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(DEEP));
    cx.simulate_resize(size(px(width), px(650.)));
    settle(cx);
    (ws, view, cx)
}

/// [`open`] with the tabs on top in the title bar, the navigation group at `nav`.
fn open_in_title(
    cx: &mut TestAppContext,
    width: f32,
    nav: NavPlace,
) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    let (ws, view, cx) = open(cx, width);
    place(cx, TabLayout::Horizontal, TabStripPlace::TitleBar, nav);
    (ws, view, cx)
}

/// Whether `view`'s search box has the keyboard.
fn searching(cx: &mut VisualTestContext, view: &Entity<Explorer>) -> bool {
    cx.update(|window, cx| {
        view.read(cx)
            .filter_input_for_test()
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    })
}

/// How many more tabs [`open_tabs`] can open.
const TABS: usize = 8;

/// The folder of the `i`th tab [`open_tabs`] opens.
fn tab_folder(i: usize) -> String {
    format!(r"C:\tabs\tab{i}")
}

/// Opens tabs on `count` more folders (at most [`TABS`]).
fn open_tabs(ws: &Entity<Workspace>, cx: &mut VisualTestContext, count: usize) {
    for i in 0..count {
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(PathBuf::from(tab_folder(i)), at, true, window, cx);
        });
    }
    settle(cx);
}

// ───────────────────────── The rows of each layout ─────────────────────────

/// `TabStripPlace::TitleBar` draws the same rows as the strip's own row: the title bar (search,
/// gear, window buttons, empty space still a drag target), then the tab strip, then the
/// bookmarks bar, then the panes. The tabs are not inside the title bar.
#[gpui::test]
fn tabs_in_the_title_bar_share_its_row(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_in_title(cx, 1500., NavPlace::SidebarTop);
    let title = bounds(cx, "title-row");
    let strip = bounds(cx, "tab-strip");
    let bookmarks = bounds(cx, "bookmarks-bar");
    let row = bounds(cx, "pane-row");
    assert_eq!(title.top(), px(0.));
    assert!(
        strip.top() >= title.bottom() - px(0.5),
        "the tab strip is under the title bar: {title:?}, {strip:?}"
    );
    assert!(
        bookmarks.top() >= strip.bottom() - px(0.5) && row.top() >= bookmarks.bottom() - px(0.5),
        "bookmarks under the strip, panes under the bookmarks: {strip:?}, {bookmarks:?}, {row:?}"
    );
    assert!(
        title.contains(&bounds(cx, "filter-box").center()),
        "the search stays in the title row"
    );
    assert!(!drawn(cx, "path-search"), "the path box is not the search");
    assert!(
        !drawn(cx, "title-drag"),
        "the tabs are not drawn in the title bar"
    );
    assert!(
        near(bounds(cx, "title-end").right(), px(1500.), 1.),
        "the window buttons end the title row"
    );
    assert!(drawn(cx, "open-settings"), "the gear is in the title row");
}

/// The default layouts stay as they were: the search box in the middle of the title row, no
/// magnifier in the path box; with the tabs on top in their own row, the strip under it.
#[gpui::test]
fn the_default_layouts_keep_the_search_in_the_title_row(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1500.);
    for strip_row in [false, true] {
        if strip_row {
            place(
                cx,
                TabLayout::Horizontal,
                TabStripPlace::OwnRow,
                NavPlace::SidebarTop,
            );
        }
        let title = bounds(cx, "title-row");
        let search = bounds(cx, "filter-box");
        assert!(
            title.contains(&search.center()),
            "the search box is in the title row"
        );
        assert!(!drawn(cx, "path-search"), "no magnifier in the path box");
        assert!(
            !drawn(cx, "title-drag"),
            "the window's own title row isn't drawn"
        );
        assert_eq!(drawn(cx, "tab-strip"), strip_row);
        if strip_row {
            assert!(bounds(cx, "tab-strip").top() >= title.bottom() - px(0.5));
        }
    }
}

/// Ctrl+F focuses the title row's search box. The path box stays the path.
#[gpui::test]
fn ctrl_f_focuses_the_title_search(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_in_title(cx, 1500., NavPlace::SidebarTop);
    assert!(drawn(cx, "path-bar"));
    assert!(!drawn(cx, "path-search"));
    cx.dispatch_action(FocusFilter);
    settle(cx);
    assert!(
        searching(cx, &view),
        "the title row's search box has the keyboard"
    );
    assert!(drawn(cx, "path-bar") && drawn(cx, "filter-box"));
}

/// Title-bar tab place still gives each page its own title row, with the search in that row.
#[gpui::test]
fn the_pages_search_under_the_title_row(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_in_title(cx, 1500., NavPlace::SidebarTop);
    let in_title = |cx: &mut VisualTestContext, selector: &'static str| {
        settle(cx);
        let search = bounds(cx, selector);
        assert!(
            search.top() < theme::h_bar(),
            "{selector} stays in the page title row: {search:?}"
        );
    };
    cx.dispatch_action(crate::workspace::OpenSettings);
    in_title(cx, "settings-search");
    close_settings(cx);
    open_home(cx, false);
    in_title(cx, "page-search");
    super::recycle_bin::read_bin(cx);
    open_recycle(cx);
    in_title(cx, "page-search");
}

/// With the navigation group in the pane bar, Home draws it before its path box as a folder does,
/// so its path box is where a folder's is.
#[gpui::test]
fn home_has_the_navigation_group_in_the_bar_too(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_in_title(cx, 1500., NavPlace::PaneBar);
    let path = bounds(cx, "path-bar");
    open_home(cx, false);
    settle(cx);
    assert!(drawn(cx, "pane-nav"), "Home has the navigation group too");
    let home_path = bounds(cx, "path-bar");
    assert!(
        near(home_path.left(), path.left(), 2.),
        "Home: the folder's {path:?}, Home's path box {home_path:?}"
    );
}

/// The pages' search box in their own title row is where a folder tab's is, as wide: switching
/// tabs leaves it in place.
#[gpui::test]
fn the_pages_search_where_the_folders_search_is(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1500.);
    let folder = bounds(cx, "filter-box");
    let check = |cx: &mut VisualTestContext, selector: &'static str, page: &str| {
        settle(cx);
        let search = bounds(cx, selector);
        assert!(
            near(search.left(), folder.left(), 2.)
                && near(search.size.width, folder.size.width, 2.),
            "{page}: the folder's {folder:?}, the page's {search:?}"
        );
    };
    cx.dispatch_action(crate::workspace::OpenSettings);
    check(cx, "settings-search", "Settings");
    close_settings(cx);
    settle(cx);
    open_home(cx, false);
    check(cx, "page-search", "Home");
}

/// A press at the middle of what `selector` draws, a move by `by` with the button down, and the
/// release.
fn drag_by(cx: &mut VisualTestContext, selector: &'static str, by: f32) {
    cx.set_drag_threshold(size(px(4.), px(4.)));
    let at = bounds(cx, selector).center();
    let to = at + gpui::point(px(by), px(0.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(cx);
}

/// Whether the keyboard is in a search box, as a screen reader tells it: on a text box named
/// "Search…".
fn page_searching(cx: &mut VisualTestContext) -> bool {
    super::screen::connect(cx);
    super::screen::Screen::read(cx)
        .focused()
        .is_some_and(|n| n.label().starts_with("Search"))
}

/// Home's search box in the window's title row moves the window when dragged, as a folder's
/// does there; a small move is still a click into it.
#[gpui::test]
fn dragging_homes_search_box_moves_the_window(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1500.);
    open_home(cx, false);
    settle(cx);
    drag_by(cx, "page-search", 20.);
    assert_eq!(cx.window_moves(), 1);
    assert!(!page_searching(cx), "the drag doesn't enter the search");
    drag_by(cx, "page-search", 3.);
    assert_eq!(cx.window_moves(), 1, "a small move is a click");
    assert!(page_searching(cx), "the click enters the search");
}

/// Settings' search box in the window's title row moves the window when dragged too; once it is
/// being typed in, a drag there doesn't.
#[gpui::test]
fn dragging_settings_search_box_moves_the_window(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1500.);
    cx.dispatch_action(crate::workspace::OpenSettings);
    settle(cx);
    drag_by(cx, "settings-search", 20.);
    assert_eq!(cx.window_moves(), 1);
    drag_by(cx, "settings-search", 3.);
    cx.simulate_input("theme");
    settle(cx);
    drag_by(cx, "settings-search", -20.);
    assert_eq!(cx.window_moves(), 1, "typing, a drag selects text");
}

/// Tetra keeps the tab strip under the title row even with the title-bar place chosen, so the
/// pages' search box stays in the title row: a drag on it moves the window.
#[gpui::test]
fn a_page_search_box_in_the_title_row_moves_the_window(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_in_title(cx, 1500., NavPlace::SidebarTop);
    open_home(cx, false);
    settle(cx);
    drag_by(cx, "page-search", 20.);
    assert_eq!(cx.window_moves(), 1);
}

/// A window resized on Home (maximized there) keeps Home's search box where a folder's is at the
/// new size, right-aligned as before, not where the folder's was before the resize.
#[gpui::test]
fn a_page_search_box_follows_the_window_resized_on_the_page(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1200.);
    settle(cx);
    open_home(cx, false);
    settle(cx);
    cx.simulate_resize(size(px(1800.), px(900.)));
    settle(cx);
    let home = bounds(cx, "page-search");
    cx.simulate_keystrokes("alt-left");
    settle(cx);
    let folder = bounds(cx, "filter-box");
    assert!(
        near(home.left(), folder.left(), 2.) && near(home.size.width, folder.size.width, 2.),
        "Home's {home:?}, the folder's {folder:?}"
    );
}

/// Outside the title bar the pages keep their search box in their own title row.
#[gpui::test]
fn the_pages_keep_their_search_in_the_title_row_otherwise(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx, 1500.);
    cx.dispatch_action(crate::workspace::OpenSettings);
    settle(cx);
    let search = bounds(cx, "settings-search");
    assert!(
        search.top() < theme::h_bar(),
        "the search box is in the page's title row: {search:?}"
    );
}

// ───────────────────────── Narrow windows and the empty title bar ─────────────────────────

/// With room to spare the tabs are drawn at their content width, and the empty drag area is
/// what the row has left, not a wide gap with the tabs shrunk.
#[gpui::test]
fn the_tabs_take_their_width_before_the_drag_area_does(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open_in_title(cx, 1600., NavPlace::SidebarTop);
    open_tabs(&ws, cx, 2);
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 3);
    for selector in ["tab-0", "tab-1", "tab-2"] {
        let tab = bounds(cx, selector);
        assert!(
            tab.size.width >= theme::scaled_px(120.) - px(0.5)
                && tab.size.width <= theme::scaled_px(200.) + px(0.5),
            "{selector} keeps its content width within the limits: {tab:?}"
        );
    }
    let strip = bounds(cx, "tab-strip");
    let drag = bounds(cx, "strip-drag");
    assert!(
        drag.left() >= bounds(cx, "tab-2").right() - px(0.5),
        "the strip's drag area follows the tabs: {drag:?} in {strip:?}"
    );
    assert!(!drawn(cx, "all-tabs"), "everything fits");
}

/// A narrow window keeps the strip's drag area and the title row's window buttons. Tabs that
/// do not fit scroll in the strip.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_narrow_window_keeps_the_drag_area(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open_in_title(cx, 720., NavPlace::SidebarTop);
    open_tabs(&ws, cx, 7);
    assert!(
        bounds(cx, "strip-drag").size.width >= theme::s_32() - px(0.5),
        "the strip keeps a drag area"
    );
    let width = cx.update(|window, _| window.viewport_size().width);
    let end = bounds(cx, "title-end");
    let row = bounds(cx, "title-row");
    assert!(
        near(end.right(), row.right(), 1.) && near(row.right(), width, 1.),
        "the title row ends at the window edge: end {end:?}, row {row:?}, window {width:?}"
    );
    assert!(drawn(cx, "tab-0"), "the tabs stay on the strip");
    // The tabs that don't fit are listed from the "All tabs" button (0.13).
    assert!(drawn(cx, "all-tabs"));
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 8);
}

/// U-2-3: the empty title bar is the window's drag area, which the system maximizes on a double
/// click (a live check); nothing in the app takes the double click there, so no tab opens.
#[gpui::test]
fn the_empty_title_bar_is_left_to_the_system(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open_in_title(cx, 1200., NavPlace::SidebarTop);
    let drag = bounds(cx, "title-band-top");
    let at = drag.center();
    for control in ["tab-strip", "strip-new-tab", "title-end"] {
        if let Some(b) = cx.debug_bounds(control) {
            assert!(!b.contains(&at), "{control} covers the drag area");
        }
    }
    let tabs = ws.update(cx, |ws, _| ws.tab_views().count());
    for _ in 0..2 {
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    }
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), tabs);
}

// ───────────────────────── Screen readers ─────────────────────────

/// The title row keeps the search and the path box stays the address. Focusing the search does
/// not turn the path into a search field.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn screen_readers_hear_the_switch(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_in_title(cx, 1500., NavPlace::SidebarTop);
    cx.dispatch_action(FocusFilter);
    settle(cx);
    assert!(searching(cx, &view));
    assert!(drawn(cx, "path-bar") && !drawn(cx, "path-search-box"));
}

/// #1080: "+" does what Ctrl+T is set to, wherever the tabs are.
#[gpui::test]
fn the_plus_follows_the_new_tab_setting(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open(cx, 1500.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(|s| s.new_tab = crate::settings::NewTabAction::Home, cx);
        });
    });
    settle(cx);
    let nav = NavPlace::SidebarTop;
    for (n, (layout, strip, plus)) in [
        (TabLayout::Vertical, TabStripPlace::OwnRow, "new-tab"),
        (
            TabLayout::Horizontal,
            TabStripPlace::OwnRow,
            "strip-new-tab",
        ),
        (
            TabLayout::Horizontal,
            TabStripPlace::TitleBar,
            "strip-new-tab",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        place(cx, layout, strip, nav);
        let at = bounds(cx, plus).center();
        click(cx, at);
        ws.update(cx, |ws, _| {
            assert!(ws.palette.open.is_none(), "{layout:?} {strip:?}: no box");
            assert_eq!(ws.tab_views().count(), n + 2, "{layout:?} {strip:?}");
        });
        assert_eq!(shown_page(cx), Some(t!("home.title").into_owned()));
    }
}

/// #873: a pinned tab is drawn narrow, so hovering it shows a tooltip, and a screen reader reads
/// its full title and that it is pinned. Checked on the strip in its own row and in the title bar.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_pinned_tab_shows_its_full_name_on_hover_in_its_own_row(cx: &mut TestAppContext) {
    pinned_tab_names(cx, TabStripPlace::OwnRow);
}

/// [`a_pinned_tab_shows_its_full_name_on_hover_in_its_own_row`], with the strip in the title bar.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_pinned_tab_shows_its_full_name_on_hover_in_the_title_bar(cx: &mut TestAppContext) {
    pinned_tab_names(cx, TabStripPlace::TitleBar);
}

fn pinned_tab_names(cx: &mut TestAppContext, strip: TabStripPlace) {
    {
        let (ws, _view, cx) = open(cx, 1500.);
        open_tabs(&ws, cx, 2);
        ws.update(cx, |ws, cx| ws.toggle_pin(0, cx));
        place(cx, TabLayout::Horizontal, strip, NavPlace::SidebarTop);
        let tab = bounds(cx, "tab-0");
        cx.simulate_mouse_move(
            Point {
                x: tab.left() + px(24.),
                y: tab.center().y,
            },
            None,
            Modifiers::none(),
        );
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(800));
        settle(cx);
        assert!(
            drawn(cx, "tooltip-card"),
            "{strip:?}: the pinned tab's tooltip"
        );
        let read = tabs_read(cx);
        assert_eq!(read[0].0, "reports", "{strip:?}: the full title");
        let pinned = t!("sidebar.tab_pinned").into_owned();
        let screen = screen::Screen::read(cx);
        assert!(
            screen
                .with_role("Tab")
                .any(|n| n.label() == "reports" && n.description().contains(&pinned)),
            "{strip:?}: read as pinned"
        );
    }
}

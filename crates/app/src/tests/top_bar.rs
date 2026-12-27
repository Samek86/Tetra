//! The title row and the pane rows: the search box sits on the right of the title row, the
//! command menu on the left, and the box searches the active pane (each pane keeps its own
//! query); every pane's first row holds its badge, Up and its path bar. What a pane is filtered
//! by is the search box's (its tokens and scope). The item count and the selection's summary are
//! in the status chip (`tests/status_chip.rs`).

use std::sync::Arc;

use gpui::{Bounds, Focusable as _, Modifiers, MouseButton, Pixels, Point, point, px, size};

use super::*;
use crate::theme;

const DEEP: &str = r"C:\top1\projects\clients\acme\reports";
const OTHER: &str = r"C:\other";

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

/// The title row has Windows' shield only while Arke runs as administrator on its own (#955).
#[gpui::test]
fn the_title_row_marks_an_administrators_arke(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\o", vec![file("a.txt", 1)]);
    let (_ws, cx) = setup_workspace(cx, fs, r"C:\o");
    settle(cx);
    assert!(cx.debug_bounds("admin-mark").is_none());
    cx.update(|_, cx| cx.set_global(crate::explorer::AdminAlone));
    settle(cx);
    let mark = cx.debug_bounds("admin-mark").expect("the shield");
    let row = cx.debug_bounds("title-row").expect("the title row");
    assert!(mark.left() > row.center().x && mark.right() <= row.right());
}

/// Whether a screen reader reads the pane row's button `id` as focused: the one the keyboard is
/// on. The two "⋯" buttons have one name, so the element tells them apart.
fn keyboard_on(cx: &mut VisualTestContext, id: &str) -> bool {
    screen::connect(cx);
    let element = format!("\"{id}\"");
    screen::Screen::read(cx).focused().is_some_and(|n| {
        n.json()["element_id"]
            .as_str()
            .is_some_and(|e| e.contains(&element))
    })
}

fn open_deep(
    cx: &mut TestAppContext,
    width: f32,
) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_many(DEEP, 3);
    fs.insert_many(OTHER, 2);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), DEEP);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(DEEP));
    cx.simulate_resize(size(px(width), px(650.)));
    settle(cx);
    (ws, view, cx)
}

/// The folder of #528's report (`D:\Transfer\Programs\Word\Macros`), five levels deep.
const ISSUE: &str = r"C:\Transfer\Programs\Word\Macros";
/// A shallow folder holding the same files as [`ISSUE`], so the pane row has the same to show.
const SHALLOW: &str = r"C:\shallow";

/// Like [`open_deep`], on [`ISSUE`], with [`SHALLOW`] and [`OTHER`] beside it.
fn open_pair(
    cx: &mut TestAppContext,
    width: f32,
) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_many(ISSUE, 3);
    fs.insert_many(SHALLOW, 3);
    fs.insert_many(OTHER, 2);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), ISSUE);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(ISSUE));
    cx.simulate_resize(size(px(width), px(650.)));
    settle(cx);
    (ws, view, cx)
}

/// Shows `path` in `view`, loaded and drawn.
fn go(cx: &mut VisualTestContext, view: &Entity<Explorer>, path: &str) {
    view.update(cx, |e, cx| {
        e.navigate(PathBuf::from(path), NavKind::New, cx);
    });
    wait_until(cx, view, path, loaded(path));
    settle(cx);
}

/// Splits the tab; the right pane shows [`OTHER`].
fn split(
    ws: &Entity<Workspace>,
    left: &Entity<Explorer>,
    cx: &mut VisualTestContext,
) -> Entity<Explorer> {
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::ToggleSplit));
    cx.run_until_parked();
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| {
        e.navigate(PathBuf::from(OTHER), NavKind::New, cx);
    });
    wait_until(cx, &right, "right pane", loaded(OTHER));
    settle(cx);
    right
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} drawn"))
}

fn near(a: Pixels, b: Pixels, within: f32) -> bool {
    (a - b).abs() <= px(within)
}

/// Whether `view`'s search box has keyboard focus.
fn searching(cx: &mut VisualTestContext, view: &Entity<Explorer>) -> bool {
    cx.update(|window, cx| {
        view.read(cx)
            .filter_input_for_test()
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    })
}

fn press(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
}

const LONG_QUERY: &str = "quarterly budget review summary for the acme corporation account \
     with every attachment, draft and note from this year, and then some more words";

#[gpui::test]
fn the_search_box_sits_centered_in_the_title_row(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    let title = bounds(cx, "title-content");
    let search = bounds(cx, "filter-box");
    let caption = bounds(cx, "caption-lead");
    let menu = bounds(cx, "menu-new-folder");
    // The split pair sits fixed between the search box and the window buttons.
    let split_right = bounds(cx, "toggle-split");
    let split_below = bounds(cx, "split-below");
    assert!(
        near(split_right.left(), search.right() + px(8.), 1.)
            && near(split_below.right(), caption.left(), 1.),
        "the split pair right of the search box: {search:?} {split_right:?} {split_below:?} {caption:?}"
    );
    assert!(
        (px(140.)..=px(300.)).contains(&search.size.width),
        "rests between 140 and 300: {search:?}"
    );
    assert!(
        near(menu.left(), title.left() + px(8.), 1.),
        "the menu starts 8 px in: {menu:?} {title:?}"
    );
    assert!(near(menu.size.width, px(32.), 1.), "{menu:?}");
    // New file sits between New folder and Paste.
    let new_file = bounds(cx, "menu-new-file");
    assert!(
        near(new_file.left(), menu.right() + px(4.), 1.),
        "buttons are 4 px apart: {menu:?} {new_file:?}"
    );
    // The pane's own row, below: Up and the path bar. The commands are the menu.
    let row = bounds(cx, "pane-row");
    let path = bounds(cx, "path-bar");
    assert!(row.top() >= title.bottom());
    assert!(path.top() >= row.top() && path.bottom() <= row.bottom());
    assert!(
        path.size.width > px(600.),
        "the path bar fills the pane row"
    );
    assert!(cx.debug_bounds("sel-cut").is_none());
    assert!(cx.debug_bounds("sort-options").is_some());
}

#[gpui::test]
fn long_text_grows_the_search_box_but_never_over_the_buttons(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 2200.);
    let rest = bounds(cx, "filter-box");
    cx.dispatch_action(FocusFilter);
    cx.simulate_input(&LONG_QUERY.repeat(2));
    settle(cx);
    assert!(view.update(cx, |v, _| v.query.len()) > 200);
    let search = bounds(cx, "filter-box");
    let title = bounds(cx, "title-row");
    let caption = bounds(cx, "caption-lead");
    assert!(search.size.width > rest.size.width + px(100.), "{search:?}");
    assert!(search.left() >= title.left());
    assert!(
        search.right() <= caption.left() + px(0.5),
        "{search:?} {caption:?}"
    );
    // Not in use: back to its resting width.
    view.update_in(cx, Explorer::cancel_path_edit);
    settle(cx);
    assert!(near(
        bounds(cx, "filter-box").size.width,
        rest.size.width,
        1.
    ));
}

#[gpui::test]
fn splitting_the_tab_does_not_move_the_title_row(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    let title = bounds(cx, "title-row");
    let search = bounds(cx, "filter-box");
    split(&ws, &left, cx);
    assert_eq!(bounds(cx, "title-row"), title);
    assert_eq!(bounds(cx, "filter-box"), search);
}

/// Each pane keeps its own query; the search box shows the active pane's. A filtered pane beside
/// the active one says its query after its path (#216), which brings it back to the search box;
/// the pane row has no chip of its own.
#[gpui::test]
fn each_pane_keeps_its_own_filter(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    let right = split(&ws, &left, cx);
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::Activated));
    settle(cx);
    cx.dispatch_action(FocusFilter);
    cx.simulate_input("qu");
    settle(cx);
    assert!(searching(cx, &left));

    // The right pane becomes active: the search box is its own, empty one.
    right.update(cx, |_, cx| cx.emit(ExplorerEvent::Activated));
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.active_pane()), 1);
    assert_eq!(left.update(cx, |v, _| v.query.clone()), "qu");
    assert!(right.update(cx, |v, _| v.query.is_empty()));
    cx.dispatch_action(FocusFilter);
    settle(cx);
    assert!(searching(cx, &right), "Ctrl+F searches the active pane");
    cx.simulate_input("x");
    settle(cx);
    assert_eq!(right.update(cx, |v, _| v.query.clone()), "x");
    assert_eq!(left.update(cx, |v, _| v.query.clone()), "qu");

    // Escape clears only the right pane's filter.
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(right.update(cx, |v, _| v.query.is_empty()));
    assert_eq!(left.update(cx, |v, _| v.query.clone()), "qu");

    // The left pane's tag: activates it and puts its query back in the search box.
    assert!(
        cx.debug_bounds("filter-chip").is_none(),
        "no chip in the pane row"
    );
    let tag = bounds(cx, "path-filter-tag").center();
    press(cx, tag);
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.active_pane()), 0);
    assert!(searching(cx, &left));
    assert!(
        cx.debug_bounds("path-filter-tag").is_none(),
        "the active pane's query is the box's"
    );

    // × on the tag (the left pane inactive again) clears that pane's filter.
    right.update(cx, |_, cx| cx.emit(ExplorerEvent::Activated));
    settle(cx);
    let clear = bounds(cx, "path-filter-tag-clear").center();
    press(cx, clear);
    assert!(left.update(cx, |v, _| v.query.is_empty()));
    assert!(cx.debug_bounds("path-filter-tag").is_none());
}

#[gpui::test]
fn the_searched_pane_is_outlined_while_typing(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    assert!(cx.debug_bounds("search-target").is_none());
    cx.dispatch_action(FocusFilter);
    settle(cx);
    let outline = bounds(cx, "search-target");
    assert!(outline.top() >= bounds(cx, "title-row").bottom());
    view.update_in(cx, Explorer::cancel_path_edit);
    settle(cx);
    assert!(cx.debug_bounds("search-target").is_none());
}

/// A click in the preview pane leaves the search box, as one in the list does.
#[gpui::test]
fn a_click_in_the_preview_pane_leaves_the_search_box(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    view.update(cx, |v, cx| {
        v.display.preview_pane = true;
        cx.notify();
    });
    settle(cx);
    cx.dispatch_action(FocusFilter);
    settle(cx);
    assert!(searching(cx, &view));
    // Near the pane's foot, not its center: the search panel floats under the focused box
    // over the pane's upper half, and a press on the panel rightly stays in the box.
    let preview = bounds(cx, "preview-pane");
    let at = point(preview.center().x, preview.bottom() - px(16.));
    let panel = bounds(cx, "search-panel");
    assert!(
        !panel.contains(&at),
        "the press lands on the preview, not the search panel over it"
    );
    press(cx, at);
    assert!(!searching(cx, &view));
}

/// A press anywhere outside the path input ends editing, also on parts that don't take focus:
/// the column headers, the title row, the search box.
#[gpui::test]
fn a_press_outside_the_path_input_ends_editing(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1000.);
    let editing = super::path_bar::editing_path;
    for target in ["headers", "title", "search"] {
        cx.dispatch_action(FocusPathBar);
        settle(cx);
        assert!(editing(cx), "editing before pressing the {target}");
        let path = bounds(cx, "path-bar");
        let at = match target {
            "headers" => point(path.left() + px(40.), path.bottom() + px(25.)),
            "title" => bounds(cx, "caption-lead").center(),
            _ => bounds(cx, "filter-box").center(),
        };
        press(cx, at);
        assert!(!editing(cx), "a press on the {target} ends editing");
    }
    // A press inside the input keeps editing.
    cx.dispatch_action(FocusPathBar);
    settle(cx);
    let input = bounds(cx, "path-bar").center();
    press(cx, input);
    assert!(editing(cx));
}

/// The search box says what the pane is filtered by: the pane row carries no chip or other
/// description of the query, so the path bar keeps its room.
#[gpui::test]
fn the_pane_row_has_no_query_description(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1000.);
    let before = bounds(cx, "path-bar").size.width;
    cx.dispatch_action(FocusFilter);
    cx.simulate_input("file");
    settle(cx);
    let parts = view.update(cx, |v, cx| v.info_parts(cx));
    assert!(
        parts.iter().all(|p| !p.contains("file")),
        "no description of the query: {parts:?}"
    );
    view.update_in(cx, Explorer::cancel_path_edit);
    settle(cx);
    assert!(cx.debug_bounds("filter-chip").is_none());
    assert!(
        cx.debug_bounds("path-filter-tag").is_none(),
        "unsplit: the box says it"
    );
    let after = bounds(cx, "path-bar").size.width;
    assert!(
        near(after, before, 1.),
        "the path bar keeps its room: {before:?} -> {after:?}"
    );
}

/// The filters set from the panel are tokens in the search box, before the text typed: a term
/// typed by hand becomes one when a space ends it, Backspace at the start of the text removes the
/// last one, × removes one, Esc clears the box. The query stays one text.
#[gpui::test]
fn conditions_are_tokens_in_the_search_box(cx: &mut TestAppContext) {
    use arke_core::index_query::Facet;
    let (_ws, view, cx) = open_deep(cx, 1600.);
    let query = |cx: &mut VisualTestContext| view.update(cx, |v, _| v.query.clone());
    // The tokens as a screen reader finds them: each named on its × button.
    let terms = super::search::search_tokens;
    let input = view.update(cx, |v, _| v.filter_input_for_test());
    let typed = |cx: &mut VisualTestContext| input.update(cx, |i, _| i.text().to_owned());
    cx.dispatch_action(FocusFilter);
    settle(cx);

    view.update_in(cx, |v, window, cx| {
        v.set_facet(Facet::Type, Some("type:image"), window, cx);
    });
    settle(cx);
    assert_eq!(query(cx), "type:image");
    assert_eq!(terms(cx), [t!("filter.type_image").into_owned()]);
    assert_eq!(typed(cx), "", "the term is a token, not text");
    assert!(cx.debug_bounds("filter-token-0").is_some());
    assert!(
        cx.debug_bounds("filter-chip").is_none(),
        "nothing in the pane row"
    );

    cx.simulate_input("qu");
    assert_eq!(query(cx), "type:image qu");
    cx.simulate_keystrokes("backspace backspace");
    assert_eq!(query(cx), "type:image", "Backspace edits the text first");
    cx.simulate_keystrokes("backspace");
    assert!(terms(cx).is_empty(), "then takes the last token");
    assert_eq!(query(cx), "");

    // Typed by hand: a token once a space ends it; the text goes on after it.
    cx.simulate_input("ext:txt ");
    assert_eq!(terms(cx), ["ext:txt"]);
    assert_eq!(typed(cx), "");
    cx.simulate_input("me");
    assert_eq!(query(cx), "ext:txt me");
    settle(cx);
    let remove = bounds(cx, "filter-token-remove-0").center();
    press(cx, remove);
    assert!(terms(cx).is_empty());
    assert_eq!(query(cx), "me");

    // Esc clears the text and the tokens.
    view.update_in(cx, |v, window, cx| {
        v.set_facet(Facet::Size, Some("size:>1mb"), window, cx);
    });
    assert_eq!(query(cx), "size:>1mb me");
    cx.simulate_keystrokes("escape");
    assert_eq!(query(cx), "");
    assert!(terms(cx).is_empty());
}

/// A box too narrow for every token shows one counting them, and its × removes them all; a wide
/// one shows each.
#[gpui::test]
fn conditions_collapse_to_a_count_in_a_narrow_box(cx: &mut TestAppContext) {
    use arke_core::index_query::Facet;
    for (width, counted) in [(1600., false), (700., true)] {
        let (_ws, view, cx) = open_deep(cx, width);
        cx.dispatch_action(FocusFilter);
        view.update_in(cx, |v, window, cx| {
            v.set_facet(Facet::Type, Some("type:image"), window, cx);
            v.set_facet(Facet::Size, Some("size:>1mb"), window, cx);
            v.set_facet(Facet::Date, Some("dm:thisweek"), window, cx);
        });
        settle(cx);
        assert_eq!(
            cx.debug_bounds("filter-token-count").is_some(),
            counted,
            "{width}: counted"
        );
        assert_eq!(
            cx.debug_bounds("filter-token-2").is_some(),
            !counted,
            "{width}: each token"
        );
        let search = bounds(cx, "filter-box");
        assert!(
            search.right() <= bounds(cx, "title-row").right(),
            "{width}: the box stays in the title row"
        );
        if counted {
            let remove = bounds(cx, "filter-token-count-remove").center();
            press(cx, remove);
            assert!(view.update(cx, |v, _| v.query.is_empty()));
        }
    }
}

/// Split view: only the active pane's border color changes. The paper keeps its color, so there
/// is no wash under the rows.
#[gpui::test]
fn the_active_pane_has_a_thin_outline_and_no_tint(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    assert!(cx.debug_bounds("active-pane-outline").is_none(), "unsplit");
    assert!(cx.debug_bounds("active-pane-tint").is_none(), "unsplit");
    split(&ws, &left, cx);
    let outline = bounds(cx, "active-pane-outline");
    assert!(outline.size.width < px(1600.) / 2.);
    assert!(outline.top() >= bounds(cx, "title-row").bottom());
    assert!(
        cx.debug_bounds("active-pane-tint").is_none(),
        "the active pane changes its border only"
    );
    // Unsplit again: the one pane left is no longer marked.
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |_, cx| cx.emit(ExplorerEvent::ToggleSplit));
    cx.run_until_parked();
    settle(cx);
    assert!(cx.debug_bounds("active-pane-outline").is_none());
    assert!(cx.debug_bounds("active-pane-tint").is_none());
}

/// #646: the path bar is a field at rest in each pane of a split tab, with the search box's
/// resting fill and no line. Editing it gives the search box's focused fill and line at the same
/// place and height, and leaves the other pane's at rest.
#[gpui::test]
fn the_path_bar_is_a_field_in_each_pane(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    let right = split(&ws, &left, cx);
    let resting = crate::components::search_field(false, false);
    assert!(resting.0.a > 0., "the resting field has a fill");
    let field = |cx: &mut VisualTestContext, view: &Entity<Explorer>| {
        view.update(cx, |v, _| {
            (v.path_bar_bounds_for_test(), v.path_field_for_test())
        })
    };
    let (left_bar, left_field) = field(cx, &left);
    let (right_bar, right_field) = field(cx, &right);
    assert!(
        left_bar.size.width > px(0.) && right_bar.size.width > px(0.),
        "each pane draws its bar: {left_bar:?}, {right_bar:?}"
    );
    assert!(
        left_bar.right() <= right_bar.left(),
        "two bars, side by side: {left_bar:?}, {right_bar:?}"
    );
    assert_eq!(left_field, resting, "left pane at rest");
    assert_eq!(right_field, resting, "right pane at rest");

    right.update_in(cx, |v, window, cx| {
        v.focus_path_bar(&crate::explorer::FocusPathBar, window, cx);
    });
    settle(cx);
    // A bar is edited; the right pane's, as its field drawn below says.
    assert!(super::path_bar::editing_path(cx));
    let (editing_bar, editing_field) = field(cx, &right);
    assert_eq!(
        editing_field,
        crate::components::search_field(true, false),
        "editing: the search box's focused look"
    );
    assert_ne!(editing_field, resting, "editing reads apart from rest");
    assert_eq!(
        (editing_bar.origin, editing_bar.size.height),
        (right_bar.origin, right_bar.size.height),
        "the bar doesn't move or change height while edited"
    );
    assert_eq!(field(cx, &left).1, resting, "the other pane stays at rest");
}

/// A search box too narrow for "Search <folder> (Ctrl+F)" shows the short placeholder.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_narrow_search_box_shows_the_short_placeholder(cx: &mut TestAppContext) {
    // A screen reader names the box by the placeholder it shows.
    let placeholder = super::search::search_box_name;
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    // The resting box is half its old width, so the folder name does not fit.
    let shown = placeholder(cx);
    assert_eq!(shown, format!("{} (Ctrl+F)", t!("filter.placeholder")));
    assert!(!shown.contains("reports"));
    cx.simulate_resize(size(px(800.), px(650.)));
    settle(cx);
    assert_eq!(
        placeholder(cx),
        format!("{} (Ctrl+F)", t!("filter.placeholder"))
    );
}

/// A click in the split tab's shared preview leaves the search box too.
#[gpui::test]
fn a_click_in_the_shared_preview_leaves_the_search_box(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1700.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.preview_pane = true, cx));
    });
    let right = split(&ws, &left, cx);
    settle(cx);
    assert!(
        ws.update(cx, |ws, _| ws.shared_preview_for_test())
            .is_some()
    );
    cx.dispatch_action(FocusFilter);
    settle(cx);
    let active = ws.update(cx, |ws, _| ws.active_view().clone());
    assert_eq!(active, right);
    assert!(searching(cx, &active));
    let preview = bounds(cx, "shared-preview");
    press(
        cx,
        gpui::point(preview.right() - px(24.), preview.bottom() - px(24.)),
    );
    assert!(!searching(cx, &active));
}

#[gpui::test]
fn a_narrow_window_keeps_everything_in_reach(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 800.);
    let title = bounds(cx, "title-row");
    let search = bounds(cx, "filter-box");
    let caption = bounds(cx, "caption-lead");
    assert!(search.size.width > px(0.), "{search:?}");
    assert!(search.left() >= title.left() && search.right() <= caption.left() + px(0.5));
    if let Some(menu) = cx.debug_bounds("title-menu") {
        assert!(
            search.left() + px(0.5) >= menu.right(),
            "the search box stays clear of the menu: {search:?} {menu:?}"
        );
    }
    assert!(caption.right() + theme::h_ctl() * 3. <= px(800.));
    assert!(bounds(cx, "path-bar").size.width >= px(150.));
}

/// The commands live on the title menu. Selecting files enables Delete there; the pane row
/// keeps the path bar, and the count stays in the status row.
#[gpui::test]
fn the_selection_actions_share_the_pane_row(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    let status = bounds(cx, "status-row");
    assert!(
        status.top() >= bounds(cx, "pane-row").bottom(),
        "the item count is under the list, not in the row: {status:?}"
    );
    cx.simulate_keystrokes("ctrl-a");
    settle(cx);
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 3);
    assert!(cx.debug_bounds("menu-delete").is_some());
    assert!(cx.debug_bounds("sel-delete").is_none());
    assert!(cx.debug_bounds("selection-actions").is_none());
    assert!(bounds(cx, "path-bar").size.width > px(400.));
}

/// Selecting files does not squeeze the path bar: the commands are not on the pane row.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_selection_never_squeezes_the_path_bar(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1400.);
    let before = bounds(cx, "path-bar").size.width;
    cx.simulate_keystrokes("ctrl-a");
    settle(cx);
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 3);
    assert!(near(bounds(cx, "path-bar").size.width, before, 1.));
    assert!(cx.debug_bounds("menu-cut").is_some());
}

/// The title menu keeps the same buttons in a deep folder and a shallow one, at a wide window
/// and a narrow one. The pane row does not fold them into "⋯".
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_buttons_fold_by_the_width_alone(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_pair(cx, 1800.);
    for width in [1800., 1100., 800.] {
        cx.simulate_resize(size(px(width), px(650.)));
        settle(cx);
        go(cx, &view, SHALLOW);
        let shallow = bounds(cx, "path-bar").size.width;
        go(cx, &view, ISSUE);
        let deep = bounds(cx, "path-bar").size.width;
        assert!(
            cx.debug_bounds("menu-new-folder").is_some()
                || cx.debug_bounds("menu-overflow").is_some(),
            "{width}"
        );
        assert!(
            cx.debug_bounds("menu-delete").is_some() || cx.debug_bounds("menu-overflow").is_some(),
            "{width}"
        );
        assert!(cx.debug_bounds("sel-more").is_none(), "{width}");
        assert!(
            (shallow - deep).abs() < px(80.) || deep > px(80.),
            "both folders keep a path bar: {shallow:?} {deep:?}"
        );
    }
}

/// A window about 960 px wide still shows the commands on the title menu, in a deep folder.
#[gpui::test]
fn a_960_px_window_keeps_the_buttons_in_a_deep_folder(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_pair(cx, 960.);
    let wide = 960. + f32::from(crate::theme::tab_column_width());
    cx.simulate_resize(size(px(wide), px(650.)));
    settle(cx);
    go(cx, &view, ISSUE);
    assert!(cx.debug_bounds("menu-delete").is_some() || cx.debug_bounds("menu-overflow").is_some());
    assert!(cx.debug_bounds("sel-delete").is_none());
    go(cx, &view, SHALLOW);
    assert!(
        cx.debug_bounds("sort-options").is_some() || cx.debug_bounds("menu-overflow").is_some()
    );
}

/// Sort sits before View options on the title menu.
#[gpui::test]
fn the_view_tools_fold_in_order(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    let sort = bounds(cx, "sort-options");
    let options = bounds(cx, "view-options");
    assert!(
        sort.right() <= options.left(),
        "{sort:?} before {options:?}"
    );
    assert!(cx.debug_bounds("view-switcher").is_none());
}

/// A folder right under a drive keeps its name in a split pane with the tabs in the title bar,
/// where the path bar is at its narrowest: "C: › …" said nothing (D#620). The blank end for
/// clicking gives way first, whatever the width.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn a_folder_under_the_drive_keeps_its_name(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 2400.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| st.tab_layout = crate::settings::TabLayout::Horizontal,
                cx,
            );
        });
    });
    // C: › other
    split(&ws, &left, cx);
    settle(cx);
    let whole = bounds(cx, "crumb-1").size.width;
    let mut narrowest = px(f32::MAX);
    for width in (700..=2400_u16).rev().step_by(20) {
        cx.simulate_resize(size(px(f32::from(width)), px(650.)));
        settle(cx);
        let bar = bounds(cx, "path-bar");
        // Not even the name alone fits from there on.
        if bar.size.width < px(80.) {
            break;
        }
        let name = bounds(cx, "crumb-1");
        // Alone in the bar it has no › before it.
        let alone = cx.debug_bounds("crumb-0").is_none() && cx.debug_bounds("crumb-more").is_none();
        let needs = if alone { whole - theme::s_20() } else { whole };
        assert!(
            near(name.size.width, needs, 0.5),
            "{width} px: the name is {name:?} of {needs:?}, in {bar:?}"
        );
        assert!(
            name.right() <= bar.right(),
            "{width} px: {name:?} in {bar:?}"
        );
        assert!(
            bounds(cx, "path-blank").size.width >= px(8.),
            "{width} px: somewhere to click stays"
        );
        narrowest = narrowest.min(bar.size.width);
    }
    assert!(narrowest < px(215.), "as narrow as reported: {narrowest:?}");
}

/// Sort opens its flyout from the title menu.
#[gpui::test]
fn the_folded_sort_is_in_the_menu(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    let at = bounds(cx, "sort-options").center();
    press(cx, at);
    assert!(view.update(cx, |v, _| v.sort_options.is_open()));
}

/// Two panes share one menu. It stays put when the other pane is active. The built-in row
/// carries copy path and the preview / folder-tree toggles; sync and compare are
/// palette-only now, so a pair does not bring them back.
#[gpui::test]
fn each_pane_folds_its_own_row(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    let before = bounds(cx, "menu-new-folder");
    let _right = split(&ws, &left, cx);
    assert_eq!(bounds(cx, "menu-new-folder"), before);
    assert!(cx.debug_bounds("menu-copy-path").is_some());
    assert!(cx.debug_bounds("toggle-preview").is_some());
    assert!(cx.debug_bounds("toggle-folder-tree").is_some());
    assert!(cx.debug_bounds("toggle-sync").is_none());
    assert!(cx.debug_bounds("toggle-compare").is_none());
    assert!(cx.debug_bounds("sel-cut").is_none());
}

/// The toggles on the built-in row stay on the menu for a pair, in row order; the split
/// pair is fixed right of the search box, off the toolbar.
#[gpui::test]
fn the_folded_toggles_take_access_keys(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    split(&ws, &left, cx);
    let tree = bounds(cx, "toggle-folder-tree");
    let preview = bounds(cx, "toggle-preview");
    let search = bounds(cx, "filter-box");
    let split_right = bounds(cx, "toggle-split");
    let split_below = bounds(cx, "split-below");
    assert!(
        tree.right() <= preview.left()
            && preview.right() <= search.left()
            && search.right() <= split_right.left()
            && split_right.right() <= split_below.left(),
        "folder tree, preview, search, then the split pair: {tree:?} {preview:?} {search:?} {split_right:?} {split_below:?}"
    );
}

/// A single pane still draws the built-in toggles and the split pair right of the search
/// box; sync and compare stay off the row until they are added from the toolbar editor's
/// palette.
#[gpui::test]
fn the_dual_pane_toggles_fold_into_the_menu(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    assert!(cx.debug_bounds("toggle-folder-tree").is_some());
    assert!(cx.debug_bounds("toggle-preview").is_some());
    assert!(cx.debug_bounds("toggle-split").is_some());
    assert!(cx.debug_bounds("split-below").is_some());
    assert!(cx.debug_bounds("toggle-sync").is_none());
    assert!(cx.debug_bounds("toggle-compare").is_none());
}

/// Resizing keeps Up and the path bar, and the menu's commands.
#[gpui::test]
fn the_pane_row_keeps_up_with_a_resize(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    for width in [1600., 1100., 800.] {
        cx.simulate_resize(size(px(width), px(650.)));
        settle(cx);
        assert!(cx.debug_bounds("up").is_some(), "{width}");
        assert!(bounds(cx, "path-bar").size.width > px(40.), "{width}");
        assert!(
            cx.debug_bounds("menu-new-folder").is_some()
                || cx.debug_bounds("menu-overflow").is_some(),
            "{width}"
        );
    }
}

/// The keyboard reaches Delete on the title menu, not through a folded "⋯" on the pane row.
#[gpui::test]
fn the_folded_selection_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    cx.simulate_keystrokes("ctrl-a");
    settle(cx);
    view.update_in(cx, Explorer::focus_title_menu);
    settle(cx);
    assert!(keyboard_on(cx, "menu-new-folder") || keyboard_on(cx, "title-menu"));
    assert!(cx.debug_bounds("menu-delete").is_some());
    assert!(cx.debug_bounds("sel-more").is_none());
}

/// A narrow window keeps the commands, folding the tail into » rather than off the pane row.
#[gpui::test]
fn a_narrow_pane_folds_the_selection_actions_into_a_menu(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 720.);
    settle(cx);
    let overflow = cx.debug_bounds("menu-overflow").is_some();
    let delete = cx.debug_bounds("menu-delete").is_some();
    assert!(overflow || delete, "the commands stay reachable");
    assert!(cx.debug_bounds("sel-more").is_none());
}

/// Sort sits before View options, and opens the active pane's flyout.
#[gpui::test]
fn the_sort_button_sits_before_the_view_switcher(cx: &mut TestAppContext) {
    let (ws, left, cx) = open_deep(cx, 1600.);
    let sort = bounds(cx, "sort-options");
    let options = bounds(cx, "view-options");
    assert!(sort.top() < bounds(cx, "pane-row").top());
    assert!(
        sort.right() <= options.left(),
        "{sort:?} before {options:?}"
    );
    let right = split(&ws, &left, cx);
    let at = bounds(cx, "sort-options").center();
    press(cx, at);
    let open: Vec<bool> = [&left, &right]
        .into_iter()
        .map(|v| v.update(cx, |v, _| v.sort_options.is_open()))
        .collect();
    assert_eq!(open.iter().filter(|o| **o).count(), 1, "{open:?}");
}

/// Tabs on top, as in VS Code: the title row (search, window buttons) stays on top, as with tabs
/// in the sidebar; the tab strip goes under it, over the panes.
#[gpui::test]
fn horizontal_tabs_go_under_the_title_row(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open_deep(cx, 1000.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| st.tab_layout = crate::settings::TabLayout::Horizontal,
                cx,
            );
        });
    });
    settle(cx);
    let title = bounds(cx, "title-row");
    let strip = bounds(cx, "tab-strip");
    let search = bounds(cx, "filter-box");
    assert_eq!(title.top(), px(0.), "the title row is on top");
    assert!(strip.top() >= title.bottom() - px(0.5), "the tabs under it");
    // The title-row search starts after the empty window lead when the sidebar column is
    // gone, so the strip (the full column) begins to the left of that box. It still sits
    // under the title band.
    if crate::theme::sidebar_gone() {
        let lead = bounds(cx, "window-lead");
        assert!(
            (strip.left() - lead.left()).abs() <= px(1.),
            "the strip starts with the window lead, not in a sidebar: strip {:?} lead {:?}",
            strip.left(),
            lead.left()
        );
    } else {
        assert!(
            strip.left() >= title.left() - px(0.5),
            "over the panes, not the sidebar"
        );
    }
    assert!(search.right() <= title.right());
    assert!(
        cx.debug_bounds("caption-lead").is_some(),
        "the title row has the window buttons"
    );

    // More tabs than fit: the strip scrolls, and the active tab is scrolled into view.
    let paths: Vec<String> = (0..14).map(|i| format!(r"C:\tabs\tab{i}")).collect();
    for path in &paths {
        ws.update_in(cx, |ws, window, cx| {
            let at = ws.tab_views().count();
            ws.open_tab(PathBuf::from(path), at, true, window, cx);
        });
    }
    settle(cx);
    let strip = bounds(cx, "tab-strip-tabs");
    let last = ws.update(cx, |ws, _| ws.tab_views().count() - 1);
    let tab = cx
        .debug_bounds(Box::leak(format!("tab-{last}").into_boxed_str()))
        .expect("the active tab is drawn");
    assert!(
        tab.left() >= strip.left() - px(1.) && tab.right() <= strip.right() + px(1.),
        "the active (last) tab is in view: {tab:?} in {strip:?}"
    );
}

/// Rests the mouse at `at` long enough for gpui to show the tooltip there.
fn hover_for_tooltip(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(800));
    settle(cx);
}

/// What something was just dropped on says nothing until the pointer comes back to it.
#[gpui::test]
fn no_tooltip_where_something_was_dropped(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1200.);
    let blank = bounds(cx, "path-blank");
    let at = point(blank.center().x, blank.top() + px(4.));
    let away = point(px(600.), px(500.));
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::FileDrop(gpui::FileDropEvent::Entered {
                position: at,
                paths: gpui::ExternalPaths(vec![std::path::PathBuf::from("a.txt")].into()),
            }),
            cx,
        );
        window.dispatch_event(
            gpui::PlatformInput::FileDrop(gpui::FileDropEvent::Submit { position: at }),
            cx,
        );
    });
    settle(cx);
    hover_for_tooltip(cx, at + point(px(1.), px(0.)));
    assert!(cx.debug_bounds("tooltip-card").is_none(), "just dropped");
    cx.simulate_mouse_move(away, None, Modifiers::none());
    settle(cx);
    hover_for_tooltip(cx, at + point(px(10.), px(0.)));
    assert!(cx.debug_bounds("tooltip-card").is_some(), "back again");
}

/// #246: a tooltip at the mouse starts below the pointer's arrow, not at its tip, so the arrow
/// doesn't cover it; the sidebar button's sits under the button like Back and Forward beside it.
#[gpui::test]
fn tooltips_clear_the_pointer(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1200.);
    // The collapse button is on the places column's title row.
    places_sidebar(cx);
    // The path bar's blank part: a tooltip at the mouse.
    let blank = bounds(cx, "path-blank");
    let at = point(blank.center().x, blank.top() + px(4.));
    hover_for_tooltip(cx, at);
    let card = bounds(cx, "tooltip-card");
    assert!(
        card.top() >= at.y + px(18.),
        "below the arrow: mouse {:?}, tooltip {:?}",
        at.y,
        card.top()
    );
    cx.simulate_mouse_move(point(px(600.), px(500.)), None, Modifiers::none());
    settle(cx);

    // The sidebar button: its tooltip sits under the button, like Back and Forward beside it.
    let button = bounds(cx, "sidebar-toggle");
    for at in [
        point(button.center().x, button.top() + px(2.)),
        point(button.right() - px(2.), button.bottom() - px(2.)),
    ] {
        hover_for_tooltip(cx, at);
        let card = bounds(cx, "tooltip-card");
        assert!(
            near(card.top(), button.bottom() + theme::s_8(), 1.),
            "under the button: button {:?}, tooltip {:?}",
            button.bottom(),
            card.top()
        );
        cx.simulate_mouse_move(point(px(600.), px(500.)), None, Modifiers::none());
        settle(cx);
    }
}

/// A pointer that jumps off a button and out of the window takes the button's tooltip with it, and
/// none comes up for a button it had left before its tooltip was due. Nothing in the window was
/// moved over on the way out, so only the window's "the pointer is gone" tells.
#[gpui::test]
fn a_tooltip_goes_when_the_pointer_leaves_the_window(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1200.);
    // The collapse button is on the places column's title row.
    places_sidebar(cx);
    let button = bounds(cx, "sidebar-toggle").center();
    let leave = |cx: &mut VisualTestContext| {
        cx.simulate_event(gpui::MouseExitEvent {
            position: button,
            ..Default::default()
        });
        settle(cx);
    };
    hover_for_tooltip(cx, button);
    assert!(cx.debug_bounds("tooltip-card").is_some(), "over the button");
    leave(cx);
    assert!(cx.debug_bounds("tooltip-card").is_none(), "gone with it");

    cx.simulate_mouse_move(button, None, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(100));
    leave(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(1500));
    settle(cx);
    assert!(cx.debug_bounds("tooltip-card").is_none(), "left too soon");

    hover_for_tooltip(cx, button);
    assert!(cx.debug_bounds("tooltip-card").is_some(), "back over it");
}

/// The search box's placeholder always starts with the same verb, whatever the scope (#388): the
/// folder shown, the subfolders of it, the whole PC. The shortcut hint stays on the folder one.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_search_placeholder_follows_the_scope(cx: &mut TestAppContext) {
    use crate::explorer::scope::Scope;
    rust_i18n::set_locale("en");
    let (_ws, view, cx) = open_deep(cx, 1600.);
    // A screen reader names the box by the placeholder it shows.
    let shown = |cx: &mut VisualTestContext| {
        settle(cx);
        super::search::search_box_name(cx)
    };
    // The resting box is too narrow for the folder's name, so the screen reader hears the
    // short form. The full wording still follows the scope.
    assert_eq!(shown(cx), "Search (Ctrl+F)");
    let wording =
        |cx: &mut VisualTestContext| view.update(cx, |v, cx| v.filter_placeholder("en", false, cx));
    assert_eq!(wording(cx), "Search reports (Ctrl+F)");
    view.update(cx, |v, cx| v.set_scope(Scope::Subfolders, cx));
    assert_eq!(wording(cx), "Search subfolders of reports");
    view.update(cx, |v, cx| v.set_scope(Scope::Computer, cx));
    assert_eq!(wording(cx), "Search this PC");
    view.update(cx, |v, cx| v.set_scope(Scope::Here, cx));
    assert_eq!(wording(cx), "Search reports (Ctrl+F)");

    // Other languages go through the same function; only the verb and the wording differ.
    let in_zh = |cx: &mut VisualTestContext, scope: Scope, locale: &str| {
        view.update(cx, |v, cx| {
            v.set_scope(scope, cx);
            v.filter_placeholder(locale, false, cx)
        })
    };
    assert_eq!(in_zh(cx, Scope::Here, "zh-TW"), "搜尋「reports」（Ctrl+F）");
    assert_eq!(
        in_zh(cx, Scope::Subfolders, "zh-TW"),
        "搜尋「reports」的子資料夾"
    );
    assert_eq!(in_zh(cx, Scope::Computer, "zh-TW"), "搜尋整台電腦");
    assert_eq!(in_zh(cx, Scope::Here, "zh-CN"), "搜索“reports”（Ctrl+F）");
    assert_eq!(in_zh(cx, Scope::Computer, "zh-CN"), "搜索整台电脑");
}

// Dragging the search box moves the window, like the rest of the title bar.

/// A press at the box's middle, a move by `by` with the button down, and the release.
fn drag_search_box(cx: &mut VisualTestContext, by: f32) {
    cx.set_drag_threshold(size(px(4.), px(4.)));
    let at = bounds(cx, "filter-box").center();
    let to = at + point(px(by), px(0.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(cx);
}

#[gpui::test]
fn a_small_move_on_the_search_box_is_still_a_click(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    drag_search_box(cx, 3.);
    assert_eq!(cx.window_moves(), 0);
    assert!(searching(cx, &view), "the click enters the search");
}

#[gpui::test]
fn dragging_the_idle_search_box_moves_the_window(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    drag_search_box(cx, 20.);
    assert_eq!(cx.window_moves(), 1);
    assert!(!searching(cx, &view), "the drag doesn't enter the search");
}

#[gpui::test]
fn the_window_moves_once_per_press(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open_deep(cx, 1600.);
    cx.set_drag_threshold(size(px(4.), px(4.)));
    let at = bounds(cx, "filter-box").center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    for step in [10., 20., 30.] {
        let to = at + point(px(step), px(0.));
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    }
    assert_eq!(cx.window_moves(), 1);
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dragging_in_the_search_box_while_typing_selects_text(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open_deep(cx, 1600.);
    cx.dispatch_action(FocusFilter);
    cx.simulate_input("quarterly budget");
    settle(cx);
    let input = view.update(cx, |v, _| v.filter_input_for_test());
    // From past the text's end back over it.
    let search = bounds(cx, "filter-box");
    let from = search.center();
    let to = from - point(search.size.width * 0.4, px(0.));
    cx.set_drag_threshold(size(px(4.), px(4.)));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(cx.window_moves(), 0);
    assert!(searching(cx, &view));
    assert!(!input.read_with(cx, |i, _| i.selection().is_empty()));
}

/// #806: a split tab whose active side is in the column view previews in that side's own last
/// column only; no shared preview is drawn beside it to say so. Back in another view, the shared
/// preview is back.
#[gpui::test]
fn the_column_view_side_of_a_split_has_no_shared_preview(cx: &mut TestAppContext) {
    use crate::explorer::ViewMode;
    let (ws, left, cx) = open_deep(cx, 1700.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(|st| st.preview_pane = true, cx));
    });
    let right = split(&ws, &left, cx);
    settle(cx);
    assert!(
        ws.update(cx, |ws, _| ws.shared_preview_for_test())
            .is_some(),
        "the details view gets the shared preview"
    );
    right.update(cx, |v, cx| v.pick_view_mode(ViewMode::Columns, cx));
    settle(cx);
    assert!(
        ws.update(cx, |ws, _| ws.shared_preview_for_test())
            .is_none(),
        "the column view previews in its own last column"
    );
    assert!(cx.debug_bounds("shared-preview").is_none());

    right.update(cx, |v, cx| v.pick_view_mode(ViewMode::Details, cx));
    settle(cx);
    assert!(
        ws.update(cx, |ws, _| ws.shared_preview_for_test())
            .is_some(),
        "back in the details view, the shared preview is back"
    );
}

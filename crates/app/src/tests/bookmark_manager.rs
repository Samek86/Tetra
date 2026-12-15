//! The bookmark manager opens as one tab, filters its list, and keeps the fixed groups fixed.

use gpui::Modifiers;

use super::*;

fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\w", vec![dir("a")]);
    fs.insert_dir(r"C:\w\a", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(900.)));
    cx.run_until_parked();
    (ws, cx)
}

fn tab_count(ws: &Entity<Workspace>, cx: &mut VisualTestContext) -> usize {
    ws.update(cx, |ws, _| ws.tab_views().count())
}

fn set_bookmarks(cx: &mut VisualTestContext, nodes: Vec<crate::bookmarks::Bookmark>) {
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    settings.bookmarks = Some(nodes);
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
}

/// Ctrl+Shift+O opens one manager tab and focuses it again. The bar menu and the window menu
/// offer the same page.
#[gpui::test]
fn the_manager_opens_once_and_is_focused_again(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    assert_eq!(tab_count(&ws, cx), 1);
    assert!(cx.debug_bounds("bookmark-manager").is_none());

    cx.simulate_keystrokes("ctrl-shift-o");
    assert_eq!(tab_count(&ws, cx), 2);
    assert!(cx.debug_bounds("bookmark-manager").is_some());

    cx.simulate_keystrokes("ctrl-shift-o");
    assert_eq!(tab_count(&ws, cx), 2, "a second press focuses the open tab");
    assert!(cx.debug_bounds("bookmark-manager").is_some());

    cx.simulate_keystrokes("ctrl-shift-tab");
    assert!(cx.debug_bounds("bookmark-manager").is_none());
    assert_eq!(tab_count(&ws, cx), 2);

    cx.simulate_keystrokes("ctrl-shift-o");
    assert_eq!(tab_count(&ws, cx), 2);
    assert!(cx.debug_bounds("bookmark-manager").is_some());

    let bar = cx.debug_bounds("bookmarks-bar").expect("the bookmarks bar");
    cx.simulate_mouse_down(bar.center(), gpui::MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("bookmark-manage").is_some(),
        "the bar menu offers the manager"
    );

    ws.update_in(cx, |ws, window, cx| {
        ws.open_window_menu(gpui::point(gpui::px(40.), gpui::px(8.)), window, cx);
    });
    cx.run_until_parked();
    let label = t!("bookmarks.manage").into_owned();
    let labels = side_menus::labels(cx).expect("the window menu opens");
    assert!(labels.contains(&label), "{labels:?}");
}

/// The star at the front of the favorites bar opens the manager tab, and a second click keeps
/// the one manager tab.
#[gpui::test]
fn the_star_at_the_front_of_the_bar_opens_the_manager(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    cx.run_until_parked();
    let star = cx
        .debug_bounds("bookmark-manage-star")
        .expect("the star is drawn");
    let quick = cx
        .debug_bounds("bookmark-qa")
        .expect("the Quick access chip is drawn");
    assert!(
        star.right() <= quick.left(),
        "the star is the leftmost item of the bar"
    );
    assert!(cx.debug_bounds("bookmark-manager").is_none());

    click_drawn(cx, "bookmark-manage-star");
    assert_eq!(tab_count(&ws, cx), 2);
    assert!(cx.debug_bounds("bookmark-manager").is_some());

    click_drawn(cx, "bookmark-manage-star");
    assert_eq!(tab_count(&ws, cx), 2, "a second click keeps the open tab");
    assert!(cx.debug_bounds("bookmark-manager").is_some());
}

/// The search box filters the selected group's rows by name and by path.
#[gpui::test]
fn search_filters_the_list_by_name_and_path(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(
        cx,
        vec![
            crate::bookmarks::Bookmark::leaf(r"C:\Work\Alpha", "Alpha", false),
            crate::bookmarks::Bookmark::leaf(r"D:\Notes", "Beta", false),
        ],
    );
    cx.simulate_keystrokes("ctrl-shift-o");
    assert!(cx.debug_bounds("bm-row-0").is_some());
    assert!(cx.debug_bounds("bm-row-1").is_some());

    cx.simulate_keystrokes("ctrl-f");
    cx.simulate_input("beta");
    assert!(cx.debug_bounds("bm-row-0").is_some(), "the match stays");
    assert!(
        cx.debug_bounds("bm-row-1").is_none(),
        "the other row is hidden"
    );

    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("ctrl-f");
    cx.simulate_input(r"d:\notes");
    assert!(cx.debug_bounds("bm-row-0").is_some());
    assert!(cx.debug_bounds("bm-row-1").is_none());
}

/// A favorite folder or file shows its absolute path in a tooltip below it, and a
/// manager row's right click opens the same menu as its … button.
#[gpui::test]
fn favorites_show_their_path_and_rows_open_the_menu_on_right_click(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(
            r"F:\UTILS",
            "UTILS",
            false,
        )],
    );
    let chip = cx
        .debug_bounds("bookmark-0")
        .expect("the favorite chip is drawn");
    cx.simulate_mouse_move(chip.center(), None, Modifiers::none());
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(800));
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    let card = cx
        .debug_bounds("tooltip-card")
        .expect("the path tooltip shows");
    assert!(
        card.top() >= chip.bottom(),
        "below the chip: chip {:?}, tooltip {:?}",
        chip.bottom(),
        card.top()
    );

    cx.simulate_keystrokes("ctrl-shift-o");
    let row = cx.debug_bounds("bm-row-0").expect("the manager row");
    assert!(cx.debug_bounds("bm-menu").is_none());
    cx.simulate_mouse_down(row.center(), gpui::MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(row.center(), gpui::MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("bm-menu").is_some(),
        "right click opens the row menu"
    );
    assert!(cx.debug_bounds("bm-open").is_some());
    assert!(cx.debug_bounds("bm-delete").is_some());

    // A click on empty space closes the menu, as in the other menus: the scrim
    // covers the whole viewport, not just the anchored layer's own (empty) size.
    let scrim = cx.debug_bounds("bm-scrim").expect("the menu scrim");
    assert!(
        scrim.size.width >= gpui::px(1200.) && scrim.size.height >= gpui::px(900.),
        "the scrim covers the viewport: {scrim:?}"
    );
    let empty = gpui::point(gpui::px(1100.), gpui::px(800.));
    cx.simulate_click(empty, Modifiers::none());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("bm-menu").is_none(),
        "clicking empty space closes the row menu"
    );
}

/// Opens a bar chip's context menu.
fn bar_menu(cx: &mut VisualTestContext, selector: &'static str) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
        .center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
}

fn click_drawn(cx: &mut VisualTestContext, selector: &'static str) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

/// The name of the selected row of `role` in the window, as a screen reader reads it.
fn selected_label(cx: &mut VisualTestContext, role: &str) -> Option<String> {
    screen::connect(cx);
    screen::Screen::read(cx)
        .with_role(role)
        .find(|n| n.selected() == Some(true))
        .map(|n| n.label().to_owned())
}

/// The text in the focused text field: the field's synthetic text run.
fn focused_input_text(cx: &mut VisualTestContext) -> Option<String> {
    screen::connect(cx);
    let screen = screen::Screen::read(cx);
    let focused = screen.focused()?;
    (focused.role() == "TextInput").then(|| {
        focused
            .descendants()
            .into_iter()
            .find(|n| n.role() == "TextRun")
            .map_or_else(|| focused.value().to_owned(), |n| n.value().to_owned())
    })
}

/// The bar's New group on a group opens Manage favorites with the new group under it, its name
/// selected in the focused rename field, ready to type.
#[gpui::test]
fn bar_new_group_opens_the_manager_ready_to_name(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);
    assert_eq!(tab_count(&ws, cx), 1);

    bar_menu(cx, "bookmark-0");
    click_drawn(cx, "bookmark-new-group-here");

    assert_eq!(tab_count(&ws, cx), 2, "one manager tab");
    assert!(cx.debug_bounds("bookmark-manager").is_some());
    assert_eq!(
        selected_label(cx, "TreeItem").as_deref(),
        Some("Work"),
        "the group acted on is selected in the tree"
    );
    let name = t!("bookmarks.group_name").into_owned();
    assert_eq!(
        selected_label(cx, "ListBoxOption"),
        Some(format!("{name}, {}", t!("bookmarks.kind_group"))),
        "the new group is the selected row"
    );
    assert_eq!(
        focused_input_text(cx).as_deref(),
        Some(name.as_str()),
        "the new group's name field has the keyboard"
    );

    // The name was selected, so typing replaces it.
    cx.simulate_input("Projects");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| crate::bookmarks::load(cx)[0].children[0].name.clone()),
        "Projects"
    );
    assert_eq!(focused_input_text(cx), None, "the rename is done");
}

/// The bar's Rename on a group opens Manage favorites with that group selected and its name in
/// the focused rename field.
#[gpui::test]
fn bar_rename_opens_the_manager_on_the_group(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);

    bar_menu(cx, "bookmark-0");
    click_drawn(cx, "bookmark-rename");

    assert_eq!(tab_count(&ws, cx), 2);
    assert_eq!(
        selected_label(cx, "TreeItem").as_deref(),
        Some(t!("bookmarks.manager_root").as_ref()),
        "the parent group is selected"
    );
    assert_eq!(
        selected_label(cx, "ListBoxOption"),
        Some(format!("Work, {}", t!("bookmarks.kind_group"))),
        "the group's row is selected"
    );
    assert_eq!(focused_input_text(cx).as_deref(), Some("Work"));

    // The name was selected, so typing replaces it.
    cx.simulate_input("Projects");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        cx.update(|_, cx| crate::bookmarks::load(cx)[0].name.clone()),
        "Projects"
    );
}

/// Asking twice uses the one manager tab, for both requests.
#[gpui::test]
fn bar_requests_reuse_the_manager_tab(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);

    for _ in 0..2 {
        bar_menu(cx, "bookmark-0");
        click_drawn(cx, "bookmark-rename");
        assert_eq!(tab_count(&ws, cx), 2);
    }
    assert!(cx.debug_bounds("bookmark-manager").is_some());
    assert_eq!(focused_input_text(cx).as_deref(), Some("Work"));

    // Escape leaves the name as it was; New group opens one in the same tab.
    cx.simulate_keystrokes("escape");
    for _ in 0..2 {
        bar_menu(cx, "bookmark-0");
        click_drawn(cx, "bookmark-new-group-here");
        assert_eq!(tab_count(&ws, cx), 2);
    }
    assert_eq!(tab_count(&ws, cx), 2);
    assert!(cx.debug_bounds("bookmark-manager").is_some());
}

/// The bar has no inline rename field: its menu opens the manager's field instead.
#[gpui::test]
fn bar_has_no_inline_rename_input(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);
    screen::connect(cx);

    let text_inputs =
        |cx: &mut VisualTestContext| screen::Screen::read(cx).with_role("TextInput").count();
    let before = text_inputs(cx);

    bar_menu(cx, "bookmark-0");
    assert_eq!(
        text_inputs(cx),
        before,
        "the bar's menu has no inline rename input"
    );

    click_drawn(cx, "bookmark-new-group-here");
    assert!(cx.debug_bounds("bookmark-manager").is_some());
    assert!(
        focused_input_text(cx).is_some(),
        "the manager's rename field is the one shown"
    );
}

/// A This PC known folder hides from its right-click menu on the bar, stays in the
/// manager (faint), and Show again there brings it back.
#[gpui::test]
fn a_pc_folder_hides_and_shows_again_from_the_manager(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    let hidden = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            crate::settings::SettingsStore::global(cx)
                .read(cx)
                .settings
                .hidden_pc_folders
                .clone()
        })
    };
    assert!(hidden(cx).is_empty());

    // The PC dropdown's first row is Desktop; its menu offers Hide.
    click_drawn(cx, "bookmark-pc");
    bar_menu(cx, "bookmark-pc-0");
    assert!(
        cx.debug_bounds("bookmark-hide").is_some(),
        "the PC row menu offers Hide"
    );
    click_drawn(cx, "bookmark-hide");
    assert_eq!(hidden(cx), ["desktop"]);

    // Hidden: the dropdown no longer lists it (only the Recycle Bin is left).
    click_drawn(cx, "bookmark-pc");
    assert!(cx.debug_bounds("bookmark-pc-0").is_some());
    assert!(
        cx.debug_bounds("bookmark-pc-1").is_none(),
        "Desktop left the PC dropdown"
    );
    cx.simulate_click(
        gpui::point(gpui::px(600.), gpui::px(500.)),
        Modifiers::none(),
    );
    cx.run_until_parked();

    // The manager still lists it; its menu offers Show again.
    cx.simulate_keystrokes("ctrl-shift-o");
    click_drawn(cx, "bm-pc");
    let row = cx.debug_bounds("bm-row-0").expect("Desktop stays listed");
    cx.simulate_mouse_down(row.center(), gpui::MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(row.center(), gpui::MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("bm-show-again").is_some(),
        "the manager row menu offers Show again"
    );
    click_drawn(cx, "bm-show-again");
    assert!(hidden(cx).is_empty(), "shown again");
}

//! The favorites tiles left the sidebar. Folders the user pins live on the bookmarks bar.

use gpui::{Modifiers, point, px};

use super::tab_drag::{move_to, release_at, start_row_drag};
use super::*;

/// A window on `C:\w`.
fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\w",
        vec![dir("a"), dir("b"), dir("c"), file("note.txt", 1)],
    );
    fs.insert_dir(r"C:\w\a", Vec::new());
    fs.insert_dir(r"C:\w\b", Vec::new());
    fs.insert_dir(r"C:\w\c", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    cx.run_until_parked();
    (ws, cx)
}

/// A window on `C:\\w`, with its shell to read the file operations from.
fn window_with_shell(
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, Arc<FakeShell>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\w",
        vec![dir("a"), dir("b"), dir("c"), file("note.txt", 1)],
    );
    fs.insert_dir(r"C:\w\a", Vec::new());
    fs.insert_dir(r"C:\w\b", Vec::new());
    fs.insert_dir(r"C:\w\c", Vec::new());
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    cx.run_until_parked();
    (ws, shell, cx)
}

/// Drags the list row named `name` onto `at` and lets go there.
fn drag_row_to(
    cx: &mut VisualTestContext,
    ws: &Entity<Workspace>,
    name: &str,
    at: gpui::Point<gpui::Pixels>,
) {
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    let names = view.update(cx, |v, _| view_names(v));
    let row = names
        .iter()
        .position(|shown| shown == name)
        .unwrap_or_else(|| panic!("{name} is listed: {names:?}"));
    start_row_drag(cx, &view, row);
    move_to(cx, at);
    release_at(cx, at, Modifiers::none());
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

/// A group chip shows the stacked-cards icon, and no folder or file icon.
#[gpui::test]
fn a_group_chip_shows_the_stack_icon(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);
    assert!(cx.debug_bounds("bookmark-icon-group").is_some());
    assert!(cx.debug_bounds("bookmark-icon-folder").is_none());
    assert!(cx.debug_bounds("bookmark-icon-file").is_none());
}

// Upstream's sidebar favorites tests (F2/menu rename, tile and list drags, the Recycle Bin
// row) are dropped: Tetra moved favorites to the bookmarks bar, so those tiles, rows and the
// sidebar rename box are no longer drawn.

/// A folder favorite shows the file list's folder icon, and no group icon.
#[gpui::test]
fn a_folder_favorite_shows_the_folder_icon(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(r"C:\w\a", "", false)],
    );
    assert!(cx.debug_bounds("bookmark-icon-folder").is_some());
    assert!(cx.debug_bounds("bookmark-icon-group").is_none());
    assert!(cx.debug_bounds("bookmark-icon-file").is_none());
}

/// A file favorite shows the file list's icon for its type, and no group icon.
#[gpui::test]
fn a_file_favorite_shows_the_file_icon(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(
            r"C:\w\notes.txt",
            "",
            true,
        )],
    );
    assert!(cx.debug_bounds("bookmark-icon-file").is_some());
    assert!(cx.debug_bounds("bookmark-icon-group").is_none());
    assert!(cx.debug_bounds("bookmark-icon-folder").is_none());
}

/// A group menu opens under the chip. Moving onto another group opens that one instead.
#[gpui::test]
fn a_group_menu_opens_under_the_chip_and_follows_the_pointer(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    let qa = cx.debug_bounds("bookmark-qa").unwrap();
    cx.simulate_click(qa.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let menu = cx.debug_bounds("bookmark-menu-0").unwrap();
    assert!(
        (menu.left() - qa.left()).abs() < px(8.),
        "left {menu:?} chip {qa:?}"
    );
    assert!(
        menu.top() + px(2.) >= qa.bottom(),
        "under the chip {menu:?} {qa:?}"
    );

    let pc = cx.debug_bounds("bookmark-pc").unwrap();
    cx.simulate_mouse_move(pc.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    let menu = cx.debug_bounds("bookmark-menu-0").unwrap();
    assert!(
        (menu.left() - pc.left()).abs() < px(8.),
        "follows the pointer {menu:?} {pc:?}"
    );
}

/// A group inside a group opens beside its row. A file row closes that submenu.
#[gpui::test]
fn a_nested_group_opens_when_the_pointer_moves_onto_it(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    let mut inner = crate::bookmarks::Bookmark::group("Inner");
    inner
        .children
        .push(crate::bookmarks::Bookmark::leaf(r"C:\w\a", "A", false));
    let mut work = crate::bookmarks::Bookmark::group("Work");
    work.children.push(inner);
    work.children
        .push(crate::bookmarks::Bookmark::leaf(r"C:\w", "Folder", false));
    set_bookmarks(cx, vec![work]);

    let chip = cx.debug_bounds("bookmark-0").unwrap();
    cx.simulate_click(chip.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("bookmark-menu-1").is_none());

    let row = cx.debug_bounds("bookmark-node-0-0").unwrap();
    cx.simulate_mouse_move(row.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    let child = cx.debug_bounds("bookmark-menu-1").unwrap();
    assert!(child.left() + px(8.) >= row.right(), "{child:?} {row:?}");

    let file = cx.debug_bounds("bookmark-node-0-1").unwrap();
    cx.simulate_mouse_move(file.center(), None, gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("bookmark-menu-1").is_none());
}

/// Right-clicking an item inside a group menu keeps that menu open.
#[gpui::test]
fn a_right_click_inside_a_group_keeps_the_group_menu(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    let mut work = crate::bookmarks::Bookmark::group("Work");
    work.children
        .push(crate::bookmarks::Bookmark::leaf(r"C:\w\a", "A", false));
    set_bookmarks(cx, vec![work]);

    let chip = cx.debug_bounds("bookmark-0").unwrap();
    cx.simulate_click(chip.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let row = cx.debug_bounds("bookmark-node-0-0").unwrap().center();
    cx.simulate_mouse_down(row, gpui::MouseButton::Right, gpui::Modifiers::none());
    cx.simulate_mouse_up(row, gpui::MouseButton::Right, gpui::Modifiers::none());
    cx.run_until_parked();

    assert!(cx.debug_bounds("bookmark-menu-0").is_some());
    assert!(cx.debug_bounds("bookmark-node-0-0").is_some());
    assert!(cx.debug_bounds("bookmark-menu-1").is_some());
    assert!(cx.debug_bounds("bookmark-open").is_some());
}

/// Quick access and This PC keep their own icons: none of the three new selectors.
#[gpui::test]
fn the_fixed_chips_do_not_use_the_favorite_icons(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    // With no user nodes, nothing on the bar draws a favorite's icon.
    assert!(cx.debug_bounds("bookmark-qa").is_some());
    assert!(cx.debug_bounds("bookmark-pc").is_some());
    assert!(cx.debug_bounds("bookmark-icon-group").is_none());
    assert!(cx.debug_bounds("bookmark-icon-folder").is_none());
    assert!(cx.debug_bounds("bookmark-icon-file").is_none());
}

/// Ctrl+D opens the favorite popup for the folder shown; picking a group and confirming
/// puts it there, and opening it again can remove it.
#[gpui::test]
fn ctrl_d_favorites_into_a_chosen_group(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);
    cx.dispatch_action(crate::workspace::AddFavorite);
    cx.run_until_parked();
    assert!(cx.debug_bounds("favorite-ok").is_some());
    assert!(
        ws.update(cx, |ws, _| ws.favorite_dialog_for_test().is_some()),
        "the popup is open"
    );
    click_drawn(cx, "favorite-group-0");
    click_drawn(cx, "favorite-ok");
    cx.run_until_parked();
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    assert_eq!(tree[0].children.len(), 1);
    assert_eq!(tree[0].children[0].path, r"C:\w");
    // Again: it is a favorite now, so the popup offers Remove.
    cx.dispatch_action(crate::workspace::AddFavorite);
    cx.run_until_parked();
    click_drawn(cx, "favorite-remove");
    cx.run_until_parked();
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    assert!(tree[0].children.is_empty());
}

/// On a fresh profile the known folders are derived favorites, not bar chips.
/// Ctrl+D into a new group adds that group alone; it must not store the derived
/// folders at the root, where they would appear on the bar unasked.
#[gpui::test]
fn ctrl_d_new_group_does_not_add_the_default_folders(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    assert!(cx.update(|_, cx| crate::bookmarks::load(cx)).is_empty());
    cx.dispatch_action(crate::workspace::AddFavorite);
    cx.run_until_parked();
    click_drawn(cx, "favorite-new-group");
    cx.simulate_input("test");
    click_drawn(cx, "favorite-ok");
    cx.run_until_parked();
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    assert_eq!(tree.len(), 1, "only the new group: {tree:?}");
    assert_eq!(tree[0].name, "test");
    assert_eq!(tree[0].children.len(), 1);
    assert_eq!(tree[0].children[0].path, r"C:\w");
    let favorites = cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .favorites
            .clone()
    });
    assert_eq!(favorites, None, "the known folders stay derived");
}

/// A folder chip takes what is let go on its middle into the folder, as a favorite in
/// the sidebar does; it does not add it to the favorites.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dropping_on_a_folder_chip_goes_into_the_folder(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_with_shell(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(r"C:\w\a", "", false)],
    );
    let chip = cx.debug_bounds("bookmark-0").unwrap();
    drag_row_to(cx, &ws, "note.txt", chip.center());
    wait_shell("move into the chip's folder", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops(),
        [FileOp::Move {
            sources: vec![PathBuf::from(r"C:\w\note.txt")],
            dest: PathBuf::from(r"C:\w\a"),
        }]
    );
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    assert_eq!(tree.len(), 1, "nothing joined the favorites: {tree:?}");
}

/// Only a folder chip's edges add the dragged folder to the favorites, beside it:
/// the left edge before it, the right edge after it. Nothing is moved.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dropping_on_a_folder_chips_edges_adds_beside_it(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_with_shell(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(r"C:\w\a", "", false)],
    );
    let chip = cx.debug_bounds("bookmark-0").unwrap();
    let left = point(chip.left() + px(2.), chip.center().y);
    drag_row_to(cx, &ws, "b", left);
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    let paths: Vec<&str> = tree.iter().map(|node| node.path.as_str()).collect();
    assert_eq!(paths, [r"C:\w\b", r"C:\w\a"], "before it at the left edge");

    let chip = cx.debug_bounds("bookmark-1").unwrap();
    let right = point(chip.right() - px(2.), chip.center().y);
    drag_row_to(cx, &ws, "c", right);
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    let paths: Vec<&str> = tree.iter().map(|node| node.path.as_str()).collect();
    assert_eq!(
        paths,
        [r"C:\w\b", r"C:\w\a", r"C:\w\c"],
        "after it at the right edge"
    );
    assert!(shell.ops().is_empty(), "nothing moved: {:?}", shell.ops());
}

/// A group chip still takes a dropped folder into the group, middle and all.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dropping_on_a_group_chip_adds_to_the_group(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_with_shell(cx);
    set_bookmarks(cx, vec![crate::bookmarks::Bookmark::group("Work")]);
    let chip = cx.debug_bounds("bookmark-0").unwrap();
    drag_row_to(cx, &ws, "b", chip.center());
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    assert_eq!(tree.len(), 1);
    assert_eq!(tree[0].children.len(), 1);
    assert_eq!(tree[0].children[0].path, r"C:\w\b");
    assert!(shell.ops().is_empty(), "nothing moved: {:?}", shell.ops());
}

/// The Quick access chip still pins a dropped folder there.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dropping_on_the_quick_access_chip_pins_there(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_with_shell(cx);
    let chip = cx.debug_bounds("bookmark-qa").unwrap();
    drag_row_to(cx, &ws, "b", chip.center());
    let pins = cx.update(|_, cx| crate::quick_access::cached_pins(cx));
    assert_eq!(pins, [PathBuf::from(r"C:\w\b")]);
    assert!(shell.ops().is_empty(), "nothing moved: {:?}", shell.ops());
}

/// The side tree follows the same policy: a folder row's middle takes files into it,
/// its top and bottom edges add the dragged folder beside it.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn dropping_on_a_tree_folder_row_follows_the_same_policy(cx: &mut TestAppContext) {
    let (ws, shell, cx) = window_with_shell(cx);
    set_bookmarks(
        cx,
        vec![crate::bookmarks::Bookmark::leaf(r"C:\w\a", "", false)],
    );
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    settings.bookmarks_bar_place = crate::settings::BookmarksBarPlace::Left;
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
    let row = cx.debug_bounds("bookmark-tree-node-0").unwrap();
    drag_row_to(cx, &ws, "note.txt", row.center());
    wait_shell("move into the row's folder", || !shell.ops().is_empty());
    assert_eq!(
        shell.ops(),
        [FileOp::Move {
            sources: vec![PathBuf::from(r"C:\w\note.txt")],
            dest: PathBuf::from(r"C:\w\a"),
        }]
    );

    let row = cx.debug_bounds("bookmark-tree-node-0").unwrap();
    let top = point(row.center().x, row.top() + px(2.));
    drag_row_to(cx, &ws, "b", top);
    let tree = cx.update(|_, cx| crate::bookmarks::load(cx));
    let paths: Vec<&str> = tree.iter().map(|node| node.path.as_str()).collect();
    assert_eq!(paths, [r"C:\w\b", r"C:\w\a"], "before it at the top edge");
}

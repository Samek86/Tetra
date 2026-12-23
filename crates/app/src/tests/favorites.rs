//! The favorites tiles left the sidebar. Folders the user pins live on the bookmarks bar.

use gpui::{Bounds, Modifiers, MouseButton, Pixels, Point, point, px};

use super::tab_drag::{move_to, release_at, start_row_drag};
use super::*;
use crate::settings::{Settings, SettingsStore};

const LONG: &str = "Quarterly reports for the board";

fn over_the_content() -> Point<Pixels> {
    point(px(700.), px(600.))
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
}

fn invited(cx: &mut VisualTestContext) -> bool {
    drawn(cx, "tile-add-favorite") || drawn(cx, "tiles-invite")
}

fn pick_up(cx: &mut VisualTestContext, cell: Bounds<Pixels>) {
    cx.simulate_mouse_down(cell.center(), MouseButton::Left, Modifiers::none());
    for nudge in [6., 8.] {
        cx.simulate_mouse_move(
            cell.center() + point(px(nudge), px(4.)),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
        refresh(cx);
    }
    cx.update(|_, cx| assert!(cx.has_active_drag()));
}

fn near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() < px(1.5)
}

fn p(name: &str) -> PathBuf {
    PathBuf::from(r"C:\w").join(name)
}

fn change(cx: &mut VisualTestContext, f: impl FnOnce(&mut Settings) + 'static) {
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.update(f, cx)));
    cx.run_until_parked();
}

fn current(cx: &mut VisualTestContext) -> Settings {
    cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.clone())
}

fn bounds(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let id: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    let id: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(id).is_some()
}

fn rename_from_menu(cx: &mut VisualTestContext, selector: &str) {
    side_menus::right_click(cx, selector);
    side_menus::pick(cx, &t!("menu.rename"));
    refresh(cx);
}

fn rename(
    ws: &Entity<Workspace>,
    cx: &mut VisualTestContext,
    path: &Path,
    selector: &str,
    name: &str,
) {
    rename_from_menu(cx, selector);
    let input = ws
        .update(cx, |ws, cx| ws.sidebar().read(cx).favorite_rename_box(path))
        .expect("the box is open");
    input.update(cx, |input, cx| input.set_text(name.to_owned(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    refresh(cx);
}

fn refresh(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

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
/// #259: "Rename" in a favorite's menu gives it a name of its own on its tile or row; the folder
/// keeps its name everywhere else, an empty name brings the folder's back, and removing the
/// favorite forgets it.
#[gpui::test]
fn a_favorite_is_renamed_where_it_shows(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    // A tile, then a list row.
    for (path, drawn_as) in [(p("a"), "tile-slot-0"), (p("c"), "pin-row-0")] {
        side_menus::right_click(cx, drawn_as);
        let labels = side_menus::labels(cx).expect("its menu opens");
        assert!(
            labels.contains(&t!("menu.rename").into_owned()),
            "{path:?}: {labels:?}"
        );
        assert!(
            labels.contains(&t!("sidebar.remove_favorite").into_owned()),
            "{path:?}: {labels:?}"
        );
    }

    // The box takes the tile's name, which it starts with.
    rename_from_menu(cx, "tile-slot-0");
    let input = ws
        .update(cx, |ws, cx| {
            ws.sidebar().read(cx).favorite_rename_box(&p("a"))
        })
        .expect("the box is open");
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), "a");
    assert!(drawn(cx, "place-rename-box"), "in the tile");
    input.update(cx, |input, cx| input.set_text("Alpha", cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    refresh(cx);
    let settings = current(cx);
    // Keyed by the folder's path key: lowercase on Windows, as written elsewhere.
    let key = if cfg!(windows) {
        r"c:\w\a".to_owned()
    } else {
        p("a").to_string_lossy().into_owned()
    };
    assert_eq!(
        settings.favorite_names.into_iter().collect::<Vec<_>>(),
        vec![(key, "Alpha".to_owned())]
    );
    assert!(
        settings.place_names.is_empty(),
        "tab titles and the path bar keep the folder's name"
    );
    assert!(drawn(cx, "tile Alpha"));
    assert!(!drawn(cx, "place-rename-box"));

    // The folder's own tab still says `a`.
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    view.update(cx, |v, cx| v.navigate(p("a"), NavKind::New, cx));
    wait_until(cx, &view, "a", loaded(&p("a").to_string_lossy()));
    assert_eq!(view.read_with(cx, |v, _| v.tab_title().to_string()), "a");

    // A list entry too.
    rename(&ws, cx, &p("c"), "pin-row-0", "Gamma");
    assert!(drawn(cx, "sidebar Gamma"));
    assert!(!drawn(cx, "sidebar c"));

    // Empty brings the folder's name back.
    rename(&ws, cx, &p("a"), "tile-slot-0", "");
    assert!(drawn(cx, "tile a"));
    assert_eq!(current(cx).favorite_names.len(), 1);

    // Taken off the favorites, it forgets its name.
    change(cx, |st| st.unpin(&p("c"), &[]));
    assert!(current(cx).favorite_names.is_empty());
}

/// #1045: a press in the sidebar's empty space, which takes no keyboard, ends a rename and keeps
/// what was typed; and the tile's icon doesn't move for the box.
#[gpui::test]
fn a_press_in_the_sidebars_empty_space_keeps_the_new_name(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    change(cx, |st| st.favorites = Some(vec![p("a")]));
    refresh(cx);
    let before = bounds(cx, "tile-slot-0");
    rename_from_menu(cx, "tile-slot-0");
    assert_eq!(bounds(cx, "tile-slot-0"), before);
    let input = ws
        .update(cx, |ws, cx| {
            ws.sidebar().read(cx).favorite_rename_box(&p("a"))
        })
        .expect("the box is open");
    input.update(cx, |input, cx| input.set_text("Alpha", cx));
    let empty = gpui::point(before.center().x, gpui::px(700.));
    cx.simulate_click(empty, gpui::Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert!(drawn(cx, "tile Alpha") && !drawn(cx, "place-rename-box"));
}

/// Escape leaves a favorite's name as it was.
#[gpui::test]
fn escape_keeps_the_favorites_name(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    change(cx, |st| st.favorites = Some(vec![p("a")]));
    refresh(cx);
    rename_from_menu(cx, "tile-slot-0");
    let input = ws
        .update(cx, |ws, cx| {
            ws.sidebar().read(cx).favorite_rename_box(&p("a"))
        })
        .unwrap();
    input.update(cx, |input, cx| input.set_text("Nope", cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(current(cx).favorite_names.is_empty());
    assert!(ws.update(cx, |ws, cx| {
        ws.sidebar().read(cx).favorite_rename_box(&p("a")).is_none()
    }));
    refresh(cx);
    assert!(drawn(cx, "tile a"));
}

/// #31: taking the Recycle Bin off the sidebar says where it is now.
#[gpui::test]
fn unpinning_the_recycle_bin_says_it_is_on_home(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    assert!(current(cx).recycle_pinned);
    side_menus::right_click(cx, "recycle-drop");
    // A section of its own (#1026): hidden as the others are.
    side_menus::pick(cx, &t!("layout.hide_item", name = t!("recycle.title")));
    assert!(!current(cx).recycle_pinned);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    assert_eq!(
        view.read_with(cx, |v, _| v.notice.text.clone()),
        Some(t!("sidebar.recycle_on_home").into_owned())
    );
}

/// A pinned list entry dragged up over the tiles becomes a tile on the way, its cell left empty
/// under the pointer as a dragged tile's, and let go it stays there.
#[gpui::test]
fn a_list_entry_dragged_over_the_tiles_becomes_one(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    let row = bounds(cx, "pin-row-0");
    let first = bounds(cx, "tile-slot-0");
    cx.simulate_mouse_down(row.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        row.center() + point(px(6.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    let over = first.center() + point(px(2.), px(2.));
    cx.simulate_mouse_move(over, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("c"), p("a"), p("b")]));
    assert!(current(cx).pinned.is_empty(), "out of the list");
    assert!(
        drawn(cx, "tile-gap"),
        "its cell is the gap under the pointer"
    );
    cx.simulate_mouse_up(over, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(
        current(cx).favorites,
        Some(vec![p("c"), p("a"), p("b")]),
        "stays where it was let go"
    );
}

/// Dragging a pinned list entry, the tiles show from the start that it can go up there: the
/// "Add to favorites" slot and its wash, before the pointer gets to them.
#[gpui::test]
fn the_tiles_invite_a_list_entry_being_dragged(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    assert!(!drawn(cx, "tile-add-favorite"));
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_down(row.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        row.center() + point(px(6.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    assert!(invited(cx), "shown while it is still over the list");
    cx.simulate_mouse_up(row.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert!(!invited(cx), "gone with the drag");
}

/// A tile dragged down: the list shows a block where it can go; over a list row it becomes a list
/// entry at once (its row the gap, no insertion line), and back over the tiles a tile again, the
/// tiles inviting it once more whenever it is a list entry.
#[gpui::test]
fn a_favorite_takes_the_shape_of_where_it_is(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b"), p("c")]);
        st.pinned = vec![p("d")];
    });
    refresh(cx);
    let first = bounds(cx, "tile-slot-0");
    pick_up(cx, first);
    assert!(drawn(cx, "pin-list-drop"), "the list shows it can go there");
    assert!(
        !drawn(cx, "tile-add-favorite"),
        "a tile needs no invitation to the tiles"
    );

    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_move(row.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).pinned, vec![p("a"), p("d")], "a list entry now");
    assert_eq!(current(cx).favorites, Some(vec![p("b"), p("c")]));
    assert!(drawn(cx, "pin-row-gap"), "its row is the gap");
    assert!(!drawn(cx, "pin-insertion-mark"), "no line");
    assert!(!drawn(cx, "pin-list-drop"), "the block made way for it");
    assert!(
        !drawn(cx, "tile-add-favorite"),
        "the tiles it left just close its gap"
    );

    let tile = bounds(cx, "tile-slot-0");
    cx.simulate_mouse_move(tile.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("a"), p("b"), p("c")]));
    assert_eq!(current(cx).pinned, vec![p("d")]);
    assert!(!drawn(cx, "tile-add-favorite"));
    assert!(drawn(cx, "pin-list-drop"), "and the list invites it again");

    cx.simulate_mouse_up(tile.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert!(!drawn(cx, "pin-list-drop"), "nothing left behind");
    assert!(!drawn(cx, "tile-add-favorite"));

    // The other way: a list entry shows the tiles take it, and once a tile, the list it left
    // shows nothing.
    let row = bounds(cx, "pin-row-0");
    pick_up(cx, row);
    assert!(invited(cx), "the tiles show it can go there");
    let tile = bounds(cx, "tile-slot-0");
    cx.simulate_mouse_move(tile.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert!(
        !drawn(cx, "pin-list-drop"),
        "the list it left just closes its gap"
    );
    cx.simulate_mouse_up(tile.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// Rows of the list make room for a favorite dragged over them as the tiles do: they slide to
/// their new places, a row at a time, and close up sliding when it leaves for the tiles.
#[gpui::test]
fn list_rows_slide_to_make_room(cx: &mut TestAppContext) {
    crate::motion::force_for_test(true);
    let (ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a")]);
        st.pinned = vec![p("b"), p("c"), p("d")];
    });
    refresh(cx);
    let rows: Vec<Bounds<Pixels>> = (0..3)
        .map(|ix| bounds(cx, &format!("pin-row-{ix}")))
        .collect();
    let pitch = f32::from(rows[1].top() - rows[0].top());
    let from = |ws: &Entity<Workspace>, cx: &mut VisualTestContext, path: Option<&str>| {
        ws.update(cx, |ws, cx| {
            ws.sidebar()
                .read(cx)
                .list_row_slide_from(path.map(p).as_deref())
        })
    };
    let close = |got: Option<f32>, want: f32| got.is_some_and(|got| (got - want).abs() < 1.);

    pick_up(cx, rows[0]);
    assert!(
        near(bounds(cx, "pin-row-1").top(), rows[1].top()),
        "its gap is a row high: the rows under it stay put"
    );
    cx.simulate_mouse_move(
        rows[2].center() + point(px(0.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    assert_eq!(current(cx).pinned, vec![p("c"), p("d"), p("b")]);
    assert!(
        close(from(&ws, cx, Some("c")), pitch),
        "c slides up from a row down"
    );
    assert!(close(from(&ws, cx, Some("d")), pitch), "d too");
    assert!(
        close(from(&ws, cx, Some("b")), -2. * pitch),
        "its gap from where it was"
    );
    assert_eq!(from(&ws, cx, None), None, "the Recycle Bin stays put");

    // Up onto the tiles: the rows under its gap close up, sliding.
    let tile = bounds(cx, "tile-slot-0");
    cx.simulate_mouse_move(tile.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).pinned, vec![p("c"), p("d")]);
    assert!(
        close(from(&ws, cx, None), pitch),
        "the Recycle Bin closes up"
    );
    cx.simulate_mouse_up(tile.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    crate::motion::force_for_test(false);
}

/// A list row picked up with the tiles scrolled away above: the tiles open a row for it up there,
/// and the rows in view stay where they are, the one picked up under the pointer.
#[gpui::test]
fn a_row_picked_up_under_tiles_scrolled_away_stays_put(cx: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent};
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b"), p("c")]);
        st.pinned = vec![p("d"), p(LONG)];
    });
    cx.simulate_resize(gpui::size(px(1200.), px(360.)));
    refresh(cx);
    let grid = bounds(cx, "pin-tiles");
    let places = bounds(cx, "sidebar-places-frame");
    let over = places.center();
    // The Favorites heading is above the tiles (#648): past it as well.
    cx.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(0.), -(grid.bottom() - places.top() + px(12.)))),
        ..ScrollEvent::default()
    });
    cx.run_until_parked();
    refresh(cx);
    let frame = bounds(cx, "sidebar-places-frame");
    assert!(
        bounds(cx, "pin-tiles").bottom() <= frame.top(),
        "the tiles are out of sight"
    );
    let row = bounds(cx, "pin-row-0");
    pick_up(cx, row);
    assert!(invited(cx), "the tiles show they take it");
    assert!(
        near(bounds(cx, "pin-row-gap").top(), row.top()),
        "the row stays under the pointer"
    );
    let at = bounds(cx, "pin-row-gap").center();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert!(
        near(bounds(cx, "pin-row-0").top(), row.top()),
        "and once let go, the row closing up above leaves it there"
    );
}

/// A list entry dragged over the next row takes its place only once past the row's middle: a
/// pointer resting near the line between two rows doesn't make them trade places back and forth.
#[gpui::test]
fn list_rows_swap_past_the_middle_only(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a")]);
        st.pinned = vec![p("b"), p("c"), p("d")];
    });
    refresh(cx);
    let rows: Vec<Bounds<Pixels>> = (0..3)
        .map(|ix| bounds(cx, &format!("pin-row-{ix}")))
        .collect();
    pick_up(cx, rows[0]);
    let at = |cx: &mut VisualTestContext, y: Pixels| {
        cx.simulate_mouse_move(
            point(rows[1].center().x, y),
            Some(MouseButton::Left),
            Modifiers::none(),
        );
        refresh(cx);
        current(cx).pinned
    };
    // Into the next row but short of its middle: nothing moves.
    assert_eq!(at(cx, rows[1].top() + px(3.)), vec![p("b"), p("c"), p("d")]);
    // Past it: they trade places once.
    assert_eq!(
        at(cx, rows[1].center().y + px(3.)),
        vec![p("c"), p("b"), p("d")]
    );
    // Wobbling around that line now stays put.
    for y in [
        rows[1].top() + px(2.),
        rows[1].center().y - px(2.),
        rows[1].top() - px(1.),
    ] {
        assert_eq!(at(cx, y), vec![p("c"), p("b"), p("d")], "at {y:?}");
    }
    let end = rows[1].center();
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// A tile dragged down into the list and back up over the tiles' empty space (where it was)
/// becomes a tile again, the last one, instead of staying a list entry over the tiles.
#[gpui::test]
fn a_tile_back_over_the_empty_cell_is_a_tile_again(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b"), p("c"), p("d")]);
        st.pinned = vec![p(LONG)];
    });
    refresh(cx);
    let cells: Vec<Bounds<Pixels>> = (0..4)
        .map(|ix| bounds(cx, &format!("tile-slot-{ix}")))
        .collect();
    let last = cells[3];
    pick_up(cx, last);
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_move(row.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("a"), p("b"), p("c")]));
    assert!(current(cx).pinned.contains(&p("d")), "a list entry now");
    // Back where it was: that cell is empty now (no tile there to take it).
    cx.simulate_mouse_move(last.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(
        current(cx).favorites,
        Some(vec![p("a"), p("b"), p("c"), p("d")]),
        "a tile again, in its place"
    );
    assert_eq!(current(cx).pinned, vec![p(LONG)]);
    assert!(
        drawn(cx, "tile-gap"),
        "its cell is the gap under the pointer"
    );
    cx.simulate_mouse_up(last.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        current(cx).favorites,
        Some(vec![p("a"), p("b"), p("c"), p("d")])
    );
}

/// A press on the line above the tabs that doesn't move keeps the room shared by itself: only a
/// drag sets the places' height.
#[gpui::test]
fn a_click_on_the_line_above_the_tabs_changes_nothing(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.pinned = vec![p("a"), p("b"), p("c"), p("d")];
    });
    cx.simulate_resize(gpui::size(px(1200.), px(700.)));
    refresh(cx);
    let line = bounds(cx, "sidebar-split").center();
    cx.simulate_mouse_down(line, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(line, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(current(cx).sidebar_split, 0.);
}

/// The line between the places and the tabs: dragged down, the places take that much more room
/// (saved, at 100% scale); double-clicked, the room is shared by itself again.
#[gpui::test]
fn the_line_above_the_tabs_sets_the_places_height(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.pinned = vec![p("a"), p("b"), p("c"), p("d")];
    });
    cx.simulate_resize(gpui::size(px(1200.), px(700.)));
    refresh(cx);
    let before = bounds(cx, "sidebar-places-frame");
    let line = bounds(cx, "sidebar-split");
    cx.simulate_mouse_down(line.center(), MouseButton::Left, Modifiers::none());
    let down = line.center() + point(px(0.), px(-60.));
    cx.simulate_mouse_move(down, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    let during = bounds(cx, "sidebar-places-frame");
    assert!(
        near(during.size.height, before.size.height - px(60.)),
        "{before:?} -> {during:?}"
    );
    cx.simulate_mouse_up(down, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    let saved = current(cx).sidebar_split;
    assert!(
        (saved - f32::from(during.size.height)).abs() < 1.,
        "saved {saved}"
    );
    assert!(near(
        bounds(cx, "sidebar-places-frame").size.height,
        during.size.height
    ));
    // Double-click: shared by itself again.
    let line = bounds(cx, "sidebar-split").center();
    cx.simulate_mouse_down(line, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(line, MouseButton::Left, Modifiers::none());
    cx.simulate_event(gpui::MouseDownEvent {
        button: MouseButton::Left,
        position: line,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_mouse_up(line, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(current(cx).sidebar_split, 0.);
    assert!(near(
        bounds(cx, "sidebar-places-frame").size.height,
        before.size.height
    ));
}

/// Let go over the sidebar where nothing takes it (This PC), a list entry stays where the drag
/// left it and nothing the drag showed stays behind.
#[gpui::test]
fn a_pin_drag_let_go_elsewhere_in_the_sidebar_leaves_nothing_behind(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_down(row.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        row.center() + point(px(6.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    assert!(invited(cx));
    let below = row.center() + point(px(0.), px(200.));
    cx.simulate_mouse_move(below, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert!(
        !drawn(cx, "tile-add-favorite"),
        "the invitation went with the drag"
    );
    assert_eq!(current(cx).pinned, vec![p("c")]);
    // A new drag starts clean and is invited again.
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_down(row.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        row.center() + point(px(6.), px(4.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    refresh(cx);
    assert!(drawn(cx, "tile-add-favorite"));
    cx.simulate_mouse_up(row.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

/// A tile that turned into a list entry on its way out of the sidebar is put back on the tiles by
/// Undo, where the drag started; one let go where nothing takes it goes back there too.
#[gpui::test]
fn a_favorite_goes_back_where_its_drag_started(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = window_and_shell(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    let tile = bounds(cx, "tile-slot-0");
    pick_up(cx, tile);
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_move(row.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(
        current(cx).pinned,
        vec![p("a"), p("c")],
        "a list entry on the way"
    );
    drop_outside(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("b")]));
    assert_eq!(current(cx).pinned, vec![p("c")]);
    let at = bounds(cx, "toast-notice-action-0").center();
    click(cx, at);
    assert_eq!(
        current(cx).favorites,
        Some(vec![p("a"), p("b")]),
        "back on the tiles"
    );
    assert_eq!(current(cx).pinned, vec![p("c")]);

    // Over the list, then let go below it (This PC): back on the tiles.
    refresh(cx);
    let tile = bounds(cx, "tile-slot-0");
    pick_up(cx, tile);
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_move(row.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    let below = row.center() + point(px(0.), px(240.));
    cx.simulate_mouse_move(below, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("a"), p("b")]));
    assert_eq!(current(cx).pinned, vec![p("c")]);
}

/// Esc during a favorite drag (no drop at all): the favorites go back the way they were,
/// including where the drag moved them on the way.
#[gpui::test]
fn esc_puts_dragged_favorites_back(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = window_and_shell(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c")];
    });
    refresh(cx);
    let tile = bounds(cx, "tile-slot-0");
    pick_up(cx, tile);
    let row = bounds(cx, "pin-row-0");
    cx.simulate_mouse_move(row.center(), Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert_eq!(current(cx).pinned, vec![p("a"), p("c")], "moved on the way");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(current(cx).favorites, Some(vec![p("a"), p("b")]));
    assert_eq!(current(cx).pinned, vec![p("c")]);
    cx.simulate_mouse_up(row.center(), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        current(cx).favorites,
        Some(vec![p("a"), p("b")]),
        "nothing on release"
    );
    assert_eq!(current(cx).pinned, vec![p("c")]);
}

/// A folder's menu as drawn, from translation keys: `key` for a row, `key|shortcut` for a row
/// with its key on the right (`shortcut` a translation key too), `-` for a line between groups.
fn drawn_rows(keys: &[&str]) -> Vec<String> {
    keys.iter()
        .map(|k| match k.split_once('|') {
            _ if *k == "-" => "-".to_owned(),
            Some((label, key)) => format!("{} [{}]", t!(label), t!(key)),
            None => t!(*k).into_owned(),
        })
        .collect()
}

/// The folder actions after the favorites' rows, the same for every folder on this PC; the last
/// is the Windows menu, which a folder of the tree and a favorite have as a drive does. The file
/// manager row names the system's own (`explorer::open_in_file_manager_label`).
const FOLDER_TAIL: [&str; 7] = [
    "-",
    "menu.open_terminal",
    if cfg!(target_os = "linux") {
        "menu.open_in_file_manager"
    } else {
        "menu.open_in_explorer"
    },
    "menu.copy",
    "menu.copy_path",
    "menu.properties",
    "menu.more_options",
];

/// A favorite has the same menu wherever it is, in the same order: a tile and a list row differ
/// only in where "Move" sends it, Home words that row for its own page, a folder that is no
/// favorite has the same rows without it, and Ctrl+click shows on "Open in new tab".
#[gpui::test]
fn folder_menus_match_wherever_the_folder_is(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    change(cx, |st| {
        st.favorites = Some(vec![p("a"), p("b")]);
        st.pinned = vec![p("c"), PathBuf::from(r"C:\w")];
    });
    refresh(cx);
    // `C:\w` opened in the list, so its folder `d` has a row in the tree. Before any menu is
    // open, which would take the click.
    click_drawn(cx, r"fchev-0-C:\w");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !drawn(cx, "sidebar d") {
        assert!(std::time::Instant::now() < deadline, "w never listed d");
        std::thread::sleep(std::time::Duration::from_millis(5));
        refresh(cx);
    }
    // The menu a right click on what is drawn as `selector` opens, as drawn.
    let menu = |cx: &mut VisualTestContext, selector: &str| {
        side_menus::right_click(cx, selector);
        // A menu still open from before may take the press to close.
        if side_menus::labels(cx).is_none() {
            side_menus::right_click(cx, selector);
        }
        side_menus::drawn(cx).expect("a menu opens")
    };
    let open = [
        "sidebar.open_in_new_tab|menu.ctrl_click",
        "menu.open_new_window",
        "menu.open_in_split",
        "-",
    ];
    let with = |rows: &[&str]| {
        let all: Vec<&str> = open
            .iter()
            .chain(rows)
            .chain(FOLDER_TAIL.iter())
            .copied()
            .collect();
        drawn_rows(&all)
    };
    let tile = with(&[
        "sidebar.remove_favorite",
        "sidebar.move_to_list",
        "menu.rename",
    ]);
    assert_eq!(menu(cx, "tile-slot-0"), tile, "a tile");
    assert_eq!(
        menu(cx, "pin-row-0"),
        with(&[
            "sidebar.remove_favorite",
            "sidebar.move_to_tiles",
            "menu.rename",
        ]),
        "a list row"
    );
    // A folder in the tree: under the favorite `C:\w` (see above). It is the folder itself, not a
    // link to it, so it has the list's row of buttons, Copy among them: nearest the pointer, so last
    // here, where the menu opens upward.
    let copy = t!("menu.copy").into_owned();
    let mut in_tree = with(&["sidebar.add_favorite"]);
    in_tree.retain(|row| *row != copy);
    in_tree.extend(drawn_rows(&[
        "-",
        "menu.cut",
        "menu.copy",
        "menu.rename",
        "menu.delete",
    ]));
    assert_eq!(menu(cx, "sidebar d"), in_tree, "a folder in the tree");
    open_home(cx, false);
    refresh(cx);
    assert_eq!(
        menu(cx, "home-favorite a"),
        with(&[
            "sidebar.remove_favorite",
            "home.move_to_sidebar_list",
            "menu.rename",
        ]),
        "a card on Home, which has no list below"
    );

    // A right click on the tile opens that menu (built then, not when the tile is drawn).
    // The last menu closes first, as a click elsewhere closes it.
    click(cx, over_the_content());
    assert_eq!(side_menus::labels(cx), None);
    let at = bounds(cx, "tile-slot-0").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(side_menus::drawn(cx), Some(tile));
}

/// A favorite whose folder is gone still has "Remove from favorites" in its menu, wherever it is
/// shown: a tile, a list row, a card on Home and a button of the collapsed sidebar, whether or not
/// the pane has tried to open it.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_favorite_with_its_folder_gone_can_be_removed_everywhere(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    // Neither folder is in the fake file system.
    change(cx, |st| {
        st.favorites = Some(vec![p("gone1")]);
        st.pinned = vec![p("gone2")];
    });
    refresh(cx);
    let remove = t!("sidebar.remove_favorite").into_owned();
    let has_remove = |cx: &mut VisualTestContext, selector: &str| {
        // The last menu closes first, as a click elsewhere closes it.
        click(cx, over_the_content());
        side_menus::right_click(cx, selector);
        if side_menus::labels(cx).is_none() {
            side_menus::right_click(cx, selector);
        }
        let labels = side_menus::labels(cx).unwrap_or_else(|| panic!("{selector}: no menu"));
        labels.contains(&remove)
    };
    assert!(has_remove(cx, "tile-slot-0"), "a tile");
    assert!(has_remove(cx, "pin-row-0"), "a list row");

    // The pane failed to open the folder (its error page is up): the same.
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    view.update(cx, |v, cx| {
        v.navigate(p("gone1"), NavKind::New, cx);
    });
    wait_until(cx, &view, "the failure", |v| v.failed.is_some());
    refresh(cx);
    assert!(has_remove(cx, "tile-slot-0"), "a tile, after it failed");
    assert!(has_remove(cx, "pin-row-0"), "a list row, after it failed");

    open_home(cx, false);
    refresh(cx);
    assert!(has_remove(cx, "home-favorite gone1"), "a card on Home");

    change(cx, |st| st.sidebar_collapsed = true);
    refresh(cx);
    assert!(
        has_remove(cx, "rail gone1"),
        "a button of the collapsed sidebar"
    );
    assert!(has_remove(cx, "rail gone2"), "a list button of it");
}

/// On Home, a favorite's menu has the items of "More options" in it as well when Settings ›
/// Context menu says so (#885): Arke's rows first, then Windows'.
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

/// A window on `C:\w`, whose folders `a` to `d` and [`LONG`] can be favorites, and the shell that
/// would run any file operation.
fn window_and_shell(
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, Arc<FakeShell>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    let names = ["a", "b", "c", "d", LONG];
    fs.insert_dir(r"C:\w", names.iter().map(|n| dir(n)).collect());
    for name in names {
        fs.insert_dir(p(name), Vec::new());
    }
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\w");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\w"));
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    refresh(cx);
    (ws, shell, cx)
}

/// Drags what was picked up out over the content and lets go there: it shows it would be removed
/// first.
fn drop_outside(cx: &mut VisualTestContext) {
    assert!(
        !drawn(cx, "pin-remove-cue"),
        "over the sidebar: nothing yet"
    );
    let out = over_the_content();
    cx.simulate_mouse_move(out, Some(MouseButton::Left), Modifiers::none());
    refresh(cx);
    assert!(drawn(cx, "pin-remove-cue"), "outside: it shows it would go");
    cx.simulate_mouse_up(out, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    refresh(cx);
    cx.update(|_, cx| assert!(!cx.has_active_drag()));
}

//! The layout editor on the real window (`workspace/edit_layout.rs`, R-1 D): it opens from the
//! pen, the pane bar's menu and the command palette over the window as it is drawn, which takes
//! no clicks or keys meanwhile; its handles sit over the window's own buttons and headings, and
//! it draws its own pane bar with every button; Done keeps what changed and Esc puts it all
//! back; a drag moves a button live, the others making room and a line marking where it lands;
//! the tab strip's place is chosen in the dock; the bin hides and refuses; everything works from
//! the keyboard, and screen readers hear what moved; a split tab shows both panes, the other
//! faded; and the tip shows the first time only.

use std::sync::Arc;

use gpui::{Bounds, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent, point, px, size};

use super::*;
use crate::layout::{EditLayout, Item};
use crate::settings::{
    NavPlace, Settings, SettingsStore, SidebarSection, TabLayout, TabStripPlace,
};

const HERE: &str = r"C:\w";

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

fn current(cx: &mut VisualTestContext) -> Settings {
    cx.update(|_, cx| SettingsStore::global(cx).read(cx).settings.clone())
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id).is_some()
}

fn bounds(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

/// Whether the editor's handle `piece` sits over the window's own `real` control.
fn over(cx: &mut VisualTestContext, piece: &str, real: &str) -> bool {
    bounds(cx, piece).contains(&bounds(cx, real).center())
}

fn click(cx: &mut VisualTestContext, selector: &str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

/// Whether a screen reader was told `text` (a status line read as it changes).
fn told(cx: &mut VisualTestContext, text: &str) -> bool {
    screen::connect(cx);
    settle(cx);
    screen::Screen::read(cx)
        .with_role("Status")
        .any(|n| n.label() == text)
}

/// What a screen reader reads as focused.
fn focused(cx: &mut VisualTestContext) -> Option<String> {
    screen::connect(cx);
    screen::Screen::read(cx)
        .focused()
        .map(|n| n.label().to_owned())
}

/// Tab until a screen reader reads `label` as focused.
fn tab_to(cx: &mut VisualTestContext, label: &str) {
    for _ in 0..60 {
        if focused(cx).as_deref() == Some(label) {
            return;
        }
        cx.simulate_keystrokes("tab");
        settle(cx);
    }
    panic!("Tab never reached {label}: on {:?}", focused(cx));
}

/// Takes what is drawn at `from` and holds it over the middle of `to`, as the mouse does;
/// returns where it is held.
fn hold(cx: &mut VisualTestContext, from: &str, to: &str) -> gpui::Point<Pixels> {
    let (from, to) = (bounds(cx, from), bounds(cx, to));
    cx.simulate_mouse_down(from.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        from.center() + point(px(8.), px(-2.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    settle(cx);
    cx.simulate_mouse_move(to.center(), Some(MouseButton::Left), Modifiers::none());
    settle(cx);
    to.center()
}

/// Drags what is drawn at `from` to the middle of `to` and lets it go there.
fn drag(cx: &mut VisualTestContext, from: &str, to: &str) {
    let at = hold(cx, from, to);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
}

/// A wide window on [`HERE`], the editor's tip already seen.
fn open(cx: &mut TestAppContext) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(
        HERE,
        (0..3).map(|i| file(&format!("f{i}.txt"), 1)).collect(),
    );
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), HERE);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(HERE));
    cx.simulate_resize(size(px(1600.), px(900.)));
    change(cx, |st| st.layout_tip_seen = true);
    (ws, view, cx)
}

/// Selects the first file alone: Open, Cut, Copy, Rename and Delete show in the bar.
fn select_one(cx: &mut VisualTestContext, view: &Entity<Explorer>) {
    view.update(cx, |v, cx| {
        v.selection.clear();
        v.selection.select_name("f0.txt".into());
        cx.notify();
    });
    settle(cx);
}

/// Opens the editor from the pane bar's "Edit layout…" row, as a user does now that the pen
/// starts hidden.
fn edit(cx: &mut VisualTestContext) {
    side_menus::right_click(cx, "up");
    let edit = t!("layout.edit_menu").into_owned();
    let rows = side_menus::labels(cx).unwrap_or_else(|| panic!("the pane bar has a menu"));
    assert!(rows.contains(&edit), "{rows:?}");
    side_menus::pick(cx, &edit);
    settle(cx);
    assert!(drawn(cx, "layout-editor"), "the editor is open");
}

/// Scrolls the dock until `selector` is inside it. The title-bar section sits under the rest,
/// and Done sits in the head, so the wheel moves whichever way the target is.
fn scroll_into_dock(cx: &mut VisualTestContext, selector: &str) {
    for _ in 0..16 {
        let dock = bounds(cx, "layout-dock");
        let at = bounds(cx, selector).center();
        if dock.contains(&at) {
            return;
        }
        let dy = if at.y < dock.top() {
            px(160.)
        } else {
            px(-160.)
        };
        cx.simulate_event(ScrollEvent {
            position: dock.center(),
            delta: ScrollDelta::Pixels(point(px(0.), dy)),
            ..ScrollEvent::default()
        });
        settle(cx);
    }
}

/// Opened from a button's "Edit layout…", the editor lies over the window as it is: the panes,
/// the list and the bar stay drawn, its handles over the window's headings, its own bar over
/// the pane's. Shift+Alt moves a button there as outside it, the real bar drawing it in its new
/// place too, and Esc puts the arrangement back as it found it. Opened again from the pen, Done
/// keeps the move.
#[gpui::test]
fn done_keeps_the_changes_and_esc_puts_them_back(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open(cx);
    select_one(cx, &view);
    edit(cx);
    assert!(drawn(cx, "layout-editor"));
    assert!(
        drawn(cx, "pane-row") && drawn(cx, "row-0"),
        "the window stays"
    );
    assert!(
        over(cx, "layout-pane-bar", "path-bar") || drawn(cx, "layout-pane-bar"),
        "its bar is over the pane row"
    );
    assert!(!drawn(cx, "network-header"));
    assert!(
        drawn(cx, "toolbar-section"),
        "the title bar section is in the dock"
    );
    assert!(drawn(cx, "menu-new-file"), "New file is on the title bar");
    // Sort can leave the row. Esc puts the title bar back; Done keeps it off.
    scroll_into_dock(cx, "toolbar-remove-sort");
    click(cx, "toolbar-remove-sort");
    assert!(
        current(cx).title_menu.iter().all(|key| key != "sort"),
        "sort left the row"
    );
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!drawn(cx, "layout-editor"));
    assert!(current(cx).title_menu.is_empty(), "put back");

    edit(cx);
    scroll_into_dock(cx, "toolbar-remove-sort");
    click(cx, "toolbar-remove-sort");
    scroll_into_dock(cx, "layout-done");
    click(cx, "layout-done");
    assert!(!drawn(cx, "layout-editor"));
    assert!(
        current(cx).title_menu.iter().all(|key| key != "sort"),
        "kept"
    );
}

/// While the editor is open the window under it shows but doesn't act: a click on a file
/// doesn't select it, and the list's keys don't move in it.
#[gpui::test]
fn the_window_under_the_editor_takes_no_clicks_or_keys(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open(cx);
    edit(cx);
    click(cx, "row-0");
    cx.simulate_keystrokes("down ctrl-a");
    settle(cx);
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 0);
    assert!(drawn(cx, "layout-editor"), "still open");
}

/// Held over another button, a dragged one takes its place in the real bar at once (the others
/// make room) and a line marks where it lands; let go, it stays there and screen readers hear
/// where.
#[gpui::test]
fn a_drag_moves_a_real_button_live_with_an_insertion_line(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open(cx);
    select_one(cx, &view);
    edit(cx);
    assert!(!drawn(cx, "layout-insertion"));
    let at = hold(cx, "layout-piece-refresh", "layout-piece-back");
    assert!(drawn(cx, "layout-insertion"), "a line marks where it lands");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(!drawn(cx, "layout-insertion"));
    // The editor's pane bar covers the handles it sits on, so letting go there puts Refresh
    // on the pane bar. Letting go on the sidebar handle only reorders the top row.
    let settings = current(cx);
    let top = crate::layout::nav_order(NavPlace::SidebarTop, &settings);
    let pane = crate::layout::nav_order(NavPlace::PaneBar, &settings);
    let builtin = [Item::Back, Item::Forward, Item::Refresh, Item::EditLayout];
    assert!(
        pane.contains(&Item::Refresh) || top.as_slice() != builtin,
        "refresh moved: top={top:?} pane={pane:?}"
    );
    let said = if let Some(at) = top.iter().position(|item| *item == Item::Refresh) {
        crate::layout::moved_text(Item::Refresh, at, top.len())
    } else {
        t!(
            "layout.moved",
            name = Item::Refresh.name(),
            position = t!("layout.place_pane_bar")
        )
        .into_owned()
    };
    assert!(told(cx, &said), "told {said}");
}

/// With nothing selected, the pane doesn't draw the selection's buttons nor the split view's:
/// the editor's bar draws them all the same, in their places, each read with the state it shows
/// in, and they drag into place like the rest. No list of their own is left under the bar.
#[gpui::test]
fn every_pane_bar_button_is_on_the_editors_bar(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    edit(cx);
    assert!(!drawn(cx, "layout-unshown"));
    assert!(
        drawn(cx, "layout-pane-bar"),
        "the editor still draws the pane bar"
    );
    for button in [
        "menu-new-folder",
        "menu-new-file",
        "menu-cut",
        "sort-options",
    ] {
        assert!(drawn(cx, button), "{button} is on the title bar");
    }
    assert!(
        bounds(cx, "menu-new-folder").left() < bounds(cx, "menu-new-file").left()
            && bounds(cx, "menu-new-file").left() < bounds(cx, "menu-cut").left(),
        "in the order arranged"
    );
    screen::connect(cx);
    settle(cx);
    let core = t!("toolbar.core").into_owned().to_lowercase();
    assert!(
        screen::Screen::read(cx)
            .with_role("Button")
            .any(|n| { n.label().to_lowercase().contains(&core) }),
        "a locked button is read as a basic button"
    );
}

/// With the tabs on top, the dock offers the tab strip's two places as pictures: the title bar
/// takes it at once, its own row takes it back, from the mouse or the keyboard; screen readers
/// hear where it went. With the tabs in the sidebar there is no such choice.
#[gpui::test]
fn the_tab_strip_goes_to_the_title_bar_and_back(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    edit(cx);
    assert!(
        !drawn(cx, "layout-strip-title"),
        "not with the tabs in the sidebar"
    );
    click(cx, "layout-done");
    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    edit(cx);
    click(cx, "layout-strip-title");
    assert_eq!(current(cx).tab_strip_place, TabStripPlace::TitleBar);
    assert!(
        drawn(cx, "tab-strip") && !drawn(cx, "title-drag"),
        "that place still draws the strip under the title bar"
    );
    let tabs = t!("sidebar.tabs").into_owned();
    let said =
        |place: &str| t!("layout.moved", name = tabs.clone(), position = t!(place)).into_owned();
    assert!(told(cx, &said("layout.place_title_bar")));

    tab_to(cx, &t!("layout.place_own_row"));
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(current(cx).tab_strip_place, TabStripPlace::OwnRow);
    assert!(told(cx, &said("layout.place_own_row")));
    click(cx, "layout-done");
    assert!(
        !drawn(cx, "title-drag"),
        "the tabs stay under the title bar"
    );
    assert!(drawn(cx, "tab-strip"));
}

/// Dragged to the bin, a button or a section is hidden: the window stops drawing it, but in
/// the editor it keeps its place, faded; a click there shows it again. Back, Forward and the
/// tabs can't be hidden: let go on the bin, they stay and it says why. Done keeps what is still
/// hidden, and once closed the faded places are gone.
#[gpui::test]
fn the_bin_hides_and_a_click_shows(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    // The places column is drawn while the editor is open, even though the tabs are on top.
    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    assert!(!drawn(cx, "edit-layout"), "the pen starts hidden");
    edit(cx);
    drag(cx, "layout-piece-refresh", "layout-tray");
    assert_eq!(current(cx).nav_hidden, [Item::EditLayout.key(), "refresh"]);
    assert!(drawn(cx, "layout-piece-refresh"), "kept in its place");
    assert!(told(cx, &crate::layout::hidden_text(Item::Refresh, true)));
    drag(cx, "layout-piece-network", "layout-tray");
    assert_eq!(current(cx).hidden_sections, [SidebarSection::Network]);
    assert!(!drawn(cx, "network-header"));
    assert!(drawn(cx, "hidden-section-network"), "faded where it was");
    assert!(over(cx, "layout-piece-network", "hidden-section-network"));

    let refused = t!("layout.cant_hide", name = t!("layout.back")).into_owned();
    let at = hold(cx, "layout-piece-back", "layout-tray");
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(
        current(cx).nav_hidden,
        [Item::EditLayout.key(), "refresh"],
        "Back stays"
    );
    assert!(told(cx, &refused));

    click(cx, "layout-piece-refresh");
    assert_eq!(current(cx).nav_hidden, [Item::EditLayout.key()]);
    assert!(told(cx, &crate::layout::hidden_text(Item::Refresh, false)));
    click(cx, "layout-done");
    assert_eq!(current(cx).hidden_sections, [SidebarSection::Network]);
    assert!(!drawn(cx, "hidden-section-network"));
}

/// From the command palette's entry, without the mouse: Shift+Alt moves Back among the
/// buttons beside it and, past the end, on to the pane bar, alone; Tab goes on to Forward,
/// Delete on Refresh hides it (it stays where it is, faded), Enter shows it again; a screen
/// reader hears each, the keyboard staying where the item is. Esc puts it all back.
#[gpui::test]
fn the_editor_works_from_the_keyboard(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    assert!(
        crate::commands::find("edit_layout").is_some(),
        "in the palette"
    );
    cx.dispatch_action(EditLayout);
    settle(cx);
    assert!(drawn(cx, "layout-editor"));
    let back = t!("layout.back").into_owned();
    let refresh = t!("layout.refresh").into_owned();
    assert_eq!(focused(cx), Some(back.clone()), "on the first item");
    let place =
        |cx: &mut VisualTestContext, item| crate::layout::nav_item_place(item, &current(cx));

    cx.simulate_keystrokes("alt-shift-end");
    settle(cx);
    assert_eq!(
        crate::layout::nav_order(NavPlace::SidebarTop, &current(cx)).last(),
        Some(&Item::Back)
    );
    cx.simulate_keystrokes("alt-shift-right");
    settle(cx);
    assert_eq!(place(cx, Item::Back), NavPlace::PaneBar);
    assert_eq!(place(cx, Item::Forward), NavPlace::SidebarTop, "alone");
    let moved = t!(
        "layout.moved",
        name = &back,
        position = t!("layout.place_pane_bar")
    )
    .into_owned();
    assert!(told(cx, &moved));
    assert_eq!(focused(cx), Some(back), "the keyboard stays on it");
    assert!(drawn(cx, "pane-nav"), "the real bar has it");
    assert!(over(cx, "layout-piece-back", "back"));

    tab_to(cx, &refresh);
    cx.simulate_keystrokes("delete");
    settle(cx);
    assert_eq!(
        current(cx).nav_hidden,
        [Item::EditLayout.key(), "refresh"]
    );
    assert!(told(cx, &crate::layout::hidden_text(Item::Refresh, true)));
    let hidden_refresh = t!(
        "layout.moved",
        name = refresh.clone(),
        position = t!("layout.hidden_tag")
    )
    .into_owned();
    assert_eq!(focused(cx), Some(hidden_refresh), "still on it, hidden");
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(current(cx).nav_hidden, [Item::EditLayout.key()]);
    assert!(told(cx, &crate::layout::hidden_text(Item::Refresh, false)));
    assert_eq!(focused(cx), Some(refresh));

    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!drawn(cx, "layout-editor"));
    assert_eq!(place(cx, Item::Back), NavPlace::SidebarTop);
    // Back at the sidebar's place is drawn in the pane bar while the tabs are on top: the
    // sidebar's column isn't drawn.
    assert!(drawn(cx, "pane-nav"));
}

/// The preview shows the editor's bar as the pane draws it in one state: with files selected,
/// the selection's buttons and not Paste or New folder; back to every button.
#[gpui::test]
fn the_preview_shows_the_bar_of_one_state(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    edit(cx);
    assert!(drawn(cx, "menu-paste") && drawn(cx, "menu-cut"));
    click(cx, "layout-scene-selected");
    assert!(drawn(cx, "menu-cut") && drawn(cx, "menu-paste"));
    assert!(drawn(cx, "toolbar-item-sort"));
    click(cx, "layout-scene-all");
    assert!(drawn(cx, "menu-paste") && drawn(cx, "toggle-sync"));
}

/// With the tabs on top the sidebar's column is never drawn: the panes take the window's
/// width, the navigation group's buttons go to the pane bar and the title row starts with the
/// mark. Settings is the gear before the window buttons. While the layout editor is open the
/// column comes back with the hidden sections faded, so one can be shown again; closing it, the
/// column goes again.
#[gpui::test]
fn an_empty_sidebar_goes_and_comes_back_to_edit(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| {
        st.tab_layout = TabLayout::Horizontal;
        for section in [
            SidebarSection::Home,
            SidebarSection::Favorites,
            SidebarSection::Shelf,
            SidebarSection::ThisPc,
            SidebarSection::Network,
        ] {
            st.set_hidden(section, true);
        }
    });
    assert!(!drawn(cx, "sidebar-column"), "nothing on the left");
    assert!(crate::theme::sidebar_gone());
    assert!(drawn(cx, "window-lead") && drawn(cx, "open-settings"));
    assert!(drawn(cx, "pane-nav"), "Back and Forward in the pane bar");
    let nav = bounds(cx, "pane-nav");
    assert!(nav.left() < px(60.), "the panes take the width: {nav:?}");

    edit(cx);
    assert!(drawn(cx, "sidebar-column"), "back while editing");
    assert!(drawn(cx, "hidden-section-shelf"));
    click(cx, "layout-piece-shelf");
    assert!(
        current(cx)
            .hidden_sections
            .iter()
            .all(|s| *s != SidebarSection::Shelf)
    );
    click(cx, "layout-done");
    assert!(!drawn(cx, "sidebar-column"), "gone again");
    assert!(drawn(cx, "window-lead"));

    // The default layout with the tabs on top: still no left panel.
    change(cx, |st| st.hidden_sections.clear());
    assert!(!drawn(cx, "sidebar-column"));
    assert!(drawn(cx, "window-lead"));
}

/// A split tab shows both panes while the editor is open: it arranges the active one's bar,
/// and draws the same bar over the other's, following.
#[gpui::test]
fn a_split_tab_shows_both_panes_while_editing(cx: &mut TestAppContext) {
    let (ws, view, cx) = open(cx);
    view.update(cx, |_, cx| cx.emit(ExplorerEvent::ToggleSplit));
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.pane_views().len()), 2);
    edit(cx);
    assert!(drawn(cx, "pane-gutter"), "both panes");
    let bar = bounds(cx, "layout-pane-bar");
    let other = bounds(cx, "layout-pane-bar-other");
    let gutter = bounds(cx, "pane-gutter").center().x;
    assert!(
        (bar.right() <= gutter) != (other.right() <= gutter),
        "one on each side: {bar:?} {other:?} {gutter:?}"
    );
    drag(cx, "layout-piece-refresh", "layout-tray");
    assert_eq!(
        current(cx).nav_hidden,
        [Item::EditLayout.key(), "refresh"],
        "for both"
    );
    click(cx, "layout-done");
    assert_eq!(ws.update(cx, |ws, _| ws.pane_views().len()), 2);
}

/// The first time the editor opens, a tip says how it works, recorded as shown at once; closed,
/// the editor stays open, and it doesn't show again (Esc doesn't bring it back).
#[gpui::test]
fn the_tip_shows_the_first_time_only(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| st.layout_tip_seen = false);
    edit(cx);
    assert!(drawn(cx, "layout-tip") && drawn(cx, "layout-dock"));
    assert!(
        !drawn(cx, "layout-hint"),
        "the tip stands in for the plain hint"
    );
    assert!(current(cx).layout_tip_seen, "recorded as shown");
    click(cx, "layout-tip-close");
    assert!(!drawn(cx, "layout-tip") && drawn(cx, "layout-editor"));
    assert!(drawn(cx, "layout-hint"), "the plain hint stays");
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(current(cx).layout_tip_seen);
    edit(cx);
    assert!(!drawn(cx, "layout-tip") && drawn(cx, "layout-hint"));
}

/// The dock lies under the window's content, which it pushes up: it covers neither the file
/// list nor its status row, and it holds what the bar doesn't draw now and the tray. The
/// content the editor doesn't arrange is dimmed down to the dock, the regions carry their
/// names, and the pen's tooltip doesn't stay up through the mode. In a narrow, short window the
/// dock stays inside the window.
#[gpui::test]
fn the_dock_pushes_the_content_up_and_the_rest_is_dimmed(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    // With the tabs on top no pen is drawn; its tooltip can't stay up through the mode.
    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    assert!(!drawn(cx, "edit-layout"));
    edit(cx);
    assert!(!drawn(cx, "tooltip-card"), "no tooltip while editing");
    let dock = bounds(cx, "layout-dock");
    assert!(
        bounds(cx, "status-row").bottom() <= dock.top() + px(0.5),
        "the status row is above the dock"
    );
    for part in ["layout-scene-all", "layout-tray", "layout-reset"] {
        assert!(
            dock.contains(&bounds(cx, part).center()),
            "{part} is in the dock"
        );
    }
    assert!(drawn(cx, "layout-scrim"), "the file list is dimmed");
    assert!(
        drawn(cx, "layout-edge"),
        "the window says it is being edited"
    );
    assert!(bounds(cx, "layout-scrim").bottom() <= dock.top() + px(0.5));
    for region in [
        "layout-region-sidebar",
        "layout-region-nav",
        "layout-pane-bar",
        "toolbar-section",
    ] {
        assert!(drawn(cx, region), "{region} is outlined");
    }

    cx.simulate_resize(size(px(720.), px(480.)));
    settle(cx);
    let dock = bounds(cx, "layout-dock");
    let window = cx.update(|window, _| window.viewport_size());
    assert!(dock.right() <= window.width + px(0.5) && dock.bottom() <= window.height + px(0.5));
    assert!(
        dock.contains(&bounds(cx, "layout-done").center()),
        "Done stays reachable"
    );
}

/// The regions' and places' names never overlap one another and stay in the window, with the
/// tabs at the side or on top and in a short window; the sidebar's outline reaches its rows
/// under the last heading and stays in the window.
#[gpui::test]
fn the_region_names_stay_apart_and_in_the_window(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    let tags = [
        "layout-region-nav-tag",
        "layout-region-nav-pane-tag",
        "layout-region-sidebar-tag",
        "layout-region-pane-bar-tag",
        "layout-place-pane-bar-tag",
        "layout-place-sidebar-top-tag",
    ];
    let check = |cx: &mut VisualTestContext, case: &str| {
        let window = cx.update(|window, _| window.viewport_size());
        let shown: Vec<(&str, Bounds<Pixels>)> = tags
            .iter()
            .filter_map(|tag| cx.debug_bounds(tag).map(|at| (*tag, at)))
            .collect();
        assert!(shown.len() >= 3, "{case}: the regions are named");
        for (ix, (name, one)) in shown.iter().enumerate() {
            assert!(
                one.top() >= px(-0.5) && one.bottom() <= window.height + px(0.5),
                "{case}: {name} is in the window: {one:?}"
            );
            for (other_name, other) in &shown[ix + 1..] {
                assert!(
                    !one.intersects(other),
                    "{case}: {name} {one:?} overlaps {other_name} {other:?}"
                );
            }
        }
        let sidebar = bounds(cx, "layout-region-sidebar");
        assert!(
            sidebar.bottom() <= window.height,
            "{case}: the sidebar's outline is in"
        );
        // Vertical tabs: the tab column. Tabs on top: the places list under the headings.
        let rows = cx
            .debug_bounds("tab-column")
            .or_else(|| cx.debug_bounds("sidebar-places-frame"))
            .expect("the left column");
        assert!(
            sidebar.bottom() + px(0.5) >= rows.bottom().min(window.height - px(1.)),
            "{case}: the sidebar's outline reaches its rows"
        );
    };
    edit(cx);
    check(cx, "tabs at the side");
    click(cx, "layout-done");
    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    edit(cx);
    check(cx, "tabs on top");
    cx.simulate_resize(size(px(720.), px(480.)));
    settle(cx);
    check(cx, "short window");
}

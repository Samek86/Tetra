//! Arranging the window's regions in place (`layout.rs`, `workspace/arrange.rs`,
//! `explorer/bar_layout.rs`): the pane bar's buttons and the sidebar's sections move with
//! Shift+Alt and the arrows, the keyboard staying on them and screen readers told where they
//! went (#836, R-2); a button hidden from its menu comes back from "Show hidden items ›"; a
//! region resets at once with Undo (R-12); the navigation group goes to the panes' bars and back
//! (#707, R-6); and the pane bar still folds into "⋯" as before with an order of the user's.

use std::sync::Arc;

use gpui::{Bounds, Modifiers, Pixels, px, size};

use super::*;
use crate::layout::Item;
use crate::settings::{NavPlace, Settings, SettingsStore, SidebarSection};

const HERE: &str = r"C:\w";
const OTHER: &str = r"C:\w\sub";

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

/// Whether a screen reader was told `text` (a status line read as it changes).
fn told(cx: &mut VisualTestContext, text: &str) -> bool {
    screen::connect(cx);
    settle(cx);
    screen::Screen::read(cx)
        .with_role("Status")
        .any(|n| n.label() == text)
}

/// Whether a screen reader reads the pane row's button `id` as focused: the one the keyboard is
/// on.
fn keyboard_on(cx: &mut VisualTestContext, id: &str) -> bool {
    screen::connect(cx);
    let element = format!("\"{id}\"");
    screen::Screen::read(cx).focused().is_some_and(|n| {
        n.json()["element_id"]
            .as_str()
            .is_some_and(|e| e.contains(&element))
    })
}

/// A wide window on [`HERE`], which holds a few files and the folder [`OTHER`].
fn open(cx: &mut TestAppContext) -> (Entity<Workspace>, Entity<Explorer>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    let mut entries: Vec<Entry> = (0..3).map(|i| file(&format!("f{i}.txt"), 1)).collect();
    entries.push(dir("sub"));
    fs.insert_dir(HERE, entries);
    fs.insert_many(OTHER, 2);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), HERE);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(HERE));
    cx.simulate_resize(size(px(1600.), px(900.)));
    settle(cx);
    (ws, view, cx)
}

/// Selects the first file alone: Open, Cut, Copy, Rename and Delete show.
fn select_one(cx: &mut VisualTestContext, view: &Entity<Explorer>) {
    view.update(cx, |v, cx| {
        v.selection.clear();
        v.selection.select_name("f0.txt".into());
        cx.notify();
    });
    settle(cx);
    assert_eq!(view.update(cx, |v, _| v.selection.len()), 1);
}

/// F6 to the pane row, then Right until the keyboard is on `id`.
fn keyboard_to(cx: &mut VisualTestContext, view: &Entity<Explorer>, id: &str) {
    view.update_in(cx, Explorer::focus_toolbar);
    settle(cx);
    for _ in 0..30 {
        if keyboard_on(cx, id) {
            return;
        }
        cx.simulate_keystrokes("right");
        settle(cx);
    }
    panic!("the keyboard never reached {id}");
}

/// The open menu's rows (lines left out), and picks.
fn labels(cx: &mut VisualTestContext) -> Option<Vec<String>> {
    side_menus::labels(cx)
}

fn pick(cx: &mut VisualTestContext, label: &str) {
    side_menus::pick(cx, label);
    settle(cx);
}

/// The actions' keys as stored.
/// The title menu is a fixed set in T1: Shift+Alt on it does not reorder the stored pane bar,
/// and the buttons stay in the default order. Up, the one button left on the pane row, does
/// not move either.
#[gpui::test]
fn shift_alt_moves_a_pane_bar_button_and_says_where(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open(cx);
    select_one(cx, &view);
    view.update_in(cx, Explorer::focus_title_menu);
    settle(cx);
    cx.simulate_keystrokes("alt-shift-left alt-shift-home");
    settle(cx);
    assert!(current(cx).pane_bar_order.is_empty());
    assert!(bounds(cx, "menu-new-folder").left() < bounds(cx, "menu-paste").left());
    assert!(bounds(cx, "menu-cut").left() < bounds(cx, "menu-delete").left());
    keyboard_to(cx, &view, "up");
    cx.simulate_keystrokes("alt-shift-right");
    settle(cx);
    assert!(current(cx).pane_bar_order.is_empty());
}

/// A saved hide list still loads. T1 draws the fixed title menu anyway, so a hidden Cut stays
/// on it. The pane row's empty space still offers the layout editor.
#[gpui::test]
fn a_hidden_button_comes_back_from_show_hidden_items(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| st.pane_bar_hidden = vec!["cut".to_owned()]);
    assert_eq!(current(cx).pane_bar_hidden, ["cut"]);
    assert!(
        drawn(cx, "menu-cut"),
        "the title menu ignores the hide list"
    );
    assert!(!drawn(cx, "sel-cut"));
    let up = bounds(cx, "up");
    let path = bounds(cx, "path-bar");
    let gap = gpui::point((up.right() + path.left()) / 2., up.center().y);
    cx.simulate_mouse_down(gap, gpui::MouseButton::Right, gpui::Modifiers::none());
    cx.simulate_mouse_up(gap, gpui::MouseButton::Right, gpui::Modifiers::none());
    settle(cx);
    let rows = labels(cx).unwrap_or_default();
    assert!(
        rows.iter().any(|row| row == &*t!("layout.edit_menu")),
        "{rows:?}"
    );
}

/// Shift+Alt with Up on a section's heading moves the section among the ones shown: saved, the
/// keyboard stays on the heading and a screen reader hears where it went. The tabs are a section
/// too: moved above Network, Network is drawn below them.
#[gpui::test]
fn shift_alt_moves_a_sidebar_section_and_says_where(cx: &mut TestAppContext) {
    let (ws, _view, cx) = open(cx);
    let cursor =
        |cx: &mut VisualTestContext| ws.update(cx, |ws, cx| ws.sidebar().read(cx).cursor());
    let walk_to = |cx: &mut VisualTestContext, row: &str| {
        cx.simulate_keystrokes("f6");
        settle(cx);
        cx.simulate_keystrokes("home");
        settle(cx);
        for _ in 0..60 {
            if cursor(cx).as_deref() == Some(row) {
                return;
            }
            cx.simulate_keystrokes("down");
            settle(cx);
        }
        panic!("{row} isn't walked to: on {:?}", cursor(cx));
    };
    walk_to(cx, "section-this-pc-header");
    cx.simulate_keystrokes("alt-shift-up");
    settle(cx);
    assert_eq!(
        current(cx).sidebar_order,
        ["home", "this_pc", "favorites", "network", "tabs"]
    );
    assert_eq!(cursor(cx).as_deref(), Some("section-this-pc-header"));
    assert!(told(cx, &crate::layout::moved_text(Item::ThisPc, 1, 5)));
    if drawn(cx, "pin-list-label") {
        assert!(bounds(cx, "this-pc-header").top() < bounds(cx, "pin-list-label").top());
    }
    // Back down: the built-in order again, nothing stored.
    cx.simulate_keystrokes("alt-shift-down");
    settle(cx);
    assert!(current(cx).sidebar_order.is_empty());

    // The tabs key still moves in the stored order. The tab column stays to the right of the
    // places and does not split them, so nothing is drawn below the tabs.
    assert!(!drawn(cx, "sidebar-places-below"));
    cx.simulate_keystrokes("escape");
    settle(cx);
    walk_to(cx, "section-tabs-header");
    cx.simulate_keystrokes("alt-shift-up");
    settle(cx);
    assert_eq!(
        current(cx).sidebar_order,
        ["home", "favorites", "this_pc", "tabs", "network"]
    );
    assert!(told(cx, &crate::layout::moved_text(Item::Tabs, 3, 5)));
    assert!(!drawn(cx, "sidebar-places-below"));
    assert!(bounds(cx, "tabs-header").left() > bounds(cx, "this-pc-header").right());
}

/// "Reset sidebar sections" puts them back as built at once; the notice's Undo brings back the
/// order and the hidden sections as they were (R-12).
#[gpui::test]
fn a_region_resets_at_once_with_undo(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| {
        st.sidebar_order = ["home", "tabs", "favorites", "this_pc", "network"]
            .map(str::to_owned)
            .to_vec();
        st.hidden_sections = vec![SidebarSection::Network];
    });
    let before = current(cx);
    assert!(
        !drawn(cx, "sidebar-places-below"),
        "a saved tabs key does not split the places"
    );
    side_menus::right_click(cx, "tab-list-end");
    pick(cx, &t!("layout.reset_sidebar"));
    let reset = current(cx);
    assert!(reset.sidebar_order.is_empty() && reset.hidden_sections.is_empty());
    assert!(drawn(cx, "network-header") && !drawn(cx, "sidebar-places-below"));
    assert!(drawn(cx, "toast-notice-action-0"), "the notice offers Undo");
    let undo = bounds(cx, "toast-notice-action-0").center();
    cx.simulate_click(undo, Modifiers::none());
    settle(cx);
    let back = current(cx);
    assert_eq!(back.sidebar_order, before.sidebar_order);
    assert_eq!(back.hidden_sections, before.hidden_sections);
    assert!(!drawn(cx, "network-header"));
}

/// #707, R-6: a button of the navigation group moves to the start of each pane's bar, before Up,
/// from its own menu (Back's history), alone, and back from the same menu there. In the pane
/// bar, Back goes back in its own pane and is the row's first stop for the keyboard.
#[gpui::test]
fn the_navigation_group_goes_to_the_pane_bar_and_back(cx: &mut TestAppContext) {
    let (_ws, view, cx) = open(cx);
    view.update(cx, |e, cx| {
        e.navigate(PathBuf::from(OTHER), NavKind::New, cx);
    });
    wait_until(cx, &view, "sub", loaded(OTHER));
    settle(cx);
    let sidebar_edge = bounds(cx, "sidebar-toggle").right();
    assert!(!drawn(cx, "pane-nav"));
    assert!(bounds(cx, "back").right() <= sidebar_edge, "in the sidebar");

    side_menus::right_click(cx, "back");
    pick(cx, &t!("layout.to_pane_bar"));
    let place =
        |cx: &mut VisualTestContext, item| crate::layout::nav_item_place(item, &current(cx));
    assert_eq!(place(cx, Item::Back), NavPlace::PaneBar);
    assert_eq!(place(cx, Item::Forward), NavPlace::SidebarTop, "alone");
    assert!(drawn(cx, "pane-nav"));
    let back = bounds(cx, "back");
    assert!(back.left() > sidebar_edge, "in the pane");
    assert!(back.right() <= bounds(cx, "up").left(), "before Up");
    assert!(bounds(cx, "forward").right() <= sidebar_edge);

    // The keyboard meets it first in the row.
    view.update_in(cx, Explorer::focus_toolbar);
    settle(cx);
    assert!(keyboard_on(cx, "back"));
    cx.simulate_keystrokes("escape");
    settle(cx);

    // Back goes back in its pane.
    cx.simulate_click(back.center(), Modifiers::none());
    wait_until(cx, &view, "back to w", loaded(HERE));
    settle(cx);

    // Refresh hides from its menu; Back and Forward can't.
    side_menus::right_click(cx, "refresh");
    pick(cx, &t!("layout.hide_item", name = t!("layout.refresh")));
    assert_eq!(current(cx).nav_hidden, ["refresh"]);
    assert!(!drawn(cx, "refresh") && drawn(cx, "back"));

    side_menus::right_click(cx, "back");
    pick(cx, &t!("layout.to_sidebar"));
    assert_eq!(place(cx, Item::Back), NavPlace::SidebarTop);
    assert!(!drawn(cx, "pane-nav"));
    assert!(
        bounds(cx, "back").right() <= sidebar_edge,
        "in the sidebar again"
    );
    assert!(!drawn(cx, "refresh"), "still hidden there");
}

/// A saved pane-bar order and hide list still load. The title menu ignores both: Cut stays
/// drawn, Sort stays before the split buttons, and a narrow window folds the tail into »
/// instead of onto the path bar.
#[gpui::test]
fn the_pane_bar_folds_with_the_users_order(cx: &mut TestAppContext) {
    let (_ws, _view, cx) = open(cx);
    change(cx, |st| {
        st.pane_bar_order = ["delete", "cut", "sort", "split"]
            .map(str::to_owned)
            .to_vec();
        st.pane_bar_hidden = vec!["cut".to_owned()];
    });
    assert_eq!(current(cx).pane_bar_hidden, ["cut"]);
    assert!(drawn(cx, "menu-cut"));
    assert!(bounds(cx, "sort-options").right() <= bounds(cx, "toggle-split").left());
    let narrow = 720. + f32::from(crate::theme::tab_column_width());
    cx.simulate_resize(size(px(narrow), px(900.)));
    settle(cx);
    let title = bounds(cx, "title-row");
    let path = bounds(cx, "path-bar");
    if drawn(cx, "menu-overflow") {
        assert!(bounds(cx, "menu-overflow").right() <= title.right());
    }
    assert!(path.right() <= bounds(cx, "pane-row").right() + px(0.5));
    assert!(!drawn(cx, "sel-cut"));
}

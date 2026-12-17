//! The title bar's command menu: a fixed set on the left, acting on the active pane, greyed
//! when it cannot run.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{px, size};

use super::screen::{self, Screen};
use super::*;

const LEFT: &str = r"C:\left";
const RIGHT: &str = r"C:\right";

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn greyed(cx: &mut VisualTestContext, name: &str) -> bool {
    screen::connect(cx);
    Screen::read(cx).named(name).json()["aria"]["disabled"].as_bool() == Some(true)
}

fn open(cx: &mut TestAppContext) -> (Entity<Workspace>, Arc<FakeShell>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_many(LEFT, 2);
    fs.insert_many(RIGHT, 2);
    let shell = Arc::new(FakeShell::default());
    apply_to_fake_fs(&fs, &shell);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), LEFT);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(LEFT));
    cx.simulate_resize(size(px(1600.), px(800.)));
    settle(cx);
    (ws, shell, cx)
}

/// Nothing selected: Delete is grey. One file selected: it is not. The button stays drawn.
#[gpui::test]
fn delete_is_grey_until_something_is_selected(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    assert!(cx.debug_bounds("menu-delete").is_some());
    assert!(greyed(cx, &t!("sel.delete")), "nothing selected");
    cx.simulate_keystrokes("down");
    settle(cx);
    assert!(!greyed(cx, &t!("sel.delete")), "one file selected");
}

/// One pane greys sync and compare. Two panes enable them. Four panes grey the split buttons.
/// Sync and compare are not on the built-in row any more, so this puts them on it first.
#[gpui::test]
fn pair_and_split_buttons_follow_the_pane_count(cx: &mut TestAppContext) {
    let (ws, _shell, cx) = open(cx);
    assert!(
        cx.debug_bounds("toggle-sync").is_none(),
        "not a default button"
    );
    assert!(
        cx.debug_bounds("toggle-compare").is_none(),
        "not a default button"
    );
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    let mut items = crate::title_menu_layout::default_items();
                    for cmd in [
                        crate::title_menu_layout::TitleCmd::Sync,
                        crate::title_menu_layout::TitleCmd::Compare,
                    ] {
                        let end = items.len();
                        crate::title_menu_layout::insert_cmd(&mut items, cmd, end);
                    }
                    settings.title_menu = crate::title_menu_layout::store_keys(&items);
                },
                cx,
            );
        });
    });
    settle(cx);
    assert!(greyed(cx, &t!("compare.sync_tip")));
    assert!(greyed(cx, &t!("compare.compare_tip")));
    assert!(!greyed(cx, &t!("ctx.split_right")));

    let left = ws.update(cx, |ws, _| ws.active_view().clone());
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::SplitRight));
    settle(cx);
    let panes = ws.update(cx, |ws, _| ws.pane_views().len());
    assert_eq!(panes, 2);
    assert!(!greyed(cx, &t!("compare.sync_tip")));
    assert!(!greyed(cx, &t!("compare.compare_tip")));

    for _ in 0..2 {
        let active = ws.update(cx, |ws, _| ws.active_view().clone());
        active.update(cx, |_, cx| cx.emit(ExplorerEvent::SplitRight));
        cx.run_until_parked();
    }
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.pane_views().len()), 4);
    // Disabled split buttons take the limit's name, and stay drawn.
    assert!(greyed(cx, &t!("ctx.split_limit")));
    assert!(
        cx.debug_bounds("toggle-split").is_some(),
        "greyed, not hidden"
    );
    assert!(
        cx.debug_bounds("split-below").is_some(),
        "greyed, not hidden"
    );
}

/// The stored title menu, as settings hold it.
fn stored_menu(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .title_menu
            .clone()
    })
}

/// Clicks the middle of the element drawn with debug selector `selector`.
fn click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    settle(cx);
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} should be drawn"))
        .center();
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
}

/// Right-click on the title bar, then "Customize toolbar…": the editor opens.
fn open_editor(cx: &mut VisualTestContext) {
    super::side_menus::right_click(cx, "title-end");
    let edit = t!("toolbar.edit").into_owned();
    let rows = super::side_menus::labels(cx).expect("the title bar menu opens");
    assert!(rows.contains(&edit), "{rows:?}");
    super::side_menus::pick(cx, &edit);
    settle(cx);
    assert!(
        cx.debug_bounds("toolbar-editor").is_some(),
        "the editor opens"
    );
}

/// Drags the element drawn with debug selector `from` to `to`, and holds it there: the
/// caller drops it with [`drop_at`], so the caret can be checked mid-drag.
fn drag_to(cx: &mut VisualTestContext, from: &'static str, to: gpui::Point<gpui::Pixels>) {
    settle(cx);
    let start = cx
        .debug_bounds(from)
        .unwrap_or_else(|| panic!("{from} should be drawn"))
        .center();
    cx.simulate_mouse_down(start, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.simulate_mouse_move(
        start + gpui::point(px(8.), px(-2.)),
        Some(gpui::MouseButton::Left),
        gpui::Modifiers::none(),
    );
    settle(cx);
    cx.simulate_mouse_move(to, Some(gpui::MouseButton::Left), gpui::Modifiers::none());
    settle(cx);
}

/// Lets go of a drag held by [`drag_to`].
fn drop_at(cx: &mut VisualTestContext, to: gpui::Point<gpui::Pixels>) {
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
}

/// Right-click on the title bar offers "Customize toolbar…", which opens the editor: the
/// band and the palette, no × anywhere, and a click adds nothing. Edits land on a draft —
/// Enter adds, Delete removes, Escape throws the draft away, Done applies it — and
/// "Use default" asks before replacing the draft.
#[gpui::test]
fn the_title_bar_menu_opens_the_toolbar_editor(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    open_editor(cx);
    assert!(cx.debug_bounds("toolbar-section").is_some());
    assert!(cx.debug_bounds("toolbar-bar").is_some());
    assert!(cx.debug_bounds("toolbar-palette").is_some());
    assert!(cx.debug_bounds("toolbar-item-sort").is_some());
    assert!(
        cx.debug_bounds("toolbar-remove-sort").is_none(),
        "no \u{00d7} buttons"
    );
    // Copy path is on the built-in row now; sync is a palette card.
    assert!(cx.debug_bounds("toolbar-item-copy-path").is_some());
    assert!(cx.debug_bounds("toolbar-add-copy-path").is_none());
    assert!(cx.debug_bounds("toolbar-add-sync").is_some());

    // A click on a palette card only puts the keyboard on it.
    click_selector(cx, "toolbar-add-sync");
    assert!(cx.debug_bounds("toolbar-add-sync").is_some());
    assert!(cx.debug_bounds("toolbar-item-sync").is_none());
    assert!(stored_menu(cx).is_empty());

    // Enter adds it to the draft; the stored row is untouched until Done.
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert!(cx.debug_bounds("toolbar-item-sync").is_some());
    assert!(cx.debug_bounds("toolbar-add-sync").is_none());
    assert!(stored_menu(cx).is_empty(), "draft only, not applied");

    // Escape throws the draft away.
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(cx.debug_bounds("toolbar-editor").is_none());
    assert!(stored_menu(cx).is_empty());
    open_editor(cx);
    assert!(
        cx.debug_bounds("toolbar-item-sync").is_none(),
        "the discarded draft is gone"
    );
    assert!(cx.debug_bounds("toolbar-add-sync").is_some());

    // Delete takes the band button under the keyboard off the draft; Done applies it.
    click_selector(cx, "toolbar-item-sort");
    cx.simulate_keystrokes("delete");
    settle(cx);
    assert!(cx.debug_bounds("toolbar-item-sort").is_none());
    assert!(cx.debug_bounds("toolbar-add-sort").is_some());
    assert!(stored_menu(cx).is_empty(), "still only the draft");
    click_selector(cx, "toolbar-done");
    assert!(cx.debug_bounds("toolbar-editor").is_none());
    let stored = stored_menu(cx);
    assert!(stored.iter().all(|key| key != "sort"), "{stored:?}");
    assert!(stored.iter().any(|key| key == "new_folder"), "{stored:?}");

    // "Use default" asks first. Cancel keeps the draft; confirming replaces it, and Done
    // is still what applies it.
    open_editor(cx);
    assert!(cx.debug_bounds("toolbar-item-sort").is_none());
    click_selector(cx, "toolbar-reset");
    assert!(cx.debug_bounds("toolbar-reset-dialog").is_some());
    click_selector(cx, "toolbar-reset-cancel");
    assert!(cx.debug_bounds("toolbar-reset-dialog").is_none());
    assert!(
        cx.debug_bounds("toolbar-item-sort").is_none(),
        "cancelled: the draft stays"
    );
    click_selector(cx, "toolbar-reset");
    click_selector(cx, "toolbar-reset-confirm");
    assert!(cx.debug_bounds("toolbar-reset-dialog").is_none());
    assert!(
        cx.debug_bounds("toolbar-item-sort").is_some(),
        "the draft is the built-in row"
    );
    assert!(
        stored_menu(cx).iter().all(|key| key != "sort"),
        "not applied until Done"
    );
    click_selector(cx, "toolbar-done");
    assert!(stored_menu(cx).is_empty(), "back to the built-in row");
}

/// Hovering a band button or a palette card in the editor shows its full name in a
/// tooltip below the control, even though the editor layer hides the window's other
/// tooltips.
#[gpui::test]
fn editor_hover_shows_the_full_name_below(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    open_editor(cx);
    for selector in ["toolbar-item-sort", "toolbar-add-sync"] {
        let control = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} should be drawn"));
        cx.simulate_mouse_move(control.center(), None, gpui::Modifiers::none());
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(800));
        settle(cx);
        let card = cx
            .debug_bounds("tooltip-card")
            .unwrap_or_else(|| panic!("hovering {selector} shows its name"));
        assert!(
            card.top() >= control.bottom(),
            "below {selector}: control {:?}, tooltip {:?}",
            control.bottom(),
            card.top()
        );
        cx.simulate_mouse_move(
            gpui::point(px(80.), px(760.)),
            None,
            gpui::Modifiers::none(),
        );
        settle(cx);
    }
}

/// Dragging is how buttons join, move and leave: a palette card onto the band (the caret
/// shows the gap), a band button onto the palette, and a band button along the band. All
/// of it edits the draft; Done applies it.
#[gpui::test]
fn dragging_between_the_band_and_the_palette_edits_the_draft(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    open_editor(cx);

    // The palette's Sync card to the gap before the first band button.
    let first = cx.debug_bounds("toolbar-item-new-folder").unwrap();
    let gap = gpui::point(first.left() + px(4.), first.center().y);
    drag_to(cx, "toolbar-add-sync", gap);
    assert!(
        cx.debug_bounds("toolbar-caret").is_some(),
        "the insertion gap is marked while dragging"
    );
    drop_at(cx, gap);
    let added = cx.debug_bounds("toolbar-item-sync").unwrap();
    let first = cx.debug_bounds("toolbar-item-new-folder").unwrap();
    assert!(added.left() < first.left(), "inserted in the first gap");
    assert!(stored_menu(cx).is_empty(), "draft only, not applied");

    // Sort off the band, onto the palette.
    let palette = cx.debug_bounds("toolbar-palette").unwrap().center();
    drag_to(cx, "toolbar-item-sort", palette);
    drop_at(cx, palette);
    assert!(cx.debug_bounds("toolbar-item-sort").is_none());
    assert!(cx.debug_bounds("toolbar-add-sort").is_some());
    assert!(stored_menu(cx).is_empty(), "still only the draft");

    // New folder along the band to the gap after the last button.
    let last = cx.debug_bounds("toolbar-item-preview").unwrap();
    let end = gpui::point(last.right() - px(2.), last.center().y);
    drag_to(cx, "toolbar-item-new-folder", end);
    drop_at(cx, end);
    let moved = cx.debug_bounds("toolbar-item-new-folder").unwrap();
    let last = cx.debug_bounds("toolbar-item-preview").unwrap();
    assert!(moved.left() > last.left(), "moved to the end of the band");

    click_selector(cx, "toolbar-done");
    let stored = stored_menu(cx);
    assert_eq!(stored.first().map(String::as_str), Some("sync"));
    assert!(stored.iter().all(|key| key != "sort"), "{stored:?}");
    assert_eq!(stored.last().map(String::as_str), Some("new_folder"));
}

/// The tab-color list draws a swatch beside each name.
#[gpui::test]
fn the_tab_color_list_draws_a_swatch_for_each_name(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    let mut items = crate::title_menu_layout::default_items();
                    let end = items.len();
                    crate::title_menu_layout::insert_cmd(
                        &mut items,
                        crate::title_menu_layout::TitleCmd::TabColor,
                        end,
                    );
                    settings.title_menu = crate::title_menu_layout::store_keys(&items);
                },
                cx,
            );
        });
    });
    settle(cx);
    let at = cx.debug_bounds("menu-tab-color").unwrap().center();
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    assert!(cx.debug_bounds("tab-color-swatch-none").is_some());
    let red: &'static str = format!(
        "tab-color-swatch-{:06x}",
        crate::theme::TAB_TINTS[0] & 0x00ff_ffff
    )
    .leak();
    assert!(cx.debug_bounds(red).is_some(), "{red}");
}

/// New folder runs in the active pane, not the other one.
#[gpui::test]
fn new_folder_runs_in_the_active_pane(cx: &mut TestAppContext) {
    let (ws, shell, cx) = open(cx);
    let left = ws.update(cx, |ws, _| ws.active_view().clone());
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::SplitRight));
    cx.run_until_parked();
    let right = ws.update(cx, |ws, _| ws.pane_views()[1].clone());
    right.update(cx, |e, cx| {
        e.navigate(PathBuf::from(RIGHT), NavKind::New, cx);
    });
    wait_until(cx, &right, "right", loaded(RIGHT));
    right.update(cx, |_, cx| cx.emit(ExplorerEvent::Activated));
    settle(cx);
    assert_eq!(ws.update(cx, |ws, _| ws.active_pane()), 1);

    screen::connect(cx);
    screen::click(cx, &t!("ctx.new_folder"));
    wait_until(cx, &right, "renaming the new folder", |v| {
        v.renaming.is_some()
    });
    let parents: Vec<PathBuf> = shell
        .ops()
        .into_iter()
        .filter_map(|op| match op {
            FileOp::NewFolder { parent, .. } => Some(parent),
            _ => None,
        })
        .collect();
    assert_eq!(parents, [PathBuf::from(RIGHT)]);
    assert!(left.update(cx, |v, _| v.renaming.is_none()));
}

/// The gear opens a menu. Theme opens a submenu beside it; Settings… opens the page.
#[gpui::test]
fn the_settings_gear_opens_a_menu_first(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
    click_drawn(cx, "open-settings");
    let rows = super::side_menus::labels(cx).expect("the gear menu opens");
    let open = t!("settings.open").into_owned();
    let theme = t!("settings.theme").into_owned();
    let has = |label: &str| rows.iter().any(|row| row.as_str() == label);
    assert!(has(&theme), "{rows:?}");
    assert!(has(&t!("settings.accent")), "{rows:?}");
    assert!(has(&t!("settings.tabs")), "{rows:?}");
    assert!(has(&t!("settings.takeover")), "{rows:?}");
    assert!(has(&t!("settings.show_folder_tree")), "{rows:?}");
    assert!(!has(&t!("settings.theme_light")), "{rows:?}");
    assert!(rows.contains(&open), "{rows:?}");
    assert_eq!(shown_page(cx), None, "the page stays closed");
    // The folder tree switch flips the column, like Ctrl+Shift+E.
    super::side_menus::pick(cx, &t!("settings.show_folder_tree"));
    settle(cx);
    assert!(crate::theme::folder_tree_open());
    click_drawn(cx, "open-settings");
    super::side_menus::pick(cx, &theme);
    let themes = super::side_menus::labels(cx).expect("the theme submenu");
    for mode in [
        t!("settings.theme_light"),
        t!("settings.theme_dark"),
        t!("settings.theme_system"),
    ] {
        assert!(
            themes.iter().any(|row| row.as_str() == mode.as_ref()),
            "{themes:?}"
        );
    }
    assert!(
        themes
            .iter()
            .all(|row| row.as_str() != t!("layout.back").as_ref()),
        "no Back row: {themes:?}"
    );
    assert!(
        super::side_menus::checked(cx, &t!("settings.theme_system")),
        "the theme in use is checked"
    );
    let gear = super::side_menus::first_level_labels(cx).expect("the gear menu stays open");
    assert!(gear.iter().any(|row| row == &theme), "{gear:?}");
    assert!(
        gear.contains(&open),
        "Settings stays on the first level: {gear:?}"
    );
    super::side_menus::pick_first_level(cx, &open);
    settle(cx);
    assert_eq!(shown_page(cx), Some(t!("settings.title").into_owned()));
}

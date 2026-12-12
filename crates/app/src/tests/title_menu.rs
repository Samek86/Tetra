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

/// Scrolls the layout dock until `selector` sits inside it. The wheel goes up or down.
fn scroll_dock_to(cx: &mut VisualTestContext, selector: &'static str) {
    for _ in 0..16 {
        let dock = cx.debug_bounds("toolbar-scroll").unwrap();
        let at = cx.debug_bounds(selector).unwrap().center();
        if dock.contains(&at) {
            return;
        }
        let dy = if at.y < dock.top() {
            px(160.)
        } else {
            px(-160.)
        };
        cx.simulate_event(gpui::ScrollEvent {
            position: dock.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), dy)),
            ..gpui::ScrollEvent::default()
        });
        settle(cx);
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
#[gpui::test]
fn pair_and_split_buttons_follow_the_pane_count(cx: &mut TestAppContext) {
    let (ws, _shell, cx) = open(cx);
    assert!(greyed(cx, &t!("compare.sync_tip")));
    assert!(greyed(cx, &t!("compare.compare_tip")));
    assert!(!greyed(cx, &t!("ctx.split_right")));

    let left = ws.update(cx, |ws, _| ws.active_view().clone());
    left.update(cx, |_, cx| cx.emit(ExplorerEvent::SplitRight));
    settle(cx);
    let panes = ws.update(cx, |ws, _| ws.pane_views().len());
    assert_eq!(panes, 2);
    assert!(!greyed(cx, &t!("compare.sync_tip")));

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

/// Right-click on the title bar offers "Customize toolbar…", which opens the editor.
/// Every button, including New file, can be taken off.
#[gpui::test]
fn the_title_bar_menu_opens_the_toolbar_editor(cx: &mut TestAppContext) {
    let (_ws, _shell, cx) = open(cx);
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
    assert!(cx.debug_bounds("toolbar-section").is_some());
    assert!(cx.debug_bounds("toolbar-remove-new-file").is_some());
    assert!(cx.debug_bounds("toolbar-remove-sort").is_some());

    scroll_dock_to(cx, "toolbar-remove-sort");
    let remove = cx.debug_bounds("toolbar-remove-sort").unwrap().center();
    cx.simulate_click(remove, gpui::Modifiers::none());
    settle(cx);
    let stored = cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .title_menu
            .clone()
    });
    assert!(stored.iter().all(|key| key != "sort"), "{stored:?}");
    scroll_dock_to(cx, "toolbar-reset");
    let reset = cx.debug_bounds("toolbar-reset").unwrap().center();
    cx.simulate_click(reset, gpui::Modifiers::none());
    settle(cx);
    let stored = cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .title_menu
            .clone()
    });
    assert!(stored.is_empty(), "back to the built-in row: {stored:?}");

    scroll_dock_to(cx, "toolbar-add-copy-path");
    let add = cx.debug_bounds("toolbar-add-copy-path").unwrap().center();
    cx.simulate_click(add, gpui::Modifiers::none());
    settle(cx);
    let stored = cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .title_menu
            .clone()
    });
    assert!(
        stored.iter().any(|key| key == "copy_path"),
        "added from the palette: {stored:?}"
    );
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

/// The gear opens a menu. Settings… is what opens the page.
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
    let themes = super::side_menus::labels(cx).expect("the theme list");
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
    let back = t!("layout.back");
    super::side_menus::pick(cx, &back);
    super::side_menus::pick(cx, &open);
    settle(cx);
    assert_eq!(shown_page(cx), Some(t!("settings.title").into_owned()));
}

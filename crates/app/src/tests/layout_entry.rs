//! Settings › Appearance opens the title-bar editor. It does not reset an arrangement or list
//! hidden items. The old layout editor is not on the right-click menus.

use std::sync::Arc;

use gpui::{Bounds, Modifiers, Pixels, px, size};

use super::*;
use crate::settings::{
    NavPlace, Settings, SettingsStore, SidebarSection, TabLayout, TabStripPlace,
};

const HERE: &str = r"C:\w\sub";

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

fn bounds(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id).is_some()
}

fn click(cx: &mut VisualTestContext, selector: &str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

/// A window on [`HERE`], tall enough for the longest Settings page, the editor's tip seen.
fn open(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\w", vec![file("f0.txt", 1), dir("sub")]);
    fs.insert_many(HERE, 2);
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), HERE);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(HERE));
    cx.simulate_resize(size(px(1600.), px(2400.)));
    change(cx, |st| st.layout_tip_seen = true);
    (ws, cx)
}

/// Settings, on its Appearance page.
fn open_appearance(cx: &mut VisualTestContext) {
    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    settings_category(cx, &t!("settings.appearance"));
    settle(cx);
}

/// A window whose layout was changed everywhere: the navigation group in the pane bar, Cut and
/// Refresh and the Network section hidden.
fn change_everywhere(cx: &mut VisualTestContext) {
    change(cx, |st| {
        crate::layout::put_nav_at(st, NavPlace::PaneBar);
        st.nav_hidden = vec!["refresh".to_owned()];
        st.pane_bar_hidden = vec!["cut".to_owned()];
        st.hidden_sections = vec![SidebarSection::Network];
    });
}

/// "Customize toolbar…" in Settings opens the title-bar editor over the page. Esc closes it.
#[gpui::test]
fn the_settings_row_opens_the_toolbar_editor(cx: &mut TestAppContext) {
    let (_ws, cx) = open(cx);
    open_appearance(cx);
    assert_eq!(shown_page(cx), Some(t!("settings.title").into_owned()));
    assert!(!drawn(cx, "toolbar-editor"));

    click(cx, "settings-layout-edit");
    assert!(drawn(cx, "toolbar-editor"), "the editor is open");
    assert!(drawn(cx, "toolbar-section"));
    assert_eq!(
        shown_page(cx),
        Some(t!("settings.title").into_owned()),
        "settings stays"
    );

    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!drawn(cx, "toolbar-editor"));
}

/// Settings does not reset the arrangement or list hidden items. Customize toolbar stays.
#[gpui::test]
fn settings_does_not_reset_or_list_hidden_layout_items(cx: &mut TestAppContext) {
    let (_ws, cx) = open(cx);
    open_appearance(cx);
    change_everywhere(cx);
    assert!(drawn(cx, "settings-layout-edit"));
    assert!(!drawn(cx, "settings-layout-reset"));
    assert!(!drawn(cx, "settings-layout-undo"));
    assert!(!drawn(cx, "settings-layout-show-Refresh"));
    assert!(!drawn(cx, "settings-layout-show-Network"));
}

/// Right click on the sidebar's empty space, the pane bar's Up button, and the tab strip's own
/// row no longer offers the layout editor.
#[gpui::test]
fn the_layout_editor_is_not_on_those_right_clicks(cx: &mut TestAppContext) {
    let (_ws, cx) = open(cx);
    let edit = t!("layout.edit_menu").into_owned();
    let try_menu = |cx: &mut VisualTestContext, selector: &str| {
        side_menus::right_click(cx, selector);
        let rows = side_menus::labels(cx).unwrap_or_default();
        assert!(!rows.contains(&edit), "{selector}: {rows:?}");
        cx.simulate_keystrokes("escape");
        settle(cx);
        assert!(!drawn(cx, "toolbar-editor"));
    };

    try_menu(cx, "tab-list-end");
    side_menus::right_click(cx, "up");
    assert!(
        side_menus::labels(cx).is_none(),
        "Up no longer opens a layout menu"
    );

    change(cx, |st| {
        st.tab_layout = TabLayout::Horizontal;
        st.tab_strip_place = TabStripPlace::OwnRow;
    });
    side_menus::right_click(cx, "strip-drag");
    let rows = side_menus::labels(cx).expect("the strip's empty room opens a menu");
    assert!(
        rows.contains(&t!("window.minimize").into_owned()),
        "{rows:?}"
    );
    assert!(!rows.contains(&edit), "{rows:?}");
}

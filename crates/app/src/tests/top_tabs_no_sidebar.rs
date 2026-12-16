//! Tabs on top: no left sidebar at all (`workspace/render.rs`). The navigation group moves to
//! the start of the panes' bars, the title row starts with the window lead, and Home and
//! Settings sit beside the small gap the sidebar leaves. Vertical tabs keep the tab column and
//! the collapse rail exactly as they were.

use std::sync::Arc;

use gpui::{Pixels, px, size};

use super::*;
use crate::settings::{SettingsStore, TabLayout};

const HERE: &str = r"C:\w";

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn change(cx: &mut VisualTestContext, f: impl FnOnce(&mut crate::settings::Settings) + 'static) {
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.update(f, cx)));
    settle(cx);
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id).is_some()
}

fn bounds(cx: &mut VisualTestContext, selector: &str) -> gpui::Bounds<Pixels> {
    let id: &'static str = selector.to_owned().leak();
    cx.debug_bounds(id)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

/// A window on a folder, with the tabs on top from the first frame.
fn horizontal(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(HERE, vec![file("a.txt", 1), dir("sub")]);
    fs.insert_many(r"C:\w\sub", 1);
    cx.update(|cx| {
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.tab_layout = TabLayout::Horizontal, cx);
        });
    });
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::new(FakeShell::default()), HERE);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(HERE));
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(cx);
    (ws, cx)
}

/// With the tabs on top there is no sidebar column, the pane bar starts with the navigation
/// group, and the title row starts with the window lead.
#[gpui::test]
fn horizontal_tabs_have_no_left_panel(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    assert!(!drawn(cx, "sidebar-column"), "nothing on the left");
    assert!(crate::theme::sidebar_gone());
    assert!(drawn(cx, "pane-nav"), "the nav group is in the pane bar");
    assert!(drawn(cx, "window-lead"));
    assert!(drawn(cx, "open-settings"));
    assert!(!drawn(cx, "edit-layout"), "the pen starts hidden");
    // The tab-search button sits at the very front of the tabs on top.
    let search = bounds(cx, "tab-search");
    let tabs = bounds(cx, "tab-strip-tabs");
    assert!(search.right() <= tabs.left(), "{search:?} before {tabs:?}");

    // The panes use the width: the pane bar starts at the window's left gap.
    let nav = bounds(cx, "pane-nav");
    assert!(nav.left() < px(60.), "{nav:?}");
    // The small gap is what is left of the sidebar's column.
    let gap = bounds(cx, "sidebar-gap");
    assert_eq!(gap.size.width, crate::theme::paper_gap());
}

/// The vertical layout is unchanged: the tab column is the left side, and no window lead is
/// needed. Switching back and forth keeps each layout's own left side.
#[gpui::test]
fn vertical_tabs_keep_their_tab_column_and_switch_back(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    assert!(!drawn(cx, "tab-column"));
    change(cx, |st| st.tab_layout = TabLayout::Vertical);
    assert!(drawn(cx, "tab-column"), "the tab column is the left side");
    assert!(!crate::theme::sidebar_gone());
    assert!(!drawn(cx, "window-lead"));

    change(cx, |st| st.tab_layout = TabLayout::Horizontal);
    assert!(!drawn(cx, "tab-column"));
    assert!(crate::theme::sidebar_gone());
    change(cx, |st| st.tab_layout = TabLayout::Vertical);
    assert!(drawn(cx, "tab-column"));
    assert!(!crate::theme::sidebar_gone());
}

/// Ctrl+B in the horizontal layout is harmless: no rail is drawn, the stored choice is kept and
/// comes back when the tabs go vertical.
#[gpui::test]
fn ctrl_b_in_horizontal_mode_keeps_the_choice_without_a_rail(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    assert!(!drawn(cx, "sidebar-rail"));
    cx.simulate_keystrokes("ctrl-b");
    settle(cx);
    assert!(settings(cx).sidebar_collapsed, "the choice is stored");
    assert!(!drawn(cx, "sidebar-rail"), "there is no left rail");
    assert!(!drawn(cx, "sidebar-column"));
    assert!(crate::theme::sidebar_gone());
    assert!(drawn(cx, "pane-nav"), "the nav group stays in the pane bar");

    // Toggling again stores the choice back, still with nothing on the left.
    cx.simulate_keystrokes("ctrl-b");
    settle(cx);
    assert!(!settings(cx).sidebar_collapsed);
    assert!(!drawn(cx, "sidebar-rail"));
    assert!(crate::theme::sidebar_gone());

    // The stored collapse is what vertical mode uses.
    change(cx, |st| st.sidebar_collapsed = true);
    change(cx, |st| st.tab_layout = TabLayout::Vertical);
    assert!(
        drawn(cx, "sidebar-rail"),
        "the rail is back with vertical tabs"
    );
    assert!(!crate::theme::sidebar_gone());
}

/// Home and Settings are pages beside the small gap, with the title row's window lead.
#[gpui::test]
fn pages_sit_beside_the_gap(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    open_home(cx, false);
    settle(cx);
    assert_eq!(shown_page(cx), Some(t!("home.title").into_owned()));
    assert!(!drawn(cx, "sidebar-column"));
    assert!(drawn(cx, "window-lead"));

    cx.dispatch_action(crate::workspace::OpenSettings);
    settle(cx);
    assert_eq!(shown_page(cx), Some(t!("settings.title").into_owned()));
    assert!(!drawn(cx, "sidebar-column"));
    assert!(drawn(cx, "window-lead"));
    assert!(drawn(cx, "open-settings"), "the gear is on the page");
}

/// F6 does not try to enter the sidebar while it is gone.
#[gpui::test]
fn keyboard_skips_the_missing_sidebar(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    assert_eq!(super::sidebar_keys::keyboard_region(cx), "list");
    for _ in 0..6 {
        cx.simulate_keystrokes("f6");
        settle(cx);
        assert_ne!(
            super::sidebar_keys::keyboard_region(cx),
            "sidebar",
            "there is no sidebar to focus"
        );
    }
}

/// The window lead carries the Tetra brand at the left of the title row, before the search box.
#[gpui::test]
fn window_lead_starts_the_title_row(cx: &mut TestAppContext) {
    let (_ws, cx) = horizontal(cx);
    let lead = bounds(cx, "window-lead");
    assert!(lead.left() < px(60.), "{lead:?}");
    assert!(
        lead.size.width > crate::theme::s_8() + px(24.),
        "lead carries the mark and name: {lead:?}"
    );
    assert!(!drawn(cx, "tabs-header-logo"));
    assert!(drawn(cx, "title-logo-mark"));
    assert!(!drawn(cx, "brand-mark"));
}

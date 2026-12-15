//! The vertical tab column, tab colors, and tab lock (the existing pinned flag).

use std::path::PathBuf;

use super::*;

fn p(path: &str) -> PathBuf {
    PathBuf::from(path)
}

/// An older session file has no `color` and may omit `pinned`. Both still load.
#[test]
fn an_old_session_tab_loads_without_color_or_lock() {
    let old = r#"{"panes":["C:\\a"],"active_pane":0,"ratio":0.5}"#;
    let tab: crate::settings::SessionTab = serde_json::from_str(old).unwrap();
    assert!(!tab.pinned);
    assert_eq!(tab.color, None);
    assert_eq!(tab.panes, vec![p(r"C:\a")]);

    let locked = r#"{"panes":["C:\\b"],"pinned":true,"tint":12863290}"#;
    let tab: crate::settings::SessionTab = serde_json::from_str(locked).unwrap();
    assert!(tab.pinned);
    assert_eq!(tab.color, Some(0xC4_473A));
    let saved = serde_json::to_value(&tab).unwrap();
    assert_eq!(saved["pinned"], true);
    assert_eq!(saved["tint"], 0xC4_473A);
    assert!(
        saved.get("color").is_none(),
        "the tint is not stored as color"
    );
    assert!(
        saved.get("tab_color").is_none(),
        "the tint is not stored as tab_color"
    );

    // A later version's `color` or `tab_color`, whatever its shape, stays an unknown key.
    let future = r#"{"panes":["C:\\a"],"color":"red","tab_color":"blue"}"#;
    let tab: crate::settings::SessionTab = serde_json::from_str(future).unwrap();
    assert_eq!(tab.color, None);
    assert_eq!(tab.other["color"], "red");
    assert_eq!(tab.other["tab_color"], "blue");
    let back: crate::settings::SessionTab = serde_json::from_value(saved).unwrap();
    assert!(back.pinned);
    assert_eq!(back.color, Some(0xC4_473A));
}

/// Settings from before the tab column have no width or collapsed key: the column starts at its
/// default width, expanded. The toggle is written back like any other setting.
#[test]
fn an_old_settings_file_has_no_tab_column_width_or_collapse() {
    let old: crate::settings::Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(old.tab_column_width, 0.);
    assert!(!old.tab_column_collapsed);
    let saved = serde_json::to_value(crate::settings::Settings {
        tab_column_collapsed: true,
        ..crate::settings::Settings::default()
    })
    .unwrap();
    assert_eq!(saved["tab_column_collapsed"], true);
    let back: crate::settings::Settings = serde_json::from_value(saved).unwrap();
    assert!(back.tab_column_collapsed);
}

/// Lock is the pinned flag: Ctrl+W, close-all and close-others leave it. Its color is in the
/// session. The tab column is the whole left side and hides when tabs are horizontal or the
/// sidebar is collapsed; the horizontal bar shows the tabs then.
#[gpui::test]
#[expect(
    clippy::too_many_lines,
    reason = "one flow: column, lock, color, collapse"
)]
fn the_tab_column_locks_and_colors(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "load", loaded(r"C:\a"));
    ws.update_in(cx, |ws, window, cx| {
        ws.open_tab(p(r"C:\b"), 1, true, window, cx);
    });
    let second = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &second, "load", loaded(r"C:\b"));
    cx.run_until_parked();

    let column = cx.debug_bounds("tab-column").expect("the tab column");
    assert!(
        cx.debug_bounds("sidebar-places-frame").is_none(),
        "favorites are on the bookmarks bar, not beside the tabs"
    );
    assert!(
        column.left() <= gpui::px(1.),
        "the tab column is the left side: {column:?}"
    );
    assert!(cx.debug_bounds("new-tab").is_some());

    ws.update(cx, |ws, cx| {
        ws.toggle_pin(0, cx);
        ws.set_tab_color(0, Some(crate::theme::TAB_TINTS[5]), cx);
        ws.set_tab_color(0, Some(0x010203), cx);
    });
    cx.run_until_parked();
    ws.update(cx, |ws, cx| {
        let snap = ws.session_snapshot(cx);
        assert!(snap.tabs[0].pinned, "lock is the pinned flag");
        assert_eq!(snap.tabs[0].color, Some(crate::theme::TAB_TINTS[5]));
        assert_eq!(snap.tabs.len(), 2);
    });

    ws.update_in(cx, |ws, window, cx| ws.activate(0, window, cx));
    cx.simulate_keystrokes("ctrl-w");
    cx.run_until_parked();
    ws.update(cx, |ws, cx| {
        assert_eq!(
            ws.session_snapshot(cx).tabs.len(),
            2,
            "Ctrl+W does not close a lock"
        );
    });

    ws.update_in(cx, |ws, window, cx| ws.close_other_tabs(1, window, cx));
    cx.run_until_parked();
    ws.update(cx, |ws, cx| {
        assert_eq!(
            ws.session_snapshot(cx).tabs.len(),
            2,
            "close others spares a lock"
        );
        assert!(ws.session_snapshot(cx).tabs.iter().any(|t| t.pinned));
    });

    ws.update_in(cx, Workspace::close_all_tabs);
    cx.run_until_parked();
    ws.update(cx, |ws, cx| {
        assert_eq!(
            ws.session_snapshot(cx).tabs.len(),
            1,
            "close all spares a lock"
        );
        assert!(ws.session_snapshot(cx).tabs[0].pinned);
        assert_eq!(
            ws.session_snapshot(cx).tabs[0].color,
            Some(crate::theme::TAB_TINTS[5])
        );
    });

    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| st.tab_layout = crate::settings::TabLayout::Horizontal,
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("tab-column").is_none(),
        "horizontal tabs hide the column"
    );
    assert!(
        cx.debug_bounds("tab-strip").is_some(),
        "the bar shows the tabs"
    );

    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.tab_layout = crate::settings::TabLayout::Vertical;
                    st.sidebar_collapsed = false;
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("tab-column").is_some());

    cx.simulate_keystrokes("ctrl-b");
    cx.run_until_parked();
    assert!(settings(cx).sidebar_collapsed);
    assert!(
        cx.debug_bounds("tab-column").is_none(),
        "a collapsed sidebar hides the tab column"
    );
    assert!(
        cx.debug_bounds("tab-strip").is_some(),
        "the bar keeps the tabs reachable"
    );
}

/// A saved width outside 96..=320 is clamped when the look is applied. 0 stays the default.
#[gpui::test]
fn a_saved_tab_column_width_is_clamped(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    let (_ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let set = |cx: &mut VisualTestContext, width: f32| {
        cx.update(|_, cx| {
            crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
                s.update(|st| st.tab_column_width = width, cx);
            });
        });
        cx.run_until_parked();
    };
    set(cx, 50.);
    assert_eq!(
        crate::theme::tab_column_base(),
        crate::theme::TAB_COLUMN_MIN
    );
    set(cx, 900.);
    assert_eq!(
        crate::theme::tab_column_base(),
        crate::theme::TAB_COLUMN_MAX
    );
    set(cx, 0.);
    assert_eq!(crate::theme::tab_column_base(), 0.);
}

/// The heading's only button is the collapse toggle: the workspaces and tabs-on-top buttons
/// left it for the menus and the top strip.
#[gpui::test]
fn the_tabs_heading_has_only_the_collapse_toggle(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    let (_ws, cx) = setup_workspace(cx, fs, r"C:\a");
    cx.run_until_parked();
    assert!(cx.debug_bounds("tabs-header").is_some());
    assert!(cx.debug_bounds("tabs-header-logo").is_some());
    assert!(cx.debug_bounds("tab-column-collapse").is_some());
    assert!(
        cx.debug_bounds("open-workspaces").is_none(),
        "the workspaces button is no longer in the heading"
    );
    assert!(
        cx.debug_bounds("toggle-tab-layout").is_none(),
        "the tabs-on-top button is no longer in the heading"
    );
}

/// The toggle narrows the column to its icon rail, then brings the names back.
#[gpui::test]
fn the_toggle_collapses_and_expands_the_tab_column(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    for dir in [r"C:\a", r"C:\b"] {
        fs.insert_many(dir, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\a");
    let first = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &first, "load", loaded(r"C:\a"));
    ws.update_in(cx, |ws, window, cx| {
        ws.open_tab(p(r"C:\b"), 1, true, window, cx);
    });
    cx.run_until_parked();
    let expanded = cx.debug_bounds("tab-column").expect("the tab column");
    assert_eq!(expanded.size.width, crate::theme::tab_column_width());
    assert!(crate::theme::tab_column_width() > crate::theme::rail_w());
    assert!(cx.debug_bounds("tab-column-edge").is_some());
    assert!(cx.debug_bounds("tab-title-0").is_some());

    let toggle = cx
        .debug_bounds("tab-column-collapse")
        .expect("the collapse toggle")
        .center();
    cx.simulate_mouse_down(toggle, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.simulate_mouse_up(toggle, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.run_until_parked();

    assert!(settings(cx).tab_column_collapsed);
    let collapsed = cx.debug_bounds("tab-column").expect("the icon rail");
    assert_eq!(collapsed.size.width, crate::theme::rail_w());
    assert_eq!(crate::theme::tab_column_width(), crate::theme::rail_w());
    assert!(
        cx.debug_bounds("tab-column-edge").is_none(),
        "a narrowed column has no resize edge"
    );
    assert!(cx.debug_bounds("tab-icon-0").is_some());
    assert!(cx.debug_bounds("tab-title-0").is_none(), "no names");
    assert!(
        cx.debug_bounds("tabs-header-logo").is_none(),
        "the heading keeps only the toggle"
    );
    assert!(cx.debug_bounds("new-tab").is_some(), "the + stays");
    assert!(cx.debug_bounds("tab-pin-0").is_none(), "no pin button text");

    // The toggle moved to the middle of the narrow rail: click where it is now.
    let toggle = cx
        .debug_bounds("tab-column-collapse")
        .expect("the expand toggle")
        .center();
    cx.simulate_mouse_down(toggle, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.simulate_mouse_up(toggle, gpui::MouseButton::Left, gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(!settings(cx).tab_column_collapsed);
    assert_eq!(
        cx.debug_bounds("tab-column")
            .expect("the column")
            .size
            .width,
        crate::theme::tab_column_width()
    );
    assert!(cx.debug_bounds("tab-column-edge").is_some());
    assert!(cx.debug_bounds("tab-title-0").is_some());
}

/// A saved width is kept while the column is narrowed, so it comes back on expanding.
#[gpui::test]
fn the_collapsed_column_keeps_its_width_for_later(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    let (_ws, cx) = setup_workspace(cx, fs, r"C:\a");
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.tab_column_width = 240.;
                    st.tab_column_collapsed = true;
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
    assert_eq!(crate::theme::tab_column_width(), crate::theme::rail_w());
    assert_eq!(crate::theme::tab_column_base(), 240.);
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.tab_column_collapsed = false, cx);
        });
    });
    cx.run_until_parked();
    assert_eq!(
        crate::theme::tab_column_width(),
        crate::theme::scaled_px(240.)
    );
}

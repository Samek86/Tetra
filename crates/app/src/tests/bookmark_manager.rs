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

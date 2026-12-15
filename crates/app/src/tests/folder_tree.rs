//! The folder tree column (Ctrl+Shift+E): one tree beside the panes, following the active pane.

use std::time::{Duration, Instant};

use gpui::px;

use super::*;
use crate::settings::{SettingsStore, TabLayout};

fn drive(letter: char) -> Place {
    Place {
        label: format!("Local Disk ({letter}:)"),
        path: PathBuf::from(format!(r"{letter}:\")),
        kind: PlaceKind::Drive {
            remote: false,
            space: None,
        },
    }
}

fn refresh(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn settle(
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&mut VisualTestContext) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done(cx) {
        assert!(Instant::now() < deadline, "timed out waiting for: {what}");
        refresh(cx);
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A window on `C:\work`, `C:` under This PC, and the folder tree column shown.
fn window(
    cx: &mut TestAppContext,
    sidebar_follow: bool,
) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\", vec![dir("work")]);
    fs.insert_dir(r"C:\work", vec![dir("a")]);
    fs.insert_dir(r"C:\work\a", vec![dir("b")]);
    fs.insert_dir(r"C:\work\a\b", Vec::new());
    let shell = Arc::new(FakeShell::default());
    shell.extra_places.lock().push(drive('C'));
    cx.update(|cx| {
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.tab_layout = TabLayout::Vertical;
                    st.show_folder_tree = true;
                    st.sidebar_follow = sidebar_follow;
                },
                cx,
            );
        });
    });
    let (ws, cx) = setup_workspace_with(cx, fs, shell, r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    settle(cx, "the tree opens to the current folder", |cx| {
        cx.debug_bounds("folder-tree work").is_some()
    });
    (ws, cx)
}

/// Off by default; Ctrl+Shift+E shows the column and again hides it, and the panes start past it.
#[gpui::test]
fn ctrl_shift_e_toggles_the_column(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\work", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    refresh(cx);
    assert!(cx.debug_bounds("folder-tree").is_none());
    assert!(!crate::theme::folder_tree_open());

    cx.simulate_keystrokes("ctrl-shift-e");
    refresh(cx);
    assert!(cx.debug_bounds("folder-tree").is_some());
    assert_eq!(crate::theme::folder_tree_width(), px(240.));
    assert_eq!(
        crate::theme::columns_width(),
        crate::theme::left_column_width() + crate::theme::folder_tree_width()
    );

    cx.simulate_keystrokes("ctrl-shift-e");
    refresh(cx);
    assert!(cx.debug_bounds("folder-tree").is_none());
    assert_eq!(crate::theme::folder_tree_width(), px(0.));
}

/// The panel follows the active pane even with `sidebar_follow` off: the folders down to it open
/// and its row is drawn.
#[gpui::test]
fn the_panel_follows_the_active_folder_without_sidebar_follow(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx, false);
    assert!(cx.debug_bounds("folder-tree work").is_some());

    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    view.update(cx, |view, cx| {
        view.navigate(PathBuf::from(r"C:\work\a\b"), NavKind::New, cx);
    });
    wait_until(cx, &view, "load", loaded(r"C:\work\a\b"));
    settle(cx, "the tree opens to the new folder", |cx| {
        cx.debug_bounds("folder-tree b").is_some()
    });
    assert!(cx.debug_bounds("folder-tree a").is_some());
    let opened = ws.update(cx, |ws, cx| {
        ws.sidebar()
            .read(cx)
            .tree()
            .is_open(std::path::Path::new(r"C:\work\a"), false)
    });
    assert!(opened, "the ancestors opened");
}

/// The width setting is applied to the theme, clamped, and 0 is the default width.
#[gpui::test]
fn the_width_setting_applies_and_clamps(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx, false);
    let set = |cx: &mut VisualTestContext, width: f32| {
        cx.update(|_, cx| {
            SettingsStore::global(cx).update(cx, |s, cx| {
                s.update(|st| st.folder_tree_width = width, cx);
            });
        });
        refresh(cx);
    };
    set(cx, 300.);
    assert_eq!(crate::theme::folder_tree_width(), px(300.));
    assert_eq!(
        crate::theme::columns_width(),
        crate::theme::left_column_width() + px(300.)
    );
    set(cx, 1000.);
    assert_eq!(crate::theme::folder_tree_width(), px(480.));
    set(cx, 0.);
    assert_eq!(crate::theme::folder_tree_width(), px(240.));
}

/// A folder on a file server: the panel shows its share as a root and opens down to it, even
/// when the share was removed from the sidebar's Network list.
#[gpui::test]
fn the_panel_follows_a_folder_on_a_file_server(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"\\nas\docs", vec![dir("2026")]);
    fs.insert_dir(r"\\nas\docs\2026", vec![dir("reports")]);
    fs.insert_dir(r"\\nas\docs\2026\reports", Vec::new());
    let shell = Arc::new(FakeShell::default());
    cx.update(|cx| {
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| {
                    st.tab_layout = TabLayout::Vertical;
                    st.show_folder_tree = true;
                    st.net_places_removed = vec![PathBuf::from(r"\\nas\docs")];
                },
                cx,
            );
        });
    });
    // Following opens the ancestors down to the current folder's row; the folder itself
    // stays closed, as a local one does, so start one level below the share's folder.
    let (ws, cx) = setup_workspace_with(cx, fs, shell, r"\\nas\docs\2026\reports");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"\\nas\docs\2026\reports"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    settle(cx, "the tree opens to the share's folder", |cx| {
        cx.debug_bounds("folder-tree reports").is_some()
    });
    assert!(cx.debug_bounds("folder-tree 2026").is_some());
    let opened = ws.update(cx, |ws, cx| {
        ws.sidebar()
            .read(cx)
            .tree()
            .is_open(std::path::Path::new(r"\\nas\docs"), false)
    });
    assert!(opened, "the share root opened");
}

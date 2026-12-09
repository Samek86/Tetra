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

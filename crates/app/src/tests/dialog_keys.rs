//! GPUI tests for the keys of the permanent-delete dialog (`explorer/confirm.rs`): Space presses
//! its button on the release, like a button in Windows, and the dialog owns the keyboard while it
//! is open, even over a rename in progress.

use super::*;

/// Releases `key`, which `simulate_keystrokes` (a press only) doesn't send.
pub(super) fn release(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = gpui::Keystroke::parse(key).unwrap();
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    cx.run_until_parked();
}

/// A folder of `a.txt` and `b.txt`, the cursor on `a.txt`.
fn folder(cx: &mut TestAppContext) -> (Entity<Explorer>, Arc<FakeShell>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    let dir_path = Path::new(r"C:\d");
    fs.insert_dir(dir_path, vec![file("a.txt", 1), file("b.txt", 1)]);
    let shell = Arc::new(FakeShell::default());
    apply_to_fake_fs(&fs, &shell);
    let (view, cx) = setup(cx, Arc::clone(&fs), Arc::clone(&shell), r"C:\d");
    wait_until(cx, &view, "load", loaded(r"C:\d"));
    wait_watcher(&fs, dir_path);
    (view, shell, cx)
}

fn asking(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |v, _| v.confirm_title().is_some())
}

fn quick_look_open(view: &Entity<Explorer>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |v, _| v.quick_look.open)
}

fn purged_a() -> [FileOp; 1] {
    [FileOp::Delete {
        paths: vec![Path::new(r"C:\d").join("a.txt")],
        recycle: false,
    }]
}

/// Space acts when it is released, not when it goes down (#564): held down, the dialog still asks;
/// a Space that went down before the dialog was there and is released in it does nothing.
#[gpui::test]
fn space_cancels_the_permanent_delete_on_release(cx: &mut TestAppContext) {
    let (view, shell, cx) = folder(cx);
    cx.simulate_keystrokes("down shift-delete");
    assert!(asking(&view, cx), "Shift+Delete asks first");

    // A release with no press in the dialog is not a press of its button.
    release(cx, "space");
    assert!(asking(&view, cx), "a release alone confirms nothing");
    assert!(shell.ops().is_empty());
    assert!(!view.update(cx, |v, _| v.confirm_pressed_for_test()));

    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(asking(&view, cx), "still asking while Space is down");
    assert!(
        view.update(cx, |v, _| v.confirm_pressed_for_test()),
        "the button is drawn pressed while Space is down"
    );
    assert!(shell.ops().is_empty(), "nothing is deleted on the press");
    assert!(!quick_look_open(&view, cx));

    // The keyboard starts on Cancel: the release cancels, deleting nothing.
    release(cx, "space");
    wait_until(cx, &view, "closed", |v| v.confirm_title().is_none());
    assert!(shell.ops().is_empty());
    assert_eq!(view.update(cx, |v, _| names(v)), ["a.txt", "b.txt"]);

    // On the confirm button, the release is what deletes.
    cx.simulate_keystrokes("shift-delete right space");
    cx.run_until_parked();
    assert!(asking(&view, cx), "still asking while Space is down");
    release(cx, "space");
    wait_until(cx, &view, "purged", |v| names(v) == ["b.txt"]);
    assert_eq!(shell.ops(), purged_a());
}

/// Enter acts on the press, like a default button — and the default here is Cancel, so a
/// stray Enter right after Shift+Delete deletes nothing.
#[gpui::test]
fn enter_cancels_on_the_press(cx: &mut TestAppContext) {
    let (view, shell, cx) = folder(cx);
    cx.simulate_keystrokes("down shift-delete enter");
    wait_until(cx, &view, "closed", |v| v.confirm_title().is_none());
    assert!(shell.ops().is_empty());
    assert_eq!(view.update(cx, |v, _| names(v)), ["a.txt", "b.txt"]);

    cx.simulate_keystrokes("shift-delete right enter");
    wait_until(cx, &view, "purged", |v| names(v) == ["b.txt"]);
    assert_eq!(shell.ops(), purged_a());
}

/// Opens the permanent-delete dialog over a rename in progress. Shift+Delete in the rename
/// box cuts its text, as in a Windows edit box (#1425), so the command is dispatched as a
/// menu or the toolbar would dispatch it.
fn ask_over_rename(cx: &mut VisualTestContext) {
    cx.dispatch_action(crate::explorer::ops::DeletePermanently);
    cx.run_until_parked();
}

/// The dialog opened over a rename in progress takes Space and Enter, and Quick Look behind it
/// hears neither (#565). Ending the rename used to give the focus back to the list.
#[gpui::test]
fn the_dialog_over_a_rename_owns_space(cx: &mut TestAppContext) {
    let (view, shell, cx) = folder(cx);
    cx.simulate_keystrokes("down f2");
    assert!(view.update(cx, |v, _| v.renaming.is_some()), "renaming");
    ask_over_rename(cx);
    assert!(asking(&view, cx), "the dialog is open over the rename");

    cx.simulate_keystrokes("space");
    cx.run_until_parked();
    assert!(
        !quick_look_open(&view, cx),
        "Space went to the dialog, not to Quick Look"
    );
    assert!(asking(&view, cx));
    release(cx, "space");
    wait_until(cx, &view, "closed", |v| v.confirm_title().is_none());
    assert!(shell.ops().is_empty(), "Space on Cancel deletes nothing");
    assert!(!quick_look_open(&view, cx));
}

/// The same for Enter, and Esc cancels, with Quick Look closed throughout.
#[gpui::test]
fn the_dialog_over_a_rename_owns_enter_and_escape(cx: &mut TestAppContext) {
    let (view, shell, cx) = folder(cx);
    cx.simulate_keystrokes("down f2");
    ask_over_rename(cx);
    assert!(asking(&view, cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!asking(&view, cx), "Esc cancels the dialog");
    assert!(shell.ops().is_empty());
    assert!(!quick_look_open(&view, cx));

    cx.simulate_keystrokes("f2");
    ask_over_rename(cx);
    assert!(asking(&view, cx));
    cx.simulate_keystrokes("enter");
    wait_until(cx, &view, "closed", |v| v.confirm_title().is_none());
    assert!(shell.ops().is_empty(), "Enter on Cancel deletes nothing");
    assert!(!quick_look_open(&view, cx));
}

/// Y confirms the permanent delete and N cancels it, like the access keys of Explorer's dialog
/// (#603).
#[gpui::test]
fn y_confirms_and_n_cancels_the_permanent_delete(cx: &mut TestAppContext) {
    let (view, shell, cx) = folder(cx);
    cx.simulate_keystrokes("down shift-delete n");
    cx.run_until_parked();
    assert!(shell.ops().is_empty(), "N deletes nothing");
    wait_until(cx, &view, "closed", |v| v.confirm_title().is_none());

    cx.simulate_keystrokes("shift-delete y");
    wait_until(cx, &view, "purged", |v| names(v) == ["b.txt"]);
    assert_eq!(shell.ops(), purged_a());
}

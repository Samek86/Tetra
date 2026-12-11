//! Alt+Z (`clipboard_hotkey.rs`): a folder is a new tab, a file goes to the shell, and a miss
//! is a notice. The plan is handed in so the test does not need the system clipboard.

use std::sync::Arc;

use super::*;
use crate::clippath::ClipPlan;

#[gpui::test]
fn a_folder_is_a_new_tab_a_file_opens_and_a_miss_is_a_notice(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\a", vec![dir("sub")]);
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, Arc::clone(&fs), Arc::clone(&shell), r"C:\a");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\a"));

    let services = Services {
        fs,
        shell: Arc::clone(&shell) as Arc<dyn Shell>,
        remotes: crate::remote_shell::test_remotes(),
    };

    // The folder already on screen still gets its own tab. Maguro never comes back to one.
    cx.cx.update(|app| {
        crate::clipboard_hotkey::open_plan(
            app,
            &services,
            Some(ClipPlan::Folder(r"C:\a".to_owned())),
        );
    });
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 2);
    let paths = ws.update(cx, |ws, cx| tab_paths(ws, cx));
    assert_eq!(paths[1].as_deref(), Some(Path::new(r"C:\a")));

    cx.cx.update(|app| {
        crate::clipboard_hotkey::open_plan(
            app,
            &services,
            Some(ClipPlan::File(r"C:\a\note.txt".to_owned())),
        );
    });
    wait_shell_in(cx, "the file opens", || {
        shell.opened.lock().as_slice() == [PathBuf::from(r"C:\a\note.txt")]
    });
    assert_eq!(
        ws.update(cx, |ws, _| ws.tab_views().count()),
        2,
        "a file is not a tab"
    );

    cx.cx.update(|app| {
        crate::clipboard_hotkey::open_plan(app, &services, None);
    });
    let note = ws.update(cx, |ws, cx| ws.active_view().read(cx).notice.text.clone());
    assert_eq!(note.as_deref(), Some(t!("clipboard.path_missing").as_ref()));
}

#[gpui::test]
fn a_program_is_revealed_in_its_folder_not_opened(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\a", vec![dir("sub")]);
    fs.insert_dir(
        r"C:\a\sub",
        vec![file("setup.exe", 1), file("notes.txt", 1)],
    );
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, Arc::clone(&fs), Arc::clone(&shell), r"C:\a");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\a"));

    let services = Services {
        fs,
        shell: Arc::clone(&shell) as Arc<dyn Shell>,
        remotes: crate::remote_shell::test_remotes(),
    };

    cx.cx.update(|app| {
        crate::clipboard_hotkey::open_plan(
            app,
            &services,
            Some(ClipPlan::Reveal {
                folder: r"C:\a\sub".to_owned(),
                name: "setup.exe".to_owned(),
            }),
        );
    });
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "reveal", |v| {
        loaded(r"C:\a\sub")(v) && selected_names(v) == ["setup.exe"]
    });
    assert_eq!(ws.update(cx, |ws, _| ws.tab_views().count()), 2);
    let paths = ws.update(cx, |ws, cx| tab_paths(ws, cx));
    assert_eq!(paths[1].as_deref(), Some(Path::new(r"C:\a\sub")));
    assert!(
        shell.opened.lock().is_empty(),
        "a program must not be handed to the shell"
    );
}

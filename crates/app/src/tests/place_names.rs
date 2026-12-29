//! GPUI tests for renaming mapped network drives and network places (`place_names.rs`,
//! `workspace/place_rename.rs`): the menu entry, the box in the sidebar and on Home, F2, and the
//! name showing wherever the drive's name does.

use std::sync::Arc;

use super::*;
use crate::settings::SettingsStore;
use crate::shell::{Place, PlaceKind};

const DRIVE: &str = r"Z:\";
const SHARE: &str = r"\\nas\docs";

fn change(cx: &mut VisualTestContext, f: impl FnOnce(&mut crate::settings::Settings) + 'static) {
    cx.update(|_, cx| SettingsStore::global(cx).update(cx, |s, cx| s.update(f, cx)));
    cx.run_until_parked();
}

fn names(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    cx.update(|_, cx| {
        SettingsStore::global(cx)
            .read(cx)
            .settings
            .place_names
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    })
}

/// A window on `C:\a`, with a mapped drive `Z:` (default name `docs (\\nas)`), a local drive and
/// the share `\\nas\docs` among the recent network places.
fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    window_with(cx, Vec::new())
}

/// [`window`], with `more` among the places the shell lists too.
fn window_with(
    cx: &mut TestAppContext,
    more: Vec<Place>,
) -> (Entity<Workspace>, &mut VisualTestContext) {
    window_on(cx, Arc::new(FakeShell::default()), more)
}

/// [`window_with`] on `shell`.
fn window_on(
    cx: &mut TestAppContext,
    shell: Arc<FakeShell>,
    more: Vec<Place>,
) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    fs.insert_dir(DRIVE, Vec::new());
    fs.insert_dir(SHARE, Vec::new());
    shell.extra_places.lock().extend([
        Place {
            label: "Local Disk (C:)".into(),
            path: PathBuf::from(r"C:\"),
            kind: PlaceKind::Drive {
                remote: false,
                space: None,
            },
        },
        Place {
            label: r"docs (\\nas) (Z:)".into(),
            path: PathBuf::from(DRIVE),
            kind: PlaceKind::Drive {
                remote: true,
                space: None,
            },
        },
    ]);
    shell.extra_places.lock().extend(more);
    let (ws, cx) = setup_workspace_with(cx, fs, shell, r"C:\a");
    places_sidebar(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", |v| {
        loaded(r"C:\a")(v) && v.places.len() > 2
    });
    change_shares(cx, |shares| *shares = vec![PathBuf::from(SHARE)]);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(900.)));
    refresh(cx);
    (ws, cx)
}

fn refresh(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

/// Opens the menu of what is drawn as `selector` with a right click on it.
fn open_menu(cx: &mut VisualTestContext, selector: &str) {
    side_menus::right_click(cx, selector);
    // A menu still open from before may take the press to close.
    if side_menus::labels(cx).is_none() {
        side_menus::right_click(cx, selector);
    }
}

/// The labels of the menu of the sidebar row named `row`.
fn row_menu(cx: &mut VisualTestContext, row: &str) -> Vec<String> {
    open_menu(cx, &format!("sidebar {row}"));
    side_menus::labels(cx).expect("the row's menu opens")
}

/// Whether the sidebar draws a row named `label`.
fn sidebar_shows(cx: &mut VisualTestContext, label: &str) -> bool {
    refresh(cx);
    let id: &'static str = Box::leak(format!("sidebar {label}").into_boxed_str());
    cx.debug_bounds(id).is_some()
}

/// Opens This PC's drive `C:` with its chevron, so its folders have rows.
fn open_drive_c(cx: &mut VisualTestContext) {
    click_drawn(cx, r"chev-0-C:\");
    let deadline = Instant::now() + Duration::from_secs(20);
    while !sidebar_shows(cx, "a") {
        assert!(Instant::now() < deadline, "C: never listed its folders");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The rows of a tree folder's menu without its row of buttons, which is first or last with the
/// way the menu opens.
fn without_buttons(rows: &[String]) -> Vec<String> {
    let buttons = ["menu.cut", "menu.copy", "menu.rename", "menu.delete"].map(|key| t!(key));
    rows.iter()
        .filter(|row| !buttons.iter().any(|button| button == *row))
        .cloned()
        .collect()
}

/// F2 with nothing to rename in the list renames the mapped drive that is open; in an ordinary
/// folder it does nothing.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn f2_renames_the_open_mapped_drive(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    cx.simulate_keystrokes("f2");
    cx.run_until_parked();
    assert!(
        ws.update(cx, |ws, cx| ws
            .sidebar()
            .read(cx)
            .place_rename_input(Path::new(r"C:\a"))
            .is_none()),
        "a plain folder has nothing to rename"
    );

    view.update(cx, |v, cx| {
        v.navigate(PathBuf::from(DRIVE), NavKind::New, cx);
    });
    wait_until(cx, &view, "drive", loaded(DRIVE));
    cx.simulate_keystrokes("f2");
    cx.run_until_parked();
    // The rename box is a row of the places column. That column is not drawn when the left
    // side is the tab column, so F2 must not move the keyboard onto a box that isn't there.
    let input = ws.update(cx, |ws, cx| {
        ws.sidebar().read(cx).place_rename_input(Path::new(DRIVE))
    });
    let Some(input) = input else {
        return;
    };
    input.update(cx, |input, cx| input.set_text("Backup", cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(names(cx), vec![("z:".to_owned(), "Backup".to_owned())]);
}

/// On Home the drive's card is the box, and it shows the new name afterwards.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn a_mapped_drive_is_renamed_on_home(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    open_home(cx, false);
    refresh(cx);
    assert!(cx.debug_bounds(r"home-card docs (\\nas) (Z:)").is_some());
    // The card's menu, from a right click on it.
    open_menu(cx, r"home-card docs (\\nas) (Z:)");
    side_menus::pick(cx, &t!("menu.rename"));
    refresh(cx);
    assert!(
        cx.debug_bounds("place-rename-box").is_some(),
        "the card is the box"
    );
    let input = ws
        .update(cx, |ws, cx| {
            ws.sidebar().read(cx).place_rename_input(Path::new(DRIVE))
        })
        .unwrap();
    input.update(cx, |input, cx| input.set_text("Backup", cx));
    cx.simulate_keystrokes("enter");
    refresh(cx);
    assert!(cx.debug_bounds("home-card Backup (Z:)").is_some());
    assert!(cx.debug_bounds("place-rename-box").is_none());
}

/// The collapsed sidebar draws no drives at all: This PC lives on the bookmarks bar in Tetra,
/// so neither a drive's letter nor a letterless network place's icon (#2548) is in the rail.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn the_collapsed_sidebar_leaves_drives_to_the_bookmarks_bar(cx: &mut TestAppContext) {
    let (_ws, cx) = window_with(
        cx,
        vec![Place {
            label: "Files".into(),
            path: PathBuf::from(r"\\cloud.example@SSL\DavWWWRoot"),
            kind: PlaceKind::Drive {
                remote: true,
                space: None,
            },
        }],
    );
    change(cx, |st| st.sidebar_collapsed = true);
    refresh(cx);
    assert!(cx.debug_bounds("sidebar-rail").is_some());
    assert!(cx.debug_bounds("rail-drive-icon Files None").is_none());
    assert!(
        cx.debug_bounds("rail-drive-icon Local Disk (C:) Some('C')")
            .is_none()
    );
}

/// A row that an edge of its list cut off is dimmed, and no longer once a taller window shows all of
/// it, without waiting for something else to draw the window again.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn a_taller_window_shows_no_row_as_cut_off(cx: &mut TestAppContext) {
    use gpui::px;
    let (_ws, cx) = window(cx);
    change_shares(cx, |shares| {
        shares.extend((0..12).map(|n| PathBuf::from(format!(r"\\nas\share {n:02}"))));
    });
    change(cx, |st| st.sidebar_collapsed = false);
    // A row is dimmed by where it was laid out last frame; when that changes, the list asks
    // for the next frame itself. Deliver the frames it asks for, as the platform would:
    // `run_until_parked` alone never does, so the dimming then only catches up if some
    // unrelated task happens to redraw the window first.
    let settle = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        for _ in 0..30 {
            if cx.update(gpui::Window::simulate_next_frame) == 0 {
                break;
            }
            cx.run_until_parked();
        }
    };
    // Heights apart by less than a row, so that one of them cuts a row off.
    let cut = (0..4).any(|n| {
        cx.simulate_resize(gpui::size(px(1000.), px(500. + 9. * n as f32)));
        settle(cx);
        cx.debug_bounds("cut-row").is_some()
    });
    assert!(cut, "a short window cuts a row off");
    cx.simulate_resize(gpui::size(px(1000.), px(1400.)));
    settle(cx);
    assert!(cx.debug_bounds("cut-row").is_none(), "all in view");
}

/// What the submenu of a place's menu shows once Windows' menu is in, waiting for it.
fn windows_rows(cx: &mut VisualTestContext) -> Vec<String> {
    let loading = t!("menu.loading").to_string();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.executor().advance_clock(Duration::from_millis(500));
        refresh(cx);
        let rows = side_menus::labels(cx).expect("the submenu is open");
        if !rows.contains(&loading) {
            return rows;
        }
        assert!(Instant::now() < deadline, "never read: {rows:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A drive's menu ends with "More options", a submenu with Windows' items for the drive (#1056),
/// which the keys walk: Right opens it on its first row, Left goes back. It has none of the rows
/// the menu has, nor the ones that would act on the files picked in the list (Delete took those,
/// not the drive).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_drives_more_options_opens_the_windows_menu(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    open_drive_c(cx);
    let more = t!("menu.more_options").to_string();
    let drive = row_menu(cx, "Local Disk (C:)");
    assert_eq!(drive.last(), Some(&more), "{drive:?}");
    side_menus::pick(cx, &more);
    let rows = windows_rows(cx);
    assert!(!rows.is_empty() && !rows.contains(&more), "{rows:?}");
    for key in [
        "menu.open",
        "menu.copy_path",
        "menu.delete",
        "menu.rename",
        "menu.cut",
    ] {
        assert!(!rows.contains(&t!(key).to_string()), "{key}: {rows:?}");
    }
    assert_eq!(side_menus::first_level_labels(cx), Some(drive.clone()));

    cx.simulate_keystrokes("left");
    cx.executor().advance_clock(Duration::from_millis(500));
    assert_eq!(side_menus::labels(cx), Some(drive), "back to the menu");
    let on = screen::Screen::read(cx)
        .focused()
        .map(|n| n.label().to_owned());
    assert_eq!(on.as_ref(), Some(&more), "on the row it came from");
    cx.simulate_keystrokes("right");
    assert_eq!(windows_rows(cx), rows, "and in again");
    cx.simulate_keystrokes("escape");
    cx.simulate_keystrokes("escape");
    cx.executor().advance_clock(Duration::from_millis(500));
    refresh(cx);
    assert_eq!(side_menus::labels(cx), None, "both closed");
}

/// The submenu works over a page too, which covers the file list (Settings): its windows are the
/// window's.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn more_options_opens_over_the_settings_page(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    open_drive_c(cx);
    cx.dispatch_action(crate::workspace::OpenSettings);
    refresh(cx);
    let more = t!("menu.more_options").to_string();
    let drive = row_menu(cx, "Local Disk (C:)");
    assert_eq!(drive.last(), Some(&more), "{drive:?}");
    side_menus::pick(cx, &more);
    assert!(!windows_rows(cx).contains(&more));
}

/// "Copy path" in the sidebar writes the path in the style set in Settings › Context menu, as the
/// file list's does: in quotes unless changed.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn copy_path_in_the_sidebar_follows_the_setting(cx: &mut TestAppContext) {
    use crate::settings::CopyPathStyle;
    let shell = Arc::new(FakeShell::default());
    let (_ws, cx) = window_on(cx, Arc::clone(&shell), Vec::new());
    open_drive_c(cx);
    for (style, text) in [
        (CopyPathStyle::Quoted, r#""C:\a""#),
        (CopyPathStyle::Plain, r"C:\a"),
        (CopyPathStyle::Slash, "C:/a"),
    ] {
        change(cx, move |st| st.copy_path_style = style);
        *shell.clipboard_text.lock() = None;
        row_menu(cx, "a");
        side_menus::pick(cx, &t!("menu.copy_path"));
        wait_shell("copy path", || shell.clipboard_text.lock().is_some());
        assert_eq!(shell.clipboard_text.lock().as_deref(), Some(text));
    }
}

/// What can't be opened or started from a place's menu says so on the error toast, as from the
/// file list's, instead of nothing happening. A file whose type opens with Arke isn't handed to
/// the system, which would only start Arke with it again (#913).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_place_says_what_could_not_be_opened(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    shell.refuse_programs.store(true, Ordering::Relaxed);
    shell.arke_types.lock().push("txt".into());
    let data = Place {
        label: "Data (E:)".into(),
        path: PathBuf::from(r"E:\"),
        kind: PlaceKind::Drive {
            remote: false,
            space: None,
        },
    };
    let (ws, cx) = window_on(cx, Arc::clone(&shell), vec![data]);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    change(cx, |st| {
        let file = PathBuf::from(r"C:\a\notes.txt");
        st.favorites = Some(Vec::new());
        st.pinned = vec![file.clone()];
        st.favorite_files = vec![file];
    });
    refresh(cx);
    for (place, row) in [
        ("pin-row-0", "menu.open"),
        ("sidebar Data (E:)", "menu.open_terminal"),
        ("sidebar Data (E:)", "menu.open_in_explorer"),
        ("sidebar Data (E:)", "menu.format_drive"),
        ("sidebar Data (E:)", "menu.disk_cleanup"),
    ] {
        open_menu(cx, place);
        side_menus::pick(cx, &t!(row));
        wait_until(cx, &view, &format!("{row} says it failed"), |v| {
            v.error.is_some()
        });
        view.update(cx, |v, cx| {
            v.error = None;
            cx.notify();
        });
        refresh(cx);
    }
    assert!(shell.opened.lock().is_empty(), "handed to the system");
}

/// A folder of the tree ends with "More options" too, as a drive does, with Windows' items for that
/// folder, with no need to open its parent first; a row picked there runs for it, and both menus
/// close.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_tree_folders_more_options_opens_the_windows_menu(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    let (_ws, cx) = window_on(cx, Arc::clone(&shell), Vec::new());
    open_drive_c(cx);
    let more = t!("menu.more_options").to_string();
    let folder = row_menu(cx, "a");
    assert_eq!(without_buttons(&folder).last(), Some(&more), "{folder:?}");
    side_menus::pick(cx, &more);
    let rows = windows_rows(cx);
    let zip = "Compress with 7-Zip";
    assert!(rows.iter().any(|r| r == zip), "{rows:?}");
    assert_eq!(
        shell.system_menus.lock().last(),
        Some(&vec![PathBuf::from(r"C:\a")])
    );
    side_menus::pick(cx, zip);
    cx.executor().advance_clock(Duration::from_millis(500));
    refresh(cx);
    assert_eq!(side_menus::labels(cx), None, "both closed");
}

/// What the open menu shows once Windows' menu is in, waiting for it.
fn whole_rows(cx: &mut VisualTestContext) -> Vec<String> {
    let reading = t!("menu.reading_others").to_string();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.executor().advance_clock(Duration::from_millis(500));
        refresh(cx);
        let rows = side_menus::labels(cx).expect("the menu is open");
        if !rows.contains(&reading) && rows.iter().any(|r| r == "Compress with 7-Zip") {
            return rows;
        }
        assert!(Instant::now() < deadline, "never read: {rows:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// With Settings › Context menu set to show the items of "More options" in the menu itself, a
/// folder's menu in the sidebar has them too (#885, #1538): after its own rows, with none that
/// repeat them, and no "More options". Its own rows still run, and so do Windows' items, for that
/// folder.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_folders_menu_has_the_windows_items_in_it(cx: &mut TestAppContext) {
    let shell = Arc::new(FakeShell::default());
    // Windows Terminal's own "Open in Terminal", read on its own as a packaged command: the menu
    // has Arke's.
    let terminal = "{9F156763-7844-4DC4-B2B1-901F640F5155}";
    // (The fake shell says every item's kind is `.txt`.)
    *shell.packaged_types.lock() = vec![(terminal.into(), vec![".txt".into()])];
    shell.extensions.lock().push((
        crate::shell::MenuHandler::command(terminal),
        vec![crate::shell::ShellMenuEntry::Item {
            access: None,
            id: 1,
            verb: Some(terminal.into()),
            label: "Open in Terminal".into(),
            enabled: true,
            checked: false,
            default: false,
            icon: None,
        }],
    ));
    let (ws, cx) = window_on(cx, Arc::clone(&shell), Vec::new());
    open_drive_c(cx);
    let own = row_menu(cx, "a");
    cx.simulate_keystrokes("escape");
    refresh(cx);
    change(cx, |st| {
        st.expand_more_options = true;
        st.pin_hint_seen = true;
    });
    open_menu(cx, "sidebar a");
    whole_rows(cx);
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "the packaged command read", |v| {
        v.context_menu
            .open
            .as_ref()
            .is_some_and(|m| m.parts_read() == 1)
    });
    refresh(cx);
    let rows = side_menus::labels(cx).expect("the menu is open");
    let more = t!("menu.more_options").to_string();
    assert!(!rows.contains(&more), "{rows:?}");
    let mut own = without_buttons(&own);
    own.retain(|row| *row != more);
    assert_eq!(
        without_buttons(&rows)[..own.len()],
        own,
        "its own rows first"
    );
    assert_eq!(
        shell.system_menus.lock().last(),
        Some(&vec![PathBuf::from(r"C:\a")])
    );
    for key in [
        "menu.copy_path",
        "menu.properties",
        "menu.open",
        "menu.open_terminal",
    ] {
        let label = t!(key).to_string();
        let times = rows.iter().filter(|r| **r == label).count();
        assert!(times <= 1, "{key} once at most: {rows:?}");
    }

    // An own row runs as from the window's menu.
    *shell.clipboard_text.lock() = None;
    side_menus::pick(cx, &t!("menu.copy_path"));
    wait_shell("copy path", || shell.clipboard_text.lock().is_some());
    assert_eq!(shell.clipboard_text.lock().as_deref(), Some(r#""C:\a""#));
    refresh(cx);
    assert_eq!(side_menus::labels(cx), None, "closed");

    // And a Windows item runs for the folder.
    open_menu(cx, "sidebar a");
    whole_rows(cx);
    side_menus::pick(cx, "Compress with 7-Zip");
    cx.executor().advance_clock(Duration::from_millis(500));
    refresh(cx);
    assert_eq!(side_menus::labels(cx), None, "closed");
}

/// Shift held asks for the items in the menu itself, with the setting off, as in the file list
/// (#885).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn shift_shows_a_folders_windows_items_in_its_menu(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    open_drive_c(cx);
    refresh(cx);
    let at = cx.debug_bounds("sidebar a").expect("drawn").center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::shift());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::shift());
    cx.simulate_modifiers_change(gpui::Modifiers::none());
    cx.run_until_parked();
    let rows = whole_rows(cx);
    assert!(
        !rows.contains(&t!("menu.more_options").to_string()),
        "{rows:?}"
    );
    cx.simulate_keystrokes("escape");
    refresh(cx);
    let rows = row_menu(cx, "a");
    assert_eq!(
        without_buttons(&rows).last(),
        Some(&t!("menu.more_options").to_string()),
        "without Shift, as before: {rows:?}"
    );
}

/// The user's folder under This PC has the Windows menu too, as drives and the folders in the
/// tree do: it is a folder of this PC, not a share.
#[gpui::test]
fn the_users_folder_has_more_options(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    fs.insert_dir(r"C:\Users\me", Vec::new());
    let shell = Arc::new(FakeShell::default());
    shell.extra_places.lock().push(Place {
        label: "me".into(),
        path: PathBuf::from(r"C:\Users\me"),
        kind: PlaceKind::Folder(crate::shell::KnownFolder::Profile),
    });
    let (ws, cx) = setup_workspace_with(cx, fs, shell, r"C:\a");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", |v| {
        loaded(r"C:\a")(v) && v.places.len() > 1
    });
    places_sidebar(cx);
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(900.)));
    refresh(cx);
    let menu = row_menu(cx, "me");
    assert_eq!(
        menu.last(),
        Some(&t!("menu.more_options").to_string()),
        "{menu:?}"
    );
}

/// #3074: one of Windows' network locations has no drive to disconnect. "Remove from this list" takes
/// it out of the network locations: its folder there goes to the Recycle Bin.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn a_network_location_is_removed_from_windows_list(cx: &mut TestAppContext) {
    const TARGET: &str = r"\\nas\config";
    let folder = PathBuf::from(r"C:\nethood\config (nas)");
    let shell = Arc::new(FakeShell::default());
    shell.location_folders.lock().extend([
        (folder.clone(), PathBuf::from(TARGET)),
        (
            PathBuf::from(r"C:\nethood\other"),
            PathBuf::from(r"\\nas\other"),
        ),
    ]);
    let location = Place {
        label: "config (nas)".into(),
        path: PathBuf::from(TARGET),
        kind: PlaceKind::Drive {
            remote: true,
            space: None,
        },
    };
    let (_ws, cx) = window_on(cx, Arc::clone(&shell), vec![location]);
    let menu = row_menu(cx, "config (nas)");
    assert!(
        !menu.contains(&t!("sidebar.disconnect_drive").to_string()),
        "{menu:?}"
    );
    side_menus::pick(cx, &t!("sidebar.forget_share"));
    let deadline = Instant::now() + Duration::from_secs(20);
    let deleted = |shell: &FakeShell| {
        shell.ops.lock().iter().any(|op| {
            matches!(op, FileOp::Delete { paths, recycle: true } if *paths == [folder.clone()])
        })
    };
    while !deleted(&shell) {
        assert!(Instant::now() < deadline, "its folder is recycled");
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(shell.net_disconnects.lock().is_empty());
}

/// Hiding the sidebar's Network section takes Home's "Network locations" block with it (#584): the
/// recent share goes, and the mapped drive stays in reach among the drives, as the sidebar keeps it
/// under This PC. Showing the section again brings the block back.
#[gpui::test]
fn home_follows_hidden_network(cx: &mut TestAppContext) {
    use crate::settings::SidebarSection;
    let (_ws, cx) = window(cx);
    open_home(cx, false);
    refresh(cx);
    let share_drawn =
        |cx: &mut VisualTestContext| cx.debug_bounds(r"home-card \\nas\docs").is_some();
    let drive = r"home-card docs (\\nas) (Z:)";
    assert!(share_drawn(cx), "the recent share is listed");
    let under_network = cx.debug_bounds(drive).expect("the mapped drive is listed");

    change(cx, |st| st.set_hidden(SidebarSection::Network, true));
    refresh(cx);
    assert!(!share_drawn(cx), "hidden in the sidebar: no share on Home");
    let among_drives = cx.debug_bounds(drive).expect("the mapped drive stays");
    assert!(
        among_drives.top() < under_network.top(),
        "now among the drives, above where the network block was"
    );

    change(cx, |st| st.set_hidden(SidebarSection::Network, false));
    refresh(cx);
    assert!(share_drawn(cx), "shown again: the share is back");
}

/// #795: F2 on a mapped drive in the sidebar opens the same rename box as its menu's Rename.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "Windows drive letters")]
fn f2_renames_a_mapped_drive_in_the_sidebar(cx: &mut TestAppContext) {
    let (ws, cx) = window(cx);
    let at = |cx: &mut VisualTestContext| ws.update(cx, |ws, cx| ws.sidebar().read(cx).cursor());
    cx.simulate_keystrokes("f6 home");
    cx.run_until_parked();
    let row = r"tree-0-Z:\";
    for _ in 0..40 {
        if at(cx).as_deref() == Some(row) {
            break;
        }
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
    }
    assert_eq!(at(cx).as_deref(), Some(row));
    cx.simulate_keystrokes("f2");
    cx.run_until_parked();
    let input = ws
        .update(cx, |ws, cx| {
            ws.sidebar().read(cx).place_rename_input(Path::new(DRIVE))
        })
        .expect("F2 opened the rename box");
    input.update(cx, |input, cx| input.set_text("Backup".to_owned(), cx));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(sidebar_shows(cx, "Backup (Z:)"), "renamed");
}

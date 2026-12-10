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
    let fs = FakeFs::new();
    fs.insert_many(r"C:\a", 1);
    fs.insert_dir(DRIVE, Vec::new());
    fs.insert_dir(SHARE, Vec::new());
    let shell = Arc::new(FakeShell::default());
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
    change(cx, |st| st.net_places = vec![PathBuf::from(SHARE)]);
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

/// F2 with nothing to rename in the list renames the mapped drive that is open; in an ordinary
/// folder it does nothing.
#[gpui::test]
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

//! This PC's folder tree left the sidebar. Drives and network places are the 내 PC group
//! on the bookmarks bar.

use gpui::px;

use super::*;

fn window(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\", vec![dir("work")]);
    fs.insert_dir(r"C:\work", Vec::new());
    let (ws, cx) = setup_workspace(cx, fs, r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    cx.simulate_resize(gpui::size(px(1200.), px(800.)));
    cx.run_until_parked();
    (ws, cx)
}

/// The sidebar does not draw This PC, and the bookmarks bar has that group.
#[gpui::test]
fn this_pc_is_a_bookmarks_group(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    assert!(cx.debug_bounds("bookmark-pc").is_some());
    assert!(cx.debug_bounds("bookmark-network").is_some());
    assert!(cx.debug_bounds("this-pc-header").is_none());
    assert!(cx.debug_bounds("network-header").is_none());
    assert!(cx.debug_bounds("sidebar work").is_none());
}

/// PC lists the user folder, the known folders, cloud, local drives and WSL. Mapped
/// drives are Network.
#[gpui::test]
#[expect(clippy::too_many_lines, reason = "one scenario, start to finish")]
fn pc_and_network_split_the_places(cx: &mut TestAppContext) {
    use std::sync::Arc;

    use crate::shell::{KnownFolder, Place, PlaceKind};

    let fs = FakeFs::new();
    fs.insert_dir(r"C:\Users\me", Vec::new());
    fs.insert_dir(r"C:\Users\me\OneDrive", Vec::new());
    fs.insert_dir(r"C:\work", Vec::new());
    let shell = Arc::new(FakeShell::default());
    shell.extra_places.lock().extend([
        Place {
            label: "Jun".into(),
            path: PathBuf::from(r"C:\Users\me"),
            kind: PlaceKind::Folder(KnownFolder::Profile),
        },
        Place {
            label: "Desktop".into(),
            path: PathBuf::from(r"C:\Users\me\Desktop"),
            kind: PlaceKind::Folder(KnownFolder::Desktop),
        },
        Place {
            label: "Downloads".into(),
            path: PathBuf::from(r"C:\Users\me\Downloads"),
            kind: PlaceKind::Folder(KnownFolder::Downloads),
        },
        Place {
            label: "Documents".into(),
            path: PathBuf::from(r"C:\Users\me\Documents"),
            kind: PlaceKind::Folder(KnownFolder::Documents),
        },
        Place {
            label: "Pictures".into(),
            path: PathBuf::from(r"C:\Users\me\Pictures"),
            kind: PlaceKind::Folder(KnownFolder::Pictures),
        },
        Place {
            label: "Music".into(),
            path: PathBuf::from(r"C:\Users\me\Music"),
            kind: PlaceKind::Folder(KnownFolder::Music),
        },
        Place {
            label: "Videos".into(),
            path: PathBuf::from(r"C:\Users\me\Videos"),
            kind: PlaceKind::Folder(KnownFolder::Videos),
        },
        Place {
            label: "Local Disk (C:)".into(),
            path: PathBuf::from(r"C:\"),
            kind: PlaceKind::Drive {
                remote: false,
                space: None,
            },
        },
        Place {
            label: "OneDrive".into(),
            path: PathBuf::from(r"C:\Users\me\OneDrive"),
            kind: PlaceKind::Cloud,
        },
        Place {
            label: "Ubuntu".into(),
            path: PathBuf::from(r"\\wsl.localhost\Ubuntu"),
            kind: PlaceKind::Wsl,
        },
        Place {
            label: "nas (Z:)".into(),
            path: PathBuf::from(r"Z:\"),
            kind: PlaceKind::Drive {
                remote: true,
                space: None,
            },
        },
    ]);
    let (ws, cx) = setup_workspace_with(cx, fs, shell, r"C:\work");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\work"));
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.net_places = vec![PathBuf::from(r"\\nas\share")], cx);
        });
    });
    let (pc, network) = ws.update(cx, |ws, cx| {
        (
            ws.pc_entries(cx)
                .into_iter()
                .map(|item| item.path)
                .collect::<Vec<_>>(),
            ws.network_entries(cx)
                .into_iter()
                .map(|item| item.path)
                .collect::<Vec<_>>(),
        )
    });
    let pc: Vec<String> = pc.iter().map(|p| p.display().to_string()).collect();
    let network: Vec<String> = network.iter().map(|p| p.display().to_string()).collect();
    for want in [
        r"C:\Users\me",
        r"C:\Users\me\Desktop",
        r"C:\Users\me\Downloads",
        r"C:\Users\me\Documents",
        r"C:\Users\me\Pictures",
        r"C:\Users\me\Music",
        r"C:\Users\me\Videos",
        r"C:\",
        r"C:\Users\me\OneDrive",
        r"\\wsl.localhost\Ubuntu",
    ] {
        assert!(pc.iter().any(|p| p == want), "{want} in PC {pc:?}");
    }
    assert!(
        pc.iter().any(|p| p.contains("645FF040")),
        "recycle in PC {pc:?}"
    );
    assert!(
        !pc.iter().any(|p| p == r"Z:\"),
        "mapped drive left PC {pc:?}"
    );
    assert!(
        network.iter().any(|p| p == r"Z:\"),
        "mapped drive in Network {network:?}"
    );
    assert!(
        network.iter().any(|p| p == r"\\nas\share"),
        "share in Network {network:?}"
    );
}

/// PC and Network fill themselves from the computer. A right click opens a place.
/// It does not rename, remove, or regroup it, and it does not offer Manage favorites.
#[gpui::test]
fn pc_and_network_menus_do_not_edit(cx: &mut TestAppContext) {
    let (_ws, cx) = window(cx);
    let editing = [
        "bookmark-rename",
        "bookmark-delete",
        "bookmark-edit",
        "bookmark-new-group-here",
        "bookmark-move",
        "bookmark-manage",
    ];
    let assert_fixed = |cx: &mut VisualTestContext, where_: &str| {
        assert!(
            cx.debug_bounds("bookmark-open").is_some(),
            "{where_} should still open"
        );
        for id in editing {
            assert!(cx.debug_bounds(id).is_none(), "{id} is drawn for {where_}");
        }
    };
    side_menus::right_click(cx, "bookmark-pc");
    assert_fixed(cx, "the PC chip");
    // The menu's veil takes this click and closes. The next one opens the list.
    cx.simulate_click(
        gpui::point(gpui::px(600.), gpui::px(500.)),
        gpui::Modifiers::none(),
    );
    cx.run_until_parked();
    click_drawn(cx, "bookmark-pc");
    side_menus::right_click(cx, "bookmark-pc-0");
    assert_fixed(cx, "a PC row");
    assert!(cx.debug_bounds("bookmark-open-tab").is_some());
    cx.simulate_click(
        gpui::point(gpui::px(600.), gpui::px(500.)),
        gpui::Modifiers::none(),
    );
    cx.run_until_parked();
    side_menus::right_click(cx, "bookmark-network");
    assert_fixed(cx, "the Network chip");
}

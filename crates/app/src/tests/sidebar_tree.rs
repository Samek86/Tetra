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

/// PC lists the user folder, cloud, local drives and WSL. Mapped drives are Network.
#[gpui::test]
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

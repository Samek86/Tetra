//! Which mapped drives Windows remembers but hasn't connected (#1972), for the cross on their
//! icons and the "Not connected" beside their names.
//!
//! The drive list never asks: it is asked here, on a thread of its own after the list is in
//! (`Explorer::refresh_locked_drives`), and only of the mapped drives, from Windows' own record
//! (`Shell::is_drive_unconnected`). The answer is kept for the icons to read while they draw.

use std::path::{Path, PathBuf};

use parking_lot::RwLock;
use rust_i18n::t;

use crate::shell::{Place, PlaceKind};

/// The roots of the mapped drives found not connected.
static UNCONNECTED: RwLock<Vec<PathBuf>> = RwLock::new(Vec::new());

/// Whether the drive at `root` is a mapped one that isn't connected: opening it connects it.
/// Cheap: for drawing.
pub(crate) fn is_unconnected(root: &Path) -> bool {
    let unconnected = UNCONNECTED.read();
    !unconnected.is_empty() && unconnected.iter().any(|r| same_root(r, root))
}

/// The mapped drives among `places`, the ones that may be remembered but not connected.
pub(crate) fn candidates(places: &[Place]) -> Vec<PathBuf> {
    places
        .iter()
        .filter(|p| matches!(p.kind, PlaceKind::Drive { remote: true, .. }))
        .map(|p| p.path.clone())
        .collect()
}

/// Notes that `root` is not connected (`true`) or is (`false`). Returns whether that changed
/// anything.
pub(crate) fn set(root: &Path, unconnected: bool) -> bool {
    let mut all = UNCONNECTED.write();
    let at = all.iter().position(|r| same_root(r, root));
    match (at, unconnected) {
        (None, true) => {
            all.push(root.to_path_buf());
            true
        }
        (Some(ix), false) => {
            all.remove(ix);
            true
        }
        _ => false,
    }
}

/// Notes that the mapped drive `root` is out of reach (`true`), or answered (`false`), and
/// redraws.
pub(crate) fn set_unconnected(root: &Path, unconnected: bool, cx: &mut gpui::App) {
    if set(root, unconnected) {
        log::info!("{}: within reach: {}", root.display(), !unconnected);
        for window in cx.windows() {
            let _ = window.update(cx, |_, window, _| window.refresh());
        }
    }
}

/// The pane listed `path`: a mapped drive it is on is within reach again.
pub(crate) fn answered(path: &Path, cx: &mut gpui::App) {
    if let Some(root) = path.ancestors().last().filter(|root| is_unconnected(root)) {
        set_unconnected(root, false, cx);
    }
}

/// (free, total) bytes to show for the drive at `root` that has `space` on record: none while it
/// isn't connected, when what was read before says nothing about now. Cheap: for drawing.
pub(crate) fn shown_space(root: &Path, space: Option<(u64, u64)>) -> Option<(u64, u64)> {
    space.filter(|_| !is_unconnected(root))
}

/// The words that say so of a drive that isn't connected, `None` for any other: next to its name,
/// and read out with it.
pub(crate) fn state_text(root: &Path) -> Option<String> {
    is_unconnected(root).then(|| t!("sidebar.drive_unconnected").into_owned())
}

/// Drive roots compare ignoring case (`z:\` and `Z:\`).
fn same_root(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(path: &str, remote: bool) -> Place {
        Place {
            label: path.to_owned(),
            path: PathBuf::from(path),
            kind: PlaceKind::Drive {
                remote,
                space: None,
            },
        }
    }

    /// Only a mapped drive is asked whether it is connected.
    #[test]
    fn only_mapped_drives_are_candidates() {
        let places = [drive(r"C:\", false), drive(r"Z:\", true)];
        assert_eq!(candidates(&places), [PathBuf::from(r"Z:\")]);
    }

    /// A drive noted as not connected shows no space, not even what it had the last time, until
    /// it is connected again.
    #[test]
    fn an_unconnected_drive_shows_no_space() {
        let root = Path::new(r"V:\");
        assert_eq!(shown_space(root, Some((1, 2))), Some((1, 2)));
        assert!(set(root, true));
        assert!(is_unconnected(Path::new(r"v:\")) && state_text(root).is_some());
        assert_eq!(shown_space(root, Some((1, 2))), None);
        assert!(set(root, false));
        assert!(!is_unconnected(root) && state_text(root).is_none());
        assert_eq!(shown_space(root, Some((1, 2))), Some((1, 2)));
    }
}

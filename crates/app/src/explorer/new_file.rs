//! Whether the active pane can take a new text file (Ctrl+Alt+N).
//!
//! Maguro creates the file in the active pane, and only when that pane is a real folder:
//! a drive path (`C:\…`) or a UNC path (`\\server\share`). Recent files and shell places
//! (This PC, the Recycle Bin) are refused. A server with no share (`\\server`) is a list of
//! shares, not a folder, so it is refused too. Tetra remote folders (SFTP, WebDAV) already
//! take a new folder, so they take a new file as well.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::path::Path;

/// `true` when Ctrl+Alt+N (and the folder's "New text document") may create a file here.
///
/// `searching` is a results list, not the folder itself: Maguro's locked Recent pane.
pub(crate) fn pane_can_take_new_file(path: Option<&Path>, searching: bool) -> bool {
    if searching {
        return false;
    }
    let Some(path) = path else {
        return false;
    };
    if arke_core::net::share_server(path).is_some() {
        return false;
    }
    is_filesystem(path) || arke_core::remote::is_remote(path)
}

/// Maguro `is_fs`: a drive path or a UNC path. Not a shell place such as This PC.
fn is_filesystem(path: &Path) -> bool {
    let Some(text) = path.to_str() else {
        return false;
    };
    text.get(1..3) == Some(":\\") || text.starts_with(r"\\")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::pane_can_take_new_file;

    #[test]
    fn a_drive_or_share_can_take_a_file_and_a_shell_place_cannot() {
        assert!(pane_can_take_new_file(Some(Path::new(r"C:\work")), false));
        assert!(pane_can_take_new_file(Some(Path::new(r"C:\")), false));
        assert!(pane_can_take_new_file(
            Some(Path::new(r"\\nas\share\docs")),
            false
        ));
        assert!(pane_can_take_new_file(
            Some(Path::new("sftp://nas/home")),
            false
        ));
        assert!(!pane_can_take_new_file(Some(Path::new(r"C:\work")), true));
        assert!(!pane_can_take_new_file(None, false));
        assert!(!pane_can_take_new_file(Some(Path::new(r"\\nas")), false));
        assert!(!pane_can_take_new_file(
            Some(Path::new(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}")),
            false
        ));
    }
}

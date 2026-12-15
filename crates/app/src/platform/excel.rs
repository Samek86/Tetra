//! Opening Excel read-only, and replacing a workbook after its package was rewritten.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.

use std::path::{Path, PathBuf};

/// What `excel.exe /r` did for a selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(windows),
    expect(dead_code, reason = "excel.exe is launched on Windows")
)]
pub(crate) enum OpenReadonly {
    /// Excel was asked to open every file.
    Started,
    /// Excel is not installed. Nothing was launched.
    Missing,
    /// At least one launch failed. The others were still asked.
    Failed,
}

/// Open each path with `excel.exe /r`. One missing Excel reports [`OpenReadonly::Missing`]
/// and launches nothing.
pub(crate) fn open_readonly(paths: &[PathBuf]) -> OpenReadonly {
    #[cfg(windows)]
    {
        super::windows::excel::open_readonly(paths)
    }
    #[cfg(not(windows))]
    {
        let _ = paths;
        OpenReadonly::Missing
    }
}

/// Replace `to` with `from` (a temp file beside it). On Windows this is `MoveFileExW`
/// with replace and write-through; elsewhere it is a rename, which replaces too.
pub(crate) fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        super::windows::excel::replace_file(from, to)
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(from, to)
    }
}

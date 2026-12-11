//! Where Tetra keeps its files: the one place that reads `%APPDATA%`, `%LOCALAPPDATA%` and
//! `%TEMP%` and adds the `Tetra` folder.
//!
//! - **Roaming** (`%APPDATA%\Tetra`): settings, the search index, the shelf, folder views, search
//!   history, trusted host keys. The index sits with the settings so one folder holds what the
//!   user manages.
//! - **Local** (`%LOCALAPPDATA%\Tetra`): what Tetra rebuilds or that belongs to this PC: the log,
//!   thumbnails, downloaded updates, recycle bin usage records.
//! - **Temp** (`%TEMP%\Tetra`): downloads from remote places.
//!
//! The variables are read on every call, never cached, so a process started with `APPDATA` and
//! `LOCALAPPDATA` pointing at a temp profile (the live checks and the crash log test do this)
//! keeps all of its files there. The path functions give `None` when the variable isn't set, and
//! do no file system access after the first call (see below), so they are safe to call from any
//! thread. [`adopt_search_index`] is the exception: it renames an old index once, at startup.
//! Callers that must stay out of the real profile in tests (`cfg!(test)`) check that themselves.
//!
//! **Portable mode** (#345): when a file named `portable` or a folder named `data` sits next to
//! `tetra.exe`, every file above (the roaming and the local ones) goes in that `data` folder
//! instead, side by side, and the variables are not looked at. That is found once per process (a
//! look at two names in the exe's folder, on the first call), since the exe doesn't move while
//! it runs. [`portable_dir`] says whether it is on; what else portable mode turns off is the
//! app's to decide.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folder name under each root.
pub const APP_DIR: &str = "Tetra";

/// `%APPDATA%` itself (the roaming profile), for what lives outside Tetra's folder, like the
/// Start menu shortcuts.
pub fn roaming_root() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

/// `%LOCALAPPDATA%` itself, for what lives outside Tetra's folder, like other programs'
/// install folders.
pub(crate) fn local_root() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

/// The folder next to `tetra.exe` that holds everything in portable mode.
pub const PORTABLE_DATA_DIR: &str = "data";

/// Names of the marker file that turns portable mode on without a `data` folder (the second for
/// a file Explorer shows without its extension).
const PORTABLE_MARKERS: [&str; 2] = ["portable", "portable.txt"];

/// The `data` folder next to `tetra.exe` when this copy is portable, `None` otherwise. Found on
/// the first call.
pub fn portable_dir() -> Option<&'static Path> {
    static PORTABLE: OnceLock<Option<PathBuf>> = OnceLock::new();
    PORTABLE
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            detect_portable(exe.parent()?)
        })
        .as_deref()
}

/// Whether this copy of Arke keeps its files next to its exe.
pub fn is_portable() -> bool {
    portable_dir().is_some()
}

/// `exe_dir\data` when `exe_dir` has a `data` folder or a `portable` marker file.
pub fn detect_portable(exe_dir: &Path) -> Option<PathBuf> {
    let data = exe_dir.join(PORTABLE_DATA_DIR);
    let marked = data.is_dir() || PORTABLE_MARKERS.iter().any(|m| exe_dir.join(m).is_file());
    marked.then_some(data)
}

/// `%APPDATA%\Tetra`, or the portable `data` folder.
pub(crate) fn roaming_dir() -> Option<PathBuf> {
    roaming_dir_in(portable_dir())
}

/// `%LOCALAPPDATA%\Tetra`, or the portable `data` folder.
pub fn local_dir() -> Option<PathBuf> {
    local_dir_in(portable_dir())
}

fn roaming_dir_in(portable: Option<&Path>) -> Option<PathBuf> {
    match portable {
        Some(data) => Some(data.to_path_buf()),
        None => roaming_root().map(|root| root.join(APP_DIR)),
    }
}

fn local_dir_in(portable: Option<&Path>) -> Option<PathBuf> {
    match portable {
        Some(data) => Some(data.to_path_buf()),
        None => local_root().map(|root| root.join(APP_DIR)),
    }
}

/// `%APPDATA%\Tetra\<name>`: a file next to the settings.
pub fn roaming_file(name: &str) -> Option<PathBuf> {
    roaming_dir().map(|dir| dir.join(name))
}

/// `%LOCALAPPDATA%\Tetra\<name>`.
pub(crate) fn local_file(name: &str) -> Option<PathBuf> {
    local_dir().map(|dir| dir.join(name))
}

/// `%APPDATA%\Tetra\settings.json`.
pub fn settings_file() -> Option<PathBuf> {
    roaming_file("settings.json")
}

/// `%APPDATA%\Tetra\known_hosts`: the SFTP host keys the user trusted.
pub fn known_hosts_file() -> Option<PathBuf> {
    roaming_file("known_hosts")
}

/// `%LOCALAPPDATA%\Tetra\arke.log`.
pub fn log_file() -> Option<PathBuf> {
    local_file("tetra.log")
}

/// `%APPDATA%\Tetra\index.bin`: the search index, in the same folder as the settings.
pub fn index_cache_file() -> Option<PathBuf> {
    roaming_file("index.bin")
}

/// Moves a search index left in `%LOCALAPPDATA%\Tetra` next to the settings.
///
/// Called once at startup, before the index is opened. `index.bin`, a network
/// location's `index-net-*.bin`, and their alternate, checkpoint and walk files
/// move with a rename. A name already next to the settings stays. Portable mode
/// keeps both folders as one, so this does nothing. A rename that fails is logged.
pub fn adopt_search_index() {
    let (Some(from), Some(to)) = (local_dir(), roaming_dir()) else {
        return;
    };
    move_index_files(&from, &to);
}

/// Moves index files from `from` to `to`. The same folder, or a missing `from`, is left as it is.
pub(crate) fn move_index_files(from: &Path, to: &Path) {
    if from == to {
        return;
    }
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    let names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_index_file(name))
        .collect();
    if names.is_empty() {
        return;
    }
    if let Err(err) = std::fs::create_dir_all(to) {
        log::warn!("search index stayed put; {}: {err}", to.display());
        return;
    }
    let mut moved = 0u32;
    for name in names {
        let src = from.join(&name);
        let dst = to.join(&name);
        if dst.exists() {
            continue;
        }
        match std::fs::rename(&src, &dst) {
            Ok(()) => moved += 1,
            Err(err) => log::warn!("search index stayed in {}: {err}", src.display()),
        }
    }
    if moved > 0 {
        log::info!("moved {moved} search index files next to settings");
    }
}

/// `index.bin` and the files saved beside it, including a network location's index.
fn is_index_file(name: &str) -> bool {
    name.starts_with("index.") || name.starts_with("index-net-")
}

/// `%LOCALAPPDATA%\Tetra\menu-icons.bin`: the pinned menu commands' pictures.
pub fn menu_icons_file() -> Option<PathBuf> {
    local_file("menu-icons.bin")
}

/// `%LOCALAPPDATA%\Tetra\thumbs`: the thumbnail disk cache.
pub fn thumbs_dir() -> Option<PathBuf> {
    local_file("thumbs")
}

/// `%LOCALAPPDATA%\Tetra\updates`: downloaded updates.
pub fn updates_dir() -> Option<PathBuf> {
    local_file("updates")
}

/// `%LOCALAPPDATA%\Tetra\bin-usage`: the recycle bin usage records.
pub(crate) fn bin_usage_dir() -> Option<PathBuf> {
    local_file("bin-usage")
}

/// `%TEMP%\Tetra\remote`: where remote files are downloaded to. Always has a value (the temp
/// folder falls back to the Windows folder).
pub fn remote_cache_dir() -> PathBuf {
    std::env::temp_dir().join(APP_DIR).join("remote")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files sit under the right root, with the names other code and the uninstaller know.
    /// Nothing is written, and the assertions hold for any value of the variables, so no test
    /// changes the process's environment.
    #[test]
    fn files_sit_under_their_roots() {
        if let Some(dir) = roaming_dir() {
            assert_eq!(dir.file_name().and_then(|n| n.to_str()), Some(APP_DIR));
            assert_eq!(settings_file(), Some(dir.join("settings.json")));
            assert_eq!(index_cache_file(), Some(dir.join("index.bin")));
            assert_eq!(known_hosts_file(), Some(dir.join("known_hosts")));
            assert_eq!(roaming_file("shelf.json"), Some(dir.join("shelf.json")));
        } else {
            assert_eq!(settings_file(), None);
            assert_eq!(index_cache_file(), None);
        }
        if let Some(dir) = local_dir() {
            assert_eq!(log_file(), Some(dir.join("tetra.log")));
            assert_eq!(menu_icons_file(), Some(dir.join("menu-icons.bin")));
            assert_eq!(thumbs_dir(), Some(dir.join("thumbs")));
            assert_eq!(updates_dir(), Some(dir.join("updates")));
            assert_eq!(bin_usage_dir(), Some(dir.join("bin-usage")));
        } else {
            assert_eq!(log_file(), None);
        }
    }

    /// Portable mode is a `data` folder or a marker file next to the exe; nothing is created.
    #[test]
    fn portable_is_a_data_folder_or_a_marker_next_to_the_exe() {
        let exe_dir = tempfile::tempdir().unwrap();
        let dir = exe_dir.path();
        assert_eq!(detect_portable(dir), None, "a plain folder");
        // A marker file turns it on without the folder, which is not made here.
        std::fs::write(dir.join("portable"), "").unwrap();
        assert_eq!(detect_portable(dir), Some(dir.join("data")));
        assert!(!dir.join("data").exists());
        std::fs::remove_file(dir.join("portable")).unwrap();
        std::fs::write(dir.join("portable.txt"), "").unwrap();
        assert_eq!(detect_portable(dir), Some(dir.join("data")));
        std::fs::remove_file(dir.join("portable.txt")).unwrap();
        // So does the folder; a file named like it does not.
        std::fs::create_dir(dir.join("data")).unwrap();
        assert_eq!(detect_portable(dir), Some(dir.join("data")));
        // A folder named like the marker is not the marker file.
        let other = tempfile::tempdir().unwrap();
        std::fs::create_dir(other.path().join("portable")).unwrap();
        assert_eq!(detect_portable(other.path()), None);
    }

    /// Both roots become the one `data` folder, whatever the variables say.
    #[test]
    fn portable_replaces_both_roots() {
        let data = Path::new(r"D:\tool\data");
        assert_eq!(roaming_dir_in(Some(data)), Some(data.to_path_buf()));
        assert_eq!(local_dir_in(Some(data)), Some(data.to_path_buf()));
        assert_eq!(
            roaming_dir_in(None),
            roaming_root().map(|r| r.join(APP_DIR))
        );
        assert_eq!(local_dir_in(None), local_root().map(|r| r.join(APP_DIR)));
    }

    /// An index left in the local folder moves next to settings. The log stays.
    #[test]
    fn a_local_index_moves_next_to_settings() {
        let root = tempfile::tempdir().unwrap();
        let from = root.path().join("Local").join("Tetra");
        let to = root.path().join("Roaming").join("Tetra");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("index.bin"), b"idx").unwrap();
        std::fs::write(from.join("index.alt.bin"), b"alt").unwrap();
        std::fs::write(from.join("index.checkpoint"), b"cp").unwrap();
        std::fs::write(from.join("index-net-abc.bin"), b"net").unwrap();
        std::fs::write(from.join("tetra.log"), b"log").unwrap();
        std::fs::write(from.join("menu-icons.bin"), b"ico").unwrap();
        move_index_files(&from, &to);
        assert_eq!(std::fs::read(to.join("index.bin")).unwrap(), b"idx");
        assert_eq!(std::fs::read(to.join("index.alt.bin")).unwrap(), b"alt");
        assert_eq!(std::fs::read(to.join("index.checkpoint")).unwrap(), b"cp");
        assert_eq!(std::fs::read(to.join("index-net-abc.bin")).unwrap(), b"net");
        assert!(!from.join("index.bin").exists());
        assert_eq!(std::fs::read(from.join("tetra.log")).unwrap(), b"log");
        assert_eq!(std::fs::read(from.join("menu-icons.bin")).unwrap(), b"ico");
    }

    /// A file already next to settings is not replaced by the local copy.
    #[test]
    fn an_index_already_beside_settings_stays() {
        let root = tempfile::tempdir().unwrap();
        let from = root.path().join("Local");
        let to = root.path().join("Roaming");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(from.join("index.bin"), b"old").unwrap();
        std::fs::write(to.join("index.bin"), b"new").unwrap();
        move_index_files(&from, &to);
        assert_eq!(std::fs::read(to.join("index.bin")).unwrap(), b"new");
        assert_eq!(std::fs::read(from.join("index.bin")).unwrap(), b"old");
    }

    /// Portable mode uses one folder, so the move is a no-op.
    #[test]
    fn the_same_folder_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.bin"), b"idx").unwrap();
        move_index_files(dir.path(), dir.path());
        assert_eq!(std::fs::read(dir.path().join("index.bin")).unwrap(), b"idx");
    }

    #[test]
    fn remote_downloads_go_to_the_temp_folder() {
        assert!(remote_cache_dir().ends_with(r"Tetra\remote"));
    }
}

//! A folder from the last session that is not there: a deleted folder, a drive that is gone, an
//! unplugged disk or a network share that does not answer. The pane keeps its tab and shows the
//! nearest folder that is there, or Home when nothing above it is.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use arke_core::Fs;
use gpui::Context;

use super::{Explorer, ExplorerEvent, spawn_thread};

/// How long a path that can hang (a network share, a remote server) is given to answer. After
/// that the tree is treated as gone, so startup does not walk every ancestor of an offline share.
const PROBE_TIMEOUT: Duration = Duration::from_millis(1_000);
/// Parents walked for a local path that is not there. A drive root stops the walk sooner.
const MAX_HOPS: u8 = 40;

/// Where a missing session folder should open.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Resolved {
    /// This directory is there.
    Folder(PathBuf),
    /// Nothing above the path is there, or the first look hung.
    ThisPc,
}

/// `path` when it is a directory, else the nearest parent that is, else [`Resolved::ThisPc`].
/// A path that can hang is given [`PROBE_TIMEOUT`]; if that first look times out, the tree is
/// gone. Not for the UI thread: it reads the file system.
pub(crate) fn resolve(fs: &Arc<dyn Fs>, path: &Path) -> Resolved {
    let mut current = Some(path.to_path_buf());
    let mut hops = 0u8;
    while let Some(candidate) = current {
        if hops == MAX_HOPS {
            break;
        }
        hops += 1;
        match directory(fs, &candidate) {
            Probe::Yes => return Resolved::Folder(candidate),
            Probe::TimedOut => return Resolved::ThisPc,
            Probe::No => current = arke_core::path::parent(&candidate),
        }
    }
    Resolved::ThisPc
}

enum Probe {
    Yes,
    No,
    TimedOut,
}

/// Whether `path` is a directory. A share or a remote server is asked on another thread so a
/// hang cannot sit here past [`PROBE_TIMEOUT`].
fn directory(fs: &Arc<dyn Fs>, path: &Path) -> Probe {
    // `Path::parent` of a relative name is empty. That is not a folder: on Windows the fake
    // root and the process directory both answer a listing of it, which is not Home.
    if path.as_os_str().is_empty() {
        return Probe::No;
    }
    if might_block(path) {
        probe_timeout(fs, path)
    } else if dir_exists(fs.as_ref(), path) {
        Probe::Yes
    } else {
        Probe::No
    }
}

fn might_block(path: &Path) -> bool {
    arke_core::path::is_unc(path) || arke_core::site::off_disk(path)
}

fn probe_timeout(fs: &Arc<dyn Fs>, path: &Path) -> Probe {
    let (tx, rx) = flume::bounded(1);
    let fs = Arc::clone(fs);
    let path = path.to_path_buf();
    spawn_thread("session-folder", move || {
        let _ = tx.send(dir_exists(fs.as_ref(), &path));
    });
    match rx.recv_timeout(PROBE_TIMEOUT) {
        Ok(true) => Probe::Yes,
        Ok(false) => Probe::No,
        Err(_) => Probe::TimedOut,
    }
}

fn dir_exists(fs: &dyn Fs, path: &Path) -> bool {
    fs.read_dir(path).is_ok()
}

impl Explorer {
    /// This pane was opened from the last session. `view` is how it was showing the folder.
    /// If the folder cannot be listed, the pane falls back instead of showing an error page.
    pub(crate) fn mark_session_restore(
        &mut self,
        view: Option<crate::settings::PaneView>,
        cx: &mut Context<Self>,
    ) {
        // The listing may still be in flight. The flag has to be set before it reports failure.
        self.session_fallback.store(true, Ordering::Release);
        self.fallback_missing = true;
        if let Some(view) = view.filter(|view| !view.is_blank()) {
            self.apply_session_chrome(&view, cx);
            self.saved_view = Some(view);
        }
    }

    /// The next listing failure of this pane is a session folder: look it up on that thread.
    pub(super) fn arm_session_fallback(&mut self) {
        self.keep_fallback = true;
        self.fallback_missing = true;
        self.session_fallback.store(true, Ordering::Release);
    }

    /// The folder asked for by the session is not there. Look for a parent off the UI thread.
    pub(super) fn begin_session_fallback(
        &mut self,
        path: PathBuf,
        error: String,
        _cx: &mut Context<Self>,
    ) {
        let fs = Arc::clone(&self.services.fs);
        let tx = self.events_tx.clone();
        let missing = path;
        let generation = self.dir_service.current_gen();
        // The listing thread usually does this before it reports the failure. This covers a
        // failure that was already on its way when the pane was marked.
        spawn_thread("session-folder", move || {
            let found = resolve(&fs, &missing);
            let _ = tx.send(super::AppEvent::SessionFallback {
                generation,
                missing,
                error,
                found,
            });
        });
    }

    pub(super) fn finish_session_fallback(
        &mut self,
        path: PathBuf,
        error: String,
        found: Resolved,
        cx: &mut Context<Self>,
    ) {
        // A search kept with the tab waits for its folder (#1174): the error page, with Retry,
        // instead of falling back to a parent and losing the search.
        if self.search.kept.is_some() {
            self.failed = Some(super::FailedNav {
                path,
                reason: error,
            });
            cx.notify();
            return;
        }
        match found {
            Resolved::Folder(folder) if folder != path => {
                if let Some(view) = self.saved_view.as_mut() {
                    view.selected = None;
                    view.clear_scroll();
                }
                // The parent may be gone too: one more look, then an error page.
                self.arm_session_fallback();
                self.navigate(folder, arke_core::NavKind::New, cx);
            }
            Resolved::ThisPc => {
                // Keep the path so the tab is still a tab, then let the window show Home.
                self.failed = Some(super::FailedNav {
                    path,
                    reason: error,
                });
                cx.emit(ExplorerEvent::SessionFolderGone);
            }
            Resolved::Folder(_) => {
                self.failed = Some(super::FailedNav {
                    path,
                    reason: error,
                });
                cx.notify();
            }
        }
    }

    /// Another pane of this tab has a folder. Show it here, and fall back again if it is gone.
    pub(crate) fn retarget_missing(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Some(view) = self.saved_view.as_mut() {
            view.selected = None;
            view.clear_scroll();
        }
        self.arm_session_fallback();
        self.navigate(path, arke_core::NavKind::New, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{Resolved, resolve};
    use arke_core::Fs;
    use arke_core::fake::FakeFs;

    fn fs_with(path: &str) -> Arc<dyn Fs> {
        let fs = FakeFs::new();
        fs.insert_dir(path, Vec::new());
        fs as Arc<dyn Fs>
    }

    #[test]
    fn a_folder_that_is_there_stays() {
        let fs = fs_with("work");
        assert_eq!(
            resolve(&fs, "work".as_ref()),
            Resolved::Folder("work".into())
        );
    }

    #[test]
    fn a_missing_folder_falls_back_to_the_nearest_parent() {
        let fs = fs_with("work");
        let missing = std::path::Path::new("work").join("gone").join("deeper");
        assert_eq!(resolve(&fs, &missing), Resolved::Folder("work".into()));
    }

    #[test]
    fn an_empty_parent_is_not_a_folder() {
        let fs = fs_with("work");
        let missing = std::path::Path::new("nowhere").join("gone");
        assert_eq!(resolve(&fs, &missing), Resolved::ThisPc);
    }

    #[test]
    fn a_folder_with_no_parent_there_is_this_pc() {
        let fs = FakeFs::new() as Arc<dyn Fs>;
        let missing = std::path::Path::new("nowhere").join("gone");
        assert_eq!(resolve(&fs, &missing), Resolved::ThisPc);
    }

    /// An offline share must not stall the walk. Windows-only: elsewhere `\\server` is not a UNC
    /// path, so the probe would wait on the hang itself.
    #[cfg(windows)]
    #[test]
    fn a_hung_share_is_treated_as_gone() {
        let fake = FakeFs::new();
        let path = std::path::PathBuf::from(r"\\server\share\photos");
        fake.hang(&path);
        let fs: Arc<dyn Fs> = Arc::clone(&fake) as Arc<dyn Fs>;
        let started = std::time::Instant::now();
        assert_eq!(resolve(&fs, &path), Resolved::ThisPc);
        assert!(started.elapsed() < std::time::Duration::from_secs(3));
        fake.release(&path);
    }
}

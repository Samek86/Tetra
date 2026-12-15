//! A named mutex serialising the folder-handler registration across Tetra processes.
//!
//! Every running Tetra (resident and standalone) keeps the registration in step with the
//! setting, and `--restore-explorer` and the uninstaller undo it: apply and restore are
//! load-modify-save over the registry and the backup file, so two processes at once could
//! lost-update backup entries or interleave apply with restore into a half-registered
//! state. `Local\` scopes the name to the logon session, which is where the per-user
//! registry and backup live.

use arke_core::wide;
use windows::Win32::Foundation::{HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::core::{Owned, PCWSTR};

/// How long to wait for another Tetra to finish registering. Registration is a handful of
/// registry writes; this only runs out when the holder is wedged.
const WAIT_MS: u32 = 10_000;

/// Held while one process registers or restores the folder handler. Windows mutexes are
/// recursive for the holding thread, so a nested sync/restore on the same thread is fine;
/// each guard releases once.
pub struct FolderHandlerLock(Owned<HANDLE>);

impl FolderHandlerLock {
    /// Takes the lock, waiting briefly for another Tetra. `None` when it could not be
    /// taken: the caller must not register or restore unlocked.
    pub fn acquire() -> Option<Self> {
        let name = wide(r"Local\Tetra.FolderHandler");
        // SAFETY: name is NUL-terminated and outlives the call; no security attributes, so
        // the mutex gets the default DACL for this user and session.
        let handle = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) }.ok()?;
        // SAFETY: CreateMutexW handed us this handle; Owned closes it once.
        let handle = unsafe { Owned::new(handle) };
        // SAFETY: handle is a live mutex handle.
        let waited = unsafe { WaitForSingleObject(*handle, WAIT_MS) };
        // Abandoned means the holder died holding it: the lock is ours, and the backup's
        // fail-closed load guards whatever it left half-done.
        (waited == WAIT_OBJECT_0 || waited == WAIT_ABANDONED).then_some(Self(handle))
    }
}

impl Drop for FolderHandlerLock {
    fn drop(&mut self) {
        // SAFETY: this thread took the mutex in `acquire` (recursion count matches guards).
        let _ = unsafe { ReleaseMutex(*self.0) };
    }
}

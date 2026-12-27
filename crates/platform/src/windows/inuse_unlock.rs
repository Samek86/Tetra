//! Ending a lock holder, or closing only its handles. Creation time is checked so a reused
//! PID is never killed. System processes and Tetra itself are refused.
//!
//! Adapted from wholock-rs (MIT, Stein Gu): identity check before terminate. See
//! THIRD_PARTY_NOTICES.md.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, DUPLICATE_CLOSE_SOURCE, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, PROCESS_DUP_HANDLE, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
};
use windows::core::{BOOL, Owned};

use crate::lock_check;
use crate::types::{LockActionError, LockHolder};

/// How long a graceful close waits for the process to exit.
const GRACE: Duration = Duration::from_secs(3);

/// Asks `holder` to close (`force` false: WM_CLOSE, then report [`LockActionError::StillRunning`])
/// or ends it (`force` true).
pub(crate) fn terminate(holder: &LockHolder, force: bool) -> Result<(), LockActionError> {
    if lock_check::is_protected(holder.pid, &holder.exe, holder.is_self) {
        return Err(LockActionError::Protected);
    }
    let process = open_for_terminate(holder.pid)?;
    check_identity(holder, *process)?;
    if !force {
        post_close(holder.pid);
        if wait_exit(*process, GRACE) {
            return Ok(());
        }
        return Err(LockActionError::StillRunning);
    }
    // SAFETY: process is open with PROCESS_TERMINATE; identity was just checked.
    unsafe { TerminateProcess(*process, 1) }
        .map_err(|err| LockActionError::Failed(err.to_string()))?;
    if wait_exit(*process, GRACE) {
        Ok(())
    } else {
        Err(LockActionError::StillRunning)
    }
}

/// Closes `holder`'s listed handles on the locked path without ending the process.
pub(crate) fn close_handles(holder: &LockHolder) -> Result<usize, LockActionError> {
    if lock_check::is_protected(holder.pid, &holder.exe, holder.is_self) {
        return Err(LockActionError::Protected);
    }
    let process = open_dup(holder.pid)?;
    check_identity(holder, *process)?;
    let mut closed = 0usize;
    let handles = if holder.handles.is_empty() {
        scan_handles_for(holder)
    } else {
        holder.handles.clone()
    };
    for value in handles {
        // A handle value can be reused for a different file after the scan; only close
        // one that still points at the locked path.
        if super::inuse_scan::handle_points_at(*process, value, &holder.locked_path)
            && close_one(*process, value)
        {
            closed += 1;
        }
    }
    Ok(closed)
}

fn scan_handles_for(holder: &LockHolder) -> Vec<u64> {
    if holder.created == 0 {
        return Vec::new();
    }
    crate::lock_check::check(&holder.locked_path)
        .holders
        .into_iter()
        .find(|h| h.pid == holder.pid && h.created == holder.created)
        .map_or_default(|h| h.handles)
}

fn close_one(process: HANDLE, value: u64) -> bool {
    use windows::Win32::Foundation::DuplicateHandle;
    let mut local = HANDLE::default();
    let source = HANDLE(value as usize as *mut _);
    // SAFETY: GetCurrentProcess is a pseudo handle that must not be closed.
    let current = unsafe { GetCurrentProcess() };
    // SAFETY: process is open with PROCESS_DUP_HANDLE; DUPLICATE_CLOSE_SOURCE closes the
    // handle in the other process; local is a valid out pointer.
    let ok = unsafe {
        DuplicateHandle(
            process,
            source,
            current,
            &raw mut local,
            0,
            false,
            DUPLICATE_CLOSE_SOURCE,
        )
    };
    if ok.is_err() {
        return false;
    }
    if !local.is_invalid() {
        // SAFETY: DuplicateHandle returned a new handle in this process.
        let _ = unsafe { CloseHandle(local) };
    }
    true
}

fn open_for_terminate(pid: u32) -> Result<Owned<HANDLE>, LockActionError> {
    // SAFETY: terminate, wait and query; no pointers.
    let process = unsafe {
        OpenProcess(
            PROCESS_TERMINATE | PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        )
    }
    .map_err(|err| LockActionError::Failed(err.to_string()))?;
    // SAFETY: OpenProcess returned a new handle that only the caller holds.
    Ok(unsafe { Owned::new(process) })
}

fn open_dup(pid: u32) -> Result<Owned<HANDLE>, LockActionError> {
    // SAFETY: duplicate handles of another process; no pointers.
    let process = unsafe {
        OpenProcess(
            PROCESS_DUP_HANDLE | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            pid,
        )
    }
    .map_err(|err| LockActionError::Failed(err.to_string()))?;
    // SAFETY: OpenProcess returned a new handle that only the caller holds.
    Ok(unsafe { Owned::new(process) })
}

fn check_identity(holder: &LockHolder, process: HANDLE) -> Result<(), LockActionError> {
    let created = creation_of(process).ok_or(LockActionError::Stale)?;
    let live_exe = super::inuse::exe_name(holder.pid).unwrap_or_default();
    if !lock_check::same_process(holder.created, created, &holder.exe, &live_exe) {
        return Err(LockActionError::Stale);
    }
    if lock_check::is_protected(holder.pid, &live_exe, holder.is_self) {
        return Err(LockActionError::Protected);
    }
    Ok(())
}

fn creation_of(process: HANDLE) -> Option<u64> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetProcessTimes;
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: process is open with query access; the out pointers are valid.
    unsafe {
        GetProcessTimes(
            process,
            &raw mut created,
            &raw mut exited,
            &raw mut kernel,
            &raw mut user,
        )
    }
    .ok()?;
    Some((u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime))
}

fn wait_exit(process: HANDLE, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        // SAFETY: process is open with SYNCHRONIZE; a zero timeout only queries.
        let wait = unsafe { WaitForSingleObject(process, 50) };
        if wait == WAIT_OBJECT_0 {
            return true;
        }
        if wait != WAIT_TIMEOUT || Instant::now() >= deadline {
            return false;
        }
    }
}

fn post_close(pid: u32) {
    // PID fits in isize on every Windows Tetra ships (32-bit and 64-bit).
    let pid_param = LPARAM(isize::try_from(pid).unwrap_or(0));
    // SAFETY: EnumWindows calls the callback with each top-level window; pid is copied in LPARAM.
    let _ = unsafe { EnumWindows(Some(close_window), pid_param) };
}

unsafe extern "system" fn close_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let want = lparam.0 as u32;
    let mut pid = 0u32;
    // SAFETY: hwnd comes from EnumWindows; pid is a valid out pointer.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    // Visible windows only: closing a hidden main or message window would end a tray
    // program outright, with no chance to save.
    // SAFETY: hwnd comes from EnumWindows; IsWindowVisible only reads its state.
    if pid == want && unsafe { IsWindowVisible(hwnd) }.as_bool() {
        // SAFETY: posting WM_CLOSE asks the window to close; it does not wait.
        let _ = unsafe {
            PostMessageW(
                Some(hwnd),
                WM_CLOSE,
                windows::Win32::Foundation::WPARAM::default(),
                LPARAM::default(),
            )
        };
    }
    BOOL(1)
}

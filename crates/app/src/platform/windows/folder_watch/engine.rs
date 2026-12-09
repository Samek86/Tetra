//! One background thread per watched folder. `ReadDirectoryChangesW` reports names;
//! the burst logic turns a run of them into a single note for the UI thread.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::sync::Arc;
use std::time::Instant;

use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING, ERROR_NOTIFY_ENUM_DIR, ERROR_OPERATION_ABORTED,
    ERROR_PATH_NOT_FOUND, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED,
    FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE, FILE_NOTIFY_CHANGE_DIR_NAME,
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetFileAttributesW,
    INVALID_FILE_ATTRIBUTES, OPEN_EXISTING, ReadDirectoryChangesW,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{
    CreateEventW, INFINITE, ResetEvent, WaitForMultipleObjects,
};
use windows::core::PCWSTR;

use crate::watch::live::Shared;
use crate::watch::model::{
    Burst, ChangeKind, Follow, Probe, Status, filter_file, join_under, leaf_name, parent_of,
    parse_named,
};
use arke_core::wide;

const BUF: usize = 16 * 1024;
/// Names, directories, writes and sizes. Attributes and security are left out: they are not a
/// change the notice reports.
const FILTER: FILE_NOTIFY_CHANGE = FILE_NOTIFY_CHANGE(
    FILE_NOTIFY_CHANGE_FILE_NAME.0
        | FILE_NOTIFY_CHANGE_DIR_NAME.0
        | FILE_NOTIFY_CHANGE_LAST_WRITE.0
        | FILE_NOTIFY_CHANGE_SIZE.0,
);

#[repr(align(16))]
struct Aligned([u8; BUF]);

pub(super) fn classify(path: &str) -> Probe {
    let attr = attributes(path);
    if attr == INVALID_FILE_ATTRIBUTES {
        if path.starts_with(r"\\") {
            return Probe::Unknown;
        }
        let err = last_error();
        if err == ERROR_FILE_NOT_FOUND.0 || err == ERROR_PATH_NOT_FOUND.0 {
            return Probe::Missing;
        }
        return Probe::Unknown;
    }
    if attr & FILE_ATTRIBUTE_DIRECTORY.0 == FILE_ATTRIBUTE_DIRECTORY.0 {
        Probe::Dir
    } else {
        Probe::File
    }
}

/// `Some` when this folder should not be watched (`Missing` or `Failed`).
fn directory_status(path: &str) -> Option<Status> {
    let attr = attributes(path);
    if attr == INVALID_FILE_ATTRIBUTES {
        // A share can sit in the redirector for a long time. Leave that to the watch thread.
        if path.starts_with(r"\\") {
            return None;
        }
        let err = last_error();
        if err == ERROR_FILE_NOT_FOUND.0 || err == ERROR_PATH_NOT_FOUND.0 {
            return Some(Status::Missing);
        }
        return None;
    }
    if attr & FILE_ATTRIBUTE_DIRECTORY.0 == FILE_ATTRIBUTE_DIRECTORY.0 {
        None
    } else {
        Some(Status::Failed)
    }
}

fn attributes(path: &str) -> u32 {
    let name = wide(path);
    // SAFETY: `name` is NUL-terminated and outlives the call.
    // `GetFileAttributesW` returns the attribute bits as `u32`, and `INVALID_FILE_ATTRIBUTES`
    // is that same `u32`.
    unsafe { GetFileAttributesW(PCWSTR(name.as_ptr())) }
}

fn last_error() -> u32 {
    use windows::Win32::Foundation::GetLastError;
    // SAFETY: reads the calling thread's last error, set by the call just above.
    unsafe { GetLastError() }.0
}

struct Hold {
    burst: Burst,
    name: String,
    follow: Follow,
}

/// Classifies `path`, then watches until `stop` is signaled. `Some` is the status to store when
/// the thread ends for a reason other than a stop.
pub(super) fn run(
    shared: &Arc<Shared>,
    id: u64,
    generation: u64,
    path: &str,
    subfolders: bool,
    file: bool,
    stop: HANDLE,
) -> Option<Status> {
    if !shared.gen_live(id, generation) {
        return None;
    }
    let (watch_path, only, preset_missing) = if file {
        let parent = parent_of(path);
        let name = leaf_name(path);
        match classify(path) {
            Probe::Dir => return Some(Status::Failed),
            Probe::Missing => {
                if classify(&parent) == Probe::Missing {
                    return Some(Status::Missing);
                }
                (parent, Some(name), true)
            }
            Probe::File | Probe::Unknown => (parent, Some(name), false),
        }
    } else if let Some(status) = directory_status(path) {
        return Some(status);
    } else {
        (path.to_owned(), None, false)
    };
    let status = if preset_missing {
        Status::Missing
    } else {
        Status::Watching
    };
    shared.set_status(id, generation, status);
    shared.wake();
    watch_loop(
        shared,
        id,
        generation,
        &watch_path,
        subfolders && only.is_none(),
        only,
        stop,
    )
}

struct Opened {
    dir: HANDLE,
    io: HANDLE,
    buf: Box<Aligned>,
    overlapped: OVERLAPPED,
}

fn open_dir(path: &str, subfolders: bool) -> Result<Opened, Status> {
    let name = wide(path);
    // SAFETY: `name` is NUL-terminated and outlives the call. The caller closes the handle.
    let dir = match unsafe {
        CreateFileW(
            PCWSTR(name.as_ptr()),
            FILE_LIST_DIRECTORY.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
            None,
        )
    } {
        Ok(handle) => handle,
        Err(err) => {
            let missing = err.code() == ERROR_FILE_NOT_FOUND.to_hresult()
                || err.code() == ERROR_PATH_NOT_FOUND.to_hresult();
            return Err(if missing {
                Status::Missing
            } else {
                Status::Failed
            });
        }
    };
    // SAFETY: no name, so no string pointer. The caller closes the handle.
    let io = match unsafe { CreateEventW(None, true, false, None) } {
        Ok(handle) => handle,
        Err(_) => {
            close_handle(dir);
            return Err(Status::Failed);
        }
    };
    let mut buf = Box::new(Aligned([0u8; BUF]));
    let mut overlapped = OVERLAPPED {
        hEvent: io,
        ..OVERLAPPED::default()
    };
    if issue(dir, &mut buf, subfolders, &mut overlapped).is_err() {
        close_handle(io);
        close_handle(dir);
        return Err(Status::Failed);
    }
    Ok(Opened {
        dir,
        io,
        buf,
        overlapped,
    })
}

fn watch_loop(
    shared: &Arc<Shared>,
    id: u64,
    generation: u64,
    path: &str,
    subfolders: bool,
    mut only: Option<String>,
    stop: HANDLE,
) -> Option<Status> {
    let mut opened = match open_dir(path, subfolders) {
        Ok(opened) => opened,
        Err(status) => return Some(status),
    };
    let base = Instant::now();
    let mut hold: Option<Hold> = None;
    let mut failed: Option<Status> = None;
    loop {
        if signaled(stop) || !shared.gen_live(id, generation) {
            break;
        }
        let now = mono(base);
        if hold.as_ref().is_some_and(|held| held.burst.due(now)) {
            settle(&mut live(
                shared, id, generation, path, &mut only, &mut hold,
            ));
        }
        let wait = hold
            .as_ref()
            .and_then(|held| held.burst.wait_ms(mono(base)))
            .map_or(INFINITE, |ms| u32::try_from(ms).unwrap_or(u32::MAX));
        // SAFETY: both handles are open until this function closes them.
        let woke = unsafe { WaitForMultipleObjects(&[stop, opened.io], false, wait) };
        if woke.0 == WAIT_OBJECT_0.0 {
            break;
        }
        if woke.0 == WAIT_TIMEOUT.0 {
            continue;
        }
        if woke.0 != WAIT_OBJECT_0.0.wrapping_add(1) {
            failed = Some(Status::Failed);
            break;
        }
        match on_io(
            &mut live(shared, id, generation, path, &mut only, &mut hold),
            opened.dir,
            opened.io,
            &mut opened.buf,
            &opened.overlapped,
            base,
        ) {
            Io::Again => {}
            Io::Cancelled => break,
            Io::Failed => {
                failed = Some(Status::Failed);
                break;
            }
        }
        opened.overlapped = OVERLAPPED {
            hEvent: opened.io,
            ..OVERLAPPED::default()
        };
        if issue(
            opened.dir,
            &mut opened.buf,
            subfolders,
            &mut opened.overlapped,
        )
        .is_err()
        {
            failed = Some(Status::Failed);
            break;
        }
    }
    if hold.is_some() && shared.gen_live(id, generation) {
        settle(&mut live(
            shared, id, generation, path, &mut only, &mut hold,
        ));
    }
    finish(opened);
    failed
}

fn live<'a>(
    shared: &'a Arc<Shared>,
    id: u64,
    generation: u64,
    path: &'a str,
    only: &'a mut Option<String>,
    hold: &'a mut Option<Hold>,
) -> Live<'a> {
    Live {
        shared,
        id,
        generation,
        path,
        only,
        hold,
    }
}

fn finish(opened: Opened) {
    // SAFETY: `dir` is the directory this function opened; `overlapped` is that call's.
    let _ = unsafe { CancelIoEx(opened.dir, Some(&raw const opened.overlapped)) };
    let mut transferred = 0u32;
    // SAFETY: as above. `true` waits out the cancel.
    let _ = unsafe {
        GetOverlappedResult(
            opened.dir,
            &raw const opened.overlapped,
            &raw mut transferred,
            true,
        )
    };
    close_handle(opened.io);
    close_handle(opened.dir);
}

enum Io {
    Again,
    Cancelled,
    Failed,
}

/// The row a burst is written to, borrowed for one pass of the watch loop.
struct Live<'a> {
    shared: &'a Arc<Shared>,
    id: u64,
    generation: u64,
    path: &'a str,
    only: &'a mut Option<String>,
    hold: &'a mut Option<Hold>,
}

fn on_io(
    live: &mut Live<'_>,
    dir: HANDLE,
    io: HANDLE,
    buf: &mut Aligned,
    overlapped: &OVERLAPPED,
    base: Instant,
) -> Io {
    let mut transferred = 0u32;
    // SAFETY: `dir` and `overlapped` belong to this watch.
    let read =
        unsafe { GetOverlappedResult(dir, &raw const *overlapped, &raw mut transferred, false) };
    // SAFETY: `io` is the event this watch created.
    let _ = unsafe { ResetEvent(io) };
    let now = mono(base);
    match read {
        Ok(()) => {
            apply_named(live, now, &parse_named(&buf.0, transferred as usize));
            Io::Again
        }
        Err(err) if err.code() == ERROR_NOTIFY_ENUM_DIR.to_hresult() => {
            apply_overflow(live, now);
            Io::Again
        }
        Err(err) if err.code() == ERROR_OPERATION_ABORTED.to_hresult() => Io::Cancelled,
        Err(_) => Io::Failed,
    }
}

fn apply_named(live: &mut Live<'_>, now: u64, named: &[crate::watch::model::NamedChange]) {
    if let Some(want) = live.only.clone() {
        for hit in filter_file(&want, named) {
            let (display, follow) = if hit.gone {
                (want.clone(), Follow::Missing)
            } else if let Some(to) = hit.renamed_to.clone() {
                (to.clone(), Follow::Renamed(join_under(live.path, &to)))
            } else {
                (want.clone(), Follow::Watching)
            };
            push_hold(live, now, hit.kind, display, follow);
        }
    } else {
        for ev in named {
            let label = ev
                .to
                .as_deref()
                .map_or_else(|| leaf_name(&ev.name), leaf_name);
            push_hold(live, now, ev.kind, label, Follow::Watching);
        }
    }
}

fn apply_overflow(live: &mut Live<'_>, now: u64) {
    if let Some(want) = live.only.clone() {
        let gone = file_gone(&join_under(live.path, &want));
        let kind = if gone {
            ChangeKind::Removed
        } else {
            ChangeKind::Modified
        };
        let follow = if gone {
            Follow::Missing
        } else {
            Follow::Watching
        };
        push_hold(live, now, kind, want, follow);
    } else {
        push_hold(
            live,
            now,
            ChangeKind::Modified,
            String::new(),
            Follow::Watching,
        );
    }
}

fn push_hold(live: &mut Live<'_>, now: u64, kind: ChangeKind, name: String, follow: Follow) {
    if live.hold.as_ref().is_some_and(|held| held.burst.due(now)) {
        settle(live);
    }
    if let Some(held) = live.hold.as_mut() {
        held.burst.push(now, kind);
        if !name.is_empty() {
            held.name = name;
        }
        held.follow = follow;
    } else {
        *live.hold = Some(Hold {
            burst: Burst::start(now, kind),
            name,
            follow,
        });
    }
}

fn settle(live: &mut Live<'_>) {
    let Some(done) = live.hold.take() else {
        return;
    };
    if let Some(leaf) = live.shared.emit_burst(
        live.id,
        live.generation,
        done.burst,
        &done.name,
        done.follow,
    ) {
        *live.only = Some(leaf);
    }
}

fn file_gone(path: &str) -> bool {
    if path.starts_with(r"\\") {
        return false;
    }
    let attr = attributes(path);
    if attr == INVALID_FILE_ATTRIBUTES {
        let err = last_error();
        err == ERROR_FILE_NOT_FOUND.0 || err == ERROR_PATH_NOT_FOUND.0
    } else {
        attr & FILE_ATTRIBUTE_DIRECTORY.0 == FILE_ATTRIBUTE_DIRECTORY.0
    }
}

fn issue(
    dir: HANDLE,
    buf: &mut Aligned,
    subfolders: bool,
    overlapped: &mut OVERLAPPED,
) -> windows::core::Result<()> {
    let buffer = buf.0.as_mut_ptr().cast();
    let pending: *mut OVERLAPPED = &raw mut *overlapped;
    // SAFETY: `dir` is open, `buf` and `overlapped` outlive the call, and the event is in
    // `overlapped`.
    match unsafe {
        ReadDirectoryChangesW(
            dir,
            buffer,
            BUF as u32,
            subfolders,
            FILTER,
            None,
            Some(pending),
            None,
        )
    } {
        Ok(()) => Ok(()),
        Err(err) if err.code() == ERROR_IO_PENDING.to_hresult() => Ok(()),
        Err(err) => Err(err),
    }
}

fn signaled(stop: HANDLE) -> bool {
    // SAFETY: `stop` stays open until the joiner closes it, after this thread has returned.
    let woke = unsafe { WaitForMultipleObjects(&[stop], false, 0) };
    woke.0 == WAIT_OBJECT_0.0
}

fn mono(base: Instant) -> u64 {
    u64::try_from(base.elapsed().as_millis()).unwrap_or(u64::MAX)
}

fn close_handle(handle: HANDLE) {
    use windows::Win32::Foundation::CloseHandle;
    // SAFETY: this function owns `handle` and closes it once.
    let _ = unsafe { CloseHandle(handle) };
}

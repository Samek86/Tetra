//! Windows folder and file watches: `ReadDirectoryChangesW`, and the balloon that reports a change.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

mod balloon;
mod engine;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::{Duration, UNIX_EPOCH};

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};

use crate::platform::types::PickRequest;
use crate::platform::types::WindowRef;
use crate::watch::live::{Shared, Toast};
use crate::watch::model::Probe;

/// The thread watching one row, and the event that asks it to stop.
pub(crate) struct WatchThread {
    stop: isize,
    ready: Arc<std::sync::atomic::AtomicBool>,
    done: Arc<std::sync::atomic::AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl WatchThread {
    /// The slot exists. The thread may leave its wait and classify the path.
    pub(crate) fn mark_ready(&self) {
        self.ready.store(true, Ordering::SeqCst);
    }

    pub(crate) fn finished(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }

    /// Signals the thread and joins it off the caller, so a stuck share does not freeze the UI.
    pub(crate) fn halt(mut self) {
        self.ready.store(true, Ordering::SeqCst);
        let stop = self.stop;
        // SAFETY: `stop` is the event this thread created, still open.
        let _ = unsafe { SetEvent(handle(stop)) };
        let join = self.join.take();
        crate::platform::spawn_thread("watch-join", move || {
            if let Some(join) = join {
                let _ = join.join();
            }
            // SAFETY: the watch thread has returned, so nothing else uses this event.
            let _ = unsafe { CloseHandle(handle(stop)) };
        });
    }
}

fn handle(bits: isize) -> HANDLE {
    HANDLE(bits as *mut core::ffi::c_void)
}

/// What `path` is. Called off the UI thread.
pub(crate) fn classify(path: &str) -> Probe {
    engine::classify(path)
}

/// Starts a watch for one row. `None` when the stop event could not be created.
pub(crate) fn start(
    shared: Arc<Shared>,
    id: u64,
    generation: u64,
    path: String,
    subfolders: bool,
    file: bool,
) -> Option<WatchThread> {
    // SAFETY: no name, so no string pointer. The joiner closes the handle.
    let stop = unsafe { CreateEventW(None, true, false, None) }.ok()?;
    // `HANDLE` is `*mut c_void`, which is not `Send`. The thread and the joiner share the
    // integer value and rebuild the handle where they use it.
    let stop_bits = stop.0 as isize;
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ready_thread = Arc::clone(&ready);
    let done_thread = Arc::clone(&done);
    let join = match std::thread::Builder::new()
        .name("tetra-watch".into())
        .spawn(move || {
            while !ready_thread.load(Ordering::SeqCst) {
                std::thread::yield_now();
            }
            if shared.gen_live(id, generation)
                && let Some(status) = engine::run(
                    &shared,
                    id,
                    generation,
                    &path,
                    subfolders,
                    file,
                    handle(stop_bits),
                )
            {
                shared.set_status(id, generation, status);
            }
            done_thread.store(true, Ordering::SeqCst);
            shared.wake();
        }) {
        Ok(join) => join,
        Err(err) => {
            log::error!("folder watch: {err}");
            // SAFETY: the thread never started, so this is the only close.
            let _ = unsafe { CloseHandle(handle(stop_bits)) };
            return None;
        }
    };
    Some(WatchThread {
        stop: stop_bits,
        ready,
        done,
        join: Some(join),
    })
}

/// The balloon. A failure queues the small window on `shared`.
pub(crate) fn notify(shared: &Arc<Shared>, path: &str, title: &str, body: &str, detail: &str) {
    let generation = shared.next_balloon();
    let current = shared.balloon_gen();
    let shared = Arc::clone(shared);
    let path = path.to_owned();
    let title = title.to_owned();
    let body = body.to_owned();
    let detail = detail.to_owned();
    let balloon = if detail.is_empty() {
        body.clone()
    } else {
        format!("{body}\n{detail}")
    };
    if let Err(err) = std::thread::Builder::new()
        .name("tetra-watch-balloon".into())
        .spawn(move || {
            let ok = balloon::try_show(
                generation,
                Arc::clone(&current),
                &title,
                &balloon,
                &path,
                &shared,
            );
            if ok || current.load(Ordering::SeqCst) != generation {
                return;
            }
            shared.set_toast(Toast {
                title,
                body,
                detail,
                path,
            });
        })
    {
        log::error!("folder watch: {err}");
    }
}

/// A date and time in the local time zone, in the UI language's date order.
pub(crate) fn format_local(ms: i64) -> String {
    let Ok(ms) = u64::try_from(ms) else {
        return String::new();
    };
    let Some(time) = UNIX_EPOCH.checked_add(Duration::from_millis(ms)) else {
        return String::new();
    };
    super::format_local_time(time, false).unwrap_or_default()
}

/// The system folder or file dialog. Blocks until it closes; a background thread.
pub(crate) fn pick(
    request: &PickRequest,
    owner: Option<WindowRef>,
) -> Result<Vec<std::path::PathBuf>, String> {
    super::picker::pick_many(request, owner)
        .map_err(|err| crate::shell::ShellError::from(err).to_string())
}

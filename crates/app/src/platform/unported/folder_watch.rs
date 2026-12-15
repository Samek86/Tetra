//! Stand-in for the folder watch. Nothing is watched; rows stay listed so the window can be tried.

use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use crate::platform::types::PickRequest;
use crate::platform::types::WindowRef;
use crate::watch::live::Shared;
use crate::watch::model::Probe;

/// No thread. `finished` stays false so a row is not marked failed for lack of a watch.
pub(crate) struct WatchThread;

impl WatchThread {
    pub(crate) const fn mark_ready(&self) {
        let _ = self;
    }

    pub(crate) const fn finished(&self) -> bool {
        let _ = self;
        false
    }

    pub(crate) const fn halt(self) {
        let _ = self;
    }
}

pub(crate) fn classify(path: &str) -> Probe {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => Probe::Dir,
        Ok(_) => Probe::File,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Probe::Missing,
        Err(_) => Probe::Unknown,
    }
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "the Windows watch returns None when the stop event cannot be created"
)]
pub(crate) fn start(
    shared: Arc<Shared>,
    id: u64,
    generation: u64,
    path: String,
    subfolders: bool,
    file: bool,
) -> Option<WatchThread> {
    let _ = (shared, id, generation, path, subfolders, file);
    Some(WatchThread)
}

pub(crate) fn notify(shared: &Arc<Shared>, path: &str, title: &str, body: &str, detail: &str) {
    let _ = (shared, path, title, body, detail);
}

/// A date and time in UTC, in the UI language's date order. The Windows build uses the
/// local time zone.
pub(crate) fn format_local(ms: i64) -> String {
    let Ok(ms) = u64::try_from(ms) else {
        return String::new();
    };
    let Some(time) = UNIX_EPOCH.checked_add(Duration::from_millis(ms)) else {
        return String::new();
    };
    let secs =
        i64::try_from(time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())).unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (year, month, day) = arke_core::time::civil_from_days(days);
    crate::shell::format_date_time(
        i32::try_from(year).unwrap_or(0),
        u32::try_from(month).unwrap_or(0),
        u32::try_from(day).unwrap_or(0),
        u32::try_from(tod / 3600).unwrap_or(0),
        u32::try_from((tod % 3600) / 60).unwrap_or(0),
    )
}

pub(crate) fn pick(
    request: &PickRequest,
    owner: Option<WindowRef>,
) -> Result<Vec<std::path::PathBuf>, String> {
    let _ = (request, owner);
    Err("unsupported".to_owned())
}

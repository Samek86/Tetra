//! Compressing and extracting: the archive jobs of a tab, run one after another in the
//! background, with their progress in the operation center. Into a folder only administrators
//! may change: `archive/admin.rs`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use arke_core::archive::{self, ExtractProgress, ExtractSummary, archive_kind, folder_name_for};
use arke_core::archive_path::{ArchivePath, in_archive};
use gpui::Context;
use parking_lot::Mutex;
use rust_i18n::t;

use crate::explorer::compress_dialog::CompressOptionsUi;
use crate::explorer::extract_undo::ExtractUndo;
use crate::explorer::{AppEvent, Explorer, ExplorerEvent, spawn_thread};
use crate::shell::OpProgress;

mod admin;
mod run;
use admin::Admin;
pub(crate) use admin::{Pack, Placed};
use run::{CompressRun, ExtractRun, On};

pub(crate) struct ExtractJob {
    pub(crate) name: String,
    /// What it does: run again as administrator, or with the archive's password.
    pack: Pack,
    /// It runs as administrator already ([`admin`]).
    as_admin: bool,
    /// Compressing rather than extracting; changes the banner text.
    pub(crate) compress: bool,
    /// Progress center job. Cancelling sets its `cancel`; the progress center and banner share one
    /// cancel button.
    pub(crate) job: u64,
    pub(crate) ops: Arc<crate::shell::OpProgress>,
    pub(crate) progress: ExtractProgress,
    /// The folder it makes its new folder or zip in, and that name (lowercase): taken for the jobs
    /// queued after it, before it exists.
    claim: Option<(PathBuf, String)>,
}

/// What is compressed, where to, and how (the Compress dialog's choices, carried to the
/// job's thread and kept for a run again as administrator).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Compression {
    sources: Vec<PathBuf>,
    /// The folder the archive goes into.
    parent: PathBuf,
    /// The archive's name without its extension, before it is made unique.
    stem: String,
    /// Format, level and password, as the dialog asked (`compress_dialog.rs`).
    options: CompressOptionsUi,
}

/// What is extracted, and where to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Extraction {
    pub(crate) archive: PathBuf,
    /// Into `parent` itself, not a new folder in it.
    pub(crate) here: bool,
    pub(crate) parent: PathBuf,
}

/// A job of the operation center that runs again, with its fresh progress.
type Again = Option<(u64, Arc<OpProgress>)>;

fn file_name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// The file's name says it is an archive Arke extracts.
pub(super) fn is_archive(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| archive_kind(&name.to_string_lossy()).is_some())
}

/// A tab's extractions and compressions and its place in the process's archive queue.
pub(crate) struct Archives {
    /// This tab's extractions and compressions, in line (#407): the first runs, the others wait
    /// for it.
    pub(crate) jobs: Vec<ExtractJob>,
    /// This tab's place in the archive queue (`op_queue::enter_archive`), unique in the process.
    pub(crate) line: u64,
}

impl Archives {
    pub(in crate::explorer) fn new() -> Self {
        Self {
            jobs: Vec::new(),
            line: next_archive_line(),
        }
    }
}

/// A new tab's key in the archive queue: unique in the process (entity ids start over in every
/// test app, and those share the queue).
fn next_archive_line() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The progress callback an archive job's thread passes to `arke_core::archive`.
type ArchiveProgress<'a> = dyn Fn(ExtractProgress) + Sync + 'a;

/// How many threads to extract `archive` into `folder` with: several only when both are on
/// solid-state drives, where writing many small files at once is faster; one on a hard disk, a
/// network share, or when that can't be told. Background thread.
fn archive_workers(shell: &dyn crate::shell::Shell, archive: &Path, folder: &Path) -> usize {
    if shell.solid_state(archive) && shell.solid_state(folder) {
        std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
    } else {
        1
    }
}

/// What an archive job's progress box shows, taken from its operation-center job in one
/// place so the toast and the card say the same: how far it got, whether it is paused
/// (and may be paused or resumed), and the status and pace lines (percent or items done;
/// time left and speed under it).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArchiveProgressState {
    /// How far it got, 0-1; `None` until a total is known.
    pub(crate) fraction: Option<f32>,
    /// Paused now: the bar greys and Resume is offered instead of Pause.
    pub(crate) paused: bool,
    /// Pause (or Resume) is offered: it runs, past its turn in the line, not stopping.
    pub(crate) can_pause: bool,
    /// What is done, or the state ("42%", "Paused · 42%", "Queued").
    pub(crate) status: String,
    /// Time left and speed, as far as they are known.
    pub(crate) pace: Option<String>,
}

impl ArchiveProgressState {
    /// The state of the operation-center job `job`, which is this archive job's.
    pub(crate) fn of(job: &crate::op_center::Job) -> Self {
        let (status, pace) = job.toast_lines();
        Self {
            fraction: job.fraction(),
            paused: job.paused(),
            can_pause: job.can_pause(),
            status,
            pace,
        }
    }
}

/// Writes background compress/extract progress (items, bytes) into the progress center entry.
/// The byte counters too, so its speed is a byte rate and not only items per second (one
/// large file would show no speed at all).
fn report(ops: &crate::shell::OpProgress, p: ExtractProgress) {
    ops.done.store(p.files, Ordering::Relaxed);
    ops.work_in_bytes.store(true, Ordering::Relaxed);
    ops.work_done.store(p.done, Ordering::Relaxed);
    ops.work_total.store(p.total, Ordering::Relaxed);
    ops.bytes.store(p.done, Ordering::Relaxed);
    ops.bytes_total.store(p.total, Ordering::Relaxed);
}

/// The archive may well be fine, but Tetra's reader for it can't get it out: compressed or
/// encrypted in a way it doesn't know, or decoded wrongly.
const fn can_not_read(e: &archive::ArchiveError) -> bool {
    matches!(
        e,
        archive::ArchiveError::UnsupportedMethod { .. }
            | archive::ArchiveError::Unreadable { .. }
            | archive::ArchiveError::Locked { .. }
            | archive::ArchiveError::SystemUnsupported { .. }
            | archive::ArchiveError::SystemReaderMissing { .. }
    )
}

/// On Windows 10, a format only Windows 11 reads (RAR, 7z, tar.xz...): said as it is, rather than
/// "may be damaged" (#858). The Open button next to it hands the file to the program Windows has
/// for it.
fn windows10_format(e: &archive::ArchiveError, windows_11: bool) -> Option<String> {
    match e {
        archive::ArchiveError::SystemUnsupported { format, .. } if !windows_11 => {
            Some(t!("extract.windows10_format", format = format).into_owned())
        }
        _ => None,
    }
}

/// The extraction stopped for a password: none was given, or it was wrong.
const fn needs_password(e: &archive::ArchiveError) -> bool {
    matches!(
        e,
        archive::ArchiveError::Encrypted | archive::ArchiveError::WrongPassword
    )
}

/// Maps a compress/extract result to a progress center outcome.
fn outcome(
    result: Result<bool, &archive::ArchiveError>,
) -> Result<crate::shell::OpOutcome, &archive::ArchiveError> {
    result.map(|cancelled| {
        if cancelled {
            crate::shell::OpOutcome::Cancelled
        } else {
            crate::shell::OpOutcome::Done
        }
    })
}

/// `folder` with a number after it when something in `parent` is called so already. Reads the
/// disk: background threads only.
fn free_folder(parent: &Path, folder: &str) -> String {
    let taken: std::collections::HashSet<String> = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_lowercase())
        .collect();
    arke_core::path::unique_name(folder, |name| taken.contains(name))
}

impl Explorer {
    /// The archive the pane is in, to extract it whole. `None` outside of one, in a search, and in
    /// an archive in another, which is no file to extract.
    pub(in crate::explorer) fn archive_to_extract(&self) -> Option<PathBuf> {
        if self.search.mode {
            return None;
        }
        let place = ArchivePath::from_path(self.current_path()?)?;
        (!place.is_nested()).then(|| place.file().to_path_buf())
    }

    /// "Extract" in an archive: all of it into a new folder beside the archive.
    pub(in crate::explorer) fn extract_all(&mut self, cx: &mut Context<Self>) {
        if let Some(archive) = self.archive_to_extract() {
            self.extract_archive(archive, false, None, None, cx);
        }
    }

    /// Extracts `archive_path` into a new folder next to it, or `here`; `password` for a
    /// protected zip or 7z (#346), asked for after a first try without one. Waits for this tab's
    /// extraction or compression running now, if any (#407). In the archive itself, the new folder
    /// goes beside the archive, in a folder that isn't the one listed.
    pub(crate) fn extract_archive(
        &mut self,
        archive_path: PathBuf,
        here: bool,
        // Where it extracts into, fixed when a password was asked for; `None` reads the
        // folder shown now.
        fixed_parent: Option<PathBuf>,
        password: Option<String>,
        cx: &mut Context<Self>,
    ) {
        // Read from the disk by its path: not one in another archive yet.
        if in_archive(&archive_path) {
            self.error = Some(arke_core::archive_fs::not_available());
            cx.notify();
            return;
        }
        let Some(folder) = self.targets_dir() else {
            return;
        };
        let beside = archive_path.parent().filter(|_| in_archive(folder));
        let parent = fixed_parent.unwrap_or_else(|| beside.unwrap_or(folder).to_path_buf());
        let work = Extraction {
            archive: archive_path,
            here,
            parent,
        };
        self.run_extraction(work, password, None, cx);
    }

    /// [`Self::extract_archive`]; `again` when it is that job run again as administrator.
    pub(super) fn run_extraction(
        &mut self,
        work: Extraction,
        password: Option<String>,
        again: Again,
        cx: &mut Context<Self>,
    ) {
        let name = file_name_of(&work.archive);
        let Some(kind) = archive_kind(&name) else {
            return;
        };
        let pack = Pack::Extract(work.clone());
        let Extraction {
            archive: archive_path,
            here,
            parent,
        } = work;
        let listed = self.model.as_ref().is_some_and(|m| m.path == parent);
        // Extracting into a new folder picks a unique name, among the items listed and the
        // folders the jobs before it will make. On a collision existing files still aren't
        // overwritten.
        let folder = (!here).then(|| {
            let taken = self.taken_names(&parent);
            arke_core::path::unique_name(&folder_name_for(&name), |n| taken.contains(n))
        });
        let as_admin = again.is_some();
        let (job, ops) = again.unwrap_or_else(|| {
            crate::op_center::OpCenter::begin(cx, "op.extract", Some((name.clone(), 1)))
        });
        let admin = as_admin.then(|| Admin {
            env: self.job_env(false, cx),
            job,
        });
        let claim = folder.as_ref().map(|f| (parent.clone(), f.to_lowercase()));
        // Names taken in the folder itself are asked about (#1818).
        let into_here = (here && !as_admin).then(|| self.job_env(false, cx));
        self.queue_archive_job(
            ExtractJob {
                name,
                pack,
                as_admin,
                compress: false,
                job,
                ops,
                progress: ExtractProgress::default(),
                claim,
            },
            "extract",
            move |on| {
                // The names in a folder that isn't on screen are only known now.
                let folder = folder.map(|f| if listed { f } else { free_folder(&parent, &f) });
                let run = ExtractRun {
                    job,
                    archive: archive_path,
                    kind,
                    password,
                    parent,
                    folder,
                    admin,
                    here: into_here,
                };
                run.run(on)
            },
            cx,
        );
    }

    /// Compresses `targets` into `parent` as `stem` with the dialog's `options` (the name
    /// made unique there). Runs in the background with pausable, cancellable progress in
    /// the banner, after this tab's extraction or compression running now, if any (#407).
    /// Items in an archive are unpacked first, and their archive goes into the folder the
    /// archive is in (the dialog fixed `parent` so).
    pub(in crate::explorer) fn compress_with(
        &mut self,
        targets: &[(PathBuf, bool)],
        parent: PathBuf,
        stem: String,
        options: CompressOptionsUi,
        cx: &mut Context<Self>,
    ) {
        if targets.is_empty() {
            return;
        }
        let work = Compression {
            sources: targets.iter().map(|(p, _)| p.clone()).collect(),
            stem,
            parent,
            options: options.sanitized(),
        };
        self.run_compression(work, None, cx);
    }

    /// [`Self::compress_with`]; `again` when it is that job run again as administrator.
    pub(super) fn run_compression(
        &mut self,
        work: Compression,
        again: Again,
        cx: &mut Context<Self>,
    ) {
        let as_admin = again.is_some();
        let (job, ops) = again.unwrap_or_else(|| {
            let first = work.sources.first().map(|p| file_name_of(p));
            let subject = first.map(|first| (first, work.sources.len()));
            crate::op_center::OpCenter::begin(cx, "op.compress", subject)
        });
        let pack = Pack::Compress(work.clone());
        let Compression {
            sources,
            parent,
            stem,
            options,
        } = work;
        let extension = options.format.extension();
        let split = options.split_size_bytes.is_some();
        let listed = self.model.as_ref().is_some_and(|m| m.path == parent);
        let taken = self.taken_names(&parent);
        // A split archive's volumes are `name.001`, `name.002`...: no volume of
        // that name may be there already, or the set would join an old volume (or
        // fail on it) instead of taking the next number.
        let free = move |taken: &std::collections::HashSet<String>, n: &str| {
            !taken.contains(n)
                && (!split
                    || !taken.iter().any(|there| {
                        there.strip_prefix(n).is_some_and(|rest| {
                            rest.len() > 1
                                && rest.starts_with('.')
                                && rest[1..].bytes().all(|b| b.is_ascii_digit())
                        })
                    }))
        };
        let name = arke_core::path::unique_file_name(&stem, extension, |n| !free(&taken, n));
        let admin = as_admin.then(|| Admin {
            env: self.job_env(false, cx),
            job,
        });
        let claim = Some((parent.clone(), name.to_lowercase()));
        self.queue_archive_job(
            ExtractJob {
                name: name.clone(),
                pack,
                as_admin,
                compress: true,
                job,
                ops,
                progress: ExtractProgress::default(),
                claim,
            },
            "compress",
            move |on| {
                let name = if listed {
                    name
                } else {
                    // The names in a folder that isn't on screen are only known now.
                    let there = crate::remote_shell::local_names(&parent);
                    arke_core::path::unique_file_name(&stem, extension, |n| {
                        !free(&taken, n) || !free(&there, n)
                    })
                };
                let run = CompressRun {
                    job,
                    sources,
                    parent,
                    name,
                    options,
                    admin,
                };
                run.run(on)
            },
            cx,
        );
    }

    /// Names in `folder` (lowercase) that a new folder or zip can't take: the items listed, and
    /// what this tab's queued and running jobs will make there before it shows up.
    fn taken_names(&self, folder: &Path) -> std::collections::HashSet<String> {
        let listed = self
            .model
            .as_ref()
            .filter(|model| model.path == folder)
            .into_iter()
            .flat_map(|model| model.entries.iter().map(|e| e.name.to_lowercase()));
        let claimed = self
            .archives
            .jobs
            .iter()
            .filter_map(|job| job.claim.as_ref())
            .filter(|(parent, _)| parent == folder)
            .map(|(_, name)| name.clone());
        listed.chain(claimed).collect()
    }

    /// Puts `job` in this tab's line (#407) and starts its thread, which waits for the jobs before
    /// it (Cancel while waiting takes it out of the line), then runs `work` with the progress
    /// callback and sends back the event `work` returns.
    fn queue_archive_job(
        &mut self,
        job: ExtractJob,
        thread: &'static str,
        work: impl FnOnce(On<'_>) -> AppEvent + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let (id, ops) = (job.job, Arc::clone(&job.ops));
        // Behind another job: "Queued" in the progress center from the start.
        if !self.archives.jobs.is_empty() {
            ops.queued.store(true, Ordering::Relaxed);
        }
        self.archives.jobs.push(job);
        self.notice.text = None;
        let tab = self.archives.line;
        let shell = Arc::clone(&self.services.shell);
        let tx = self.events_tx.clone();
        spawn_thread(thread, move || {
            let Some(_turn) = crate::op_queue::enter_archive(tab, &ops) else {
                let _ = crate::finish_first::deliver(&tx, AppEvent::ArchiveJobDropped(id));
                return;
            };
            // Banner progress is sent at most every 100 ms to avoid flooding the UI; the progress
            // center reads counters directly.
            let last = Mutex::new(Instant::now());
            let progress_tx = tx.clone();
            let counters = Arc::clone(&ops);
            let progress = move |p: ExtractProgress| {
                report(&counters, p);
                // Reported on the threads doing the work, between entries and pieces of one: a
                // paused job waits here.
                counters.wait_if_paused();
                let mut last = last.lock();
                if last.elapsed() >= Duration::from_millis(100) {
                    *last = Instant::now();
                    drop(last);
                    let _ = progress_tx.send(AppEvent::ExtractProgress {
                        job: id,
                        progress: p,
                    });
                }
            };
            let done = work(On {
                shell: shell.as_ref(),
                progress: &progress,
                ops: &ops,
            });
            crate::finish_first::deliver(&tx, done);
        });
        cx.notify();
    }

    /// Takes the job with this progress center id out of the line.
    fn take_extract_job(&mut self, id: u64) -> Option<ExtractJob> {
        let at = self.archives.jobs.iter().position(|job| job.job == id)?;
        Some(self.archives.jobs.remove(at))
    }

    /// A job cancelled before its turn came: it did nothing, so it only leaves the line.
    pub(in crate::explorer) fn handle_archive_job_dropped(
        &mut self,
        id: u64,
        cx: &mut Context<Self>,
    ) {
        if let Some(job) = self.take_extract_job(id) {
            let verb = if job.compress {
                "op.compress"
            } else {
                "op.extract"
            };
            crate::op_center::OpCenter::finish(cx, job.job, verb, &outcome(Ok(true)));
        }
        cx.notify();
    }

    /// Whether the user said no to moving what the job `id` made as administrator: then its card
    /// asks again.
    pub(in crate::explorer) fn placing_refused(
        &mut self,
        id: u64,
        placed: &Placed,
        cx: &mut Context<Self>,
    ) -> bool {
        if *placed != Placed::Refused {
            return false;
        }
        self.take_extract_job(id);
        crate::op_center::OpCenter::admin_refused(cx, id);
        cx.notify();
        true
    }

    /// `undo`: Ctrl+Z may take the zip away again (not when it was moved as administrator).
    pub(in crate::explorer) fn handle_compress_done(
        &mut self,
        id: u64,
        result: Result<archive::CompressSummary, archive::ArchiveError>,
        name: String,
        dest: PathBuf,
        undo: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(job) = self.take_extract_job(id) {
            // The count the job ends with, not the last progress tick the writer got to.
            if let Ok(s) = &result {
                job.ops.done.store(s.files, Ordering::Relaxed);
            }
            let state = outcome(result.as_ref().map(|s| s.cancelled));
            crate::op_center::OpCenter::finish(cx, job.job, "op.compress", &state);
            if let Err(e) = &result
                && self.ask_admin_for(&job, &name, e, cx)
            {
                cx.notify();
                return;
            }
        }
        match result {
            Err(e) => {
                self.error = Some(t!("compress.failed", name = name, error = e).into_owned());
            }
            Ok(s) if s.cancelled => {
                self.notice.text = Some(t!("compress.cancelled").into_owned());
            }
            Ok(s) => {
                let mut msg = tn!(
                    "compress.done",
                    usize::try_from(s.files).unwrap_or(usize::MAX),
                    name = name.as_str()
                )
                .into_owned();
                // A clean run is in the operation center only (#266); skipped files are worth a toast.
                if !s.skipped.is_empty() {
                    // Name them, not just the count: which file was left out is the point.
                    let mut names: Vec<String> = s
                        .skipped
                        .iter()
                        .take(5)
                        .map(|path| {
                            path.file_name().map_or_else(
                                || path.display().to_string(),
                                |name| name.to_string_lossy().into_owned(),
                            )
                        })
                        .collect();
                    if s.skipped.len() > names.len() {
                        names.push("…".to_owned());
                    }
                    msg.push_str(&t!(
                        "compress.skipped",
                        count = s.skipped.len(),
                        names = names.join(", ")
                    ));
                    self.notice.text = Some(msg);
                }
                // Ctrl+Z moves the new archive to the recycle bin: every volume
                // of a split one, not just the first.
                if undo {
                    let made = if s.volumes.is_empty() {
                        vec![dest.clone()]
                    } else {
                        s.volumes.clone()
                    };
                    let undo = crate::explorer::ops::UndoHistory::push(
                        cx,
                        "op.compress",
                        crate::shell::Undo::Remove(made),
                        None,
                        true,
                    );
                    crate::op_center::OpCenter::set_undo(cx, id, undo);
                }
                if dest.parent() == self.current_path() {
                    self.selection.select_name(Arc::from(name.as_str()));
                    self.scroll_to_cursor = Some(gpui::ScrollStrategy::Nearest);
                    self.resolve_cursor();
                    // Named in the render, where focus can be checked once it is listed (#409).
                    // A split set is not renamed: renaming its first volume alone
                    // would break the set.
                    if !self.search.mode && s.volumes.is_empty() {
                        self.awaited.rename_archive(Arc::from(name.as_str()));
                    }
                }
            }
        }
        cx.notify();
    }

    pub(in crate::explorer) fn handle_extract_progress(
        &mut self,
        id: u64,
        p: ExtractProgress,
        cx: &mut Context<Self>,
    ) {
        if let Some(job) = self.archives.jobs.iter_mut().find(|job| job.job == id) {
            job.progress = p;
            cx.notify();
        }
    }

    pub(in crate::explorer) fn handle_extract_done(
        &mut self,
        id: u64,
        result: Result<ExtractSummary, archive::ArchiveError>,
        folder: Option<String>,
        undo: ExtractUndo,
        cx: &mut Context<Self>,
    ) {
        let job = self.take_extract_job(id);
        // A protected archive: ask for its password (again, if this one was wrong) instead of
        // failing. The try that stopped to ask isn't a job in the operation center.
        if let (Err(e), Some(job)) = (&result, &job)
            && needs_password(e)
            && let Pack::Extract(work) = &job.pack
        {
            crate::op_center::OpCenter::forget(cx, job.job);
            let wrong = matches!(e, archive::ArchiveError::WrongPassword);
            cx.emit(ExplorerEvent::ArchivePassword(
                crate::archive_password::PasswordAsk {
                    archive: work.archive.clone(),
                    here: work.here,
                    wrong,
                    parent: work.parent.clone(),
                    as_admin: job.as_admin,
                },
            ));
            cx.notify();
            return;
        }
        let archive = job.as_ref().and_then(|job| match &job.pack {
            Pack::Extract(work) => Some(work.archive.clone()),
            Pack::Compress(_) => None,
        });
        let name = match job {
            Some(job) => {
                // The count the job ends with, not the last progress tick the writer got to.
                if let Ok(s) = &result {
                    job.ops.done.store(s.files, Ordering::Relaxed);
                }
                let state = outcome(result.as_ref().map(|s| s.cancelled));
                crate::op_center::OpCenter::finish(cx, job.job, "op.extract", &state);
                if let Err(e) = &result
                    && self.ask_admin_for(&job, &job.name, e, cx)
                {
                    cx.notify();
                    return;
                }
                let files = job.ops.done.load(Ordering::Relaxed);
                self.record_extraction(job.job, undo, files, cx);
                job.name
            }
            None => String::new(),
        };
        match result {
            Err(e) => {
                // `supports_mica`: Windows 11, build 22000 or later.
                let error = windows10_format(&e, crate::platform::sys::supports_mica())
                    .unwrap_or_else(|| e.to_string());
                self.error = Some(t!("extract.failed", name = name, error = error).into_owned());
                // Compressed in a way Arke can't read: the app Windows has for it may (#341).
                if can_not_read(&e) {
                    self.error_action = archive.map(crate::explorer::ErrorAction::OpenDefault);
                }
            }
            Ok(s) => {
                let count = s.files as usize;
                let mut msg = if s.cancelled {
                    tn!("extract.cancelled", count).into_owned()
                } else {
                    tn!("extract.done", count).into_owned()
                };
                if s.skipped_existing > 0 {
                    msg.push_str(&tn!(
                        "extract.skipped_existing",
                        usize::try_from(s.skipped_existing).unwrap_or(usize::MAX)
                    ));
                }
                if s.skipped_unsafe > 0 {
                    msg.push_str(&tn!(
                        "extract.skipped_unsafe",
                        usize::try_from(s.skipped_unsafe).unwrap_or(usize::MAX)
                    ));
                }
                // A clean, complete run is in the operation center only (#266). In the archive,
                // where the new folder doesn't show, it is said.
                let inside = self.current_path().is_some_and(in_archive);
                if s.cancelled || s.skipped_existing > 0 || s.skipped_unsafe > 0 || inside {
                    self.notice.text = Some(msg);
                }
                if let Some(folder) = folder.filter(|_| !inside) {
                    // Selected as soon as the new folder shows up in the list.
                    self.selection.select_name(Arc::from(folder.as_str()));
                    self.scroll_to_cursor = Some(gpui::ScrollStrategy::Nearest);
                    self.resolve_cursor();
                }
            }
        }
        cx.notify();
    }

    /// Delivers a compression's end without running one, so a test decides how it ended.
    #[cfg(test)]
    pub(crate) fn compress_done_for_test(
        &mut self,
        result: Result<archive::CompressSummary, archive::ArchiveError>,
        name: &str,
        dest: PathBuf,
        cx: &mut Context<Self>,
    ) {
        // Not a job of this tab's line: only the end is delivered.
        self.handle_compress_done(0, result, name.to_owned(), dest, true, cx);
    }

    /// Cancels the job the banner shows: the first in line, the one running.
    pub(crate) fn cancel_extract(&mut self) {
        if let Some(job) = self.archives.jobs.first() {
            job.ops.request_cancel();
        }
    }
}

/// An item's name without its extension; a folder's name is whole.
fn stem_of(path: &std::path::Path, is_dir: bool) -> Option<&std::ffi::OsStr> {
    if is_dir {
        path.file_name()
    } else {
        path.file_stem().or_else(|| path.file_name())
    }
}

fn zip_stem_for(path: &std::path::Path, is_dir: bool) -> String {
    stem_of(path, is_dir).map_or_else(|| "archive".into(), |s| s.to_string_lossy().into_owned())
}

/// Whether all of `targets` have one name but for their extensions (`trip.jpg` and `trip.raw`).
fn share_a_stem(targets: &[(PathBuf, bool)]) -> bool {
    let mut stems = targets.iter().map(|(path, is_dir)| stem_of(path, *is_dir));
    let Some(Some(first)) = stems.next() else {
        return false;
    };
    stems.all(|stem| stem.is_some_and(|stem| stem.eq_ignore_ascii_case(first)))
}

/// The archive name for several items that all sit directly in `dir`: the folder's name, as
/// WinRAR, 7-Zip and Bandizip do (#409). `None` for one item, for items of one name with
/// different extensions, for items from other folders (a nested tree view), and for a folder
/// without a name (a drive or share root); the first item's name is used then.
fn zip_stem_for_selection(dir: &std::path::Path, targets: &[(PathBuf, bool)]) -> Option<String> {
    if share_a_stem(targets) || targets.iter().any(|(p, _)| p.parent() != Some(dir)) {
        return None;
    }
    let name = match arke_core::archive_path::ArchivePath::from_path(dir) {
        // The top of an archive: named as the folder it would be extracted to.
        Some(place) if place.is_root() => folder_name_for(&place.name()),
        _ => dir.file_name()?.to_string_lossy().into_owned(),
    };
    (!name.trim().is_empty()).then_some(name)
}

/// The archive name (without `.zip`) for `targets` compressed in `dir`: what the menu label says
/// and what the Compress dialog starts from. `targets` is not empty.
pub(crate) fn zip_stem_for_targets(
    dir: Option<&std::path::Path>,
    targets: &[(PathBuf, bool)],
) -> String {
    dir.and_then(|dir| zip_stem_for_selection(dir, targets))
        .unwrap_or_else(|| zip_stem_for(&targets[0].0, targets[0].1))
}

#[cfg(test)]
mod compress_name_tests {
    use super::{zip_stem_for_selection, zip_stem_for_targets};
    use std::path::{Path, PathBuf};

    fn items(paths: &[&str]) -> Vec<(PathBuf, bool)> {
        paths.iter().map(|p| (PathBuf::from(p), false)).collect()
    }

    #[test]
    fn several_items_take_the_folder_name() {
        let dir = Path::new("Work").join("Report");
        let targets = vec![(dir.join("a.txt"), false), (dir.join("b.txt"), false)];
        assert_eq!(
            zip_stem_for_selection(&dir, &targets).as_deref(),
            Some("Report")
        );
    }

    /// One document saved in several formats is named after it, a folder of that name with them
    /// too; a folder's dot is no extension.
    #[test]
    fn items_of_one_name_keep_it() {
        let dir = Path::new("Work").join("Report");
        let of = |items: &[(&str, bool)]| {
            let targets: Vec<(PathBuf, bool)> = items
                .iter()
                .map(|(name, is_dir)| (dir.join(name), *is_dir))
                .collect();
            zip_stem_for_targets(Some(&dir), &targets)
        };
        assert_eq!(of(&[("trip.docx", false), ("Trip.pdf", false)]), "trip");
        assert_eq!(of(&[("trip", true), ("trip.pdf", false)]), "trip");
        assert_eq!(of(&[("v1.2", true), ("v1.txt", false)]), "Report");
        assert_eq!(
            of(&[("trip.docx", false), ("trip.pdf", false), ("b.txt", false)]),
            "Report"
        );
    }

    #[test]
    fn one_item_keeps_its_own_name() {
        let targets = items(&[r"C:\Work\Report\a.txt"]);
        assert_eq!(
            zip_stem_for_selection(Path::new(r"C:\Work\Report"), &targets),
            None
        );
    }

    #[test]
    fn a_root_has_no_folder_name() {
        let targets = items(&[r"C:\a.txt", r"C:\b.txt"]);
        assert_eq!(zip_stem_for_selection(Path::new(r"C:\"), &targets), None);
        let share = items(&[r"\\srv\share\a.txt", r"\\srv\share\b.txt"]);
        assert_eq!(
            zip_stem_for_selection(Path::new(r"\\srv\share"), &share),
            None
        );
    }

    #[test]
    fn items_from_other_folders_keep_the_first_name() {
        let targets = items(&[r"C:\Work\Report\a.txt", r"C:\Work\Report\sub\b.txt"]);
        assert_eq!(
            zip_stem_for_selection(Path::new(r"C:\Work\Report"), &targets),
            None
        );
    }
}

#[cfg(test)]
mod windows10_tests {
    use super::{archive, windows10_format};
    use rust_i18n::t;

    /// #858: on Windows 10 a format it has no reader for is said as such, not as a maybe-damaged
    /// file; on Windows 11 the reader's own message stays, and other errors are left alone.
    #[test]
    fn windows_10_says_the_format_is_not_supported() {
        let unsupported = archive::ArchiveError::SystemUnsupported {
            format: "RAR",
            source: archive::SystemReaderError {
                code: 1,
                message: "Unrecognized archive format".into(),
            },
        };
        assert_eq!(
            windows10_format(&unsupported, false).as_deref(),
            Some(&*t!("extract.windows10_format", format = "RAR"))
        );
        assert_eq!(windows10_format(&unsupported, true), None);
        assert_eq!(
            windows10_format(&archive::ArchiveError::WrongPassword, false),
            None
        );
    }
}

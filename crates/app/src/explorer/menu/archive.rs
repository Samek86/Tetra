//! Compressing and extracting: the archive jobs of a tab, run one after another in the
//! background, with their progress in the operation center.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use arke_core::archive::{
    self, ExtractOptions, ExtractProgress, ExtractSummary, NodeId, TreeOptions, archive_kind,
    folder_name_for,
};
use arke_core::archive_path::{ArchivePath, in_archive};
use gpui::Context;
use parking_lot::Mutex;
use rust_i18n::t;

use crate::explorer::extract_undo::{self, ExtractUndo};
use crate::explorer::packed::folder_on_disk;
use crate::explorer::{AppEvent, Explorer, ExplorerEvent, spawn_thread};
use crate::shell::OpProgress;

pub(crate) struct ExtractJob {
    pub(crate) name: String,
    /// What is extracted, and whether into the folder it is in: asked again for its password.
    archive: Option<(PathBuf, bool, PathBuf)>,
    /// Compressing rather than extracting; changes the banner text.
    pub(crate) compress: bool,
    /// Progress center job. Cancelling sets its `cancel`; the progress center and banner share one
    /// cancel button.
    job: u64,
    ops: Arc<crate::shell::OpProgress>,
    pub(crate) progress: ExtractProgress,
    /// The folder it makes its new folder or zip in, and that name (lowercase): taken for the jobs
    /// queued after it, before it exists.
    claim: Option<(PathBuf, String)>,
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

/// Writes background compress/extract progress (items, bytes) into the progress center entry.
fn report(ops: &crate::shell::OpProgress, p: ExtractProgress) {
    ops.done.store(p.files, Ordering::Relaxed);
    ops.work_in_bytes.store(true, Ordering::Relaxed);
    ops.work_done.store(p.done, Ordering::Relaxed);
    ops.work_total.store(p.total, Ordering::Relaxed);
}

/// The archive is fine but compressed in a way Arke has no reader for.
const fn can_not_read(e: &archive::ArchiveError) -> bool {
    matches!(
        e,
        archive::ArchiveError::UnsupportedMethod { .. }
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

/// What the name of a folder [`ask_about_taken`] works in starts with; the id of the process
/// that made it and a number follow.
const BENCH_PREFIX: &str = ".tetra-extract-";

/// Id of the process that made a working folder called `name`, if it is one.
fn bench_owner(name: &str) -> Option<u32> {
    let (pid, n) = name.strip_prefix(BENCH_PREFIX)?.split_once('-')?;
    n.parse::<u64>().ok()?;
    pid.parse().ok()
}

/// Deletes the working folders in `parent` that a Tetra which ended mid-job (killed, crashed, a
/// power cut) left there, with what it had taken out. Those of Tetras still running are theirs.
/// Read only when names are to be asked about there: no listing pays for it.
fn remove_left_benches(parent: &Path, own: u32) {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(bench_owner) else {
            continue;
        };
        let is_folder = entry.file_type().is_ok_and(|t| t.is_dir());
        if is_folder && pid != own && !crate::platform::sys::process_running(pid) {
            match std::fs::remove_dir_all(entry.path()) {
                Ok(()) => log::info!(
                    "removed {}, left by a Tetra that ended",
                    entry.path().display()
                ),
                Err(e) => log::info!("{} is not removed: {e}", entry.path().display()),
            }
        }
    }
}

/// A folder of Tetra's own in `parent`, deleted with what is left in it when dropped.
struct Bench(PathBuf);

impl Bench {
    fn inside(parent: &Path) -> Result<Self, archive::ArchiveError> {
        let id = std::process::id();
        remove_left_benches(parent, id);
        let mut n = 0_u64;
        loop {
            let folder = parent.join(format!("{BENCH_PREFIX}{id}-{n}"));
            match std::fs::create_dir(&folder) {
                Ok(()) => return Ok(Self(folder)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(source) => {
                    return Err(archive::ArchiveError::Write {
                        path: folder,
                        source,
                    });
                }
            }
        }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The files `taken` left alone because something by their name was in `parent` already are
/// asked about as a copy's are (#1818): Keep both, Replace or Skip. They are taken out again
/// into a folder of Tetra's own in `parent`, each at its place in it, and moved in from there
/// as any move is; what is skipped goes with that folder. Only those files are read again.
/// Background thread.
#[expect(clippy::too_many_arguments, reason = "what the extraction thread has")]
fn ask_about_taken(
    archive_path: &Path,
    kind: archive::ArchiveKind,
    parent: &Path,
    taken: &[PathBuf],
    env: &crate::explorer::ops::JobEnv,
    summary: &mut ExtractSummary,
    shell: &dyn crate::shell::Shell,
    ops: &Arc<OpProgress>,
    password: Option<&str>,
) -> Result<(), archive::ArchiveError> {
    let decode = |bytes: &[u8]| shell.decode_ansi(bytes);
    let local_time = |t: std::time::SystemTime| shell.local_parts(t);
    let tree = archive::read_tree(
        archive_path,
        kind,
        &TreeOptions {
            cancel: &ops.cancel,
            progress: &|_| {},
            partial: &|_| {},
            partial_every: Duration::MAX,
            decode_legacy: &decode,
            local_time: &local_time,
            password,
        },
    )?;
    let bench = Bench::inside(parent)?;
    // A name Windows doesn't allow was changed as it came out: that one stays left alone.
    let items: Vec<(NodeId, PathBuf)> = taken
        .iter()
        .filter_map(|path| {
            let rel = path.strip_prefix(parent).ok()?;
            let names: Vec<String> = rel
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            Some((tree.find(&names.join("/"))?, bench.0.join(rel)))
        })
        .collect();
    let unknown = taken.len() - items.len();
    if items.is_empty() {
        return Ok(());
    }
    let again = archive::extract_to(
        archive_path,
        &tree,
        &items,
        &|_| {},
        &ExtractOptions {
            cancel: &ops.cancel,
            progress: &|_| {},
            decode_legacy: &decode,
            local_time: &local_time,
            password,
            workers: 1,
            taken: None,
        },
    )?;
    if again.cancelled {
        summary.cancelled = true;
        return Ok(());
    }
    // The move reports its own progress.
    ops.work_done.store(0, Ordering::Relaxed);
    ops.work_total.store(0, Ordering::Relaxed);
    ops.work_in_bytes.store(false, Ordering::Relaxed);
    let count = ops.done.swap(0, Ordering::Relaxed);
    let sources: Vec<PathBuf> = std::fs::read_dir(&bench.0)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    let op = crate::shell::FileOp::Move {
        sources,
        dest: parent.to_path_buf(),
    };
    let moved = crate::platform::sys::run_on_file_op_thread(|| env.move_in(&op, ops))
        .unwrap_or_else(|e| Err(e.into()));
    ops.done.store(count, Ordering::Relaxed);
    let left = files_in(&bench.0);
    summary.files += (items.len().saturating_sub(left)) as u64;
    summary.skipped_existing = (unknown + left) as u64;
    moved.map(drop).map_err(|e| archive::ArchiveError::Write {
        path: parent.to_path_buf(),
        source: std::io::Error::other(e.to_string()),
    })
}

/// How many files are in `folder` and the folders in it. Background thread.
fn files_in(folder: &Path) -> usize {
    let mut count = 0;
    let mut folders = vec![folder.to_path_buf()];
    while let Some(dir) = folders.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => folders.push(entry.path()),
                Ok(_) => count += 1,
                Err(_) => {}
            }
        }
    }
    count
}

#[cfg(test)]
mod bench_tests {
    use super::bench_owner;

    #[test]
    fn a_bench_is_known_by_its_name() {
        assert_eq!(bench_owner(".tetra-extract-8032-0"), Some(8032));
        assert_eq!(bench_owner(".tetra-extract-8032-17"), Some(8032));
        assert_eq!(bench_owner(".tetra-extract-notes"), None);
        assert_eq!(bench_owner(".tetra-extract-8032"), None);
        assert_eq!(bench_owner(".tetra-extract-x-0"), None);
        assert_eq!(bench_owner("tetra-extract-8032-0"), None);
    }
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
        let name = archive_path
            .file_name()
            .map_or_default(|n| n.to_string_lossy().into_owned());
        let (Some(kind), Some(model)) = (archive_kind(&name), self.model.as_ref()) else {
            return;
        };
        let inside = in_archive(&model.path);
        let beside = archive_path.parent().filter(|_| inside);
        let parent = fixed_parent.unwrap_or_else(|| beside.unwrap_or(&model.path).to_path_buf());
        // The destination folder isn't the one listed (in the archive, or the pane moved on
        // while a password was typed): its names are read on the thread instead.
        let unlisted = parent != model.path;
        // Extracting into a new folder picks a unique name, among the items listed and the folders
        // the jobs before it will make. On a collision existing files still aren't overwritten.
        let (dest, folder) = if here {
            (parent.clone(), None)
        } else {
            let taken = self.taken_names(&parent);
            let folder =
                arke_core::path::unique_name(&folder_name_for(&name), |n| taken.contains(n));
            (parent.join(&folder), Some(folder))
        };
        let (job, ops) =
            crate::op_center::OpCenter::begin(cx, "op.extract", Some((name.clone(), 1)));
        let claim = folder.as_ref().map(|f| (parent.clone(), f.to_lowercase()));
        // Names taken in the folder itself are asked about (#1818).
        let into_here = here.then(|| self.job_env(false, cx));
        self.queue_archive_job(
            ExtractJob {
                name,
                archive: Some((archive_path.clone(), here, parent.clone())),
                compress: false,
                job,
                ops,
                progress: ExtractProgress::default(),
                claim,
            },
            "extract",
            move |shell, progress, ops| {
                let decode = |bytes: &[u8]| shell.decode_ansi(bytes);
                let local_time = |t: std::time::SystemTime| shell.local_parts(t);
                // What is beside the archive wasn't listed: the name is picked now.
                let (dest, folder) = match folder {
                    Some(folder) if unlisted => {
                        let folder = free_folder(&parent, &folder);
                        (parent.join(&folder), Some(folder))
                    }
                    folder => (dest, folder),
                };
                let made = folder
                    .as_ref()
                    .and_then(|_| extract_undo::new_folder(&dest));
                let taken_names: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
                let told = |path: &Path| taken_names.lock().push(path.to_path_buf());
                let mut result = archive::extract(
                    &archive_path,
                    &dest,
                    kind,
                    &ExtractOptions {
                        cancel: &ops.cancel,
                        progress,
                        decode_legacy: &decode,
                        local_time: &local_time,
                        password: password.as_deref(),
                        workers: archive_workers(shell, &archive_path, &parent),
                        taken: into_here
                            .is_some()
                            .then_some(&told as &(dyn Fn(&Path) + Sync)),
                    },
                );
                if let (Some(env), Ok(summary)) = (into_here.as_ref(), result.as_mut()) {
                    let taken_names = taken_names.into_inner();
                    if !taken_names.is_empty() && !summary.cancelled {
                        if let Err(e) = ask_about_taken(
                            &archive_path,
                            kind,
                            &parent,
                            &taken_names,
                            env,
                            summary,
                            shell,
                            ops,
                            password.as_deref(),
                        ) {
                            result = Err(e);
                        }
                    }
                }
                drop(password);
                // An archive that is one folder doesn't get a second one around it (#450): its
                // contents go straight into the new folder. Several items stay as they are.
                if folder.is_some()
                    && result.as_ref().is_ok_and(|s| !s.cancelled)
                    && let Err(e) = archive::flatten_single_folder(&dest)
                {
                    log::warn!("extract: could not flatten {}: {e}", dest.display());
                }
                // Stopped before writing anything (a password to ask for, a method Arke can't
                // read): the new folder goes. Only while it is empty, so nothing extracted is lost.
                if folder.is_some() && result.is_err() {
                    let _ = std::fs::remove_dir(&dest);
                }
                AppEvent::ExtractDone {
                    job,
                    result,
                    folder,
                    undo: ExtractUndo::of(made),
                }
            },
            cx,
        );
    }

    /// Zips into the same folder, named after the first item, or after the folder for several
    /// items (made unique). Runs in the background with cancellable progress in the banner, after
    /// this tab's extraction or compression running now, if any (#407). Items in an archive are
    /// unpacked first, and their zip goes into the folder the archive is in.
    pub(super) fn start_compress(&mut self, targets: &[(PathBuf, bool)], cx: &mut Context<Self>) {
        let (Some((first, _)), Some(model)) = (targets.first(), self.model.as_ref()) else {
            return;
        };
        let stem = zip_stem_for_targets(Some(&model.path), targets);
        let parent = folder_on_disk(&model.path);
        let listed = parent == model.path;
        let taken = self.taken_names(&parent);
        let name = arke_core::path::unique_file_name(&stem, "zip", |n| taken.contains(n));
        let dest = parent.join(&name);
        let sources: Vec<PathBuf> = targets.iter().map(|(p, _)| p.clone()).collect();
        let first_name = first.file_name().map_or_else(
            || first.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let (job, ops) =
            crate::op_center::OpCenter::begin(cx, "op.compress", Some((first_name, sources.len())));
        let claim = Some((parent.clone(), name.to_lowercase()));
        self.queue_archive_job(
            ExtractJob {
                name: name.clone(),
                archive: None,
                compress: true,
                job,
                ops,
                progress: ExtractProgress::default(),
                claim,
            },
            "compress",
            move |shell, progress, ops| {
                let local_time = |t: std::time::SystemTime| shell.local_parts(t);
                let (name, dest) = if listed {
                    (name, dest)
                } else {
                    // The names in a folder that isn't on screen are only known now.
                    let there = crate::remote_shell::local_names(&parent);
                    let name = arke_core::path::unique_file_name(&stem, "zip", |n| {
                        taken.contains(n) || there.contains(n)
                    });
                    let dest = parent.join(&name);
                    (name, dest)
                };
                let copies = shell.staged_copies(&sources, ops);
                let result = match &copies {
                    Ok(copies) => archive::compress(
                        &copies.paths,
                        &dest,
                        &archive::CompressOptions {
                            cancel: &ops.cancel,
                            progress,
                            local_time: &local_time,
                        },
                    ),
                    Err(error) if error.is_cancelled() => Ok(archive::CompressSummary {
                        cancelled: true,
                        ..archive::CompressSummary::default()
                    }),
                    Err(error) => Err(archive::ArchiveError::ReadSource {
                        path: parent,
                        source: std::io::Error::other(error.to_string()),
                    }),
                };
                // What was unpacked for it goes.
                drop(copies);
                AppEvent::CompressDone {
                    job,
                    result,
                    name,
                    dest,
                }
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
        work: impl FnOnce(&dyn crate::shell::Shell, &ArchiveProgress<'_>, &Arc<OpProgress>) -> AppEvent
        + Send
        + 'static,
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
            let done = work(shell.as_ref(), &progress, &ops);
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

    pub(in crate::explorer) fn handle_compress_done(
        &mut self,
        id: u64,
        result: Result<archive::CompressSummary, archive::ArchiveError>,
        name: String,
        dest: PathBuf,
        cx: &mut Context<Self>,
    ) {
        if let Some(job) = self.take_extract_job(id) {
            // The count the job ends with, not the last progress tick the writer got to.
            if let Ok(s) = &result {
                job.ops.done.store(s.files, Ordering::Relaxed);
            }
            let state = outcome(result.as_ref().map(|s| s.cancelled));
            crate::op_center::OpCenter::finish(cx, job.job, "op.compress", &state);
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
                // Ctrl+Z moves the new archive to the recycle bin.
                let undo = crate::explorer::ops::UndoHistory::push(
                    cx,
                    "op.compress",
                    crate::shell::Undo::Remove(vec![dest.clone()]),
                    None,
                    true,
                );
                crate::op_center::OpCenter::set_undo(cx, id, undo);
                if dest.parent() == self.current_path() {
                    self.selection.select_name(Arc::from(name.as_str()));
                    self.scroll_to_cursor = Some(gpui::ScrollStrategy::Nearest);
                    self.resolve_cursor();
                    // Named in the render, where focus can be checked once it is listed (#409).
                    if !self.search.mode {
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
            && let Some((archive, here, parent)) = job.archive.clone()
        {
            crate::op_center::OpCenter::forget(cx, job.job);
            let wrong = matches!(e, archive::ArchiveError::WrongPassword);
            cx.emit(ExplorerEvent::ArchivePassword(
                crate::archive_password::PasswordAsk {
                    archive,
                    here,
                    wrong,
                    parent,
                },
            ));
            cx.notify();
            return;
        }
        let archive = job
            .as_ref()
            .and_then(|j| j.archive.as_ref().map(|(path, _, _)| path.clone()));
        let name = match job {
            Some(job) => {
                // The count the job ends with, not the last progress tick the writer got to.
                if let Ok(s) = &result {
                    job.ops.done.store(s.files, Ordering::Relaxed);
                }
                let state = outcome(result.as_ref().map(|s| s.cancelled));
                crate::op_center::OpCenter::finish(cx, job.job, "op.extract", &state);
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
        self.handle_compress_done(0, result, name.to_owned(), dest, cx);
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
/// and what [`Explorer::start_compress`] uses. `targets` is not empty.
pub(super) fn zip_stem_for_targets(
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

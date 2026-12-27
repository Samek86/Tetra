//! What a compression or an extraction does on its thread, as the user or for an administrator's
//! folder ([`super::admin`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use arke_core::archive::{
    self, ArchiveError, ArchiveKind, CompressSummary, ExtractOptions, ExtractSummary, NodeId,
    TreeOptions,
};
use parking_lot::Mutex;

use super::admin::{Admin, Bench, Placed, contents, refused};
use super::{ArchiveProgress, archive_workers};
use crate::explorer::AppEvent;
use crate::explorer::compress_dialog::CompressOptionsUi;
use crate::explorer::extract_undo::{self, ExtractUndo};
use crate::explorer::ops::JobEnv;
use crate::shell::{FileOp, OpProgress, Shell};

/// What a job's thread works with.
#[derive(Clone, Copy)]
pub(super) struct On<'a> {
    pub(super) shell: &'a dyn Shell,
    pub(super) progress: &'a ArchiveProgress<'a>,
    pub(super) ops: &'a Arc<OpProgress>,
}

pub(super) struct ExtractRun {
    pub(super) job: u64,
    pub(super) archive: PathBuf,
    pub(super) kind: ArchiveKind,
    pub(super) password: Option<String>,
    pub(super) parent: PathBuf,
    /// The new folder in `parent`; `None` to extract into `parent` itself.
    pub(super) folder: Option<String>,
    pub(super) admin: Option<Admin>,
    /// Into `parent` itself as the user: what moves in the files whose names were taken there,
    /// as the user chooses ([`Self::ask_about`]).
    pub(super) here: Option<JobEnv>,
}

impl ExtractRun {
    pub(super) fn run(mut self, on: On<'_>) -> AppEvent {
        let made = self
            .folder
            .as_ref()
            .and_then(|_| extract_undo::new_folder(&self.dest_in(&self.parent)));
        let (result, placed) = match self.make(on) {
            Ok((summary, placed)) => (Ok(summary), placed),
            Err(e) => (Err(e), Placed::There),
        };
        if let Placed::AsAdmin(names) = &placed
            && let (Some(folder), Some(name)) = (self.folder.as_mut(), names.first())
        {
            *folder = name.to_string();
        }
        AppEvent::ExtractDone {
            job: self.job,
            result,
            folder: self.folder,
            placed,
            // What is moved as administrator isn't undone, as for any other operation.
            undo: if self.admin.is_some() {
                ExtractUndo::Nothing
            } else {
                ExtractUndo::of(made)
            },
        }
    }

    /// Where it extracts to when it works in `place`.
    fn dest_in(&self, place: &Path) -> PathBuf {
        match &self.folder {
            Some(folder) => place.join(folder),
            None => place.to_path_buf(),
        }
    }

    fn make(&mut self, on: On<'_>) -> Result<(ExtractSummary, Placed), ArchiveError> {
        // Into a new folder, only folders are made in `parent`: the top of the system drive
        // takes those from anybody.
        let files = self.folder.is_none();
        let there = self.dest_in(&self.parent);
        if self.admin.is_none()
            && let Some(e) = refused(on.shell, &self.parent, &there, files, true)
        {
            return Err(e);
        }
        let bench = Bench::new(&self.parent, self.admin.is_some())?;
        let dest = self.dest_in(bench.folder());
        let taken = Mutex::new(Vec::new());
        let mut summary = self
            .extract_to(&dest, bench.folder(), &taken, on)
            .map_err(|e| bench.told(e))?;
        if self.admin.is_none() {
            let taken = taken.into_inner();
            if let Some(env) = self.here.as_ref()
                && !taken.is_empty()
                && !summary.cancelled
            {
                self.ask_about(&taken, env, &mut summary, on)?;
            }
            return Ok((summary, Placed::There));
        }
        let mut placed = Placed::Stopped;
        if !summary.cancelled {
            let items = if self.folder.is_some() {
                vec![dest]
            } else {
                contents(&dest)
            };
            placed = bench.place(items, self.admin.as_ref(), on.ops)?;
        }
        if placed == Placed::Stopped {
            summary.cancelled = true;
            // What there was of it is gone with the folder it was in.
            summary.files = 0;
        }
        Ok((summary, placed))
    }

    /// `taken`: told of the files left alone because something by their name was there, when
    /// they are to be asked about.
    fn extract_to(
        &self,
        dest: &Path,
        place: &Path,
        taken: &Mutex<Vec<PathBuf>>,
        on: On<'_>,
    ) -> Result<ExtractSummary, ArchiveError> {
        let decode = |bytes: &[u8]| on.shell.decode_ansi(bytes);
        let local_time = |t: std::time::SystemTime| on.shell.local_parts(t);
        let told = |path: &Path| taken.lock().push(path.to_path_buf());
        let result = archive::extract(
            &self.archive,
            dest,
            self.kind,
            &ExtractOptions {
                cancel: &on.ops.cancel,
                progress: on.progress,
                decode_legacy: &decode,
                local_time: &local_time,
                password: self.password.as_deref(),
                workers: archive_workers(on.shell, &self.archive, place),
                taken: self
                    .here
                    .is_some()
                    .then_some(&told as &(dyn Fn(&Path) + Sync)),
            },
        );
        // An archive that is one folder doesn't get a second one around it (#450): its contents
        // go straight into the new folder. Several items stay as they are.
        if self.folder.is_some()
            && result.as_ref().is_ok_and(|s| !s.cancelled)
            && let Err(e) = archive::flatten_single_folder(dest)
        {
            log::warn!("extract: could not flatten {}: {e}", dest.display());
        }
        // Stopped before writing anything (a password to ask for, a method Tetra can't read):
        // the new folder goes. Only while it is empty, so nothing extracted is lost.
        if self.folder.is_some() && result.is_err() {
            let _ = std::fs::remove_dir(dest);
        }
        result
    }

    /// The files `taken` it left alone because something by their name was there already are
    /// asked about as a copy's are (#1818): Keep both, Replace or Skip. They are taken out again
    /// into a folder of Tetra's own in `parent`, each at its place in it, and moved in from
    /// there as any move is; what is skipped goes with that folder. Only those files are read
    /// again.
    fn ask_about(
        &self,
        taken: &[PathBuf],
        env: &JobEnv,
        summary: &mut ExtractSummary,
        on: On<'_>,
    ) -> Result<(), ArchiveError> {
        let decode = |bytes: &[u8]| on.shell.decode_ansi(bytes);
        let local_time = |t: std::time::SystemTime| on.shell.local_parts(t);
        let tree = archive::read_tree(
            &self.archive,
            self.kind,
            &TreeOptions {
                cancel: &on.ops.cancel,
                progress: &|_| {},
                partial: &|_| {},
                partial_every: Duration::MAX,
                decode_legacy: &decode,
                local_time: &local_time,
                password: self.password.as_deref(),
            },
        )?;
        let bench = Bench::inside(&self.parent, on.shell)?;
        // A name Windows doesn't allow was changed as it came out: that one stays left alone.
        let items: Vec<(NodeId, PathBuf)> = taken
            .iter()
            .filter_map(|path| {
                let rel = path.strip_prefix(&self.parent).ok()?;
                let names: Vec<String> = rel
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect();
                Some((tree.find(&names.join("/"))?, bench.folder().join(rel)))
            })
            .collect();
        let unknown = taken.len() - items.len();
        if items.is_empty() {
            return Ok(());
        }
        let again = archive::extract_to(
            &self.archive,
            &tree,
            &items,
            &|_| {},
            &ExtractOptions {
                cancel: &on.ops.cancel,
                progress: &|_| {},
                decode_legacy: &decode,
                local_time: &local_time,
                password: self.password.as_deref(),
                workers: 1,
                taken: None,
            },
        )
        .map_err(|e| bench.told(e))?;
        if again.cancelled {
            summary.cancelled = true;
            return Ok(());
        }
        // The move reports its own progress.
        on.ops.reset_work();
        let count = on.ops.done.swap(0, Ordering::Relaxed);
        let op = FileOp::Move {
            sources: contents(bench.folder()),
            dest: self.parent.clone(),
        };
        let moved = crate::platform::sys::run_on_file_op_thread(|| env.move_in(&op, on.ops))
            .unwrap_or_else(|e| Err(e.into()));
        on.ops.done.store(count, Ordering::Relaxed);
        let left = files_in(bench.folder());
        summary.files += (items.len().saturating_sub(left)) as u64;
        summary.skipped_existing = (unknown + left) as u64;
        moved.map(drop).map_err(|e| ArchiveError::Write {
            path: self.parent.clone(),
            source: std::io::Error::other(e.to_string()),
        })
    }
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

pub(super) struct CompressRun {
    pub(super) job: u64,
    pub(super) sources: Vec<PathBuf>,
    pub(super) parent: PathBuf,
    /// The archive's name in `parent`.
    pub(super) name: String,
    /// What the Compress dialog asked for (`compress_dialog.rs`): the format, the level
    /// and the password, handed to the backend in [`Self::compress_to`].
    pub(super) options: CompressOptionsUi,
    pub(super) admin: Option<Admin>,
}

impl CompressRun {
    pub(super) fn run(mut self, on: On<'_>) -> AppEvent {
        let (result, placed) = match self.make(on) {
            Ok((summary, placed)) => (Ok(summary), placed),
            Err(e) => (Err(e), Placed::There),
        };
        if let Ok(summary) = &result
            && let Some(first) = summary.volumes.first()
            && let Some(name) = first.file_name()
        {
            // Split: the destination itself was not made; the first volume is what
            // is selected and named.
            self.name = name.to_string_lossy().into_owned();
        } else if let Placed::AsAdmin(names) = &placed
            && let Some(name) = names.first()
        {
            self.name = name.to_string();
        }
        AppEvent::CompressDone {
            job: self.job,
            result,
            dest: self.parent.join(&self.name),
            name: self.name,
            placed,
        }
    }

    fn make(&self, on: On<'_>) -> Result<(CompressSummary, Placed), ArchiveError> {
        let there = self.parent.join(&self.name);
        if self.admin.is_none()
            && let Some(e) = refused(on.shell, &self.parent, &there, true, false)
        {
            return Err(e);
        }
        let bench = Bench::new(&self.parent, self.admin.is_some())?;
        let dest = bench.folder().join(&self.name);
        let mut summary = self.compress_to(&dest, on).map_err(|e| bench.told(e))?;
        if summary.cancelled || self.admin.is_none() {
            return Ok((summary, Placed::There));
        }
        // What was made: the archive, or its volumes when it was split (the
        // destination itself does not exist then). The volumes move last-volume
        // first, the `.001` last: it is the commit marker, so a move stopped in
        // the middle leaves no readable half set behind.
        let made = if summary.volumes.is_empty() {
            vec![dest]
        } else {
            // A volume name taken in `parent` since the job was named would make
            // the move ask about it (keep both, skip, replace) and break the set
            // whichever way it is answered: refuse before moving any of it.
            for volume in &summary.volumes {
                if let Some(name) = volume.file_name() {
                    let there = self.parent.join(name);
                    if there.exists() {
                        return Err(ArchiveError::Exists { path: there });
                    }
                }
            }
            summary.volumes.iter().rev().cloned().collect()
        };
        let placed = bench.place(made, self.admin.as_ref(), on.ops)?;
        summary.cancelled = placed == Placed::Stopped;
        match &placed {
            // The volumes are in `parent` now, under the names they landed with
            // (in the order they moved, last volume first).
            Placed::AsAdmin(names) if !summary.volumes.is_empty() => {
                summary.volumes = names
                    .iter()
                    .rev()
                    .map(|name| self.parent.join(&**name))
                    .collect();
            }
            Placed::Stopped => {
                // Volumes that already landed in `parent` are orphans without the
                // rest of the set (their names were checked free before the move,
                // so what is there now is this job's): take them back, as the
                // cancelled message says the made files were deleted. `Refused`
                // moved nothing, so nothing there is this job's to take.
                for volume in &summary.volumes {
                    if let Some(name) = volume.file_name() {
                        let _ = std::fs::remove_file(self.parent.join(name));
                    }
                }
                summary.volumes.clear();
            }
            Placed::Refused => summary.volumes.clear(),
            _ => {}
        }
        Ok((summary, placed))
    }

    fn compress_to(&self, dest: &Path, on: On<'_>) -> Result<CompressSummary, ArchiveError> {
        let local_time = |t: std::time::SystemTime| on.shell.local_parts(t);
        let options = &self.options;
        // Several threads only where both ends are solid-state, as for extracting:
        // a 7z's blocks and a .tar.xz encode side by side there.
        let workers = archive_workers(
            on.shell,
            &self.parent,
            dest.parent().unwrap_or(&self.parent),
        );
        // What is unpacked for it goes when it is done. The options were sanitized
        // by the dialog (no password or split on a TAR); `pack` refuses those too,
        // so a request is never silently made as something else.
        match on.shell.staged_copies(&self.sources, on.ops) {
            Ok(copies) => archive::pack(
                &copies.paths,
                dest,
                options.format.kind(),
                &archive::PackOptions {
                    cancel: &on.ops.cancel,
                    progress: on.progress,
                    local_time: &local_time,
                    level: options.level.backend(),
                    password: options.password.as_deref(),
                    encrypt_names: options.encrypt_file_names,
                    workers,
                    split_size: options.split_size_bytes,
                    verify: options.test_after,
                },
            ),
            Err(error) if error.is_cancelled() => Ok(CompressSummary {
                cancelled: true,
                ..CompressSummary::default()
            }),
            Err(error) => Err(ArchiveError::ReadSource {
                path: self.parent.clone(),
                source: std::io::Error::other(error.to_string()),
            }),
        }
    }
}

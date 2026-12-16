//! Git and SVN working-copy states of the current folder's items, for the badges after the
//! names, like the cloud badges (`cloud.rs`) and TortoiseGit/TortoiseSVN's overlays.
//!
//! - The nearest `.git` or `.svn` marker at or above the folder decides which system speaks
//!   for it; a folder in neither costs one `exists` check per ancestor and nothing more.
//! - Read on a background thread once the listing completes, and again when it changes (the
//!   watcher reports edits, which is when states change), at most every [`RESCAN_GAP`]. Only
//!   local folders, like thumbnails.
//! - The state comes from the system's own command (`git status`, `svn status`), never from
//!   parsing `.git`/`.svn` internals: the command is the only reader that stays right across
//!   versions. It runs without a shell, with prompts disabled, a time limit and an output
//!   cap, so a huge or broken working copy can't stall the pane. Git is also told not to run
//!   the repository's fsmonitor or hooks for a mere status read.
//! - A folder's badge is the worst state inside it, so a modified file deep below still
//!   shows on the folder here, as Tortoise does. Tracked items with nothing to report are
//!   clean; ignored items get no badge, as in Explorer's overlays they would be noise.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::Context;

use super::{AppEvent, Explorer, spawn_thread};

/// Shortest time between two reads of the same folder while it keeps changing.
const RESCAN_GAP: Duration = Duration::from_millis(500);
/// How long one status command may run before it is killed and the folder shows no badges.
const TIME_LIMIT: Duration = Duration::from_secs(5);
/// Most output read from one status command; past it the states are partial, which still
/// beats none, and the read stops so a huge working copy can't flood memory.
const OUTPUT_CAP: usize = 4 * 1024 * 1024;

/// Which version-control system a folder belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VcsKind {
    Git,
    Svn,
}

/// One item's working-copy state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VcsStatus {
    /// Tracked, nothing to report.
    Clean,
    /// Tracked and changed (or a folder holding a change or a deletion).
    Modified,
    /// Newly added, not yet committed.
    Added,
    /// Not tracked (Git) / not versioned (SVN).
    Untracked,
    /// Tracked but gone from disk (SVN missing; Git shows the folder as modified).
    Missing,
    /// Merge conflict.
    Conflict,
}

impl VcsStatus {
    /// How loudly a state speaks for its folder: a folder shows the worst inside it.
    const fn rank(self) -> u8 {
        match self {
            Self::Clean => 0,
            Self::Untracked => 1,
            Self::Added => 2,
            Self::Modified => 3,
            Self::Missing => 4,
            Self::Conflict => 5,
        }
    }

    fn worst(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

/// The states of one folder's items, by name, with the system they came from. An item
/// without one is ignored or outside the working copy and gets no badge.
pub(crate) type States = Arc<HashMap<Arc<str>, (VcsKind, VcsStatus)>>;

/// This tab's version-control states.
#[derive(Default)]
pub(crate) struct VcsStates {
    /// Folder the states belong to.
    dir: Option<PathBuf>,
    /// Listing version last read (or being read).
    version: Option<u64>,
    inflight: bool,
    states: States,
    /// Last read finished at, for [`RESCAN_GAP`].
    last_scan: Option<Instant>,
}

impl VcsStates {
    /// States of the current folder's items, to look up while drawing rows.
    pub(in crate::explorer) fn snapshot(&self) -> States {
        Arc::clone(&self.states)
    }
}

impl Explorer {
    /// Before each render: read the current folder's Git/SVN states when it is new or changed.
    pub(super) fn sync_vcs_states(&mut self, cx: &mut Context<Self>) {
        let Some(model) = self.model.as_ref() else {
            return;
        };
        if self.vcs.dir.as_deref() != Some(model.path.as_path()) {
            self.vcs = VcsStates {
                dir: Some(model.path.clone()),
                ..VcsStates::default()
            };
        }
        if !model.complete || self.vcs.inflight || self.vcs.version == Some(model.version) {
            return;
        }
        if self
            .vcs
            .last_scan
            .is_some_and(|last| last.elapsed() < RESCAN_GAP)
        {
            // The listing keeps changing; the next render after the gap reads again. A
            // render is guaranteed by the change that moved the version.
            return;
        }
        if !self.media_is_local(&model.path, cx) {
            // Not consuming the version: a local disk reads as not-local until its probe
            // lands, and the render after that must still scan. A truly remote folder
            // just rechecks the cached answer each render.
            return;
        }
        let (path, version) = (model.path.clone(), model.version);
        self.vcs.version = Some(version);
        self.vcs.inflight = true;
        let tx = self.events_tx.clone();
        spawn_thread("vcs-scan", move || {
            let states = scan(&path);
            let _ = tx.send(AppEvent::VcsScan {
                dir: path,
                version,
                states,
            });
        });
    }

    pub(super) fn handle_vcs_scan(
        &mut self,
        dir: PathBuf,
        version: u64,
        states: States,
        cx: &mut Context<Self>,
    ) {
        if self.vcs.dir.as_deref() != Some(dir.as_path()) || self.vcs.version != Some(version) {
            return;
        }
        self.vcs.inflight = false;
        self.vcs.last_scan = Some(Instant::now());
        if self.vcs.states != states {
            self.vcs.states = states;
            cx.notify();
        }
    }
}

/// The system whose marker is nearest at or above `dir`, and that marker's folder.
fn detect(dir: &Path) -> Option<(VcsKind, PathBuf)> {
    for ancestor in dir.ancestors() {
        if ancestor.join(".git").exists() {
            return Some((VcsKind::Git, ancestor.to_path_buf()));
        }
        if ancestor.join(".svn").is_dir() {
            return Some((VcsKind::Svn, ancestor.to_path_buf()));
        }
    }
    None
}

/// Reads `dir`'s items' states. Empty when `dir` is in no working copy, or the system's
/// command is missing or fails: no badges is the right answer then, not an error.
fn scan(dir: &Path) -> States {
    let Some((kind, _root)) = detect(dir) else {
        return States::default();
    };
    let states = match kind {
        VcsKind::Git => git_states(dir),
        VcsKind::Svn => svn_states(dir),
    };
    Arc::new(
        states
            .into_iter()
            .map(|(name, status)| (Arc::from(name), (kind, status)))
            .collect(),
    )
}

/// Runs `program args` in `dir`, returning its stdout (capped), or `None` when it can't
/// start, fails, or outruns [`TIME_LIMIT`].
fn run(dir: &Path, program: &str, args: &[&str]) -> Option<Vec<u8>> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("SVN_SSH", "");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    // Read on a thread: a full pipe would block the child while we wait for it.
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout
            .by_ref()
            .take((OUTPUT_CAP + 1) as u64)
            .read_to_end(&mut out);
        out
    });
    let deadline = Instant::now() + TIME_LIMIT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let out = reader.join().ok()?;
    // A capped read means the child may still be writing; its states are partial either way.
    status
        .filter(|s| s.success() || out.len() > OUTPUT_CAP)
        .map(|_| out)
}

/// Folds `status` for the path `rel` (relative to the folder shown, `/`-separated) into the
/// state of its first component: the item itself, or the folder here that holds it.
fn fold(states: &mut HashMap<String, VcsStatus>, rel: &str, status: VcsStatus) {
    let rel = rel.trim_end_matches('/');
    if rel.is_empty() || rel == "." {
        return;
    }
    let first = rel.split('/').next().unwrap_or(rel);
    if first == ".git" || first == ".svn" {
        return;
    }
    states
        .entry(first.to_owned())
        .and_modify(|s| *s = s.worst(status))
        .or_insert(status);
}

/// Git states of `dir`'s items: `git status` for what changed, `git ls-files` for what is
/// tracked and clean. Status paths come back relative to the repository root, so the
/// folder's prefix in it is stripped first.
fn git_states(dir: &Path) -> HashMap<String, VcsStatus> {
    let base = [
        "--no-optional-locks",
        "-c",
        "core.fsmonitor=false",
        "-c",
        "core.hooksPath=",
    ];
    let prefix = run(
        dir,
        "git",
        &[&base[..], &["rev-parse", "--show-prefix"]].concat(),
    )
    .map(|out| String::from_utf8_lossy(&out).trim().to_owned())
    .unwrap_or_default();
    let mut states = HashMap::new();
    // Tracked first, so a change below folds over the clean it starts from.
    if let Some(out) = run(
        dir,
        "git",
        &[&base[..], &["ls-files", "-z", "--", "."]].concat(),
    ) {
        for path in out.split(|b| *b == 0) {
            fold(
                &mut states,
                &String::from_utf8_lossy(path),
                VcsStatus::Clean,
            );
        }
    }
    let Some(out) = run(
        dir,
        "git",
        &[
            &base[..],
            &[
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=normal",
                "--",
                ".",
            ],
        ]
        .concat(),
    ) else {
        return states;
    };
    let mut records = out.split(|b| *b == 0);
    while let Some(record) = records.next() {
        if record.len() < 4 {
            continue;
        }
        let (x, y) = (record[0] as char, record[1] as char);
        let path = String::from_utf8_lossy(&record[3..]).into_owned();
        // A rename or copy is followed by its old path as a record of its own.
        if x == 'R' || x == 'C' {
            let _ = records.next();
        }
        let Some(rel) = path.strip_prefix(&prefix) else {
            continue;
        };
        fold(&mut states, rel, git_status(x, y));
    }
    states
}

/// One porcelain XY pair as a badge state.
fn git_status(x: char, y: char) -> VcsStatus {
    match (x, y) {
        ('?', '?') => VcsStatus::Untracked,
        ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => VcsStatus::Conflict,
        ('A', _) => VcsStatus::Added,
        // Deleted from disk: the item itself is gone, so this speaks for its folder.
        ('D', _) | (_, 'D') => VcsStatus::Modified,
        _ => VcsStatus::Modified,
    }
}

/// SVN states of `dir`'s items from `svn status -v`: every versioned item is listed (clean
/// ones with a blank status), unversioned ones with `?`, ignored ones with `I` (skipped).
/// Paths come back relative to `dir`.
fn svn_states(dir: &Path) -> HashMap<String, VcsStatus> {
    let mut states = HashMap::new();
    let Some(out) = run(
        dir,
        "svn",
        &["status", "-v", "--non-interactive", "--", "."],
    ) else {
        return states;
    };
    for line in String::from_utf8_lossy(&out).lines() {
        // Columns: status, props, locked, history, switched, lock, tree-conflict, then the
        // working revision, last-changed revision and author, then the path. The path is
        // what follows the author; finding it by fields would break on spaces in names, so
        // it is taken from the fixed columns when they line up, else the last field run.
        if line.len() < 9 {
            continue;
        }
        let status = match svn_status(line.as_bytes()[0] as char, line.as_bytes()[6] as char) {
            Some(status) => status,
            None => continue,
        };
        let Some(path) = svn_path(line) else {
            continue;
        };
        fold(&mut states, &path.replace('\\', "/"), status);
    }
    states
}

/// The path of an `svn status -v` line: after the three revision/author fields. Their widths
/// vary, so the fields are skipped by whitespace from column 8; a path with spaces survives
/// because everything after the author is the path.
fn svn_path(line: &str) -> Option<String> {
    let rest = line.get(8..)?;
    let mut fields = 0;
    let mut at = 0;
    let bytes = rest.as_bytes();
    while fields < 3 && at < bytes.len() {
        while at < bytes.len() && bytes[at] == b' ' {
            at += 1;
        }
        while at < bytes.len() && bytes[at] != b' ' {
            at += 1;
        }
        fields += 1;
    }
    let path = rest.get(at..)?.trim_start();
    // The folder itself is listed as "."; its state speaks for nothing here.
    (!path.is_empty() && path != ".").then(|| path.to_owned())
}

/// One SVN status letter (and the tree-conflict column) as a badge state; `None` for
/// ignored items, which get no badge.
fn svn_status(letter: char, tree_conflict: char) -> Option<VcsStatus> {
    if tree_conflict == 'C' {
        return Some(VcsStatus::Conflict);
    }
    Some(match letter {
        ' ' => VcsStatus::Clean,
        'M' | 'R' | 'D' => VcsStatus::Modified,
        'A' => VcsStatus::Added,
        '?' => VcsStatus::Untracked,
        '!' => VcsStatus::Missing,
        'C' => VcsStatus::Conflict,
        'I' | 'X' => return None,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_shows_the_worst_state_inside_it() {
        let mut states = HashMap::new();
        fold(&mut states, "docs/clean.txt", VcsStatus::Clean);
        fold(&mut states, "docs/changed.txt", VcsStatus::Modified);
        fold(&mut states, "docs/new.txt", VcsStatus::Untracked);
        fold(&mut states, "top.txt", VcsStatus::Clean);
        fold(&mut states, ".git/config", VcsStatus::Modified);
        assert_eq!(states.get("docs"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("top.txt"), Some(&VcsStatus::Clean));
        assert!(!states.contains_key(".git"));
    }

    #[test]
    fn git_porcelain_pairs_map_to_badges() {
        assert_eq!(git_status('?', '?'), VcsStatus::Untracked);
        assert_eq!(git_status('A', ' '), VcsStatus::Added);
        assert_eq!(git_status(' ', 'M'), VcsStatus::Modified);
        assert_eq!(git_status('M', 'M'), VcsStatus::Modified);
        assert_eq!(git_status(' ', 'D'), VcsStatus::Modified);
        assert_eq!(git_status('U', 'U'), VcsStatus::Conflict);
        assert_eq!(git_status('A', 'A'), VcsStatus::Conflict);
    }

    #[test]
    fn svn_letters_map_to_badges() {
        assert_eq!(svn_status(' ', ' '), Some(VcsStatus::Clean));
        assert_eq!(svn_status('M', ' '), Some(VcsStatus::Modified));
        assert_eq!(svn_status('A', ' '), Some(VcsStatus::Added));
        assert_eq!(svn_status('?', ' '), Some(VcsStatus::Untracked));
        assert_eq!(svn_status('!', ' '), Some(VcsStatus::Missing));
        assert_eq!(svn_status('C', ' '), Some(VcsStatus::Conflict));
        assert_eq!(svn_status(' ', 'C'), Some(VcsStatus::Conflict));
        assert_eq!(svn_status('I', ' '), None);
    }

    #[test]
    fn svn_paths_survive_spaces() {
        let line = "M              123      120 jun        my file.txt";
        assert_eq!(svn_path(line).as_deref(), Some("my file.txt"));
        let clean = "               123      120 jun        docs/inner.txt";
        assert_eq!(svn_path(clean).as_deref(), Some("docs/inner.txt"));
        let root = "               123      120 jun        .";
        assert_eq!(svn_path(root), None);
    }

    /// A real repository: tracked-clean, modified, staged-new and untracked items, and a
    /// folder speaking for a change inside it. Skipped where git isn't installed.
    #[test]
    fn git_states_of_a_real_repository() {
        let dir = std::env::temp_dir().join(format!("tetra-vcs-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(&dir)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .output()
        };
        if git(&["init", "-q"]).map_or(true, |o| !o.status.success()) {
            return;
        }
        std::fs::write(dir.join("clean.txt"), "a").unwrap();
        std::fs::write(dir.join("changed.txt"), "a").unwrap();
        std::fs::write(dir.join("docs/inner.txt"), "a").unwrap();
        git(&["add", "."]).unwrap();
        git(&[
            "-c",
            "user.email=a@b",
            "-c",
            "user.name=a",
            "commit",
            "-qm",
            "x",
        ])
        .unwrap();
        std::fs::write(dir.join("changed.txt"), "b").unwrap();
        std::fs::write(dir.join("docs/inner.txt"), "b").unwrap();
        std::fs::write(dir.join("staged.txt"), "a").unwrap();
        git(&["add", "staged.txt"]).unwrap();
        std::fs::write(dir.join("new.txt"), "a").unwrap();

        let states = git_states(&dir);
        assert_eq!(states.get("clean.txt"), Some(&VcsStatus::Clean));
        assert_eq!(states.get("changed.txt"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("docs"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("staged.txt"), Some(&VcsStatus::Added));
        assert_eq!(states.get("new.txt"), Some(&VcsStatus::Untracked));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

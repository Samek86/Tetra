//! Git and SVN working-copy states of the current folder's items, for the badges after the
//! names, like the cloud badges (`cloud.rs`) and TortoiseGit/TortoiseSVN's overlays.
//!
//! - The nearest `.git` or `.svn` marker at or above the folder decides which system speaks
//!   for it; a folder in neither costs one `exists` check per ancestor and nothing more.
//! - Read on a background thread once the listing completes, and again when it changes (the
//!   watcher reports edits, which is when states change), at most every [`RESCAN_GAP`]. A
//!   change that lands while a read runs or inside the gap is read again once the gap
//!   passes, never dropped: dropping it left the old badges up (a resolved conflict still
//!   showing × on a now modified or added item) until some unrelated render. States also
//!   change without the listing changing — a commit, add or resolve in TortoiseSVN, an edit
//!   deep inside a subfolder — so a folder in a working copy is read again when a render
//!   finds the last read older than [`REFRESH_AFTER`]. Only local folders, like thumbnails.
//! - The state comes from the system's own command (`git status`, `svn status --xml`), never
//!   from parsing `.git`/`.svn` internals: the command is the only reader that stays right
//!   across versions. SVN's text form is written in the system code page on Windows, so a
//!   non-ASCII name would not match; the XML form is always UTF-8. Two reads: immediate
//!   children (clean ones included), then a recursive read of what changed, folded so a
//!   change deep below still marks its folder. Commands run without a shell, with prompts
//!   disabled, a time limit and an output cap, so a huge or broken working copy can't stall
//!   the pane. Git is also told not to run the repository's fsmonitor or hooks for a mere
//!   status read.
//! - The records must not lead to a server: a `.git` file (or `commondir`, a config include, an
//!   alternates file) naming a UNC or device path would make merely opening the folder connect
//!   to that server (SMB credentials and all) once `git` followed it, so such a working copy
//!   gets no badges ([`git_records_ok`]). A path the records name is only gone to on this PC, or
//!   on the share the working copy is on.
//! - A folder's badge is the worst state inside it, so a modified file deep below still
//!   shows on the folder here, as Tortoise does. Tracked items with nothing to report are
//!   clean; ignored items get no badge, as in Explorer's overlays they would be noise.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Context, Task};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use super::{AppEvent, Explorer, spawn_thread};

/// Shortest time between two reads of the same folder while it keeps changing.
const RESCAN_GAP: Duration = Duration::from_millis(500);
/// How old a working copy folder's states may get before a render reads them again even
/// though the listing did not change: commits, adds and resolves made in another client,
/// and edits deep inside a subfolder, move no listing version here.
const REFRESH_AFTER: Duration = Duration::from_secs(15);
/// How long one status command may run before it is killed. Output read by then is kept.
const TIME_LIMIT: Duration = Duration::from_secs(5);
/// Most output read from one status command. 16 MiB covers `git ls-files` of a large
/// repository; past it the read stops and the states are partial, which still beats none.
/// The buffer is transient, so a huge working copy can't flood memory.
const OUTPUT_CAP: usize = 16 * 1024 * 1024;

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
    /// Last read finished at, for [`RESCAN_GAP`] and [`REFRESH_AFTER`].
    last_scan: Option<Instant>,
    /// The render owed once [`RESCAN_GAP`] passes, so a change inside the gap is read.
    rescan: Option<Task<()>>,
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
        // States older than REFRESH_AFTER are read again even at the same listing version:
        // another client's commit/add/resolve and deep edits move no version here. Only a
        // folder already known to be in a working copy (it has states) pays for that.
        let stale = !self.vcs.states.is_empty()
            && self
                .vcs
                .last_scan
                .is_some_and(|last| last.elapsed() >= REFRESH_AFTER);
        if !model.complete
            || self.vcs.inflight
            || (self.vcs.version == Some(model.version) && !stale)
        {
            return;
        }
        if let Some(last) = self.vcs.last_scan
            && last.elapsed() < RESCAN_GAP
        {
            // The listing keeps changing; read again once the gap passes. The render that
            // moved the version may be the last one for a while, so owe one explicitly —
            // without it the change was dropped and the old badges stayed up.
            if self.vcs.rescan.is_none() {
                let wait = RESCAN_GAP.saturating_sub(last.elapsed());
                self.vcs.rescan = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(wait).await;
                    let _ = this.update(cx, |this, cx| {
                        this.vcs.rescan = None;
                        cx.notify();
                    });
                }));
            }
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
        }
        // Repaint either way: the listing may have changed again while reading, and that
        // change's render was turned away by `inflight`. Without this repaint (which
        // schedules the gap timer in `sync_vcs_states`) the newer states were never read
        // and the badges from before the change stayed up.
        cx.notify();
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
    let Some((kind, root)) = detect(dir) else {
        return States::default();
    };
    let records_ok = match kind {
        VcsKind::Git => git_records_ok(&root),
        VcsKind::Svn => !link_leads_elsewhere(&root, &root.join(".svn")),
    };
    if !records_ok {
        log::info!(
            "no version-control badges for {}: its records lead to a server",
            dir.display()
        );
        return States::default();
    }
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

/// The volume `path` is on, for comparing: a drive (`c:`) or a share (`\\\\server\\share`),
/// lowercased; empty for a device path or a relative one.
fn volume_key(path: &Path) -> String {
    use std::path::{Component, Prefix};
    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => {
                format!("{}:", char::from(drive).to_ascii_lowercase())
            }
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => format!(
                r"\\{}\\{}",
                server.to_string_lossy().to_lowercase(),
                share.to_string_lossy().to_lowercase()
            ),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Where a record naming `named` (relative to `from`) leads, if it may be gone to from the
/// working copy at `root`: on the same volume as `root`, or on a local drive. A server or a
/// device path is refused: opening the folder must not connect anywhere.
fn led(root: &Path, from: &Path, named: &str) -> Option<PathBuf> {
    let to = arke_core::path::normalize(&from.join(named));
    let volume = volume_key(&to);
    if !volume.is_empty() && volume == volume_key(root) {
        return Some(to);
    }
    use std::path::{Component, Prefix};
    let drive = matches!(
        to.components().next(),
        Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
    );
    (drive && !arke_core::fs::is_network_path(&to)).then_some(to)
}

/// Whether `path` is a link (symlink or junction) whose target leads to a server from `root`.
/// The target is read, never followed.
fn link_leads_elsewhere(root: &Path, path: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    if !meta.file_type().is_symlink() {
        return false;
    }
    match std::fs::read_link(path) {
        Ok(target) => led(
            root,
            path.parent().unwrap_or(root),
            &target.to_string_lossy(),
        )
        .is_none(),
        Err(_) => true,
    }
}

/// The first `cap` bytes of `path` as text; `None` when it can't be read.
fn read_capped(path: &Path, cap: u64) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(cap).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether `git` may be run in the working copy at `root`: its records (the `.git` file or
/// folder, `commondir`, config includes, object alternates) name nothing on a server or a
/// device. What can't be read refuses too: no badges beats a connection nobody asked for.
fn git_records_ok(root: &Path) -> bool {
    let git = root.join(".git");
    if link_leads_elsewhere(root, &git) {
        return false;
    }
    let records = if git.is_dir() {
        git
    } else {
        let Some(text) = read_capped(&git, 64 * 1024) else {
            return false;
        };
        let Some(named) = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("gitdir:"))
            .map(str::trim)
        else {
            return false;
        };
        let Some(records) = led(root, root, named) else {
            return false;
        };
        if link_leads_elsewhere(root, &records) {
            return false;
        }
        records
    };
    // A further working copy shares the repository's objects, branches and settings. The
    // records' own files are checked for links first: reading one that leads to a server would
    // connect to it before git ever ran.
    let commondir = records.join("commondir");
    if link_leads_elsewhere(root, &commondir) {
        return false;
    }
    let shared = match read_capped(&commondir, 64 * 1024) {
        Some(to) => match led(root, &records, to.trim()) {
            Some(shared) => shared,
            None => return false,
        },
        // There, but unreadable: git would try it too.
        None if std::fs::symlink_metadata(&commondir).is_ok() => return false,
        None => records.clone(),
    };
    if link_leads_elsewhere(root, &shared)
        || link_leads_elsewhere(root, &shared.join("config"))
        || link_leads_elsewhere(root, &shared.join("objects"))
        || link_leads_elsewhere(root, &shared.join("objects/info/alternates"))
    {
        return false;
    }
    // Config includes are read by every git command; alternates are read for objects.
    if let Some(config) = read_capped(&shared.join("config"), 1024 * 1024)
        && !config_includes_ok(root, &shared, &config)
    {
        return false;
    }
    if let Some(alternates) = read_capped(&shared.join("objects/info/alternates"), 64 * 1024) {
        for line in alternates.lines() {
            let line = line.trim();
            if !line.is_empty()
                && !line.starts_with('#')
                && led(root, &shared.join("objects"), line).is_none()
            {
                return false;
            }
        }
    }
    true
}

/// Whether every `[include]`/`[includeIf]` path in `config` may be gone to from `root`.
/// Relative includes are relative to the config's folder (`shared`).
fn config_includes_ok(root: &Path, shared: &Path, config: &str) -> bool {
    let mut including = false;
    for line in config.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            let section = line
                .trim_start_matches('[')
                .split([' ', '"', ']'])
                .next()
                .unwrap_or_default()
                .to_ascii_lowercase();
            including = section == "include" || section == "includeif";
            continue;
        }
        if !including {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("path") {
            continue;
        }
        let value = value.trim().trim_matches('"');
        // `~/...` is the user's own config on this PC.
        if value.starts_with("~/") || value.starts_with("~\\") {
            continue;
        }
        if led(root, shared, value).is_none() {
            return false;
        }
    }
    true
}

/// Runs `program args` in `dir`, returning its stdout (capped). `None` when it can't start,
/// or it fails before much was read. Output cut off by the cap or [`TIME_LIMIT`] is kept:
/// partial states beat none.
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
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let out = reader.join().ok()?;
                // Success, or a read that hit the cap (the child may still have been writing).
                return (status.success() || out.len() > OUTPUT_CAP).then_some(out);
            }
            // Still running, and the reader is too: wait, unless the time limit has passed.
            Ok(None) if !reader.is_finished() && Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            // The reader finished (EOF, or the cap and a child blocked on the pipe) while the
            // child is still alive, the time limit passed, or the child can no longer be
            // waited on. Kill so we don't sit out the limit, and keep a non-empty read.
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                let out = reader.join().ok()?;
                return (!out.is_empty()).then_some(out);
            }
        }
    }
}

/// Folds `state` for the path `rel` (relative to the folder shown, `/`-separated) into the
/// state of its first component: the item itself, or the folder here that holds it.
fn fold(states: &mut HashMap<String, VcsStatus>, rel: &str, state: VcsStatus) {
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
        .and_modify(|s| *s = s.worst(state))
        .or_insert(state);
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
    .map_or_default(|out| String::from_utf8_lossy(&out).trim().to_owned());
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
        // Anything else changed; a deletion speaks for its folder, the item being gone.
        _ => VcsStatus::Modified,
    }
}

/// SVN states of `dir`'s items from `svn status --xml` (always UTF-8; the text form is the
/// system code page on Windows, so a non-ASCII name would not match). Two reads, the second
/// folded over the first so the worst state wins:
///
/// - `-v --depth immediates` lists every immediate child, clean ones included.
/// - the default depth lists only what changed, recursively, so a change deep below still
///   marks its folder here.
fn svn_states(dir: &Path) -> HashMap<String, VcsStatus> {
    let mut states = HashMap::new();
    let immediate = [
        "status",
        "-v",
        "--depth",
        "immediates",
        "--xml",
        "--non-interactive",
        "--",
        ".",
    ];
    let changed = ["status", "--xml", "--non-interactive", "--", "."];
    if let Some(out) = run(dir, "svn", &immediate) {
        svn_fold(&mut states, &out);
    }
    if let Some(out) = run(dir, "svn", &changed) {
        svn_fold(&mut states, &out);
    }
    states
}

/// Folds every complete `<entry>` of an `svn status --xml` document into `states`. A document
/// cut off by the output cap keeps the entries read so far; the unfinished tail is dropped.
fn svn_fold(states: &mut HashMap<String, VcsStatus>, xml: &[u8]) {
    let mut reader = Reader::from_reader(xml);
    let mut path = None;
    let mut item = None;
    let mut props = None;
    let mut tree_conflict = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().as_ref() == "entry" => {
                path = attr(&e, "path");
                item = None;
                props = None;
                tree_conflict = false;
            }
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().as_ref() == "wc-status" => {
                item = attr(&e, "item");
                props = attr(&e, "props");
                // A tree conflict is this attribute in status XML (the `<tree-conflict>`
                // element belongs to `svn info --xml`); the victim's item still reads
                // added/modified/deleted, so without it the conflict showed as that.
                tree_conflict = attr(&e, "tree-conflicted").as_deref() == Some("true");
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "entry" => {
                if let Some(path) = path.take()
                    && let Some(state) =
                        svn_status(item.as_deref(), props.as_deref(), tree_conflict)
                {
                    // Windows svn writes `\` between components; fold wants `/`.
                    fold(states, &path.replace('\\', "/"), state);
                }
                item = None;
                props = None;
                tree_conflict = false;
            }
            // End of the document, or a cut-off tail. Either way the entries already folded stay.
            Ok(Event::Eof) | Err(_) => break,
            Ok(_) => {}
        }
    }
}

/// One `<wc-status item props tree-conflicted>` as a badge state. Ignored items, `none`
/// and anything unrecognized get no badge.
fn svn_status(item: Option<&str>, props: Option<&str>, tree_conflict: bool) -> Option<VcsStatus> {
    // A tree or property conflict speaks over the item's own state: svn still reports the
    // victim as added/modified/deleted, and a property conflict can sit on a modified file.
    if tree_conflict || props == Some("conflicted") {
        return match item {
            Some("ignored" | "none") | None => None,
            Some(_) => Some(VcsStatus::Conflict),
        };
    }
    Some(match item? {
        // A clean entry can still have a property change.
        "normal" => match props {
            Some("modified") => VcsStatus::Modified,
            _ => VcsStatus::Clean,
        },
        // A content change, or a working copy svn could not finish reading.
        "modified" | "merged" | "replaced" | "deleted" | "obstructed" | "incomplete" => {
            VcsStatus::Modified
        }
        "added" => VcsStatus::Added,
        "unversioned" => VcsStatus::Untracked,
        "missing" => VcsStatus::Missing,
        "conflicted" => VcsStatus::Conflict,
        // The external itself is present; a change inside it arrives in the recursive read.
        "external" => VcsStatus::Clean,
        _ => return None,
    })
}

/// An attribute by local name, unescaped. The prefix is ignored.
fn attr(e: &BytesStart, name: &str) -> Option<String> {
    let mut attrs = e.attributes();
    attrs.with_checks(false);
    attrs
        .flatten()
        .find(|a| a.key.local_name().as_ref() == name)
        .and_then(|a| {
            a.normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(std::borrow::Cow::into_owned)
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

    /// A `.git` file, `commondir`, config include or alternates naming a server is refused, so
    /// opening the folder never connects to it; local records pass.
    #[test]
    #[cfg_attr(not(windows), ignore = "Windows paths")]
    fn records_leading_to_a_server_are_refused() {
        let root = Path::new(r"C:\w\repo");
        for named in [
            r"\\evil\share\repo.git",
            "//evil/share/repo.git",
            r"\\?\UNC\evil\share\repo.git",
            r"\\.\C:\repo.git",
            r"\\?\GLOBALROOT\Device\repo.git",
        ] {
            assert!(led(root, root, named).is_none(), "{named}");
        }
        for named in [
            r"..\.git\modules\x",
            r"D:\repos\x.git",
            r"\\?\D:\repos\x.git",
        ] {
            assert!(led(root, root, named).is_some(), "{named}");
        }
        // The same share the working copy is on may be gone to.
        let on_share = Path::new(r"\\nas\docs\repo");
        assert!(led(on_share, on_share, r"\\NAS\Docs\repo.git").is_some());
        assert!(led(on_share, on_share, r"\\other\docs\repo.git").is_none());

        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join(".git"), r"gitdir: \\evil\share\repo.git").unwrap();
        assert!(!git_records_ok(&repo));
        assert!(scan(&repo).is_empty(), "no badges, and no git run");

        // A plain local repository, and a submodule's records beside it.
        let records = dir.path().join("records");
        std::fs::create_dir_all(records.join("objects/info")).unwrap();
        std::fs::write(repo.join(".git"), format!("gitdir: {}", records.display())).unwrap();
        assert!(git_records_ok(&repo));
        std::fs::write(records.join("commondir"), r"\\evil\share\common").unwrap();
        assert!(!git_records_ok(&repo));
        std::fs::remove_file(records.join("commondir")).unwrap();
        std::fs::write(
            records.join("config"),
            "[include]\n\tpath = \\\\evil\\share\\config\n",
        )
        .unwrap();
        assert!(!git_records_ok(&repo));
        std::fs::write(records.join("config"), "[include]\n\tpath = ~/.gitconfig\n").unwrap();
        assert!(git_records_ok(&repo));
        std::fs::write(
            records.join("objects/info/alternates"),
            "\\\\evil\\share\\objects\n",
        )
        .unwrap();
        assert!(!git_records_ok(&repo));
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
    fn svn_xml_entries_map_to_badges() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<status>
<target path=".">
  <entry path="01_管理資料">
    <wc-status item="normal" revision="1" props="none">
      <commit revision="1"><author>jun</author><date>2020-01-01T00:00:00.000000Z</date></commit>
    </wc-status>
  </entry>
  <entry path="CLAUDE.md">
    <wc-status item="unversioned" props="none"/>
  </entry>
  <entry path="my file.txt">
    <wc-status item="added" props="none"></wc-status>
  </entry>
  <entry path="extdir">
    <wc-status item="external" props="none"></wc-status>
  </entry>
  <entry path="props.txt">
    <wc-status item="normal" props="modified"></wc-status>
  </entry>
  <entry path="props-conflict.txt">
    <wc-status item="normal" props="conflicted"></wc-status>
  </entry>
  <entry path="conflict.txt">
    <wc-status item="normal" props="none" revision="1" tree-conflicted="true">
    </wc-status>
  </entry>
  <entry path="resurrected.txt">
    <wc-status item="added" props="none" tree-conflicted="true"></wc-status>
  </entry>
  <entry path="both.txt">
    <wc-status item="modified" props="conflicted" revision="1"></wc-status>
  </entry>
  <entry path="gone.txt">
    <wc-status item="missing" props="none"></wc-status>
  </entry>
  <entry path="skip.me">
    <wc-status item="ignored" props="none"></wc-status>
  </entry>
  <entry path="none.txt">
    <wc-status item="none" props="none"></wc-status>
  </entry>
  <entry path=".">
    <wc-status item="normal" revision="1" props="none"></wc-status>
  </entry>
  <entry path="docs\inner.txt">
    <wc-status item="modified" props="none"></wc-status>
  </entry>
  <entry path="a&amp;b.txt">
    <wc-status item="unversioned" props="none"></wc-status>
  </entry>
</target>
</status>"#;
        let mut states = HashMap::new();
        svn_fold(&mut states, xml.as_bytes());
        assert_eq!(states.get("01_管理資料"), Some(&VcsStatus::Clean));
        assert_eq!(states.get("CLAUDE.md"), Some(&VcsStatus::Untracked));
        assert_eq!(states.get("my file.txt"), Some(&VcsStatus::Added));
        assert_eq!(states.get("extdir"), Some(&VcsStatus::Clean));
        assert_eq!(states.get("props.txt"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("props-conflict.txt"), Some(&VcsStatus::Conflict));
        assert_eq!(states.get("conflict.txt"), Some(&VcsStatus::Conflict));
        // A tree-conflict victim still reads added, a property conflict can sit on a
        // modified file: both are conflicts, not added/modified.
        assert_eq!(states.get("resurrected.txt"), Some(&VcsStatus::Conflict));
        assert_eq!(states.get("both.txt"), Some(&VcsStatus::Conflict));
        assert_eq!(states.get("gone.txt"), Some(&VcsStatus::Missing));
        assert!(!states.contains_key("skip.me"));
        assert!(!states.contains_key("none.txt"));
        assert!(!states.contains_key("."));
        assert_eq!(states.get("docs"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("a&b.txt"), Some(&VcsStatus::Untracked));
        // The recursive read folds over the immediate one: a change below wins.
        svn_fold(
            &mut states,
            r#"<status><entry path="01_管理資料/deep.txt"><wc-status item="modified" props="none"></wc-status></entry></status>"#
                .as_bytes(),
        );
        assert_eq!(states.get("01_管理資料"), Some(&VcsStatus::Modified));
    }

    #[test]
    fn svn_xml_keeps_complete_entries_when_cut_off() {
        // `half.txt`'s wc-status is complete but its entry never closes; `cut.txt` is mid-tag.
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<status><target path=".">
<entry path="done.txt"><wc-status item="added" props="none"></wc-status></entry>
<entry path="also.txt"><wc-status item="unversioned" props="none"></wc-status></entry>
<entry path="half.txt"><wc-status item="missing" props="none"></wc-status>
<entry path="cut.txt"><wc-status item="modif"#;
        let mut states = HashMap::new();
        svn_fold(&mut states, xml.as_bytes());
        assert_eq!(states.get("done.txt"), Some(&VcsStatus::Added));
        assert_eq!(states.get("also.txt"), Some(&VcsStatus::Untracked));
        assert!(!states.contains_key("half.txt"));
        assert!(!states.contains_key("cut.txt"));
        assert_eq!(states.len(), 2);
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

    /// A real working copy: a non-ASCII folder, a clean file, an unversioned file, and a folder
    /// speaking for a change inside it. Skipped where svn isn't installed.
    #[test]
    fn svn_states_of_a_real_working_copy() {
        if Command::new("svn")
            .arg("--version")
            .output()
            .map_or(true, |o| !o.status.success())
            || Command::new("svnadmin")
                .arg("--version")
                .output()
                .map_or(true, |o| !o.status.success())
        {
            return;
        }
        let base = std::env::temp_dir().join(format!("tetra-svn-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let repo = base.join("repo");
        let wc = base.join("wc");
        let repo_s = repo.display().to_string();
        let wc_s = wc.display().to_string();
        let svn = |args: &[&str], dir: Option<&Path>| {
            let mut cmd = Command::new("svn");
            cmd.args(args).env("LANG", "C.UTF-8");
            if let Some(dir) = dir {
                cmd.current_dir(dir);
            }
            let out = cmd.output().unwrap();
            assert!(
                out.status.success(),
                "svn {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        let created = Command::new("svnadmin")
            .args(["create", &repo_s])
            .output()
            .unwrap();
        assert!(
            created.status.success(),
            "svnadmin create: {}",
            String::from_utf8_lossy(&created.stderr)
        );
        let url = format!("file://{repo_s}");
        svn(&["checkout", "--non-interactive", &url, &wc_s], None);
        std::fs::create_dir_all(wc.join("01_管理資料")).unwrap();
        std::fs::create_dir_all(wc.join("02_資料")).unwrap();
        std::fs::write(wc.join("README.md"), "a").unwrap();
        std::fs::write(wc.join("tools"), "a").unwrap();
        std::fs::write(wc.join("01_管理資料").join("inner.txt"), "a").unwrap();
        std::fs::write(wc.join("02_資料").join("keep.txt"), "a").unwrap();
        svn(&["add", "--force", "--non-interactive", "."], Some(&wc));
        svn(
            &[
                "commit",
                "-m",
                "x",
                "--non-interactive",
                "--username",
                "tetra",
            ],
            Some(&wc),
        );
        std::fs::write(wc.join("01_管理資料").join("inner.txt"), "b").unwrap();
        std::fs::write(wc.join("README.md"), "b").unwrap();
        std::fs::write(wc.join("CLAUDE.md"), "a").unwrap();
        std::fs::create_dir_all(wc.join("03_新規").join("sub")).unwrap();
        std::fs::write(wc.join("03_新規").join("sub").join("new.txt"), "a").unwrap();
        svn(
            &["add", "--force", "--non-interactive", "03_新規"],
            Some(&wc),
        );

        let states = svn_states(&wc);
        assert_eq!(states.get("README.md"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("tools"), Some(&VcsStatus::Clean));
        assert_eq!(states.get("02_資料"), Some(&VcsStatus::Clean));
        assert_eq!(states.get("01_管理資料"), Some(&VcsStatus::Modified));
        assert_eq!(states.get("03_新規"), Some(&VcsStatus::Added));
        assert_eq!(states.get("CLAUDE.md"), Some(&VcsStatus::Untracked));
        let _ = std::fs::remove_dir_all(&base);
    }
}

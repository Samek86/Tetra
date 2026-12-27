//! Which programs have a file or folder open, so the user can close them and retry a delete
//! or rename. Windows looks with the Restart Manager first (`windows/inuse.rs`) and fills
//! gaps with a system handle scan; other systems report that the check is not available.
//!
//! Path matching, PID dedupe and the protected-process list live here so they can be tested
//! without Windows.

use std::path::{Path, PathBuf};

use crate::types::{LockActionError, LockHolder, LockReport};

/// PIDs Windows never lets a user process end, and Tetra itself.
const PROTECTED_PIDS: &[u32] = &[0, 4];

/// Process file names that must never be ended from the lock-check dialog.
const PROTECTED_NAMES: &[&str] = &[
    "registry",
    "system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
    "svchost.exe",
    "fontdrvhost.exe",
    "dwm.exe",
    "memory compression",
    "msmpeng.exe",
    "searchindexer.exe",
    "audiodg.exe",
    "conhost.exe",
    "wmiprvse.exe",
];

/// Normalizes a Windows path for comparison: `/` to `\`, strip `\\?\`, drop a trailing slash
/// except on a drive root (`C:\`).
#[must_use]
pub fn normalize_path(path: &str) -> String {
    let mut path = path.trim_end_matches('\0').replace('/', "\\");
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        path = format!(r"\\{rest}");
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        path = rest.to_owned();
    }
    while path.len() > 3 && path.ends_with('\\') {
        path.pop();
    }
    path
}

/// Whether `candidate` is `target`, or (when `target` is a folder) a path inside it.
/// Comparison is case-insensitive, as Windows paths are.
#[must_use]
pub fn path_matches(target: &str, candidate: &str, target_is_dir: bool) -> bool {
    let target = normalize_path(target);
    let candidate = normalize_path(candidate);
    if target.is_empty() || candidate.is_empty() {
        return false;
    }
    if eq_ignore_case(&target, &candidate) {
        return true;
    }
    if !target_is_dir {
        return false;
    }
    let prefix = if target.ends_with('\\') {
        target
    } else {
        format!("{target}\\")
    };
    // Compare in lowercase so a mixed-case Unicode path cannot split a character
    // when the prefix length is applied to the original bytes.
    candidate.to_lowercase().starts_with(&prefix.to_lowercase())
}

fn eq_ignore_case(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right) || left.to_lowercase() == right.to_lowercase()
}

/// Whether this PID is one Windows reserves (Idle, System).
#[must_use]
pub fn is_protected_pid(pid: u32) -> bool {
    PROTECTED_PIDS.contains(&pid)
}

/// Whether this process file name is on the protected list.
#[must_use]
pub fn is_protected_name(name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() {
        return false;
    }
    PROTECTED_NAMES
        .iter()
        .any(|protected| name.eq_ignore_ascii_case(protected))
}

/// Whether the lock-check dialog must refuse to end this process.
#[must_use]
pub fn is_protected(pid: u32, exe: &str, is_self: bool) -> bool {
    // The flag alone is not trusted: a report from the elevated helper marks the helper,
    // not this process, as itself.
    is_self || pid == std::process::id() || is_protected_pid(pid) || is_protected_name(exe)
}

/// Whether the live process is the one that was listed: creation time must be known and
/// match, and the exe name must match when both sides have one.
#[must_use]
pub fn same_process(
    listed_created: u64,
    live_created: u64,
    listed_exe: &str,
    live_exe: &str,
) -> bool {
    if listed_created == 0 || live_created == 0 || listed_created != live_created {
        return false;
    }
    listed_exe.is_empty() || live_exe.is_empty() || listed_exe.eq_ignore_ascii_case(live_exe)
}

/// One holder per PID. When two records share a PID, keep the richer one (a locked path, a
/// user, handle values) and union the handle lists.
#[must_use]
pub fn dedupe_by_pid(holders: Vec<LockHolder>) -> Vec<LockHolder> {
    let mut out: Vec<LockHolder> = Vec::new();
    for holder in holders {
        if let Some(existing) = out.iter_mut().find(|h| h.pid == holder.pid) {
            if existing.created != 0 && holder.created != 0 && existing.created != holder.created {
                // The PID was reused between the two lookups: the later record is the
                // process that exists now, and the earlier one's handles are not its.
                *existing = holder;
            } else {
                merge_into(existing, holder);
            }
        } else {
            out.push(holder);
        }
    }
    out
}

fn merge_into(into: &mut LockHolder, from: LockHolder) {
    if into.app.is_empty() && !from.app.is_empty() {
        into.app = from.app;
    }
    if into.exe.is_empty() && !from.exe.is_empty() {
        into.exe = from.exe;
    }
    if into.user.is_empty() && !from.user.is_empty() {
        into.user = from.user;
    }
    if into.locked_path.as_os_str().is_empty() && !from.locked_path.as_os_str().is_empty() {
        into.locked_path = from.locked_path;
    }
    if into.created == 0 && from.created != 0 {
        into.created = from.created;
    }
    into.is_self |= from.is_self;
    into.is_system |= from.is_system;
    for handle in from.handles {
        if !into.handles.contains(&handle) {
            into.handles.push(handle);
        }
    }
}

/// Restart Manager results first, then handle-scan extras, one row per PID.
#[must_use]
pub fn merge_holders(primary: Vec<LockHolder>, extra: Vec<LockHolder>) -> Vec<LockHolder> {
    let mut all = primary;
    all.extend(extra);
    dedupe_by_pid(all)
}

/// Programs that have `path` open. Empty holders when nothing is found; `supported` is false
/// off Windows.
#[must_use]
pub fn check(path: &Path) -> LockReport {
    #[cfg(windows)]
    {
        crate::windows::inuse::lock_check(path)
    }
    #[cfg(not(windows))]
    {
        LockReport::unsupported(path.to_path_buf())
    }
}

/// Asks a holder to close, or forces it after the user confirmed. Never ends Tetra, a system
/// process, or a PID whose creation time no longer matches.
pub fn terminate(holder: &LockHolder, force: bool) -> Result<(), LockActionError> {
    if is_protected(holder.pid, &holder.exe, holder.is_self) {
        return Err(LockActionError::Protected);
    }
    #[cfg(windows)]
    {
        crate::windows::inuse_unlock::terminate(holder, force)
    }
    #[cfg(not(windows))]
    {
        let _ = force;
        Err(LockActionError::Unsupported)
    }
}

/// Closes this holder's handles on the locked path without ending the process. Advanced only.
pub fn close_handles(holder: &LockHolder) -> Result<usize, LockActionError> {
    if is_protected(holder.pid, &holder.exe, holder.is_self) {
        return Err(LockActionError::Protected);
    }
    #[cfg(windows)]
    {
        crate::windows::inuse_unlock::close_handles(holder)
    }
    #[cfg(not(windows))]
    {
        Err(LockActionError::Unsupported)
    }
}

/// Writes a lock report as JSON, for the elevated helper. The file must not exist yet:
/// the helper runs elevated, so it must never follow a planted link or overwrite a file.
pub fn write_report(path: &Path, report: &LockReport) -> std::io::Result<()> {
    use std::io::Write as _;
    let json = serde_json::to_vec_pretty(report)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(&json)
}

/// Reads a lock report the elevated helper wrote.
pub fn read_report(path: &Path) -> std::io::Result<LockReport> {
    if std::fs::metadata(path)?.len() > 4 * 1024 * 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "lock report too large",
        ));
    }
    let bytes = std::fs::read(path)?;
    serde_json::from_slice(&bytes)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
}

/// Argument of the elevated helper: `--lock-check-elevated <out.json> <path>`.
pub const ELEVATED_ARG: &str = "--lock-check-elevated";

/// Runs the elevated helper's work: check `target` and write the report to `out`.
pub fn run_elevated_helper(out: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        crate::windows::inuse_scan::enable_debug_privilege();
    }
    let report = check(target);
    write_report(out, &report)
}

/// A lock holder built from the Restart Manager's shorter [`crate::types::Holder`].
#[must_use]
pub fn holder_from_restart(app: String, pid: u32, locked_path: PathBuf) -> LockHolder {
    let exe = String::new();
    LockHolder {
        app,
        exe,
        pid,
        created: 0,
        user: String::new(),
        locked_path,
        is_self: pid == std::process::id(),
        is_system: is_protected_pid(pid),
        handles: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holder(pid: u32, app: &str) -> LockHolder {
        LockHolder {
            app: app.into(),
            exe: format!("{app}.exe"),
            pid,
            created: u64::from(pid),
            user: "user".into(),
            locked_path: PathBuf::from(r"C:\work\a.txt"),
            is_self: false,
            is_system: false,
            handles: vec![u64::from(pid)],
        }
    }

    #[test]
    fn normalize_strips_prefix_and_slash() {
        assert_eq!(normalize_path(r"\\?\C:\Work\A.txt\"), r"C:\Work\A.txt");
        assert_eq!(normalize_path(r"C:/Work/A.txt"), r"C:\Work\A.txt");
        assert_eq!(
            normalize_path(r"\\?\UNC\server\share\f"),
            r"\\server\share\f"
        );
        assert_eq!(normalize_path(r"C:\"), r"C:\");
    }

    #[test]
    fn file_match_is_exact_and_case_insensitive() {
        assert!(path_matches(r"C:\Work\A.txt", r"c:\work\a.txt", false));
        assert!(!path_matches(r"C:\Work\A.txt", r"C:\Work\A.txt.bak", false));
        assert!(!path_matches(r"C:\Work\A.txt", r"C:\Work", false));
    }

    #[test]
    fn folder_match_includes_children_not_siblings() {
        assert!(path_matches(r"C:\Work", r"C:\Work", true));
        assert!(path_matches(r"C:\Work", r"C:\Work\sub\a.txt", true));
        assert!(!path_matches(r"C:\Work", r"C:\Workshop\a.txt", true));
        assert!(!path_matches(r"C:\Work", r"C:\Other\a.txt", true));
        assert!(path_matches(r"C:\작업", r"C:\작업\a.txt", true));
        assert!(!path_matches(r"C:\작업", r"C:\작업장\a.txt", true));
    }

    #[test]
    fn same_process_needs_creation_time_and_exe() {
        assert!(same_process(10, 10, "excel.exe", "EXCEL.EXE"));
        assert!(!same_process(0, 10, "excel.exe", "excel.exe"));
        assert!(!same_process(10, 11, "excel.exe", "excel.exe"));
        assert!(!same_process(10, 10, "excel.exe", "word.exe"));
        assert!(same_process(10, 10, "", "excel.exe"));
    }

    #[test]
    fn protected_pids_and_names() {
        assert!(is_protected_pid(0));
        assert!(is_protected_pid(4));
        assert!(!is_protected_pid(1234));
        assert!(is_protected_name("csrss.exe"));
        assert!(is_protected_name("LSASS.EXE"));
        assert!(!is_protected_name("excel.exe"));
        assert!(is_protected(10, "excel.exe", true));
        assert!(is_protected(4, "System", false));
        assert!(!is_protected(10, "excel.exe", false));
        // Even when the flag is wrong, as in a report from the elevated helper.
        assert!(is_protected(std::process::id(), "tetra.exe", false));
    }

    #[test]
    fn dedupe_replaces_a_reused_pid() {
        let mut old = holder(10, "Excel");
        old.created = 100;
        old.handles = vec![1];
        let mut new = holder(10, "Word");
        new.created = 200;
        new.handles = vec![2];
        let merged = dedupe_by_pid(vec![old, new]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].app, "Word");
        assert_eq!(merged[0].handles, vec![2]);
    }

    #[test]
    fn dedupe_keeps_one_row_per_pid_and_unions_handles() {
        let mut a = holder(10, "Excel");
        a.handles = vec![1];
        a.user.clear();
        let mut b = holder(10, "Excel");
        b.handles = vec![2];
        b.user = "alice".into();
        let c = holder(11, "Word");
        let merged = dedupe_by_pid(vec![a, b, c]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].pid, 10);
        assert_eq!(merged[0].user, "alice");
        assert_eq!(merged[0].handles, vec![1, 2]);
        assert_eq!(merged[1].pid, 11);
    }

    #[test]
    fn merge_puts_restart_manager_first() {
        let rm = holder(10, "Excel");
        let scan = holder(12, "Editor");
        let merged = merge_holders(vec![rm], vec![scan, holder(10, "Excel")]);
        assert_eq!(
            merged.iter().map(|h| h.pid).collect::<Vec<_>>(),
            vec![10, 12]
        );
    }

    #[test]
    fn report_round_trips_json() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("report.json");
        let report = LockReport {
            path: PathBuf::from("/tmp/a"),
            holders: vec![holder(10, "Excel")],
            elevated: true,
            admin_available: true,
            supported: true,
            incomplete: true,
        };
        write_report(&file, &report).unwrap();
        assert_eq!(read_report(&file).unwrap(), report);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_check_is_unsupported() {
        let report = check(Path::new("/tmp"));
        assert!(!report.supported);
        assert!(report.holders.is_empty());
        let h = holder(10, "Excel");
        assert_eq!(terminate(&h, false), Err(LockActionError::Unsupported));
        assert_eq!(close_handles(&h), Err(LockActionError::Unsupported));
    }
}

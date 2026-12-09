//! Folder and file watch entries, the burst debounce, and path rules.
//!
//! A rename is two records in one `ReadDirectoryChangesW` buffer (old name, then new). That is
//! one change. A file watch keeps only the events for that name.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use serde::{Deserialize, Serialize};

/// Quiet time before a burst becomes one notification, and the longest a burst may run.
pub(crate) const QUIET_MS: u64 = 1500;
pub(crate) const BURST_CAP_MS: u64 = 2000;
pub(crate) const MAX_WATCHES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeKind {
    Added,
    Removed,
    Modified,
    Renamed,
}

impl ChangeKind {
    pub(crate) const fn tag(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Modified => "modified",
            Self::Renamed => "renamed",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "added" => Some(Self::Added),
            "removed" => Some(Self::Removed),
            "modified" => Some(Self::Modified),
            "renamed" => Some(Self::Renamed),
            _ => None,
        }
    }

    const fn from_action(action: u32) -> Self {
        match action {
            1 => Self::Added,
            2 => Self::Removed,
            4 | 5 => Self::Renamed,
            _ => Self::Modified,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    Watching,
    Paused,
    Missing,
    Failed,
}

/// Text colour for a watch status. The accent stays off this column.
pub(crate) const fn status_color(status: Status, dark: bool) -> u32 {
    match status {
        Status::Watching => {
            if dark {
                0x3DDB8A
            } else {
                0x1FA463
            }
        }
        Status::Paused => {
            if dark {
                0xE0B15A
            } else {
                0xA07820
            }
        }
        Status::Missing | Status::Failed => {
            if dark {
                0xF07167
            } else {
                0x9F1C14
            }
        }
    }
}

/// One burst of directory events. `started_ms` and `last_ms` are a monotonic clock, not wall time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Burst {
    pub(crate) started_ms: u64,
    pub(crate) last_ms: u64,
    pub(crate) kind: ChangeKind,
    pub(crate) count: u32,
}

impl Burst {
    pub(crate) const fn start(now_ms: u64, kind: ChangeKind) -> Self {
        Self {
            started_ms: now_ms,
            last_ms: now_ms,
            kind,
            count: 1,
        }
    }

    pub(crate) const fn push(&mut self, now_ms: u64, kind: ChangeKind) {
        // A rename is reported as the old name and then the new one. That is one change.
        let pair = matches!(self.kind, ChangeKind::Renamed) && matches!(kind, ChangeKind::Renamed);
        if !pair {
            self.count = self.count.saturating_add(1);
        }
        self.kind = kind;
        self.last_ms = now_ms;
    }

    pub(crate) const fn due(&self, now_ms: u64) -> bool {
        now_ms.saturating_sub(self.last_ms) >= QUIET_MS
            || now_ms.saturating_sub(self.started_ms) >= BURST_CAP_MS
    }

    /// Milliseconds until [`due`](Self::due). `None` when it is already due.
    pub(crate) const fn wait_ms(&self, now_ms: u64) -> Option<u64> {
        if self.due(now_ms) {
            None
        } else {
            let quiet = QUIET_MS - now_ms.saturating_sub(self.last_ms);
            let cap = BURST_CAP_MS - now_ms.saturating_sub(self.started_ms);
            let wait = if quiet < cap { quiet } else { cap };
            Some(if wait == 0 { 1 } else { wait })
        }
    }
}

/// One name from a `ReadDirectoryChangesW` buffer. A rename keeps the new name in `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NamedChange {
    pub(crate) kind: ChangeKind,
    pub(crate) name: String,
    pub(crate) to: Option<String>,
}

/// What a file watch should do with one event about that file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileHit {
    pub(crate) kind: ChangeKind,
    pub(crate) gone: bool,
    pub(crate) renamed_to: Option<String>,
}

/// Status to store when a burst is shown. A rename follows the file to its new name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Follow {
    Watching,
    Missing,
    Renamed(String),
}

/// What a path looks like before a watch starts. A share, or an error that is not a clear miss,
/// is [`Unknown`](Self::Unknown): the watch thread decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Probe {
    Dir,
    File,
    Missing,
    Unknown,
}

/// Fold a `ReadDirectoryChangesW` buffer into named changes. A rename pair counts once.
pub(crate) fn parse_named(buf: &[u8], got: usize) -> Vec<NamedChange> {
    let got = got.min(buf.len());
    let mut out: Vec<NamedChange> = Vec::new();
    let mut off = 0usize;
    let mut skip_new_name = false;
    while off + 12 <= got {
        let Some(next) = u32_at(buf, off) else {
            break;
        };
        let Some(action) = u32_at(buf, off + 4) else {
            break;
        };
        let Some(name_bytes) = u32_at(buf, off + 8) else {
            break;
        };
        let name_len = name_bytes as usize;
        if off + 12 + name_len > got {
            break;
        }
        let name = utf16_name(&buf[off + 12..off + 12 + name_len]);
        if skip_new_name && action == 5 {
            if let Some(prev) = out.last_mut()
                && prev.kind == ChangeKind::Renamed
                && prev.to.is_none()
            {
                prev.to = Some(name);
            }
            skip_new_name = false;
        } else {
            skip_new_name = action == 4;
            out.push(NamedChange {
                kind: ChangeKind::from_action(action),
                name,
                to: None,
            });
        }
        if next == 0 {
            break;
        }
        let next_off = off.saturating_add(next as usize);
        if next_off <= off || next_off > got {
            break;
        }
        off = next_off;
    }
    out
}

fn u32_at(buf: &[u8], off: usize) -> Option<u32> {
    let bytes: [u8; 4] = buf.get(off..off + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(bytes))
}

fn utf16_name(bytes: &[u8]) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let Some(pair) = bytes.get(i..i + 2) else {
            break;
        };
        let Ok(pair) = pair.try_into() else {
            break;
        };
        let unit = u16::from_le_bytes(pair);
        if unit == 0 {
            break;
        }
        units.push(unit);
        i += 2;
    }
    String::from_utf16_lossy(&units)
}

/// Keep events for `file_name` only. Other names in the same directory are dropped. A delete
/// sets `gone`. A rename whose new name is this file counts too.
pub(crate) fn filter_file(file_name: &str, events: &[NamedChange]) -> Vec<FileHit> {
    let mut out = Vec::new();
    for ev in events {
        if same_leaf(&ev.name, file_name) {
            out.push(hit_for(ev));
        } else if ev.kind == ChangeKind::Renamed
            && ev.to.as_deref().is_some_and(|to| same_leaf(to, file_name))
        {
            out.push(FileHit {
                kind: ChangeKind::Renamed,
                gone: false,
                renamed_to: None,
            });
        }
    }
    out
}

fn hit_for(ev: &NamedChange) -> FileHit {
    match ev.kind {
        ChangeKind::Removed => FileHit {
            kind: ChangeKind::Removed,
            gone: true,
            renamed_to: None,
        },
        ChangeKind::Renamed => {
            if let Some(to) = ev.to.as_deref() {
                FileHit {
                    kind: ChangeKind::Renamed,
                    gone: false,
                    renamed_to: Some(leaf_name(to)),
                }
            } else {
                FileHit {
                    kind: ChangeKind::Renamed,
                    gone: true,
                    renamed_to: None,
                }
            }
        }
        kind => FileHit {
            kind,
            gone: false,
            renamed_to: None,
        },
    }
}

pub(crate) fn leaf_name(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    trimmed
        .rsplit(['\\', '/'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(path)
        .to_owned()
}

pub(crate) fn parent_of(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let Some(i) = trimmed.rfind('\\') else {
        return trimmed.to_owned();
    };
    if i == 2 && trimmed.as_bytes().get(1) == Some(&b':') {
        return format!("{}\\", &trimmed[..2]);
    }
    if i == 0 {
        return trimmed.to_owned();
    }
    trimmed[..i].to_owned()
}

pub(crate) fn join_under(dir: &str, name: &str) -> String {
    let name = name.trim_matches(['\\', '/']);
    let dir = dir.trim_end_matches(['\\', '/']);
    format!("{dir}\\{name}")
}

fn same_leaf(event_name: &str, want: &str) -> bool {
    leaf_name(event_name).eq_ignore_ascii_case(&leaf_name(want))
}

/// Filesystem path, without a trailing slash except a drive root. Shell places are refused.
pub(crate) fn canon_path(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.len() > 1024 {
        return None;
    }
    let mut text = trimmed.replace('/', "\\");
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        text = format!(r"\\{rest}");
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        text = rest.to_owned();
    }
    if text.len() >= 2 && text.as_bytes().get(1) == Some(&b':') && text.len() == 2 {
        text.push('\\');
    } else if !(text.len() == 3 && text.as_bytes().get(1) == Some(&b':') && text.ends_with('\\')) {
        while text.len() > 3 && text.ends_with('\\') {
            text.pop();
        }
    }
    if !is_fs(&text) {
        return None;
    }
    Some(text)
}

/// A drive path (`C:\...`) or a UNC path. Shell places (`::{CLSID}`, `shell:`) are not.
fn is_fs(path: &str) -> bool {
    let bytes = path.as_bytes();
    (bytes.len() >= 3 && bytes[1] == b':' && bytes[2] == b'\\') || path.starts_with(r"\\")
}

pub(crate) fn same_path(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// `YYYY-MM-DD HH:MM`, the clock the last-change column shows.
pub(crate) fn format_civil(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> String {
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WatchJson {
    pub(crate) path: String,
    /// Missing in an older file means include subfolders.
    #[serde(default = "default_sub", skip_serializing_if = "is_true")]
    pub(crate) subfolders: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) last_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) last_kind: Option<String>,
    /// Missing in an older file means this entry is a folder.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) last_name: Option<String>,
}

const fn default_sub() -> bool {
    true
}
const fn is_true(value: &bool) -> bool {
    *value
}
const fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AddFail {
    Bad,
    Dup,
    Limit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) id: u64,
    pub(crate) path: String,
    pub(crate) subfolders: bool,
    pub(crate) paused: bool,
    pub(crate) status: Status,
    pub(crate) last_ms: Option<i64>,
    pub(crate) last_kind: Option<ChangeKind>,
    pub(crate) file: bool,
    pub(crate) last_name: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct Book {
    rows: Vec<Row>,
    next_id: u64,
}

impl Book {
    pub(crate) const fn new() -> Self {
        Self {
            rows: Vec::new(),
            next_id: 1,
        }
    }

    pub(crate) fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub(crate) fn ids(&self) -> Vec<u64> {
        self.rows.iter().map(|row| row.id).collect()
    }

    pub(crate) fn get_mut(&mut self, id: u64) -> Option<&mut Row> {
        self.rows.iter_mut().find(|row| row.id == id)
    }

    pub(crate) fn add(&mut self, path: &str) -> Result<u64, AddFail> {
        self.push(path, false)
    }

    /// One file. Subfolders stay off: the parent directory is watched and filtered to this name.
    pub(crate) fn add_file(&mut self, path: &str) -> Result<u64, AddFail> {
        self.push(path, true)
    }

    fn push(&mut self, path: &str, file: bool) -> Result<u64, AddFail> {
        let path = canon_path(path).ok_or(AddFail::Bad)?;
        if self.rows.iter().any(|row| same_path(&row.path, &path)) {
            return Err(AddFail::Dup);
        }
        if self.rows.len() >= MAX_WATCHES {
            return Err(AddFail::Limit);
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.rows.push(Row {
            id,
            path,
            subfolders: !file,
            paused: false,
            status: Status::Watching,
            last_ms: None,
            last_kind: None,
            file,
            last_name: None,
        });
        Ok(id)
    }

    pub(crate) fn remove(&mut self, id: u64) -> bool {
        let before = self.rows.len();
        self.rows.retain(|row| row.id != id);
        self.rows.len() != before
    }

    pub(crate) fn to_json(&self) -> Vec<WatchJson> {
        self.rows
            .iter()
            .map(|row| WatchJson {
                path: row.path.clone(),
                subfolders: row.subfolders,
                paused: row.paused,
                last_ms: row.last_ms,
                last_kind: row.last_kind.map(ChangeKind::tag).map(str::to_owned),
                file: row.file,
                last_name: row.last_name.clone(),
            })
            .collect()
    }

    pub(crate) fn from_json(rows: &[WatchJson]) -> Self {
        let mut book = Self::new();
        book.merge(rows, &[]);
        book
    }

    /// Adds saved rows that are not already listed and not in `skip` (removed before the file
    /// was read).
    pub(crate) fn merge(&mut self, rows: &[WatchJson], skip: &[String]) {
        for row in rows
            .iter()
            .take(MAX_WATCHES.saturating_sub(self.rows.len()))
        {
            let Some(path) = canon_path(&row.path) else {
                continue;
            };
            if skip.iter().any(|gone| same_path(gone, &path)) {
                continue;
            }
            if self.rows.iter().any(|have| same_path(&have.path, &path)) {
                continue;
            }
            let id = self.next_id;
            self.next_id = self.next_id.saturating_add(1);
            let file = row.file;
            self.rows.push(Row {
                id,
                path,
                subfolders: if file { false } else { row.subfolders },
                paused: row.paused,
                status: if row.paused {
                    Status::Paused
                } else {
                    Status::Watching
                },
                last_ms: row.last_ms.filter(|ms| *ms > 0),
                last_kind: row.last_kind.as_deref().and_then(ChangeKind::parse),
                file,
                last_name: row.last_name.clone().filter(|name| !name.is_empty()),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_canonical_and_shell_places_are_refused() {
        assert_eq!(canon_path(r"  C:/Work/ ").as_deref(), Some(r"C:\Work"));
        assert_eq!(canon_path("C:").as_deref(), Some(r"C:\"));
        assert_eq!(canon_path(r"C:\").as_deref(), Some(r"C:\"));
        assert_eq!(canon_path(r"\\?\C:\Work\").as_deref(), Some(r"C:\Work"));
        assert_eq!(
            canon_path(r"\\?\UNC\server\share\").as_deref(),
            Some(r"\\server\share")
        );
        assert_eq!(
            canon_path(r"  \\server\share\a\ ").as_deref(),
            Some(r"\\server\share\a")
        );
        assert!(canon_path("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}").is_none());
        assert!(canon_path("").is_none());
        assert!(same_path(r"C:\Work", r"c:\work"));
    }

    #[test]
    fn a_burst_waits_out_the_quiet_time_then_caps() {
        let mut burst = Burst::start(0, ChangeKind::Added);
        assert!(!burst.due(1499));
        assert_eq!(burst.wait_ms(0), Some(QUIET_MS));
        burst.push(400, ChangeKind::Modified);
        assert!(!burst.due(400 + QUIET_MS - 1));
        assert!(burst.due(400 + QUIET_MS));
        let mut stream = Burst::start(0, ChangeKind::Modified);
        stream.push(1800, ChangeKind::Removed);
        assert!(stream.due(BURST_CAP_MS));
        assert!(stream.wait_ms(BURST_CAP_MS).is_none());
        assert_eq!(stream.kind, ChangeKind::Removed);
        assert_eq!(stream.count, 2);
    }

    #[test]
    fn a_rename_pair_in_one_read_is_one_change() {
        let mut buf = Vec::new();
        push_entry(&mut buf, 4, "old.txt", true);
        push_entry(&mut buf, 5, "new.txt", true);
        push_entry(&mut buf, 3, "extra.txt", false);
        let named = parse_named(&buf, buf.len());
        assert_eq!(named.len(), 2);
        assert_eq!(named[0].kind, ChangeKind::Renamed);
        assert_eq!(named[0].to.as_deref(), Some("new.txt"));
        assert_eq!(named[1].kind, ChangeKind::Modified);
        let mut burst = Some(Burst::start(10, named[0].kind));
        burst.as_mut().unwrap().push(10, named[1].kind);
        let done = burst.unwrap();
        assert_eq!(done.count, 2);
        assert_eq!(done.kind, ChangeKind::Modified);
    }

    #[test]
    fn the_list_rejects_duplicates_and_round_trips() {
        let mut book = Book::new();
        let id = book.add(r"C:\Work").unwrap();
        assert_eq!(book.add(r"c:\work"), Err(AddFail::Dup));
        assert_eq!(book.add("not-a-path"), Err(AddFail::Bad));
        let row = book.get_mut(id).unwrap();
        row.subfolders = false;
        row.paused = true;
        row.last_ms = Some(1_700_000_000_000);
        row.last_kind = Some(ChangeKind::Renamed);
        let text = serde_json::to_string(&book.to_json()).unwrap();
        assert!(text.contains("\"subfolders\":false"), "{text}");
        assert!(text.contains("\"paused\":true"), "{text}");
        assert!(text.contains("renamed"), "{text}");
        let back = Book::from_json(&serde_json::from_str::<Vec<WatchJson>>(&text).unwrap());
        let row = &back.rows()[0];
        assert_eq!(row.path, r"C:\Work");
        assert!(!row.subfolders);
        assert!(row.paused);
        assert_eq!(row.status, Status::Paused);
        assert_eq!(row.last_kind, Some(ChangeKind::Renamed));
        let bare = Book::from_json(&[WatchJson {
            path: r"D:\Pics\".into(),
            subfolders: true,
            paused: false,
            last_ms: None,
            last_kind: None,
            file: false,
            last_name: None,
        }]);
        let text = serde_json::to_string(&bare.to_json()).unwrap();
        assert!(!text.contains("subfolders"), "{text}");
        assert!(!text.contains("paused"), "{text}");
        assert_eq!(bare.rows()[0].path, r"D:\Pics");
        assert!(bare.rows()[0].subfolders);
        assert_eq!(bare.rows()[0].status, Status::Watching);
        assert!(!bare.rows()[0].file);
    }

    #[test]
    fn an_older_folder_file_loads_and_a_file_row_round_trips() {
        let old = r#"[{"path":"C:\\Work","paused":false}]"#;
        let rows: Vec<WatchJson> = serde_json::from_str(old).unwrap();
        assert!(!rows[0].file);
        assert!(rows[0].last_name.is_none());
        let book = Book::from_json(&rows);
        assert!(!book.rows()[0].file);
        assert!(book.rows()[0].subfolders);
        let text = serde_json::to_string(&book.to_json()).unwrap();
        assert!(!text.contains("\"file\""), "{text}");

        let mut files = Book::new();
        let id = files.add_file(r"C:\Work\a.txt").unwrap();
        assert!(files.rows()[0].file);
        assert!(!files.rows()[0].subfolders);
        assert_eq!(files.add_file(r"c:\work\a.txt"), Err(AddFail::Dup));
        assert!(files.add(r"C:\Work").is_ok());
        files.get_mut(id).unwrap().last_name = Some("a.txt".into());
        let saved = serde_json::to_string(&files.to_json()).unwrap();
        assert!(saved.contains("\"file\":true"), "{saved}");
        let back = Book::from_json(&serde_json::from_str::<Vec<WatchJson>>(&saved).unwrap());
        let file = back.rows().iter().find(|row| row.file).unwrap();
        assert_eq!(file.path, r"C:\Work\a.txt");
        assert!(!file.subfolders);
        assert_eq!(file.last_name.as_deref(), Some("a.txt"));
        assert_eq!(back.rows().iter().filter(|row| !row.file).count(), 1);
    }

    #[test]
    fn a_file_watch_ignores_other_names_and_follows_a_rename() {
        let events = vec![
            NamedChange {
                kind: ChangeKind::Modified,
                name: "other.txt".into(),
                to: None,
            },
            NamedChange {
                kind: ChangeKind::Modified,
                name: "a.txt".into(),
                to: None,
            },
            NamedChange {
                kind: ChangeKind::Removed,
                name: "A.TXT".into(),
                to: None,
            },
            NamedChange {
                kind: ChangeKind::Renamed,
                name: "a.txt".into(),
                to: Some("b.txt".into()),
            },
            NamedChange {
                kind: ChangeKind::Added,
                name: r"sub\a.txt".into(),
                to: None,
            },
        ];
        let hits = filter_file("a.txt", &events);
        assert_eq!(hits.len(), 4);
        assert_eq!(
            hits[0],
            FileHit {
                kind: ChangeKind::Modified,
                gone: false,
                renamed_to: None,
            }
        );
        assert!(hits[1].gone);
        assert_eq!(hits[1].kind, ChangeKind::Removed);
        assert_eq!(hits[2].renamed_to.as_deref(), Some("b.txt"));
        assert!(!hits[2].gone);
        assert_eq!(hits[3].kind, ChangeKind::Added);
        assert!(
            filter_file(
                "a.txt",
                &[NamedChange {
                    kind: ChangeKind::Modified,
                    name: "notes.txt".into(),
                    to: None,
                }]
            )
            .is_empty()
        );
        let onto = filter_file(
            "b.txt",
            &[NamedChange {
                kind: ChangeKind::Renamed,
                name: "a.txt".into(),
                to: Some("b.txt".into()),
            }],
        );
        assert_eq!(
            onto,
            vec![FileHit {
                kind: ChangeKind::Renamed,
                gone: false,
                renamed_to: None,
            }]
        );
        assert_eq!(parent_of(r"C:\Work\a.txt"), r"C:\Work");
        assert_eq!(parent_of(r"C:\a.txt"), r"C:\");
        assert_eq!(join_under(r"C:\Work", "b.txt"), r"C:\Work\b.txt");
        assert_eq!(join_under(r"C:\", "b.txt"), r"C:\b.txt");
        assert_eq!(leaf_name(r"C:\Work\a.txt"), "a.txt");
    }

    #[test]
    fn status_colours_are_not_the_accent() {
        for dark in [false, true] {
            for status in [
                Status::Watching,
                Status::Paused,
                Status::Missing,
                Status::Failed,
            ] {
                let color = status_color(status, dark);
                assert_ne!(color, 0x0A9BD6);
                assert_ne!(color, 0x2EC4A6);
            }
        }
        assert_eq!(status_color(Status::Watching, false), 0x1FA463);
        assert_eq!(status_color(Status::Missing, false), 0x9F1C14);
    }

    fn push_entry(buf: &mut Vec<u8>, action: u32, name: &str, more: bool) {
        let wide: Vec<u16> = name.encode_utf16().collect();
        let name_bytes = wide.len() * 2;
        let raw = 12 + name_bytes;
        let size = raw.saturating_add(3) & !3;
        let start = buf.len();
        let take = if more { size } else { raw };
        buf.resize(start + take, 0);
        let next = if more {
            u32::try_from(size).unwrap_or(0)
        } else {
            0
        };
        buf[start..start + 4].copy_from_slice(&next.to_le_bytes());
        buf[start + 4..start + 8].copy_from_slice(&action.to_le_bytes());
        let width = u32::try_from(name_bytes).unwrap_or(0);
        buf[start + 8..start + 12].copy_from_slice(&width.to_le_bytes());
        for (i, unit) in wide.iter().enumerate() {
            let at = start + 12 + i * 2;
            buf[at..at + 2].copy_from_slice(&unit.to_le_bytes());
        }
    }
}

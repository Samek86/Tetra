//! Rewrite each selected workbook, with an optional backup, without starting Excel.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! A workbook Excel has open is left as it is and reported. Tetra shows that in its usual
//! error toast; it does not ask to retry through Restart Manager.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rust_i18n::t;
use sha2::{Digest, Sha256};

use super::TidyChoices;
use super::ooxml;

/// One workbook the tidy did not change, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Skip {
    /// The workbook, as a path.
    pub(crate) path: String,
    kind: SkipKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SkipKind {
    Locked,
    BackupLocked(String),
    Other(Detail),
}

impl Skip {
    fn locked(path: &Path) -> Self {
        Self {
            path: show(path),
            kind: SkipKind::Locked,
        }
    }

    fn backup(path: &Path, backup: PathBuf) -> Self {
        Self {
            path: show(path),
            kind: SkipKind::BackupLocked(show(&backup)),
        }
    }

    fn other(path: &Path, detail: Detail) -> Self {
        Self {
            path: show(path),
            kind: SkipKind::Other(detail),
        }
    }

    fn line(&self) -> String {
        match &self.kind {
            SkipKind::Locked => t!("excel.tidy_locked", name = self.path.clone()).into_owned(),
            SkipKind::BackupLocked(backup) => {
                let error = t!("excel.tidy_locked", name = backup.clone()).into_owned();
                t!("excel.tidy_failed", name = self.path.clone(), error = error).into_owned()
            }
            SkipKind::Other(detail) => t!(
                "excel.tidy_failed",
                name = self.path.clone(),
                error = detail.message()
            )
            .into_owned(),
        }
    }
}

/// How a tidy of several files finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TidyReport {
    /// Files that were already in the requested state, or that were rewritten.
    pub(crate) done: usize,
    /// A file's bytes were replaced, so the folder should be read again.
    pub(crate) changed: bool,
    /// Files left untouched, locked ones first in the order they were met.
    pub(crate) skipped: Vec<Skip>,
}

/// The toast text: how many finished, then up to 20 names that did not.
pub(crate) fn summary(report: &TidyReport) -> String {
    let mut text = t!(
        "excel.tidy_summary",
        done = report.done.to_string(),
        skipped = report.skipped.len().to_string()
    )
    .into_owned();
    let shown = report.skipped.len().min(20);
    if shown > 0 {
        text.push_str("\n\n");
        for skip in report.skipped.iter().take(shown) {
            text.push_str(&skip.line());
            text.push('\n');
        }
        let extra = report.skipped.len() - shown;
        if extra > 0 {
            text.push('+');
            text.push_str(&extra.to_string());
        }
    }
    text.trim_end().to_string()
}

/// Tidy every path. One locked file does not stop the others.
pub(crate) fn tidy_paths(paths: &[PathBuf], choices: TidyChoices) -> TidyReport {
    let mut report = TidyReport {
        done: 0,
        changed: false,
        skipped: Vec::new(),
    };
    for path in paths {
        match tidy_one(path, choices) {
            Ok(wrote) => {
                report.done += 1;
                report.changed |= wrote;
            }
            Err(Fail::Locked) => report.skipped.push(Skip::locked(path)),
            Err(Fail::BackupLocked(backup)) => report.skipped.push(Skip::backup(path, backup)),
            Err(Fail::Detail(detail)) => report.skipped.push(Skip::other(path, detail)),
        }
    }
    report
}

#[derive(Debug)]
enum Fail {
    Locked,
    BackupLocked(PathBuf),
    Detail(Detail),
}

/// Why one workbook was skipped, apart from being locked. The toast shows
/// [`Detail::message`], in the UI language.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Detail {
    /// The package could not be rewritten (`ooxml.rs`).
    Ooxml(ooxml::TidyError),
    /// The file changed on disk between reading and replacing it.
    ChangedOnDisk,
    /// The folder the file was read from is gone.
    FolderGone,
    /// No temporary file could be created beside the workbook.
    TempFile,
    /// A file operation failed; the system's text for it.
    Io(String),
}

impl Detail {
    fn message(&self) -> String {
        match self {
            Self::Ooxml(error) => error.message(),
            Self::ChangedOnDisk => t!("excel.tidy_error.changed_on_disk").into_owned(),
            Self::FolderGone => t!("excel.tidy_error.folder_gone").into_owned(),
            Self::TempFile => t!("excel.tidy_error.temp_file").into_owned(),
            Self::Io(error) => error.clone(),
        }
    }
}

/// `Ok(true)` when the file on disk was replaced.
fn tidy_one(path: &Path, choices: TidyChoices) -> Result<bool, Fail> {
    let snapshot = read_snapshot(path)?;
    let next = ooxml::tidy_package(&snapshot.bytes, choices.options())
        .map_err(|error| Fail::Detail(Detail::Ooxml(error)))?;
    if next == snapshot.bytes {
        return Ok(false);
    }
    if choices.backup {
        write_backup(path, &snapshot.bytes)?;
    }
    write_replace(path, &next, &snapshot)?;
    Ok(true)
}

/// The bytes tidy read, and the identity of that version of the file on disk.
struct Snapshot {
    bytes: Vec<u8>,
    len: u64,
    modified: Option<SystemTime>,
    sha256: [u8; 32],
}

fn read_snapshot(path: &Path) -> Result<Snapshot, Fail> {
    let mut file = open_exclusive(path).map_err(map_io)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(map_io)?;
    let meta = file.metadata().map_err(map_io)?;
    let hash = sha256(&bytes);
    Ok(Snapshot {
        bytes,
        len: meta.len(),
        modified: meta.modified().ok(),
        sha256: hash,
    })
}

fn open_exclusive(path: &Path) -> std::io::Result<std::fs::File> {
    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Write access and no sharing: the same way Excel holds a workbook, so one it has
        // open fails here instead of being rewritten underneath it.
        opts.write(true).share_mode(0);
    }
    opts.open(path)
}

fn map_io(err: std::io::Error) -> Fail {
    if ooxml::is_share_violation(&err) {
        Fail::Locked
    } else {
        Fail::Detail(Detail::Io(err.to_string()))
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn sha256_reader(mut reader: impl Read) -> std::io::Result<[u8; 32]> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024].into_boxed_slice();
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(read) => hasher.update(&buf[..read]),
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
            Err(err) => return Err(err),
        }
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Ok(out)
}

/// Abort when the file on disk is no longer the version that was read.
///
/// The exclusive handle cannot stay open until the replace: on Windows `MoveFileExW` needs
/// delete access to the target, which `share_mode(0)` denies, so the replace would fail. The
/// handle is therefore closed after reading and the file is re-read here, just before the
/// replace. Size, mtime and a content hash catch a change; a writer that lands between this
/// check and the replace is still possible, but the replace is never silent about a change it
/// can see.
fn ensure_unchanged(path: &Path, snapshot: &Snapshot) -> Result<(), Fail> {
    let mut file = open_exclusive(path).map_err(map_io)?;
    let meta = file.metadata().map_err(map_io)?;
    let hash = sha256_reader(&mut file).map_err(map_io)?;
    let same = meta.len() == snapshot.len
        && meta.modified().ok() == snapshot.modified
        && hash == snapshot.sha256;
    if same {
        Ok(())
    } else {
        Err(Fail::Detail(Detail::ChangedOnDisk))
    }
}

/// Copy `bytes` to the first free backup name. `create_new` makes the existence check and the
/// creation atomic, so an existing backup is never overwritten, even by a concurrent tidy.
fn write_backup(path: &Path, bytes: &[u8]) -> Result<(), Fail> {
    let mut n = 0u32;
    loop {
        let backup = ooxml::backup_path_n(path, n);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup)
        {
            Ok(mut file) => {
                let written = file.write_all(bytes).and_then(|()| file.sync_all());
                if let Err(err) = written {
                    drop(file);
                    let _ = std::fs::remove_file(&backup);
                    return Err(map_io(err));
                }
                return Ok(());
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                n += 1;
            }
            Err(err) => {
                return Err(match map_io(err) {
                    Fail::Locked => Fail::BackupLocked(backup),
                    other => other,
                });
            }
        }
    }
}

fn write_replace(path: &Path, bytes: &[u8], expected: &Snapshot) -> Result<(), Fail> {
    // The tidy read the file from this folder. If the folder is gone, do not bring it back.
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        return Err(Fail::Detail(Detail::FolderGone));
    }
    let (tmp, mut file) = create_temp_beside(path).map_err(|err| {
        // `create_temp_beside` only reports `AlreadyExists` after every name it tried was
        // taken; that is the one failure with words of our own instead of the system's.
        if err.kind() == std::io::ErrorKind::AlreadyExists {
            Fail::Detail(Detail::TempFile)
        } else {
            map_io(err)
        }
    })?;
    let write_tmp = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(err) = write_tmp {
        let _ = std::fs::remove_file(&tmp);
        return Err(map_io(err));
    }
    if let Err(err) = ensure_unchanged(path, expected) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }
    let moved = crate::platform::excel::replace_file(&tmp, path).map_err(map_io);
    if moved.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    moved
}

fn temp_beside(path: &Path, tag: u64) -> PathBuf {
    let name = path.file_name().map_or_else(
        || "workbook.xlsx".to_string(),
        |s| s.to_string_lossy().into_owned(),
    );
    let mut tmp = path.to_path_buf();
    tmp.set_file_name(format!("{name}.{}.{tag:016x}.tidy.tmp", std::process::id()));
    tmp
}

/// A fresh temp file beside `path`. `create_new` never truncates an existing file; a name
/// collision just tries another random tag.
fn create_temp_beside(path: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    create_temp_with(path, random_tag)
}

fn create_temp_with(
    path: &Path,
    mut tag: impl FnMut() -> u64,
) -> std::io::Result<(PathBuf, std::fs::File)> {
    let mut collision = None;
    for _ in 0..64 {
        let tmp = temp_beside(path, tag());
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
        {
            Ok(file) => return Ok((tmp, file)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => collision = Some(err),
            Err(err) => return Err(err),
        }
    }
    // The caller turns this `AlreadyExists` into the toast's own words (`Detail::TempFile`).
    Err(collision.unwrap_or_else(|| std::io::Error::from(std::io::ErrorKind::AlreadyExists)))
}

/// A random temp-name tag. The app has no `rand`; std's `RandomState` is seeded from the OS.
/// `create_new` is what makes a collision harmless.
fn random_tag() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish()
}

fn show(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::{TidyChoices, summary, tidy_one, tidy_paths};

    fn all_on() -> TidyChoices {
        TidyChoices {
            backup: true,
            ..TidyChoices::DEFAULT
        }
    }

    #[test]
    fn summary_names_a_locked_file_and_stops_after_twenty() {
        let mut paths = Vec::new();
        for n in 0..22 {
            paths.push(std::path::PathBuf::from(format!("locked-{n}.xlsx")));
        }
        let choices = TidyChoices {
            a1: false,
            zoom: false,
            first: false,
            backup: false,
        };
        // The files are missing, so each is a skip. The toast keeps the first 20 names.
        let report = tidy_paths(&paths, choices);
        assert_eq!(report.done, 0);
        assert_eq!(report.skipped.len(), 22);
        assert!(!report.changed);
        let text = summary(&report);
        assert!(text.contains("locked-0.xlsx"));
        assert!(text.contains("locked-19.xlsx"));
        assert!(!text.contains("locked-20.xlsx"));
        assert!(text.contains("+2"));
    }

    #[test]
    fn tidy_one_backs_up_then_replaces_and_a_second_pass_keeps_the_backup() {
        let dir = std::env::temp_dir().join(format!(
            "tetra-excel-tidy-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = sample_book();
        let path = dir.join("report.xlsm");
        std::fs::write(&path, &src).unwrap();
        let prefs = all_on();
        assert!(tidy_one(&path, prefs).unwrap());
        let bak = dir.join("report.bak.xlsm");
        assert_eq!(std::fs::read(&bak).unwrap(), src);
        let edited = std::fs::read(&path).unwrap();
        assert_ne!(edited, src);
        let zip = crate::excel::ooxml::tidy_package(&src, prefs.options()).unwrap();
        assert_eq!(edited, zip);
        let again = TidyChoices {
            backup: false,
            ..prefs
        };
        assert!(!tidy_one(&path, again).unwrap());
        assert_eq!(
            std::fs::read(&bak).unwrap(),
            src,
            "a second pass that changes nothing does not overwrite the backup"
        );

        let case = dir.join("Book.XLSM");
        std::fs::write(&case, &src).unwrap();
        assert!(tidy_one(&case, prefs).unwrap());
        assert!(dir.join("Book.bak.XLSM").is_file());

        #[cfg(windows)]
        {
            let held = dir.join("open.xlsx");
            std::fs::write(&held, &src).unwrap();
            let err = {
                use std::os::windows::fs::OpenOptionsExt;
                let _lock = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .share_mode(0)
                    .open(&held)
                    .unwrap();
                tidy_one(&held, prefs)
            };
            assert!(matches!(err, Err(super::Fail::Locked)), "{err:?}");
            assert_eq!(std::fs::read(&held).unwrap(), src);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn backups_are_numbered_and_never_overwritten() {
        let dir = scratch("backups");
        let path = dir.join("report.xlsx");
        std::fs::write(&path, b"book").unwrap();

        super::write_backup(&path, b"first").unwrap();
        super::write_backup(&path, b"second").unwrap();
        super::write_backup(&path, b"third").unwrap();

        assert_eq!(
            std::fs::read(dir.join("report.bak.xlsx")).unwrap(),
            b"first"
        );
        assert_eq!(
            std::fs::read(dir.join("report.bak.1.xlsx")).unwrap(),
            b"second"
        );
        assert_eq!(
            std::fs::read(dir.join("report.bak.2.xlsx")).unwrap(),
            b"third"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tidy_one_numbers_a_backup_that_already_exists() {
        let dir = scratch("tidy-backup");
        let src = sample_book();
        let path = dir.join("report.xlsx");
        std::fs::write(&path, &src).unwrap();
        std::fs::write(dir.join("report.bak.xlsx"), b"keep").unwrap();

        assert!(tidy_one(&path, all_on()).unwrap());

        assert_eq!(std::fs::read(dir.join("report.bak.xlsx")).unwrap(), b"keep");
        assert_eq!(std::fs::read(dir.join("report.bak.1.xlsx")).unwrap(), src);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_aborts_when_the_file_changed_after_it_was_read() {
        let dir = scratch("changed");
        let path = dir.join("book.xlsx");
        std::fs::write(&path, b"original").unwrap();
        let snapshot = super::read_snapshot(&path).unwrap();
        std::fs::write(&path, b"edited elsewhere").unwrap();

        let err = super::write_replace(&path, b"tidied", &snapshot).unwrap_err();

        assert!(
            matches!(&err, super::Fail::Detail(super::Detail::ChangedOnDisk)),
            "{err:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"edited elsewhere");
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            1,
            "the temp file is removed"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_checks_the_contents_even_when_size_and_mtime_match() {
        let dir = scratch("changed-same-metadata");
        let path = dir.join("book.xlsx");
        std::fs::write(&path, b"original").unwrap();
        let snapshot = super::read_snapshot(&path).unwrap();
        std::fs::write(&path, b"tampered").unwrap();
        let when = snapshot.modified.expect("mtime");
        let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_times(std::fs::FileTimes::new().set_modified(when))
            .unwrap();
        drop(file);

        let err = super::write_replace(&path, b"tidied", &snapshot).unwrap_err();

        assert!(
            matches!(&err, super::Fail::Detail(super::Detail::ChangedOnDisk)),
            "{err:?}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"tampered");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_does_not_recreate_a_deleted_parent_folder() {
        let dir = scratch("missing-parent");
        let path = dir.join("book.xlsx");
        std::fs::write(&path, b"book").unwrap();
        let snapshot = super::read_snapshot(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();

        let err = super::write_replace(&path, b"tidied", &snapshot).unwrap_err();
        assert!(matches!(&err, super::Fail::Detail(_)), "{err:?}");
        let err = super::write_backup(&path, b"book").unwrap_err();
        assert!(matches!(&err, super::Fail::Detail(_)), "{err:?}");
        assert!(!dir.exists(), "the deleted folder must stay deleted");
    }

    #[test]
    fn temp_files_are_unique_and_created_new() {
        let dir = scratch("temp");
        let path = dir.join("book.xlsx");
        std::fs::write(&path, b"book").unwrap();

        assert_ne!(super::temp_beside(&path, 7), super::temp_beside(&path, 8));

        let taken = super::temp_beside(&path, 7);
        std::fs::write(&taken, b"keep").unwrap();
        let err = super::create_temp_with(&path, || 7).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&taken).unwrap(), b"keep");

        let mut tags = [7, 9].into_iter();
        let (tmp, file) = super::create_temp_with(&path, || tags.next().unwrap()).unwrap();
        drop(file);
        assert_eq!(tmp, super::temp_beside(&path, 9));
        assert!(tmp.is_file());
        assert_eq!(std::fs::read(&taken).unwrap(), b"keep");

        let (made, file) = super::create_temp_beside(&path).unwrap();
        drop(file);
        assert!(made.is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tetra-excel-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_book() -> Vec<u8> {
        let book = br#"<?xml version="1.0"?><workbook xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><bookViews><workbookView activeTab="2" firstSheet="1"/></bookViews><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
        let rels = br#"<Relationships><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
        let sheet = br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView zoomScale="40" topLeftCell="B3" workbookViewId="0"><selection activeCell="C4" sqref="C4"/></sheetView></sheetViews><sheetData/></worksheet>"#;
        mini_zip(&[
            ("xl/workbook.xml", book),
            ("xl/_rels/workbook.xml.rels", rels),
            ("xl/worksheets/sheet1.xml", sheet),
            ("xl/vbaProject.bin", b"vba-bytes"),
        ])
    }

    fn mini_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut cd = Vec::new();
        for (name, data) in files {
            let name_b = name.as_bytes();
            let off = u32::try_from(out.len()).unwrap();
            let crc = crc32(data);
            let mut local = Vec::new();
            local.extend(0x0403_4b50u32.to_le_bytes());
            local.extend(20u16.to_le_bytes());
            local.extend(0u16.to_le_bytes());
            local.extend(0u16.to_le_bytes());
            local.extend([0u8; 4]);
            local.extend(crc.to_le_bytes());
            local.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
            local.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
            local.extend(u16::try_from(name_b.len()).unwrap().to_le_bytes());
            local.extend(0u16.to_le_bytes());
            local.extend(name_b);
            out.extend(local);
            out.extend(*data);
            let mut central = Vec::new();
            central.extend(0x0201_4b50u32.to_le_bytes());
            central.extend(20u16.to_le_bytes());
            central.extend(20u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend(0u16.to_le_bytes());
            central.extend([0u8; 4]);
            central.extend(crc.to_le_bytes());
            central.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
            central.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
            central.extend(u16::try_from(name_b.len()).unwrap().to_le_bytes());
            central.extend([0u8; 12]);
            central.extend(off.to_le_bytes());
            central.extend(name_b);
            cd.extend(central);
        }
        let start = u32::try_from(out.len()).unwrap();
        out.extend(&cd);
        out.extend(0x0605_4b50u32.to_le_bytes());
        out.extend([0u8; 4]);
        out.extend(u16::try_from(files.len()).unwrap().to_le_bytes());
        out.extend(u16::try_from(files.len()).unwrap().to_le_bytes());
        out.extend(u32::try_from(cd.len()).unwrap().to_le_bytes());
        out.extend(start.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for &b in data {
            c ^= u32::from(b);
            for _ in 0..8 {
                let mask = (c & 1).wrapping_neg();
                c = (c >> 1) ^ (0xEDB8_8320 & mask);
            }
        }
        !c
    }
}

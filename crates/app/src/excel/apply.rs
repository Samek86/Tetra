//! Rewrite each selected workbook, with an optional backup, without starting Excel.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! A workbook Excel has open is left as it is and reported. Tetra shows that in its usual
//! error toast; it does not ask to retry through Restart Manager.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use rust_i18n::t;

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
    Other(String),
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

    fn other(path: &Path, detail: String) -> Self {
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
                error = detail.clone()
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
            Err(Fail::Message(detail)) => report.skipped.push(Skip::other(path, detail)),
        }
    }
    report
}

#[derive(Debug)]
enum Fail {
    Locked,
    BackupLocked(PathBuf),
    Message(String),
}

/// `Ok(true)` when the file on disk was replaced.
fn tidy_one(path: &Path, choices: TidyChoices) -> Result<bool, Fail> {
    let bytes = read_exclusive(path)?;
    let next = ooxml::tidy_package(&bytes, choices.options()).map_err(Fail::Message)?;
    if next == bytes {
        return Ok(false);
    }
    if choices.backup {
        let bak = ooxml::backup_path(path);
        // A lock on the backup is not a lock on the workbook. Leave the original alone.
        write_replace(&bak, &bytes).map_err(|err| match err {
            Fail::Locked => Fail::BackupLocked(bak),
            other => other,
        })?;
    }
    write_replace(path, &next)?;
    Ok(true)
}

fn read_exclusive(path: &Path) -> Result<Vec<u8>, Fail> {
    let mut file = open_exclusive(path).map_err(map_io)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(map_io)?;
    Ok(bytes)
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
        Fail::Message(err.to_string())
    }
}

fn write_replace(path: &Path, bytes: &[u8]) -> Result<(), Fail> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(map_io)?;
    }
    let tmp = temp_beside(path);
    let write_tmp = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok::<(), std::io::Error>(())
    })();
    if let Err(err) = write_tmp {
        let _ = std::fs::remove_file(&tmp);
        return Err(map_io(err));
    }
    let moved = crate::platform::excel::replace_file(&tmp, path).map_err(map_io);
    if moved.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    moved
}

fn temp_beside(path: &Path) -> PathBuf {
    let name = path.file_name().map_or_else(
        || "workbook.xlsx".to_string(),
        |s| s.to_string_lossy().into_owned(),
    );
    let mut tmp = path.to_path_buf();
    tmp.set_file_name(format!("{name}.{}.tidy.tmp", std::process::id()));
    tmp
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

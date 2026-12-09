//! Which files the Excel commands apply to, and how `excel.exe /r` is spelled.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.

use std::path::{Path, PathBuf};

use super::ooxml;

/// Extensions that open in Excel. Compared without regard to case.
const EXTS: &[&str] = &["xls", "xlsx", "xlsm", "csv"];

/// `HKLM` and `HKCU`, native and `WOW6432Node`. The default value is `excel.exe`.
#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
pub(crate) const APP_PATHS: &[&str] = &[
    r"Software\Microsoft\Windows\CurrentVersion\App Paths\excel.exe",
    r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths\excel.exe",
];

/// Every selected item is a file of [`EXTS`]. A folder or any other file hides the command,
/// and the returned paths are what it opens.
pub(crate) fn readonly_targets(items: &[(PathBuf, bool)]) -> Option<Vec<PathBuf>> {
    let rows = as_rows(items);
    let paths = selection_paths(&rows);
    (!paths.is_empty()).then(|| items.iter().map(|(path, _)| path.clone()).collect())
}

/// Every selected item is an `.xlsx` or `.xlsm` file. Anything else hides tidy.
pub(crate) fn tidy_targets(items: &[(PathBuf, bool)]) -> Option<Vec<PathBuf>> {
    let rows = as_rows(items);
    ooxml::applies(&rows).then(|| items.iter().map(|(path, _)| path.clone()).collect())
}

fn as_rows(items: &[(PathBuf, bool)]) -> Vec<(String, bool)> {
    items
        .iter()
        .map(|(path, is_dir)| (path.to_string_lossy().into_owned(), !is_dir))
        .collect()
}

/// Every selected item is one of [`EXTS`]. Anything else, including a folder, yields nothing.
fn selection_paths(items: &[(String, bool)]) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(items.len());
    for (path, file) in items {
        if !*file || !is_excel_file(path) {
            return Vec::new();
        }
        out.push(path.clone());
    }
    out
}

fn is_excel_file(path: &str) -> bool {
    let path = path.trim().trim_end_matches(['\\', '/']);
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    !ext.is_empty() && EXTS.iter().any(|e| ext.eq_ignore_ascii_case(e))
}

/// `excel.exe /r "path"`. `/r` opens that workbook read-only.
#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is launched on Windows")
)]
pub(crate) fn readonly_args(path: &str) -> String {
    format!("/r \"{path}\"")
}

/// Unquote a registry path. A trailing `,0` icon index is dropped.
#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
pub(crate) fn clean_exe(raw: &str) -> Option<String> {
    let s = raw.trim().trim_matches('\0');
    if s.is_empty() {
        return None;
    }
    let s = if let Some(rest) = s.strip_prefix('"') {
        rest.split('"').next().unwrap_or(rest)
    } else {
        s
    };
    let s = s.split(',').next().unwrap_or(s).trim().trim_matches('"');
    (!s.is_empty()).then(|| s.to_string())
}

/// First absolute `excel.exe` that exists. Later duplicates are ignored.
#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
pub(crate) fn pick_excel(candidates: &[String], exists: impl Fn(&str) -> bool) -> Option<String> {
    let mut seen = Vec::new();
    for raw in candidates {
        let Some(path) = clean_exe(raw) else { continue };
        if !is_absolute(&path) || !is_excel_exe(&path) {
            continue;
        }
        if seen.iter().any(|e: &String| e.eq_ignore_ascii_case(&path)) {
            continue;
        }
        seen.push(path.clone());
        if exists(&path) {
            return Some(path);
        }
    }
    None
}

#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
fn is_excel_exe(path: &str) -> bool {
    path.rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .eq_ignore_ascii_case("excel.exe")
}

#[cfg_attr(
    all(not(windows), not(test)),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
fn is_absolute(path: &str) -> bool {
    let b = path.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
        || path.starts_with(r"\\")
}

/// Whether `path` is an existing file. Used when choosing `excel.exe`.
#[cfg_attr(
    not(windows),
    expect(dead_code, reason = "excel.exe is chosen on Windows")
)]
pub(crate) fn path_is_file(path: &str) -> bool {
    Path::new(path).is_file()
}

#[cfg(test)]
mod tests {
    use super::{
        APP_PATHS, clean_exe, is_excel_file, pick_excel, readonly_args, readonly_targets,
        selection_paths, tidy_targets,
    };
    use std::path::PathBuf;

    fn item(path: &str, file: bool) -> (PathBuf, bool) {
        (PathBuf::from(path), !file)
    }

    #[test]
    fn only_an_all_excel_selection_opens_read_only() {
        let all = vec![
            item(r"C:\work\a.xlsx", true),
            item(r"C:\work\b.XLS", true),
            item(r"D:\c.xlsm", true),
            item(r"E:\sheet.CSV", true),
        ];
        assert_eq!(readonly_targets(&all).unwrap().len(), 4);
        assert!(readonly_targets(&[]).is_none());
        assert!(readonly_targets(&[item(r"C:\a.xlsx", true), item(r"C:\a.txt", true)]).is_none());
        assert!(readonly_targets(&[item(r"C:\a.xlsx", true), item(r"C:\dir", false)]).is_none());
        assert!(readonly_targets(&[item(r"C:\a.xlsx", false)]).is_none());
        assert!(!is_excel_file(r"C:\a\file.xlsx.txt"));
        assert!(!is_excel_file(r"C:\a\file.xlsb"));
        assert!(!is_excel_file(r"C:\a\file"));
        assert!(is_excel_file(r"C:\a\file.XlSx"));
        assert!(selection_paths(&[]).is_empty());
    }

    #[test]
    fn tidy_is_only_xlsx_and_xlsm() {
        assert!(tidy_targets(&[item(r"C:\a.xlsx", true), item(r"C:\b.XLSM", true)]).is_some());
        assert!(tidy_targets(&[item(r"C:\a.xlsx", true), item(r"C:\b.csv", true)]).is_none());
        assert!(tidy_targets(&[item(r"C:\a.xls", true)]).is_none());
        assert!(tidy_targets(&[item(r"C:\a.xlsx", true), item(r"C:\dir", false)]).is_none());
    }

    #[test]
    fn the_command_is_excel_read_only_switch() {
        assert_eq!(
            readonly_args(r"C:\Work\Book.xlsx"),
            r#"/r "C:\Work\Book.xlsx""#
        );
        assert_eq!(readonly_args(r"D:\a b\c.csv"), r#"/r "D:\a b\c.csv""#);
    }

    #[test]
    fn app_paths_name_excel_and_the_first_real_exe_wins() {
        assert!(
            APP_PATHS
                .iter()
                .all(|p| p.ends_with(r"App Paths\excel.exe"))
        );
        assert!(APP_PATHS.iter().any(|p| p.contains("WOW6432Node")));
        assert!(APP_PATHS.iter().any(|p| !p.contains("WOW6432Node")));

        let quoted = pick_excel(
            &[
                r#""D:\Office\EXCEL.EXE""#.into(),
                r"D:\Office\EXCEL.EXE".into(),
            ],
            |p| p.eq_ignore_ascii_case(r"D:\Office\EXCEL.EXE"),
        );
        assert_eq!(quoted.as_deref(), Some(r"D:\Office\EXCEL.EXE"));

        let skipped = pick_excel(
            &[
                r"C:\missing\EXCEL.EXE".into(),
                r"C:\Windows\notepad.exe".into(),
                r"C:\Office\EXCEL.EXE".into(),
            ],
            |p| p.ends_with("EXCEL.EXE") && p.contains("Office"),
        );
        assert_eq!(skipped.as_deref(), Some(r"C:\Office\EXCEL.EXE"));

        assert!(pick_excel(&["excel.exe".into()], |_| true).is_none());
        assert!(pick_excel(&[r"C:\gone\EXCEL.EXE".into()], |_| false).is_none());
        assert_eq!(
            clean_exe(r#""C:\Office\EXCEL.EXE",0"#).as_deref(),
            Some(r"C:\Office\EXCEL.EXE")
        );
    }
}

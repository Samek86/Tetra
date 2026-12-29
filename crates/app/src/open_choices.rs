//! Per-kind choices for what a double-click (or Enter) in Tetra opens a file with:
//! Tetra's own viewer, the Windows default app, or a program the user named. There are
//! four kinds — PDF, Markdown, images (camera raw included) and Office documents — the
//! types Tetra has a viewer for. Tetra-internal only — Windows file associations are never
//! read or changed here. The default keeps the existing behavior (the Windows default app).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What opens one kind of file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "program")]
pub(crate) enum OpenChoice {
    /// The Windows default app (the existing behavior, and the default).
    #[default]
    Windows,
    /// Tetra's built-in viewer for the kind.
    Tetra,
    /// A program the user named; the file is passed as its one argument.
    Program(PathBuf),
}

impl OpenChoice {
    /// The dropdown's value for this choice.
    pub(crate) const fn pick(&self) -> OpenPick {
        match self {
            Self::Windows => OpenPick::Windows,
            Self::Tetra => OpenPick::Tetra,
            Self::Program(_) => OpenPick::Program,
        }
    }
}

/// The three choices as the settings dropdown holds them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum OpenPick {
    #[default]
    Windows,
    Tetra,
    Program,
}

/// A kind of file Tetra has a viewer for, as Settings › Open files lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OpenKind {
    Pdf,
    Markdown,
    Image,
    Office,
}

/// The extensions of each kind (lowercase, no dot): exactly the types Tetra's viewers
/// open. Images include camera raw, which the image viewer shows from the embedded
/// preview. Office is the Open XML kinds and the old binary formats MiruOffice opens;
/// templates it doesn't (.dotx, .xltx and their macro forms) and .xlsb aren't here, so
/// they keep the Windows default app, as before.
pub(crate) const OFFICE_EXTS: &[&str] = &[
    "docx", "docm", "xlsx", "xlsm", "pptx", "pptm", "ppsx", "ppsm", "potx", "potm", "doc", "dot",
    "xls", "xlt", "ppt", "pps", "pot",
];
const PDF_EXTS: &[&str] = &["pdf"];
const MARKDOWN_EXTS: &[&str] = &["md", "markdown"];
const IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "gif", "bmp", "webp", "tif", "tiff", "ico", "cur", "svg", "heic",
    "heif", "avif", "jxl", "psd", // Camera raw.
    "3fr", "arw", "cr2", "cr3", "dcr", "dng", "erf", "iiq", "kdc", "mef", "mos", "nef", "nrw",
    "orf", "pef", "raf", "raw", "rw2", "rwl", "srw",
];

impl OpenKind {
    pub(crate) const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Pdf => PDF_EXTS,
            Self::Markdown => MARKDOWN_EXTS,
            Self::Image => IMAGE_EXTS,
            Self::Office => OFFICE_EXTS,
        }
    }

    /// The kind of `ext` (lowercase, no dot), when Tetra has a viewer for it.
    pub(crate) fn of_extension(ext: &str) -> Option<Self> {
        [Self::Pdf, Self::Markdown, Self::Image, Self::Office]
            .into_iter()
            .find(|kind| kind.extensions().contains(&ext))
    }

    /// The kind of `path`, by its extension.
    pub(crate) fn of_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .and_then(|ext| Self::of_extension(&ext))
    }
}

/// An imported choice with a program this machine didn't name taken out: an imported file
/// must not make a double-click run a program the user never picked here (the same rule
/// as the external copy/preview programs). Tetra/Windows choices import as they are; a
/// program choice already this machine's own stays.
pub(crate) fn imported(own: &OpenChoice, from: &OpenChoice) -> OpenChoice {
    match from {
        OpenChoice::Program(_) if own != from => own.clone(),
        _ => from.clone(),
    }
}

/// The per-kind choices a version-12 file's per-extension map (`open_choices`) becomes:
/// within a kind, the choice most of its extensions held wins, so a kind set extension
/// by extension keeps its intent; a tie goes to Tetra over a named program over Windows.
pub(crate) fn migrated(
    per_extension: &BTreeMap<String, OpenChoice>,
) -> (OpenChoice, OpenChoice, OpenChoice) {
    (
        migrated_kind(per_extension, OpenKind::Pdf),
        migrated_kind(per_extension, OpenKind::Markdown),
        migrated_kind(per_extension, OpenKind::Image),
    )
}

fn migrated_kind(per_extension: &BTreeMap<String, OpenChoice>, kind: OpenKind) -> OpenChoice {
    // Count each distinct choice among the kind's extensions; extensions with no entry
    // count as Windows, as they behaved.
    let mut counted: Vec<(OpenChoice, usize)> = Vec::new();
    for ext in kind.extensions() {
        let choice = per_extension.get(*ext).cloned().unwrap_or_default();
        match counted.iter_mut().find(|(seen, _)| *seen == choice) {
            Some((_, n)) => *n += 1,
            None => counted.push((choice, 1)),
        }
    }
    let rank = |choice: &OpenChoice| match choice {
        OpenChoice::Tetra => 2,
        OpenChoice::Program(_) => 1,
        OpenChoice::Windows => 0,
    };
    counted
        .into_iter()
        .max_by_key(|(choice, n)| (*n, rank(choice)))
        .map_or_default(|(choice, _)| choice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_extension_has_a_tetra_viewer() {
        for kind in [
            OpenKind::Pdf,
            OpenKind::Markdown,
            OpenKind::Image,
            OpenKind::Office,
        ] {
            for ext in kind.extensions() {
                assert_eq!(OpenKind::of_extension(ext), Some(kind), "{ext}");
                let file_kind = arke_core::filetype::kind_for_extension(ext);
                use arke_core::filetype::FileKind;
                let known = match kind {
                    OpenKind::Pdf => file_kind == FileKind::Pdf,
                    OpenKind::Markdown => file_kind == FileKind::Text,
                    OpenKind::Image => file_kind == FileKind::Image,
                    // The macro and old-template Office kinds (.docm, .ppsx, .dot…)
                    // have no file kind of their own yet.
                    OpenKind::Office => matches!(
                        file_kind,
                        FileKind::Document
                            | FileKind::Spreadsheet
                            | FileKind::Presentation
                            | FileKind::Other
                    ),
                };
                assert!(known, "{ext}: {file_kind:?}");
            }
        }
        assert_eq!(OpenKind::of_path(Path::new("a.PDF")), Some(OpenKind::Pdf));
        assert_eq!(OpenKind::of_path(Path::new("a.cr3")), Some(OpenKind::Image));
        assert_eq!(OpenKind::of_path(Path::new("a.txt")), None);
        assert_eq!(
            OpenKind::of_path(Path::new("a.DOCX")),
            Some(OpenKind::Office)
        );
        assert_eq!(
            OpenKind::of_path(Path::new("a.xls")),
            Some(OpenKind::Office)
        );
        // Templates and .xlsb have no Tetra viewer: no kind, so the default app keeps them.
        assert_eq!(OpenKind::of_path(Path::new("a.dotx")), None);
        assert_eq!(OpenKind::of_path(Path::new("a.xltx")), None);
        assert_eq!(OpenKind::of_path(Path::new("a.xlsb")), None);
    }

    #[test]
    fn imported_programs_are_not_taken_over() {
        let mine = OpenChoice::Program(PathBuf::from(r"C:\mine.exe"));
        let theirs = OpenChoice::Program(PathBuf::from(r"C:\theirs.exe"));
        assert_eq!(imported(&mine, &theirs), mine);
        assert_eq!(imported(&OpenChoice::Windows, &theirs), OpenChoice::Windows);
        assert_eq!(imported(&mine, &mine), mine);
        assert_eq!(imported(&mine, &OpenChoice::Tetra), OpenChoice::Tetra);
    }

    #[test]
    fn per_extension_choices_migrate_by_kind() {
        let mut old = BTreeMap::new();
        old.insert("pdf".to_owned(), OpenChoice::Tetra);
        old.insert("md".to_owned(), OpenChoice::Tetra);
        // Images: two Tetra, one named program, the rest Windows — Windows is the
        // majority, so the kind keeps the existing behavior.
        old.insert("png".to_owned(), OpenChoice::Tetra);
        old.insert("jpg".to_owned(), OpenChoice::Tetra);
        old.insert(
            "gif".to_owned(),
            OpenChoice::Program(PathBuf::from(r"C:\view.exe")),
        );
        let (pdf, markdown, image) = migrated(&old);
        assert_eq!(pdf, OpenChoice::Tetra);
        // md Tetra against markdown Windows: a tie, Tetra wins.
        assert_eq!(markdown, OpenChoice::Tetra);
        assert_eq!(image, OpenChoice::Windows);

        // A kind set the same way for most of its extensions keeps that choice.
        let mut old = BTreeMap::new();
        for ext in IMAGE_EXTS {
            old.insert((*ext).to_owned(), OpenChoice::Tetra);
        }
        old.insert("png".to_owned(), OpenChoice::Windows);
        assert_eq!(migrated(&old).2, OpenChoice::Tetra);
        assert_eq!(migrated(&BTreeMap::new()), Default::default());
    }

    #[test]
    fn choices_round_trip_through_json() {
        for choice in [
            OpenChoice::Windows,
            OpenChoice::Tetra,
            OpenChoice::Program(PathBuf::from(r"C:\Apps\view.exe")),
        ] {
            let text = serde_json::to_string(&choice).unwrap();
            let back: OpenChoice = serde_json::from_str(&text).unwrap();
            assert_eq!(back, choice);
        }
    }
}

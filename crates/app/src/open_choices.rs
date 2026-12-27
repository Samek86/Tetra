//! Per-extension choices for what a double-click (or Enter) in Tetra opens a file with:
//! Tetra's own viewer, the Windows default app, or a program the user named. Tetra-internal
//! only — Windows file associations are never read or changed here. An extension with no
//! entry keeps the existing behavior (the Windows default app).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// What opens one extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "program")]
pub(crate) enum OpenChoice {
    /// The Windows default app (the existing behavior, and the default).
    #[default]
    Windows,
    /// Tetra's built-in viewer (PDF, Markdown or image, by extension).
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

/// The extension groups the settings page lists, in order: documents, images, camera raw.
/// Each entry is the extension (lowercase, no dot) and its dropdown's stable id.
pub(crate) const GROUPS: [(&str, &[(&str, &str)]); 3] = [
    (
        "documents",
        &[
            ("pdf", "open-choice-pdf"),
            ("md", "open-choice-md"),
            ("markdown", "open-choice-markdown"),
        ],
    ),
    (
        "images",
        &[
            ("png", "open-choice-png"),
            ("jpg", "open-choice-jpg"),
            ("jpeg", "open-choice-jpeg"),
            ("jfif", "open-choice-jfif"),
            ("gif", "open-choice-gif"),
            ("bmp", "open-choice-bmp"),
            ("webp", "open-choice-webp"),
            ("tif", "open-choice-tif"),
            ("tiff", "open-choice-tiff"),
            ("ico", "open-choice-ico"),
            ("cur", "open-choice-cur"),
            ("svg", "open-choice-svg"),
            ("heic", "open-choice-heic"),
            ("heif", "open-choice-heif"),
            ("avif", "open-choice-avif"),
            ("jxl", "open-choice-jxl"),
            ("psd", "open-choice-psd"),
        ],
    ),
    (
        "raw",
        &[
            ("3fr", "open-choice-3fr"),
            ("arw", "open-choice-arw"),
            ("cr2", "open-choice-cr2"),
            ("cr3", "open-choice-cr3"),
            ("dcr", "open-choice-dcr"),
            ("dng", "open-choice-dng"),
            ("erf", "open-choice-erf"),
            ("iiq", "open-choice-iiq"),
            ("kdc", "open-choice-kdc"),
            ("mef", "open-choice-mef"),
            ("mos", "open-choice-mos"),
            ("nef", "open-choice-nef"),
            ("nrw", "open-choice-nrw"),
            ("orf", "open-choice-orf"),
            ("pef", "open-choice-pef"),
            ("raf", "open-choice-raf"),
            ("raw", "open-choice-raw"),
            ("rw2", "open-choice-rw2"),
            ("rwl", "open-choice-rwl"),
            ("srw", "open-choice-srw"),
        ],
    ),
];

/// Whether `ext` (lowercase, no dot) is one the settings page lists — exactly the types
/// Tetra has a viewer for.
pub(crate) fn listed(ext: &str) -> bool {
    GROUPS
        .iter()
        .flat_map(|(_, exts)| exts.iter())
        .any(|(e, _)| *e == ext)
}

/// The choice for `path` in `choices`; Windows (existing behavior) when none is stored.
pub(crate) fn choice_for<'a>(
    choices: &'a BTreeMap<String, OpenChoice>,
    path: &Path,
) -> &'a OpenChoice {
    static WINDOWS: OpenChoice = OpenChoice::Windows;
    path.extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .and_then(|ext| choices.get(&ext))
        .unwrap_or(&WINDOWS)
}

/// Stores `choice` for `ext`; Windows removes the entry, so the default file stays empty.
pub(crate) fn store(choices: &mut BTreeMap<String, OpenChoice>, ext: &str, choice: OpenChoice) {
    if choice == OpenChoice::Windows {
        choices.remove(ext);
    } else {
        choices.insert(ext.to_owned(), choice);
    }
}

/// Imported choices with programs this machine didn't name taken out: an imported file
/// must not make a double-click run a program the user never picked here (the same rule
/// as the external copy/preview programs). Tetra/Windows choices import as they are; a
/// program choice already this machine's own stays.
pub(crate) fn imported(
    own: &BTreeMap<String, OpenChoice>,
    from: &BTreeMap<String, OpenChoice>,
) -> BTreeMap<String, OpenChoice> {
    from.iter()
        .filter_map(|(ext, choice)| match choice {
            OpenChoice::Program(_) if own.get(ext) != Some(choice) => {
                own.get(ext).map(|mine| (ext.clone(), mine.clone()))
            }
            _ => Some((ext.clone(), choice.clone())),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_extension_has_a_tetra_viewer() {
        for (_, exts) in GROUPS {
            for (ext, _) in exts {
                assert!(listed(ext), "{ext}");
                let kind = arke_core::filetype::kind_for_extension(ext);
                assert!(
                    matches!(
                        kind,
                        arke_core::filetype::FileKind::Pdf
                            | arke_core::filetype::FileKind::Text
                            | arke_core::filetype::FileKind::Image
                    ),
                    "{ext}: {kind:?}"
                );
            }
        }
    }

    #[test]
    fn default_is_windows_and_windows_clears() {
        let mut choices = BTreeMap::new();
        assert_eq!(
            choice_for(&choices, Path::new("a.PDF")),
            &OpenChoice::Windows
        );
        store(&mut choices, "pdf", OpenChoice::Tetra);
        assert_eq!(choice_for(&choices, Path::new("a.PDF")), &OpenChoice::Tetra);
        store(&mut choices, "pdf", OpenChoice::Windows);
        assert!(choices.is_empty());
    }

    #[test]
    fn imported_programs_are_not_taken_over() {
        let mut own = BTreeMap::new();
        store(
            &mut own,
            "jpg",
            OpenChoice::Program(PathBuf::from(r"C:\mine.exe")),
        );
        let mut from = BTreeMap::new();
        store(&mut from, "pdf", OpenChoice::Tetra);
        store(
            &mut from,
            "jpg",
            OpenChoice::Program(PathBuf::from(r"C:\theirs.exe")),
        );
        store(
            &mut from,
            "png",
            OpenChoice::Program(PathBuf::from(r"C:\theirs.exe")),
        );
        let got = imported(&own, &from);
        assert_eq!(got.get("pdf"), Some(&OpenChoice::Tetra));
        assert_eq!(
            got.get("jpg"),
            Some(&OpenChoice::Program(PathBuf::from(r"C:\mine.exe")))
        );
        assert!(!got.contains_key("png"));
    }

    #[test]
    fn choices_round_trip_through_json() {
        let mut choices = BTreeMap::new();
        store(&mut choices, "pdf", OpenChoice::Tetra);
        store(
            &mut choices,
            "jpg",
            OpenChoice::Program(PathBuf::from(r"C:\Apps\view.exe")),
        );
        let text = serde_json::to_string(&choices).unwrap();
        let back: BTreeMap<String, OpenChoice> = serde_json::from_str(&text).unwrap();
        assert_eq!(back, choices);
    }
}

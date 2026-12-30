//! Office documents rendered as pages and sheets by MiruOffice
//! (`miruoffice-gpui`, AGPL-3.0; its parsers are silurus, MIT — see
//! THIRD_PARTY_NOTICES.md), for the preview pane and Quick Look.
//!
//! The file's bytes are read on the preview thread ([`load`], capped like the
//! fallback renderer); the entity is made on the UI thread from those bytes
//! (`miruoffice_gpui::open_document`, which parses on its own background
//! executor, so neither reading nor parsing freezes the UI). When
//! `open_document` refuses the file — encrypted, oversize, a container that
//! doesn't match its extension — the pane falls back to Arke's own text/grid/
//! card preview (`office.rs`), or to the kind icon for the old binary formats.
//! Templates MiruOffice doesn't open (.dotx, .xltx and their macro forms) and
//! .xlsb never come here: they keep the fallback preview or the icon, as before.
//! Presentations don't come here either: MiruOffice's slide view takes the
//! keyboard on every render, which would trap the list's and Quick Look's
//! arrows and Space in the pane, so a presentation keeps Arke's slide cards
//! here and renders in the Office viewer window (`office_viewer.rs`) instead.
//!
//! One entity per file: it lives in the preview body, so re-rendering the pane
//! or Quick Look only clones the handle, and the last document shown is kept
//! ([`CachedOffice`]) so stepping away and back doesn't parse it again. A file
//! saved again (size or modified time moved) is read and parsed anew.

use std::path::{Path, PathBuf};

use arke_core::{Entry, Fs};
use gpui::Entity;
use miruoffice_gpui::OfficeView;

use super::PreviewData;
use crate::open_choices::OFFICE_EXTS;

/// Largest Office file rendered here: the fallback renderer's cap, so a file
/// too large for one is too large for the other and the message is the same.
pub(super) const MAX_BYTES: u64 = arke_core::office::MAX_FILE;

/// The presentation extensions, which keep the fallback preview here (see above).
const PRESENTATION_EXTS: &[&str] = &[
    "pptx", "pptm", "ppsx", "ppsm", "potx", "potm", "ppt", "pps", "pot",
];

/// Whether MiruOffice renders a file of this name in the pane (by extension; the
/// container itself is checked by `open_document`).
pub(super) fn supported(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, ext)| {
        !stem.is_empty()
            && OFFICE_EXTS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
            && !PRESENTATION_EXTS
                .iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
    })
}

/// Reads an Office file's bytes on a background thread, for the entity the UI
/// thread makes from them. Never called for a cloud placeholder: the pane
/// shows those as online-only instead of downloading them (see
/// `PreviewPane::start_preview`).
pub(super) fn load(fs: &dyn Fs, path: &Path, size: u64, name: &str) -> PreviewData {
    if size > MAX_BYTES {
        return PreviewData::Unreadable(t!("preview.office_too_large").into_owned());
    }
    match fs.read(path, MAX_BYTES) {
        Ok(bytes) => PreviewData::Office {
            bytes,
            name: name.to_owned(),
        },
        Err(_) => PreviewData::Nothing(None),
    }
}

/// The last Office document a pane rendered, kept so showing the same file
/// again reuses its entity (and its parse) instead of opening it anew.
pub(super) struct CachedOffice {
    path: PathBuf,
    size: u64,
    modified: Option<std::time::SystemTime>,
    view: Entity<OfficeView>,
}

impl CachedOffice {
    pub(super) fn new(path: PathBuf, entry: &Entry, view: Entity<OfficeView>) -> Self {
        Self {
            path,
            size: entry.size,
            modified: entry.modified,
            view,
        }
    }

    /// The kept entity, when it is this file unchanged (same path, size and
    /// modified time — the identity the PDF page cache uses).
    pub(super) fn get(&self, path: &Path, entry: &Entry) -> Option<Entity<OfficeView>> {
        (self.path == path && self.size == entry.size && self.modified == entry.modified)
            .then(|| self.view.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_names_are_the_miruoffice_kinds() {
        for name in [
            "a.docx", "a.DOCM", "a.xlsx", "a.xlsm", "a.doc", "a.dot", "a.xls", "a.xlt",
        ] {
            assert!(supported(name), "{name}");
        }
        // Presentations (the slide view takes the keyboard), templates, .xlsb and
        // everything else keep the fallback or the icon.
        for name in [
            "a.pptx",
            "a.pptm",
            "a.ppsx",
            "a.ppsm",
            "a.potx",
            "a.potm",
            "a.ppt",
            "a.pps",
            "a.pot",
            "a.dotx",
            "a.dotm",
            "a.xltx",
            "a.xltm",
            "a.xlsb",
            "a.pdf",
            "a.odt",
            "docx",
            "a.docx.bak",
            ".docx",
        ] {
            assert!(!supported(name), "{name}");
        }
    }
}

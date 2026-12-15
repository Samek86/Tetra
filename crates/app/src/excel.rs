//! Excel read-only open, and tidy-to-A1 for `.xlsx` and `.xlsm`.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! Maguro stores the four checkboxes in its session file. Tetra remembers them for this
//! process only.

mod apply;
mod kind;
mod ooxml;

pub(crate) use apply::{TidyReport, summary, tidy_paths};
#[cfg(windows)]
pub(crate) use kind::{APP_PATHS, path_is_file, pick_excel, readonly_args};
pub(crate) use kind::{readonly_targets, tidy_targets};
use ooxml::TidyOptions;

/// The four tidy checkboxes. The first three change the workbook; backup copies it first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per checkbox, remembered and applied together"
)]
pub(crate) struct TidyChoices {
    /// Move the selection to A1 (or to the merge that contains A1).
    pub(crate) a1: bool,
    /// Set the sheet zoom to 100%.
    pub(crate) zoom: bool,
    /// Select the first sheet.
    pub(crate) first: bool,
    /// Keep a `.bak.xlsx` or `.bak.xlsm` copy of the original.
    pub(crate) backup: bool,
}

impl TidyChoices {
    /// What the dialog offers the first time: tidy on, backup off.
    pub(crate) const DEFAULT: Self = Self {
        a1: true,
        zoom: true,
        first: true,
        backup: false,
    };

    fn options(self) -> TidyOptions {
        TidyOptions {
            selection_a1: self.a1,
            zoom_100: self.zoom,
            first_sheet: self.first,
        }
    }

    /// Whether OK should rewrite files. Backup alone does not.
    pub(crate) fn changes_files(self) -> bool {
        self.options().changes_files()
    }
}

/// Checked boxes for the rest of this process.
static CHOICES: parking_lot::Mutex<TidyChoices> = parking_lot::Mutex::new(TidyChoices::DEFAULT);

/// The checkboxes as last confirmed, or the defaults.
pub(crate) fn choices() -> TidyChoices {
    *CHOICES.lock()
}

/// Remember `choices` until the process exits. Not written to settings.
pub(crate) fn remember(choices: TidyChoices) {
    *CHOICES.lock() = choices;
}

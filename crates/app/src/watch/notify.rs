//! Turns a burst into the balloon Maguro shows: a title, one line, and the folder underneath.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::sync::Arc;

use rust_i18n::t;

use super::live::{Note, Shared};
use super::window::kind_label;

pub(crate) fn show(shared: &Arc<Shared>, notes: &[Note]) {
    for note in notes {
        let kind = kind_label(note.kind);
        let body = t!(
            "watch.notify",
            name = note.item.as_str(),
            kind = kind.as_str()
        )
        .into_owned();
        let title = if note.file {
            t!("watch.file_changed").into_owned()
        } else {
            t!("watch.changed").into_owned()
        };
        crate::platform::folder_watch::notify(shared, &note.path, &title, &body, &note.folder);
    }
}

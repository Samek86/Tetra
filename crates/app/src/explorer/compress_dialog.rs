//! The Compress dialog: the archive's name (its extension follows the format), the format,
//! and, under "Advanced settings", the other formats, the compression level and, where the
//! format takes them, a password, name encryption, split volumes and the integrity test.
//!
//! The basic state offers the three representative formats (ZIP, 7z, TAR.GZ); the rest
//! (TAR, TAR.ZST, TAR.BZ2, TAR.XZ, and any later format such as TAR.LZ4 or TAR.BR) are
//! chosen in the advanced settings ([`CompressFormat::is_basic`]). The basic format row
//! always shows those three: a chosen advanced format is named by the extension and by
//! the other-formats row. No archive comment, no deleting the originals, no remembered
//! choices and no estimated size: the dialog opens at the defaults every time.
//!
//! What the dialog asks for is a [`CompressOptionsUi`], handed to
//! `Explorer::compress_with` and carried by the archive job to its thread
//! (`menu/archive/run.rs`), which maps it onto `arke_core::archive::pack`'s
//! `PackOptions`. What a format can't take (a TAR's password or split volumes) is
//! dropped by [`CompressOptionsUi::sanitized`] here and refused by the backend too,
//! so nothing is silently made as another format or without its password.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Entity, FocusHandle, Focusable as _, KeyBinding,
    KeyDownEvent, MouseDownEvent, Pixels, Subscription, Window, actions, anchored, canvas,
    deferred, div, point, prelude::*, px, svg,
};
use rust_i18n::t;

use super::Explorer;
use super::menu::zip_stem_for_targets;
use super::packed::folder_on_disk;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::dropdown::{self, Dropdown, DropdownOption, dropdown_button};
use crate::components::{
    Button, Dialog, DialogButtons, DialogWidth, Link, Segmented, Switch, error_line,
};
use crate::keynav::KeyStop as _;
use crate::net_dialog::{field, label};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

actions!(compress_dialog, [CompressDialogCancel]);

const CONTEXT: &str = "CompressDialog";

/// Width of the split-volume dropdown, as the mockup draws it.
fn split_dropdown_w() -> Pixels {
    theme::scaled_px(160.)
}

/// Height of one segment: the track's padding makes the whole control 32 px, as the mockup.
fn segment_h() -> Pixels {
    theme::scaled_px(28.)
}

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        CompressDialogCancel,
        Some(CONTEXT),
    )]);
}

/// A format the dialog can ask for. The order is the order of the segments: the basic three
/// first, then the advanced ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CompressFormat {
    #[default]
    Zip,
    SevenZip,
    TarGz,
    Tar,
    TarZst,
    TarBz2,
    TarXz,
}

impl CompressFormat {
    /// Every format, basic ones first.
    pub(crate) const ALL: [Self; 7] = [
        Self::Zip,
        Self::SevenZip,
        Self::TarGz,
        Self::Tar,
        Self::TarZst,
        Self::TarBz2,
        Self::TarXz,
    ];

    /// Shown without opening the advanced settings: the three representative formats.
    /// Every other format (a later TAR.LZ4 or TAR.BR too) is advanced-only.
    pub(crate) const fn is_basic(self) -> bool {
        matches!(self, Self::Zip | Self::SevenZip | Self::TarGz)
    }

    /// The segment's text: the format's name, the same in every language.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Zip => "ZIP",
            Self::SevenZip => "7z",
            Self::TarGz => "TAR.GZ",
            Self::Tar => "TAR",
            Self::TarZst => "TAR.ZST",
            Self::TarBz2 => "TAR.BZ2",
            Self::TarXz => "TAR.XZ",
        }
    }

    /// The file name's extension, without the dot: appended to the name the user types.
    pub(crate) const fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
            Self::TarGz => "tar.gz",
            Self::Tar => "tar",
            Self::TarZst => "tar.zst",
            Self::TarBz2 => "tar.bz2",
            Self::TarXz => "tar.xz",
        }
    }

    /// A TAR, compressed or not: no password and no split volumes.
    pub(crate) const fn is_tar_family(self) -> bool {
        matches!(
            self,
            Self::TarGz | Self::Tar | Self::TarZst | Self::TarBz2 | Self::TarXz
        )
    }

    /// A password can be put on it (ZIP and 7z only).
    pub(crate) const fn supports_password(self) -> bool {
        matches!(self, Self::Zip | Self::SevenZip)
    }

    /// The file names themselves can be encrypted, hiding the list (7z only).
    pub(crate) const fn supports_encrypt_names(self) -> bool {
        matches!(self, Self::SevenZip)
    }

    /// The archive can be split into volumes (ZIP and 7z only).
    pub(crate) const fn supports_split(self) -> bool {
        matches!(self, Self::Zip | Self::SevenZip)
    }

    /// A level means anything: a plain TAR stores, whatever is picked.
    pub(crate) const fn level_applies(self) -> bool {
        !matches!(self, Self::Tar)
    }

    /// The backend format this asks `arke_core::archive::pack` for.
    pub(crate) const fn kind(self) -> arke_core::archive::ArchiveKind {
        use arke_core::archive::ArchiveKind;
        match self {
            Self::Zip => ArchiveKind::Zip,
            Self::SevenZip => ArchiveKind::SevenZip,
            Self::TarGz => ArchiveKind::TarGz,
            Self::Tar => ArchiveKind::Tar,
            Self::TarZst => ArchiveKind::TarZst,
            Self::TarBz2 => ArchiveKind::TarBz2,
            Self::TarXz => ArchiveKind::TarXz,
        }
    }
}

/// How hard to compress, as the dialog offers it. The backend maps each to the format's
/// own scale when it learns the formats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CompressLevel {
    /// Stored, not compressed.
    Store,
    Fast,
    #[default]
    Normal,
    Max,
}

impl CompressLevel {
    pub(crate) const ALL: [Self; 4] = [Self::Store, Self::Fast, Self::Normal, Self::Max];

    fn label(self) -> String {
        match self {
            Self::Store => t!("compress.level_store").into_owned(),
            Self::Fast => t!("compress.level_fast").into_owned(),
            Self::Normal => t!("compress.level_normal").into_owned(),
            Self::Max => t!("compress.level_max").into_owned(),
        }
    }

    /// The backend level this asks `arke_core::archive::pack` for.
    pub(crate) const fn backend(self) -> arke_core::archive::CompressionLevel {
        use arke_core::archive::CompressionLevel;
        match self {
            Self::Store => CompressionLevel::Store,
            Self::Fast => CompressionLevel::Fast,
            Self::Normal => CompressionLevel::Normal,
            Self::Max => CompressionLevel::Max,
        }
    }

    /// The segment's debug selector suffix.
    const fn id(self) -> &'static str {
        match self {
            Self::Store => "store",
            Self::Fast => "fast",
            Self::Normal => "normal",
            Self::Max => "max",
        }
    }
}

/// How the archive is split, as the dropdown offers it. Converted to bytes for
/// [`CompressOptionsUi::split_size_bytes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CompressSplit {
    #[default]
    None,
    Mb10,
    Mb100,
    Mb700,
    Gb1,
    Gb4,
}

impl CompressSplit {
    const ALL: [Self; 6] = [
        Self::None,
        Self::Mb10,
        Self::Mb100,
        Self::Mb700,
        Self::Gb1,
        Self::Gb4,
    ];

    fn label(self) -> String {
        match self {
            Self::None => t!("compress.split_none").into_owned(),
            Self::Mb10 => t!("compress.split_10mb").into_owned(),
            Self::Mb100 => t!("compress.split_100mb").into_owned(),
            Self::Mb700 => t!("compress.split_700mb").into_owned(),
            Self::Gb1 => t!("compress.split_1gb").into_owned(),
            Self::Gb4 => t!("compress.split_4gb").into_owned(),
        }
    }

    /// Volume size in bytes; `None` when the archive is one file.
    const fn bytes(self) -> Option<u64> {
        const MB: u64 = 1024 * 1024;
        const GB: u64 = 1024 * MB;
        match self {
            Self::None => None,
            Self::Mb10 => Some(10 * MB),
            Self::Mb100 => Some(100 * MB),
            Self::Mb700 => Some(700 * MB),
            Self::Gb1 => Some(GB),
            Self::Gb4 => Some(4 * GB),
        }
    }

    /// The option's debug selector.
    const fn selector(self) -> &'static str {
        match self {
            Self::None => "compress-split-none",
            Self::Mb10 => "compress-split-10mb",
            Self::Mb100 => "compress-split-100mb",
            Self::Mb700 => "compress-split-700mb",
            Self::Gb1 => "compress-split-1gb",
            Self::Gb4 => "compress-split-4gb",
        }
    }
}

/// What the dialog asks the backend for: the boundary between this UI and the archive
/// writer. The password lives only here, in the job that carries it and in the writer it
/// is handed to: never logged (the `Debug` below hides it), never saved.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct CompressOptionsUi {
    pub(crate) format: CompressFormat,
    pub(crate) level: CompressLevel,
    pub(crate) password: Option<String>,
    /// Encrypt the file names too (7z with a password only; see [`Self::sanitized`]).
    pub(crate) encrypt_file_names: bool,
    /// Split into volumes of at most this many bytes; `None` for one file.
    pub(crate) split_size_bytes: Option<u64>,
    /// Read the finished archive back and check it before reporting success.
    pub(crate) test_after: bool,
}

impl std::fmt::Debug for CompressOptionsUi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompressOptionsUi")
            .field("format", &self.format)
            .field("level", &self.level)
            .field("password", &self.password.as_ref().map(|_| "<hidden>"))
            .field("encrypt_file_names", &self.encrypt_file_names)
            .field("split_size_bytes", &self.split_size_bytes)
            .field("test_after", &self.test_after)
            .finish()
    }
}

impl CompressOptionsUi {
    /// The options as the backend may take them: a password only where the format takes
    /// one, name encryption only on a 7z that has a password, split volumes only on ZIP
    /// and 7z, and no level on a plain TAR.
    pub(crate) fn sanitized(mut self) -> Self {
        if !self.format.supports_password() {
            self.password = None;
        }
        if self.password.as_deref().is_some_and(str::is_empty) {
            self.password = None;
        }
        if !self.format.supports_encrypt_names() || self.password.is_none() {
            self.encrypt_file_names = false;
        }
        if !self.format.level_applies() {
            self.level = CompressLevel::Store;
        }
        if !self.format.supports_split() || self.split_size_bytes == Some(0) {
            self.split_size_bytes = None;
        }
        self
    }
}

/// The name the user typed, as the archive's stem: trimmed, and without an archive
/// extension they typed themselves (the format's own is appended, and follows the segments).
fn normalize_stem(typed: &str) -> String {
    let mut stem = typed.trim();
    // Longest first, so ".tar.gz" goes whole rather than leaving ".tar".
    let mut suffixes: Vec<&str> = CompressFormat::ALL
        .iter()
        .map(|format| format.extension())
        // Formats the backend reads but the dialog doesn't offer: typed, they still
        // give way to the chosen format's extension.
        .chain(["tar.lz4", "tar.br"])
        .collect();
    suffixes.sort_by_key(|ext| std::cmp::Reverse(ext.len()));
    for ext in suffixes {
        if stem.len() > ext.len() + 1
            && stem
                .get(stem.len() - ext.len() - 1..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case(&format!(".{ext}")))
        {
            stem = &stem[..stem.len() - ext.len() - 1];
            break;
        }
    }
    stem.trim_end_matches(['.', ' ']).to_owned()
}

/// What is wrong with what was asked, for the error line.
#[derive(Clone, PartialEq, Eq)]
enum Bad {
    /// The name can't be a file name (the message is `validate_file_name`'s).
    Name(String),
    /// The password and its confirmation differ.
    PasswordMismatch,
    /// File-name encryption was asked for without a password: silently making a
    /// plaintext archive would betray the switch the user turned on.
    EncryptNeedsPassword,
}

impl Bad {
    fn text(&self) -> String {
        match self {
            Self::Name(message) => message.clone(),
            Self::PasswordMismatch => t!("compress.password_mismatch").into_owned(),
            Self::EncryptNeedsPassword => t!("compress.encrypt_needs_password").into_owned(),
        }
    }
}

/// The open list of split sizes.
struct SplitList {
    /// The option the keyboard is on, the chosen one until a key moves it.
    cursor: usize,
    /// Whether that shows: once a key opened the list or moved in it.
    keyboard: bool,
    /// The window the list is drawn in (`popup.rs`).
    popup: crate::popup::Single,
}

/// One Compress, asked about before it runs.
pub(crate) struct CompressDialog {
    targets: Vec<(PathBuf, bool)>,
    /// The folder the archive goes into, fixed when the dialog opened.
    parent: PathBuf,
    /// Under the title: how many items, and their size when it is known whole.
    summary: String,
    name: Entity<TextInput>,
    password: Entity<TextInput>,
    password_confirm: Entity<TextInput>,
    format: CompressFormat,
    level: CompressLevel,
    /// The advanced settings are shown.
    details: bool,
    encrypt_file_names: bool,
    split: CompressSplit,
    test_after: bool,
    error: Option<Bad>,
    scope: FocusHandle,
    /// The split dropdown: its button's focus and place, and its list while that is open.
    split_key: FocusHandle,
    split_button: Rc<Cell<Option<Bounds<Pixels>>>>,
    split_list: Option<SplitList>,
    _name: Subscription,
    _password: Subscription,
    _password_confirm: Subscription,
}

impl Explorer {
    /// "Compress" in the menu: asks the name, the format and the rest first. The name
    /// starts as the one the menu said, and the archive goes where it would have gone.
    pub(crate) fn open_compress(
        &mut self,
        targets: &[(PathBuf, bool)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if targets.is_empty() {
            return;
        }
        let Some(parent) = self.targets_dir().map(folder_on_disk) else {
            return;
        };
        let stem = zip_stem_for_targets(self.current_path(), targets);
        let summary = self.compress_summary(targets.len());
        let name = cx.new(|cx| TextInput::new("", cx).key_stop());
        name.update(cx, |input, cx| {
            input.set_text(stem, cx);
            input.select_all_text(cx);
        });
        let password = cx.new(|cx| {
            let mut input = TextInput::new("", cx).key_stop();
            input.set_masked(true, cx);
            input
        });
        let password_confirm = cx.new(|cx| {
            let mut input =
                TextInput::new(t!("compress.password_confirm").into_owned(), cx).key_stop();
            input.set_masked(true, cx);
            input
        });
        let name_sub = cx.subscribe_in(&name, window, Self::on_compress_field);
        let password_sub = cx.subscribe_in(&password, window, Self::on_compress_field);
        let confirm_sub = cx.subscribe_in(&password_confirm, window, Self::on_compress_field);
        window.focus(&name.focus_handle(cx), cx);
        self.compress_dialog = Some(CompressDialog {
            targets: targets.to_vec(),
            parent,
            summary,
            name,
            password,
            password_confirm,
            format: CompressFormat::default(),
            level: CompressLevel::default(),
            details: false,
            encrypt_file_names: false,
            split: CompressSplit::default(),
            test_after: false,
            error: None,
            scope: cx.focus_handle(),
            split_key: cx.focus_handle().tab_stop(true),
            split_button: Rc::new(Cell::new(None)),
            split_list: None,
            _name: name_sub,
            _password: password_sub,
            _password_confirm: confirm_sub,
        });
        cx.notify();
    }

    /// "3 items · 128 MB": the size only when every selected folder's is known, so the
    /// total is never quietly short.
    fn compress_summary(&self, count: usize) -> String {
        let mut summary = tn!("compress.summary", count).into_owned();
        let whole = self
            .selection_totals()
            .is_some_and(|totals| totals.uncounted_dirs == 0);
        if whole && let Some(size) = self.selected_size() {
            summary.push_str(&t!("ops.separator"));
            summary.push_str(&arke_core::format::format_size(size));
        }
        summary
    }

    fn on_compress_field(
        &mut self,
        _: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Confirm => self.confirm_compress(window, cx),
            InputEvent::Cancel => self.close_compress(window, cx),
            InputEvent::Changed => {
                if let Some(dialog) = self.compress_dialog.as_mut()
                    && dialog.error.take().is_some()
                {
                    cx.notify();
                }
            }
        }
    }

    /// Edits the open dialog's choices (a segment, the switch, the details link).
    fn edit_compress(&mut self, edit: impl FnOnce(&mut CompressDialog), cx: &mut Context<Self>) {
        self.close_compress_split(cx);
        if let Some(dialog) = self.compress_dialog.as_mut() {
            edit(dialog);
            dialog.error = None;
            cx.notify();
        }
    }

    fn confirm_compress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.compress_dialog.as_ref() else {
            return;
        };
        let stem = normalize_stem(dialog.name.read(cx).text());
        let full = format!("{stem}.{}", dialog.format.extension());
        let split_size_bytes = dialog
            .format
            .supports_split()
            .then_some(dialog.split.bytes())
            .flatten();
        // The longest name the job will make: a split volume's ".001", and the
        // ".partial" the archive is written under first. That name has to be a file
        // name too, or the job fails only after compressing.
        let longest = if split_size_bytes.is_some() {
            format!("{full}.001.partial")
        } else {
            format!("{full}.partial")
        };
        let bad = if stem.is_empty() {
            Some(Bad::Name(
                arke_core::path::validate_file_name("")
                    .err()
                    .map_or_else(String::new, |e| e.to_string()),
            ))
        } else if let Err(e) = arke_core::path::validate_file_name(&longest) {
            Some(Bad::Name(e.to_string()))
        } else if dialog.format.supports_password()
            && dialog.password.read(cx).text() != dialog.password_confirm.read(cx).text()
        {
            Some(Bad::PasswordMismatch)
        } else if dialog.encrypt_file_names
            && dialog.format.supports_encrypt_names()
            && dialog.password.read(cx).text().is_empty()
        {
            Some(Bad::EncryptNeedsPassword)
        } else {
            None
        };
        let options = CompressOptionsUi {
            format: dialog.format,
            level: dialog.level,
            password: dialog
                .format
                .supports_password()
                .then(|| dialog.password.read(cx).text().to_owned())
                .filter(|password| !password.is_empty()),
            encrypt_file_names: dialog.encrypt_file_names,
            split_size_bytes,
            test_after: dialog.test_after,
        }
        .sanitized();
        if let Some(bad) = bad {
            let focus = match bad {
                Bad::Name(_) => dialog.name.focus_handle(cx),
                Bad::PasswordMismatch => dialog.password_confirm.focus_handle(cx),
                Bad::EncryptNeedsPassword => dialog.password.focus_handle(cx),
            };
            if let Some(dialog) = self.compress_dialog.as_mut() {
                dialog.error = Some(bad);
            }
            window.focus(&focus, cx);
            cx.notify();
            return;
        }
        let Some(dialog) = self.compress_dialog.take() else {
            return;
        };
        // The password fields are emptied as the dialog goes, as on Cancel; what was
        // typed lives in `options` (and the job that carries it) only.
        dialog
            .password
            .update(cx, |input, cx| input.set_text("", cx));
        dialog
            .password_confirm
            .update(cx, |input, cx| input.set_text("", cx));
        window.focus(&self.list_focus, cx);
        self.compress_with(&dialog.targets, dialog.parent, stem, options, cx);
        cx.notify();
    }

    /// Debug builds: the dialog as a capture wants it (`ARKE_DEBUG_OPEN=compress-*`):
    /// the format chosen and the advanced settings shown or not.
    #[cfg(debug_assertions)]
    pub(crate) fn debug_preset_compress(
        &mut self,
        format: CompressFormat,
        details: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(dialog) = self.compress_dialog.as_mut() {
            dialog.format = format;
            dialog.details = details;
            dialog.encrypt_file_names = format == CompressFormat::SevenZip;
            cx.notify();
        }
    }

    fn close_compress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.compress_dialog.take() {
            dialog
                .password
                .update(cx, |input, cx| input.set_text("", cx));
            dialog
                .password_confirm
                .update(cx, |input, cx| input.set_text("", cx));
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    /// Opens the split list at the chosen size; `keyboard` when a key or a screen reader did.
    fn open_compress_split(&mut self, keyboard: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.compress_dialog.as_ref() else {
            return;
        };
        if !dialog.details || !dialog.format.supports_split() {
            return;
        }
        let cursor = CompressSplit::ALL
            .iter()
            .position(|split| *split == dialog.split)
            .unwrap_or(0);
        window.focus(&dialog.split_key, cx);
        if let Some(dialog) = self.compress_dialog.as_mut() {
            dialog.split_list = Some(SplitList {
                cursor,
                keyboard,
                popup: crate::popup::Single::new(),
            });
        }
        cx.notify();
    }

    /// Closes the split list; `false` when it wasn't open.
    fn close_compress_split(&mut self, cx: &mut Context<Self>) -> bool {
        let closed = self
            .compress_dialog
            .as_mut()
            .is_some_and(|dialog| dialog.split_list.take().is_some());
        if closed {
            cx.notify();
        }
        closed
    }

    /// Chooses split option `ix` and closes the list.
    fn pick_compress_split(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(split) = CompressSplit::ALL.get(ix).copied()
            && let Some(dialog) = self.compress_dialog.as_mut()
        {
            dialog.split = split;
            dialog.split_list = None;
            dialog.error = None;
        }
        cx.notify();
    }

    /// The keys of the split dropdown: closed, the arrows, Home and End choose, and Alt+Down
    /// or F4 opens the list; open, they move in it, and Enter or Space choose.
    fn compress_split_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog) = self.compress_dialog.as_ref() else {
            return;
        };
        let cursor = dialog.split_list.as_ref().map(|list| list.cursor);
        let at = cursor.unwrap_or_else(|| {
            CompressSplit::ALL
                .iter()
                .position(|split| *split == dialog.split)
                .unwrap_or(0)
        });
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        if dropdown::opens(&event.keystroke) {
            cx.stop_propagation();
            match cursor {
                Some(at) => self.pick_compress_split(at, cx),
                None => self.open_compress_split(true, window, cx),
            }
            return;
        }
        if mods.control || mods.alt || mods.platform || mods.function {
            return;
        }
        if cursor.is_some() && matches!(key, "enter" | "space") {
            cx.stop_propagation();
            self.pick_compress_split(at, cx);
            return;
        }
        let Some(to) = dropdown::step(at, CompressSplit::ALL.len(), key) else {
            return;
        };
        cx.stop_propagation();
        if let Some(list) = self
            .compress_dialog
            .as_mut()
            .and_then(|dialog| dialog.split_list.as_mut())
        {
            list.cursor = to;
            list.keyboard = true;
            cx.notify();
        } else if to != at {
            self.pick_compress_split(to, cx);
        }
    }

    /// Before the dialog draws: an open split list is shown in a window of its own under its
    /// button. It closes when the keyboard went to another control.
    fn sync_compress_split(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hide = self.compress_dialog.as_ref().is_some_and(|dialog| {
            dialog.split_list.is_some()
                && (!dialog.details
                    || !dialog.format.supports_split()
                    || !dialog.split_key.is_focused(window))
        });
        if hide {
            self.close_compress_split(cx);
        }
        let Some(dialog) = self.compress_dialog.as_mut() else {
            return;
        };
        let (Some(list), Some(button)) = (dialog.split_list.as_mut(), dialog.split_button.get())
        else {
            return;
        };
        let control = crate::popup::rect_to_screen(window, button);
        list.popup.ensure(
            || crate::popup::Anchor::Below {
                control,
                align_right: true,
            },
            |this: &mut Self| {
                this.compress_dialog
                    .as_mut()?
                    .split_list
                    .as_mut()
                    .map(|list| &mut list.popup)
            },
            Self::compress_split_panel,
            |this, _, cx| {
                this.close_compress_split(cx);
            },
            window,
            cx,
        );
    }

    /// The split list, drawn in its own window, as wide as its button.
    fn compress_split_panel(
        &mut self,
        _: Pixels,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let dialog = self.compress_dialog.as_ref()?;
        let list = dialog.split_list.as_ref()?;
        let cursor = list.keyboard.then_some(list.cursor);
        let chosen = dialog.split;
        let count = CompressSplit::ALL.len();
        let width = dialog
            .split_button
            .get()
            .map_or_else(split_dropdown_w, |button| button.size.width);
        let this = cx.weak_entity();
        Some(
            Dropdown::new("compress-split-list", count)
                .label(t!("compress.split").into_owned())
                .w(width)
                .children(
                    CompressSplit::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(ix, split)| {
                            let this = this.clone();
                            DropdownOption::new(("compress-split-option", ix), split.label())
                                .selector(split.selector())
                                .selected(split == chosen)
                                .highlighted(cursor == Some(ix))
                                .focused(cursor == Some(ix) && crate::a11y::active())
                                .position(ix, count)
                                .on_click(move |_, _, cx| {
                                    let _ = this
                                        .update(cx, |this, cx| this.pick_compress_split(ix, cx));
                                })
                        }),
                )
                .into_any_element(),
        )
    }

    pub(super) fn render_compress_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        self.sync_compress_split(window, cx);
        self.draw_compress_dialog(window, cx)
    }

    fn draw_compress_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let dialog = self.compress_dialog.as_ref()?;
        let panel = Dialog::new("compress-dialog", t!("compress.title").into_owned())
            .width(DialogWidth::Form)
            .message(dialog.summary.clone())
            .viewport(window.viewport_size())
            .focus_scope(&dialog.scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &CompressDialogCancel, window, cx| {
                // Esc closes the open split list first.
                if !this.close_compress_split(cx) {
                    this.close_compress(window, cx);
                }
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_compress(window, cx);
            }))
            .child(compress_name_row(dialog, window, cx))
            .child(compress_format_row(dialog, cx))
            .child(compress_details_link(dialog, cx));
        let panel = if dialog.details {
            panel.child(compress_details(dialog, window, cx))
        } else {
            panel
        };
        let panel = panel
            .when_some(dialog.error.clone(), |panel, bad| {
                let text = bad.text();
                panel.child(
                    error_line(text.clone())
                        .id("compress-bad")
                        .debug_selector(|| "compress-bad".to_owned())
                        .a11y_live(gpui::Role::Alert, text),
                )
            })
            .buttons(DialogButtons::new(
                Button::new("compress-cancel", t!("confirm.cancel").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.close_compress(window, cx);
                    }),
                ),
                Button::new("compress-ok", t!("compress.title").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.confirm_compress(window, cx);
                    }),
                ),
            ));
        Some(
            deferred(anchored().position(point(px(0.), px(0.))).child(panel))
                .with_priority(2)
                .into_any_element(),
        )
    }
}

/// The name, with the format's extension at the field's right end: typed or not, the
/// extension is the format's.
fn compress_name_row(dialog: &CompressDialog, window: &Window, cx: &App) -> impl IntoElement {
    let focused = dialog.name.focus_handle(cx).is_focused(window);
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(t!("compress.file_name").into_owned()))
        .child(
            crate::components::field_frame(focused)
                .id("compress-name")
                .debug_selector(|| "compress-name".to_owned())
                .gap(theme::s_8())
                .child(div().flex_1().min_w_0().child(dialog.name.clone()))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::text_muted())
                        .child(format!(".{}", dialog.format.extension())),
                ),
        )
        .when(crate::a11y::active(), |row| {
            row.child(crate::a11y::end_label_scope())
        })
}

/// The three basic formats, always exactly those three.
fn compress_format_row(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    let formats: Vec<CompressFormat> = CompressFormat::ALL
        .into_iter()
        .filter(|format| format.is_basic())
        .collect();
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(t!("compress.format").into_owned()))
        .child(format_segments(
            "compress-formats",
            t!("compress.format").into_owned(),
            &formats,
            dialog.format,
            cx,
        ))
}

/// "Advanced settings ›", muted, the chevron turning down while they are shown.
fn compress_details_link(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    let open = dialog.details;
    // Options set in the advanced settings stay in force while it is collapsed; a
    // dot says so, so a password or split set earlier is never a surprise.
    let active = !dialog.format.is_basic()
        || dialog.level != CompressLevel::default()
        || dialog.encrypt_file_names
        || dialog.test_after
        || dialog.split.bytes().is_some()
        || !dialog.password.read(cx).text().is_empty();
    div()
        .flex()
        .items_center()
        .gap(theme::s_4())
        .child(
            Link::new("compress-details", t!("compress.details").into_owned())
                .key_stop()
                .text_size(theme::fs_13())
                .into_div()
                .text_color(theme::text_muted())
                .aria_expanded(open)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.edit_compress(|dialog| dialog.details = !open, cx);
                })),
        )
        .child(
            svg()
                .path(Icon::ChevronRight.path())
                .size(theme::icon_sm())
                .flex_none()
                .text_color(theme::text_muted())
                .when(open, |glyph| {
                    glyph.with_transformation(gpui::Transformation::rotate(gpui::radians(
                        std::f32::consts::FRAC_PI_2,
                    )))
                }),
        )
        .when(active && !open, |row| {
            row.child(
                div()
                    .id("compress-details-active")
                    .debug_selector(|| "compress-details-active".to_owned())
                    .size(theme::scaled_px(6.))
                    .rounded(theme::R_FULL)
                    .flex_none()
                    .bg(theme::signal()),
            )
        })
}

/// The advanced settings: the other formats, the level, and the options the format takes.
fn compress_details(
    dialog: &CompressDialog,
    window: &Window,
    cx: &mut Context<Explorer>,
) -> impl IntoElement {
    let others: Vec<CompressFormat> = CompressFormat::ALL
        .into_iter()
        .filter(|format| !format.is_basic())
        .collect();
    let mut section = div()
        .flex()
        .flex_col()
        .gap(theme::s_12())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .child(label(t!("compress.more_formats").into_owned()))
                .child(format_segments(
                    "compress-more-formats",
                    t!("compress.more_formats").into_owned(),
                    &others,
                    dialog.format,
                    cx,
                )),
        )
        .child(compress_level_row(dialog, cx));
    if !dialog.format.is_tar_family() {
        section = section.child(compress_password_rows(dialog, window, cx));
    }
    if dialog.format.supports_encrypt_names() {
        section = section.child(compress_encrypt_row(dialog, cx));
        section = section.child(rule());
    }
    section = section.child(compress_test_row(dialog, cx));
    if !dialog.format.is_tar_family() {
        section = section.child(rule()).child(compress_split_row(dialog, cx));
    }
    section
}

fn compress_level_row(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    let applies = dialog.format.level_applies();
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(t!("compress.level").into_owned()))
        .child(
            Segmented::new()
                    .into_div()
                    .id("compress-levels")
                    .a11y(gpui::Role::RadioGroup, t!("compress.level").into_owned())
                    // Enter on a choice presses it, not Compress.
                    .key_context(crate::components::dialog::BUTTONS_CONTEXT)
                    .children(CompressLevel::ALL.into_iter().map(|level| {
                        // bzip2 has no stored mode: its "Store" would still compress.
                        let disabled = !applies
                            || (dialog.format == CompressFormat::TarBz2
                                && level == CompressLevel::Store);
                        level_segment(level, dialog.level == level, disabled, cx)
                    })),
        )
}

fn compress_password_rows(dialog: &CompressDialog, window: &Window, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .child(label(t!("net.password").into_owned()))
                .child(
                    field(&dialog.password, window, cx)
                        .id("compress-password")
                        .debug_selector(|| "compress-password".to_owned()),
                )
                .when(crate::a11y::active(), |row| {
                    row.child(crate::a11y::end_label_scope())
                }),
        )
        .child(
            field(&dialog.password_confirm, window, cx)
                .id("compress-password-confirm")
                .debug_selector(|| "compress-password-confirm".to_owned()),
        )
}

/// "Encrypt file names too", with its switch: shown only for 7z.
fn compress_encrypt_row(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    switch_row(
        "compress-encrypt-names",
        t!("compress.encrypt_names").into_owned(),
        t!("compress.encrypt_names_hint").into_owned(),
        dialog.encrypt_file_names,
        cx,
        |dialog, want| dialog.encrypt_file_names = want,
    )
}

/// "Split into volumes" on the left, the size dropdown on the right.
fn compress_split_row(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    let open = dialog.split_list.is_some();
    let on = dialog
        .split_list
        .as_ref()
        .filter(|list| list.keyboard && crate::a11y::active())
        .and_then(|list| CompressSplit::ALL.get(list.cursor).copied());
    let this = cx.weak_entity();
    let place = Rc::clone(&dialog.split_button);
    let value = dialog.split.label();
    let name = t!("compress.split").into_owned();
    let button = dropdown_button("compress-split", value, None, open)
        .w(split_dropdown_w())
        .min_w(split_dropdown_w())
        .track_focus(&dialog.split_key)
        .when_some(on, |d, split| d.aria_value(split.label()))
        .capture_key_down(cx.listener(Explorer::compress_split_key_down))
        .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
            if !this.close_compress_split(cx) {
                this.open_compress_split(event.is_keyboard(), window, cx);
            }
        }))
        .a11y_on_expand(move |want, window, cx| {
            let _ = this.update(cx, |this, cx| {
                if want
                    && this
                        .compress_dialog
                        .as_ref()
                        .is_some_and(|dialog| dialog.split_list.is_none())
                {
                    this.open_compress_split(true, window, cx);
                } else if !want {
                    this.close_compress_split(cx);
                }
            });
        })
        .when(open, |d| {
            d.on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.close_compress_split(cx);
            }))
        });
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme::s_12())
        .when(crate::a11y::active(), |row| {
            row.child(crate::a11y::label_scope(name.clone().into()))
        })
        .child(div().flex_1().min_w_0().child(name))
        .child(
            div().flex_none().child(
                div().relative().child(button).child(
                    canvas(
                        move |bounds, _, _| place.set(Some(bounds)),
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                ),
            ),
        )
        .when(crate::a11y::active(), |row| {
            row.child(crate::a11y::end_label_scope())
        })
}

/// "Test integrity after compressing", with its switch.
fn compress_test_row(dialog: &CompressDialog, cx: &mut Context<Explorer>) -> impl IntoElement {
    switch_row(
        "compress-test-after",
        t!("compress.test_after").into_owned(),
        t!("compress.test_after_hint").into_owned(),
        dialog.test_after,
        cx,
        |dialog, want| dialog.test_after = want,
    )
}

/// A hairline between option groups.
fn rule() -> impl IntoElement {
    div().h(theme::scaled_px(1.)).bg(theme::line())
}

/// A title and a hint on the left, a switch on the right.
fn switch_row(
    id: &'static str,
    title: String,
    hint: String,
    on: bool,
    cx: &mut Context<Explorer>,
    edit: impl Fn(&mut CompressDialog, bool) + 'static,
) -> impl IntoElement {
    let view = cx.entity();
    div()
        .flex()
        .items_center()
        .gap(theme::s_12())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .child(title.clone())
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(hint),
                ),
        )
        .child(
            Switch::new(id, on)
                .label(title)
                .key_stop()
                .on_toggle(move |want, _, cx| {
                    view.update(cx, |this, cx| {
                        this.edit_compress(|dialog| edit(dialog, want), cx);
                    });
                }),
        )
}

/// A segmented track of formats, one radio group.
fn format_segments(
    id: &'static str,
    group_label: String,
    formats: &[CompressFormat],
    chosen: CompressFormat,
    cx: &mut Context<Explorer>,
) -> impl IntoElement {
    Segmented::new()
        .into_div()
        .id(id)
        .a11y(gpui::Role::RadioGroup, group_label)
        .key_context(crate::components::dialog::BUTTONS_CONTEXT)
        .children(
            formats
                .iter()
                .map(|format| format_segment(*format, *format == chosen, cx)),
        )
}

/// One format segment, pressable by mouse and keyboard.
fn format_segment(
    format: CompressFormat,
    on: bool,
    cx: &mut Context<Explorer>,
) -> gpui::AnyElement {
    let selector = format!("compress-format-{}", format.extension());
    let el = div()
        .id(selector.clone())
        .debug_selector(move || selector)
        .flex_1()
        .min_w_0()
        .h(segment_h())
        .px(theme::s_8())
        .flex()
        .items_center()
        .justify_center()
        .text_size(theme::fs_13())
        .whitespace_nowrap()
        .a11y(gpui::Role::RadioButton, format.label())
        .aria_toggled(crate::a11y::toggled(on))
        .key_stop()
        .child(div().truncate().child(format.label()));
    let el = crate::components::segment(el, on, theme::text_subtle());
    let view = cx.entity();
    let view_by_key = view.clone();
    el.cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
            view.update(cx, |this, cx| {
                this.edit_compress(|dialog| dialog.format = format, cx);
            });
        })
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                view_by_key.update(cx, |this, cx| {
                    this.edit_compress(|dialog| dialog.format = format, cx);
                });
            }
        })
        .into_any_element()
}

/// One level segment, pressable by mouse and keyboard (the common segment style, as the
/// Convert dialog's choices).
fn level_segment(
    level: CompressLevel,
    on: bool,
    disabled: bool,
    cx: &mut Context<Explorer>,
) -> gpui::AnyElement {
    let id = format!("compress-level-{}", level.id());
    let text = level.label();
    let el = div()
        .id(id.clone())
        .debug_selector(move || id)
        .flex_1()
        .min_w_0()
        .h(segment_h())
        .px(theme::s_8())
        .flex()
        .items_center()
        .justify_center()
        .text_size(theme::fs_13())
        .whitespace_nowrap()
        .a11y(gpui::Role::RadioButton, text.clone())
        .aria_toggled(crate::a11y::toggled(on && !disabled))
        .a11y_disabled(disabled)
        .when(!disabled, crate::keynav::KeyStop::key_stop)
        .child(div().truncate().child(text));
    let el = crate::components::segment(el, on && !disabled, theme::text_subtle());
    if disabled {
        return el.text_color(theme::text_disabled()).into_any_element();
    }
    let view = cx.entity();
    let view_by_key = view.clone();
    el.cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
            view.update(cx, |this, cx| {
                this.edit_compress(|dialog| dialog.level = level, cx);
            });
        })
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                view_by_key.update(cx, |this, cx| {
                    this.edit_compress(|dialog| dialog.level = level, cx);
                });
            }
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{CompressFormat, CompressLevel, CompressOptionsUi, CompressSplit, normalize_stem};

    #[test]
    fn the_basic_formats_are_the_representative_three() {
        let basic: Vec<&str> = CompressFormat::ALL
            .into_iter()
            .filter(|format| format.is_basic())
            .map(CompressFormat::label)
            .collect();
        assert_eq!(basic, ["ZIP", "7z", "TAR.GZ"]);
        let advanced: Vec<&str> = CompressFormat::ALL
            .into_iter()
            .filter(|format| !format.is_basic())
            .map(CompressFormat::label)
            .collect();
        assert_eq!(advanced, ["TAR", "TAR.ZST", "TAR.BZ2", "TAR.XZ"]);
    }

    #[test]
    fn a_password_is_only_for_zip_and_7z_and_names_only_for_7z() {
        for format in CompressFormat::ALL {
            assert_eq!(
                format.supports_password(),
                matches!(format, CompressFormat::Zip | CompressFormat::SevenZip),
                "{format:?}"
            );
            assert_eq!(
                format.supports_encrypt_names(),
                format == CompressFormat::SevenZip,
                "{format:?}"
            );
            assert_eq!(
                format.supports_split(),
                matches!(format, CompressFormat::Zip | CompressFormat::SevenZip),
                "{format:?}"
            );
            assert_eq!(format.is_tar_family(), !format.supports_password());
        }
    }

    #[test]
    fn split_choices_become_bytes() {
        assert_eq!(CompressSplit::None.bytes(), None);
        assert_eq!(CompressSplit::Mb10.bytes(), Some(10 * 1024 * 1024));
        assert_eq!(CompressSplit::Mb100.bytes(), Some(100 * 1024 * 1024));
        assert_eq!(CompressSplit::Mb700.bytes(), Some(700 * 1024 * 1024));
        assert_eq!(CompressSplit::Gb1.bytes(), Some(1024 * 1024 * 1024));
        assert_eq!(CompressSplit::Gb4.bytes(), Some(4 * 1024 * 1024 * 1024));
    }

    #[test]
    fn sanitized_drops_what_the_format_cant_take() {
        let tar = CompressOptionsUi {
            format: CompressFormat::TarGz,
            level: CompressLevel::Max,
            password: Some("secret".to_owned()),
            encrypt_file_names: true,
            split_size_bytes: Some(100 * 1024 * 1024),
            ..CompressOptionsUi::default()
        }
        .sanitized();
        assert_eq!(tar.password, None);
        assert!(!tar.encrypt_file_names);
        assert_eq!(tar.split_size_bytes, None, "TAR can't be split");
        assert_eq!(
            tar.level,
            CompressLevel::Max,
            "a compressed tar keeps its level"
        );

        let plain_tar = CompressOptionsUi {
            format: CompressFormat::Tar,
            level: CompressLevel::Max,
            split_size_bytes: Some(10 * 1024 * 1024),
            ..CompressOptionsUi::default()
        }
        .sanitized();
        assert_eq!(plain_tar.level, CompressLevel::Store);
        assert_eq!(plain_tar.split_size_bytes, None);

        let zip = CompressOptionsUi {
            format: CompressFormat::Zip,
            password: Some("secret".to_owned()),
            encrypt_file_names: true,
            split_size_bytes: Some(100 * 1024 * 1024),
            ..CompressOptionsUi::default()
        }
        .sanitized();
        assert_eq!(zip.password.as_deref(), Some("secret"));
        assert!(!zip.encrypt_file_names, "ZIP can't hide its list");
        assert_eq!(zip.split_size_bytes, Some(100 * 1024 * 1024));

        let seven = CompressOptionsUi {
            format: CompressFormat::SevenZip,
            password: None,
            encrypt_file_names: true,
            split_size_bytes: Some(0),
            ..CompressOptionsUi::default()
        }
        .sanitized();
        assert!(
            !seven.encrypt_file_names,
            "no password, nothing to encrypt with"
        );
        assert_eq!(seven.split_size_bytes, None);
    }

    #[test]
    fn every_format_and_level_maps_to_the_backend() {
        use arke_core::archive::{ArchiveKind, CompressionLevel};
        for (format, kind) in [
            (CompressFormat::Zip, ArchiveKind::Zip),
            (CompressFormat::SevenZip, ArchiveKind::SevenZip),
            (CompressFormat::TarGz, ArchiveKind::TarGz),
            (CompressFormat::Tar, ArchiveKind::Tar),
            (CompressFormat::TarZst, ArchiveKind::TarZst),
            (CompressFormat::TarBz2, ArchiveKind::TarBz2),
            (CompressFormat::TarXz, ArchiveKind::TarXz),
        ] {
            assert_eq!(format.kind(), kind, "{format:?}");
            assert!(kind.can_pack(), "{format:?}");
            assert_eq!(
                kind.can_password(),
                format.supports_password(),
                "{format:?}: the dialog and the backend agree on passwords"
            );
            assert_eq!(kind.label(), format.extension(), "{format:?}");
        }
        for (level, backend) in [
            (CompressLevel::Store, CompressionLevel::Store),
            (CompressLevel::Fast, CompressionLevel::Fast),
            (CompressLevel::Normal, CompressionLevel::Normal),
            (CompressLevel::Max, CompressionLevel::Max),
        ] {
            assert_eq!(level.backend(), backend, "{level:?}");
        }
    }

    #[test]
    fn the_typed_extension_gives_way_to_the_formats() {
        assert_eq!(normalize_stem("Report"), "Report");
        assert_eq!(normalize_stem("  Report.zip "), "Report");
        assert_eq!(normalize_stem("Report.TAR.GZ"), "Report");
        assert_eq!(normalize_stem("Report.7z"), "Report");
        assert_eq!(normalize_stem("my.tar.notes"), "my.tar.notes");
        assert_eq!(
            normalize_stem(".zip"),
            ".zip",
            "nothing before it: kept, and refused later"
        );
        assert_eq!(normalize_stem("Report."), "Report");
    }

    #[test]
    fn the_password_is_not_in_the_debug_output() {
        let options = CompressOptionsUi {
            password: Some("secret".to_owned()),
            ..CompressOptionsUi::default()
        };
        assert!(!format!("{options:?}").contains("secret"));
    }
}

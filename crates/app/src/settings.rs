//! User settings: pins, favorite tiles, tab layout, density, and the Settings page toggles.
//!
//! Stored in `%APPDATA%\Tetra\settings.json`, never the registry. Reads and writes happen on background
//! threads. Startup renders with defaults and updates once the file is read. Writes are debounced to
//! coalesce bursts, and go to a temp file that is then renamed so a crash cannot leave a broken file.
//! The file is written only when a setting changes: the recent folders, the last session's windows
//! and the windows' places are kept beside it, in `session.json` (`session_state.rs`).
//!
//! One app-wide copy (`Global`) shared by all windows.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use arke_core::sort::{SortColumn, SortSpec};
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};
use serde::{Deserialize, Serialize};

use crate::explorer::{IconSize, ViewMode};
use crate::session_state::SessionKeeper;

mod read;

/// Debounce for coalescing consecutive changes into one write.
const SAVE_DELAY: Duration = Duration::from_millis(500);
/// How long startup waits for the settings file (read in the background, usually 1-2 ms). If it arrives
/// in time the first window opens with the saved size, tabs and language; otherwise defaults are used
/// and the file is applied when it arrives (e.g. %APPDATA% on a slow network).
const STARTUP_WAIT: Duration = Duration::from_millis(60);
/// Most windows a restored session opens: each takes a moment to open, and many at once would
/// keep a second `arke.exe` waiting.
pub(crate) const RESTORED_WINDOWS_MAX: usize = 20;
/// Most tabs one restored window opens, and most across every restored window: restore
/// creates an Explorer (and its watchers) per pane, so a corrupt or imported session file
/// with thousands of tabs would hang startup. Enforced when the session is read
/// ([`crate::session_state::SessionState`]), generously above what a window of folder tabs holds.
pub(crate) const RESTORED_TABS_PER_WINDOW_MAX: usize = 200;
pub(crate) const RESTORED_TABS_MAX: usize = 400;
/// Most panes a restored tab opens: the grid's cap, applied to a saved tab that names more.
pub(crate) const RESTORED_PANES_MAX: usize = 4;
/// Largest settings file read at all. A real one is kilobytes to a few megabytes with a
/// large bookmark tree; past this it is not settings this version can use, and reading it
/// (then cloning and comparing it on every change) would stall startup and every save.
const SETTINGS_BYTES_MAX: usize = 32 * 1024 * 1024;
/// Bounds for the plainer collections of a settings file read from disk, enforced with the
/// tab caps: far above anything the UI itself accumulates, low enough that a hand-edited,
/// synced or imported file cannot make every frame and save walk an unbounded list.
const LIST_MAX: usize = 1_000;
const MAP_MAX: usize = 2_000;
/// Number of recent folders to remember.
pub(crate) const RECENT_MAX: usize = 50;
/// Max favorite tiles; further pins go to the list below.
pub(crate) const FAVORITES_MAX: usize = 12;

/// Where a pin ended up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PinPlace {
    Tiles,
    /// Tiles were full, so it went to the list below.
    List,
    /// Every favorite is shown as a list (`Settings::favorites_in_list`), so it joined the list
    /// too, as the user chose: nothing to tell.
    AsList,
    /// Already pinned; nothing changed.
    Already,
}

/// Drop target for a dragged pin: an index in the tiles or the list (past the end means last).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PinSlot {
    Tile(usize),
    List(usize),
}

/// A favorite taken off ([`Settings::take_favorite`]): what Undo puts back.
pub(crate) struct RemovedFavorite {
    path: PathBuf,
    /// Its slot on the tiles or in the list.
    slot: PinSlot,
    /// The name the user gave it (#259), which removing forgets.
    name: Option<String>,
    /// It is a file (#348).
    file: bool,
    /// The tiles were the default folders (`Settings::favorites` unset).
    default_tiles: bool,
}

/// A sidebar section. Favorites, the Windows folders, This PC and Network collapse to their
/// heading; Home and the Recycle Bin (their rows) never collapse, nor do the tabs. Every one but
/// the tabs can be hidden (#323); the tiles belong to Favorites. The Shelf hides but doesn't
/// collapse here: its own row opens and closes its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SidebarSection {
    Home,
    Favorites,
    ThisPc,
    Network,
    /// Added in 0.11; 0.10 skips the name (`known_sections`) and shows the Shelf.
    Shelf,
    /// The Recycle Bin's row, a section of its own since 0.13 (#1026): hidden while it isn't
    /// pinned (`Settings::recycle_pinned`), never stored in `hidden_sections`.
    RecycleBin,
}

/// Reads the collapsed sections, skipping names this version doesn't know (a section added later):
/// one unknown name must not fail the whole file, which would fall back to the defaults.
fn known_sections<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<SidebarSection>, D::Error> {
    let raw = Vec::<serde_json::Value>::deserialize(deserializer)?;
    let mut out: Vec<SidebarSection> = Vec::new();
    for section in raw
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
    {
        if !out.contains(&section) {
            out.push(section);
        }
    }
    Ok(out)
}

/// Reads a list of keys (the arranged regions' orders and hidden items, `layout.rs`): anything
/// but a list of strings is left out, with a warning, instead of failing the whole file, which
/// would fall back to the defaults. Keys this version doesn't know are kept here and skipped
/// where they are used.
fn string_list<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    let raw = serde_json::Value::deserialize(deserializer)?;
    let serde_json::Value::Array(values) = raw else {
        log::warn!("settings: a list of keys is {raw}; using an empty one");
        return Ok(Vec::new());
    };
    Ok(values
        .into_iter()
        .filter_map(|v| match v {
            serde_json::Value::String(key) => Some(key),
            _ => None,
        })
        .collect())
}

/// Reads a setting a later version may add values to (an enum): a value this version doesn't
/// know falls back to the type's default, which is the field's default in [`Settings::default`],
/// with a warning naming `field`. Without this one such value failed the whole file, the defaults
/// were used, and the next change saved them over the user's settings (a later version's file
/// after going back through the update channel, or its backup imported).
fn lenient_field<'de, D, T>(deserializer: D, field: &str) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned + Default,
{
    let raw = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(&raw).unwrap_or_else(|err| {
        log::warn!(
            "settings: {field} is {raw}, which this version doesn't know; using the default ({err})"
        );
        T::default()
    }))
}

/// [`lenient_field`] for the enum-typed fields of a saved tab (`deserialize_with =
/// "lenient::<field>"`), so its warning names the field: serde doesn't tell a `deserialize_with`
/// function which field it reads. The settings' own are read in `settings/read.rs`.
mod lenient {
    macro_rules! fields {
        ($($field:ident),* $(,)?) => {$(
            pub(super) fn $field<'de, D, T>(deserializer: D) -> Result<T, D::Error>
            where
                D: serde::Deserializer<'de>,
                T: serde::de::DeserializeOwned + Default,
            {
                super::lenient_field(deserializer, stringify!($field))
            }
        )*};
    }

    /// Each pane's saved view. One bad entry is dropped; a value that is not a list is none.
    pub(super) fn views<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<super::PaneView>, D::Error> {
        let raw = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        let Some(items) = raw.as_array() else {
            log::warn!("settings: views is {raw}, which this version doesn't know; using none");
            return Ok(Vec::new());
        };
        Ok(items
            .iter()
            .filter_map(|item| serde_json::from_value(item.clone()).ok())
            .collect())
    }
    fields!(page, expanded, searches, scope);
}

/// 0.10 fails to parse a settings file whose `material` it doesn't know and then uses every
/// default. So the file never holds `acrylic` there: it is written as `"material": "mica"` plus
/// `"backdrop": "acrylic"`, which 0.10 ignores.
const BACKDROP_KEY: &str = "backdrop";
const BACKDROP_ACRYLIC: &str = "acrylic";

/// Keys that are not fields but are read or written by code of their own, so they are never kept
/// in [`Settings::other`] and written back: `backdrop` is written by [`downgrade_material`] only
/// for Acrylic, and a kept one would bring Acrylic back after it was turned off (or be written
/// twice); the old switches the migrations read are dropped on the next save, as before; the
/// export marker belongs in backups only.
const HANDLED_KEYS: [&str; 7] = [
    BACKDROP_KEY,
    OLD_TAB_SWITCH,
    OLD_THIS_PC_COLLAPSED,
    // Read by `legacy_tools::migrate` (Windows only).
    "use_teracopy",
    "space_quicklook",
    EXPORT_MARK,
    // The per-extension open choices, read by `migrate_to_13` from the raw file.
    "open_choices",
];

/// Rewrites a serialized settings object so 0.10 can read it (see [`BACKDROP_KEY`]).
fn downgrade_material(value: &mut serde_json::Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    if object.get("material").and_then(serde_json::Value::as_str) == Some("acrylic") {
        object.insert("material".into(), "mica".into());
        object.insert(BACKDROP_KEY.into(), BACKDROP_ACRYLIC.into());
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TabLayout {
    /// Tabs in the sidebar (Arc).
    #[default]
    Vertical,
    /// Tabs on top (browsers, Windows 11 Explorer).
    Horizontal,
}

/// Where the favorites (bookmarks) bar is drawn. `Top` is the horizontal bar; the sidebar
/// choices are a vertical tree column on that side of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BookmarksBarPlace {
    /// The horizontal bar under the title bar.
    #[default]
    Top,
    /// A tree column left of the vertical tab column.
    Left,
    /// A tree column at the window's right edge.
    Right,
}

/// Where the file basket opens: its own always-on-top window, or a panel inside the Tetra
/// window. The last place chosen is remembered, so the basket reopens there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum BasketPlace {
    /// A separate always-on-top window (the original basket).
    #[default]
    Window,
    /// A full-width panel along the bottom of the window, under every pane, the favorites,
    /// the vertical tabs and the status rows. Items show as icons there.
    Bottom,
    /// A panel at the window's right edge. Items show as a list there.
    Right,
}

/// Where the navigation group (back, forward, refresh, edit layout) is drawn (#707). Not in the
/// title bar: there it would take the tabs' room, and the sidebar's top row is in that band
/// already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum NavPlace {
    /// The sidebar's top row, beside the logo.
    #[default]
    SidebarTop,
    /// The start of each pane's bar, before "Up".
    PaneBar,
}

/// Where the tab strip is drawn while the tabs are on top ([`TabLayout::Horizontal`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TabStripPlace {
    /// A row of its own under the title bar.
    #[default]
    OwnRow,
    /// In the title bar; the search moves into the active pane's path box.
    TitleBar,
}

/// What Ctrl+T and the New tab buttons do (#90).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum NewTabAction {
    /// The "Go to folder" box.
    GoToFolder,
    /// A new tab with Home: favorites, drives and recent files to pick from.
    #[default]
    Home,
    /// A new tab on the current folder, as in File Explorer.
    CurrentFolder,
}

/// Where resting the pointer opens the collapsed sidebar over the content (`Settings::peek_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PeekAt {
    Off,
    /// Anywhere on its column of icons (#122).
    Column,
    /// Only at the window's left edge, beside the icons (#1154).
    Edge,
}

/// What closing the last tab does (#253, #255).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LastTabAction {
    /// The window closes, as in File Explorer and browsers (#98).
    #[default]
    CloseWindow,
    /// The tab stays and shows Home.
    Home,
}

/// Dark, light, or follow the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// Accent color for selection, focus and buttons. Stored as a string: `"arke"` (default teal),
/// `"windows"` (system accent) or `"#rrggbb"`. Anything else falls back to the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub(crate) enum Accent {
    #[default]
    Tetra,
    Windows,
    /// 0xRRGGBB
    Color(u32),
}

impl Accent {
    /// Parses `#rrggbb`, `rrggbb` or `#rgb`, case-insensitive.
    pub(crate) fn parse_hex(text: &str) -> Option<u32> {
        let digits = text.trim().trim_start_matches('#');
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            6 => Some(value),
            3 => {
                let (r, g, b) = ((value >> 8) & 0xf, (value >> 4) & 0xf, value & 0xf);
                Some(((r * 17) << 16) | ((g * 17) << 8) | (b * 17))
            }
            _ => None,
        }
    }

    pub(crate) fn hex(color: u32) -> String {
        format!("#{:06X}", color & 0x00ff_ffff)
    }
}

impl From<String> for Accent {
    fn from(text: String) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "windows" => Self::Windows,
            other => Self::parse_hex(other).map_or(Self::Tetra, Self::Color),
        }
    }
}

impl From<Accent> for String {
    fn from(accent: Accent) -> Self {
        match accent {
            Accent::Tetra => "arke".into(),
            Accent::Windows => "windows".into(),
            Accent::Color(color) => Accent::hex(color).to_ascii_lowercase(),
        }
    }
}

/// Tint applied to the frame (sidebar, top bar). Stored as a string: `"none"` (neutral gray),
/// `"accent"` (follow accent), `"paper"` (the file list's color, #576), `"white"` (the frame
/// untinted, the file list opaque white in the light theme) or `"#rrggbb"`. A version that doesn't
/// know a value reads it as `"none"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub(crate) enum Tint {
    #[default]
    None,
    Accent,
    /// The paper's color, as the file list: its white in the light theme, its dark in the dark
    /// one (#576).
    Paper,
    /// No tint, and the file list in pure white in the light theme instead of its near-white over
    /// the material; the dark theme is as `None`.
    White,
    Color(u32),
}

impl From<String> for Tint {
    fn from(text: String) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "accent" => Self::Accent,
            "paper" => Self::Paper,
            "white" => Self::White,
            other => Accent::parse_hex(other).map_or(Self::None, Self::Color),
        }
    }
}

impl From<Tint> for String {
    fn from(tint: Tint) -> Self {
        match tint {
            Tint::None => "none".into(),
            Tint::Accent => "accent".into(),
            Tint::Paper => "paper".into(),
            Tint::White => "white".into(),
            Tint::Color(color) => Accent::hex(color).to_ascii_lowercase(),
        }
    }
}

/// Background of the dark theme: near-black (since 0.5) or the gray of Tetra 0.4 and earlier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DarkShade {
    #[default]
    Black,
    Gray,
}

/// How "Copy path" writes a path to the clipboard (#408 #391).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CopyPathStyle {
    /// `"C:\a\b"`: in quotes, as File Explorer's "Copy as path" writes it.
    #[default]
    Quoted,
    /// `C:\a\b`: as it is, without quotes.
    Plain,
    /// `C:/a/b`: without quotes, with forward slashes.
    Slash,
}

impl CopyPathStyle {
    /// `path` as this style writes it.
    pub(crate) fn format(self, path: &str) -> String {
        match self {
            Self::Quoted => format!("\"{path}\""),
            Self::Plain => path.to_owned(),
            Self::Slash => path.replace('\\', "/"),
        }
    }
}

/// Window background material. Mica, Mica Alt and Acrylic need Windows 11; everything else is
/// solid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Material {
    #[default]
    Mica,
    MicaAlt,
    /// The desktop and the windows behind, blurred (`DWMSBT_TRANSIENTWINDOW`).
    Acrylic,
    Solid,
}

/// How text is fitted to the pixel grid (Settings › Appearance › Text
/// clarity). The bundled Pretendard JP has no hinting, so at small sizes the
/// default fitting reads soft beside File Explorer; the other two fit stems
/// to whole pixels, the last with File Explorer's whole-pixel spacing too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TextRendering {
    #[default]
    Default,
    /// Grid-fitted glyphs at the usual spacing.
    Sharp,
    /// GDI-classic fitting and spacing, as File Explorer.
    Explorer,
}

impl TextRendering {
    /// The fitting the text system is given.
    pub(crate) fn raster_mode(self) -> gpui::TextRasterMode {
        match self {
            Self::Default => gpui::TextRasterMode::Default,
            Self::Sharp => gpui::TextRasterMode::GridFit,
            Self::Explorer => gpui::TextRasterMode::GdiClassic,
        }
    }
}

/// The weight of ordinary text (Settings › Appearance › Text clarity).
/// Headings and other semibold text keep their own weight. The standard is
/// 450 — halfway to Medium, which a variable font draws exactly — because
/// the bundled Pretendard JP has no hinting and 400 reads thin at small
/// sizes. The stored names are the ones the choices first shipped with
/// (`regular`/`between`/`medium`), so a file that already chose keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum TextWeight {
    /// Slightly thinner than the standard.
    #[serde(rename = "regular")]
    Thinner,
    #[default]
    #[serde(rename = "between")]
    Standard,
    /// Slightly bolder than the standard.
    #[serde(rename = "medium")]
    Bolder,
}

impl TextWeight {
    /// The weight on the font's weight axis.
    pub(crate) fn value(self) -> u32 {
        match self {
            Self::Thinner => 400,
            Self::Standard => 450,
            Self::Bolder => 500,
        }
    }
}

/// Where a new window opens when no path is given. A file that leaves the key out, and a new
/// install, open the last session. Every file from before version 15 is switched to the last
/// session once (`migrate_to_15`); a choice saved after that stays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StartLocation {
    /// User profile folder.
    Home,
    /// The last folder visited.
    LastFolder,
    /// Every window open when Tetra last quit, with all its tabs and splits, like a browser. If a
    /// window is already open, new windows open Home. The default when the setting is absent.
    #[default]
    LastSession,
    /// Home page (recent files, drives, network locations).
    HomePage,
}

/// One more sort key after the column a pane was sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SortStep {
    pub(crate) by: SortBy,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) descending: bool,
}

/// How one pane of a saved tab was showing its folder: only what differs from the defaults, plus
/// a selection and a scroll position. An empty one is left out of the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct PaneView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) view: Option<ViewMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) icons: Option<IconSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sort_by: Option<SortBy>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) descending: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) then_by: Vec<SortStep>,
    /// Logical pixels down the list. Left out at the top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) scroll_y: Option<f32>,
    /// Name of the item at the top of the list, when it is scrolled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) anchor: Option<String>,
    /// The selected item's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) selected: Option<String>,
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

impl PaneView {
    /// Nothing here is worth writing: the pane matches the defaults, nothing is selected and the
    /// list is at the top.
    pub(crate) fn is_blank(&self) -> bool {
        self.view.is_none()
            && self.icons.is_none()
            && self.sort_by.is_none()
            && !self.descending
            && self.then_by.is_empty()
            && self.scroll_y.is_none()
            && self.anchor.is_none()
            && self.selected.is_none()
            && self.other.is_empty()
    }

    /// The same view without its scroll, so a scroll that is still settling compares equal.
    pub(crate) fn without_scroll(&self) -> Self {
        Self {
            scroll_y: None,
            anchor: None,
            ..self.clone()
        }
    }

    pub(crate) fn clear_scroll(&mut self) {
        self.scroll_y = None;
        self.anchor = None;
    }
}

/// A saved tab: the folder of each pane, up to four, and how they are arranged.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SessionTab {
    pub(crate) panes: Vec<PathBuf>,
    #[serde(default)]
    pub(crate) active_pane: usize,
    /// Left column's share when the tab is two columns of one row. Older files have only this.
    #[serde(default = "half")]
    pub(crate) ratio: f32,
    /// Rows in each column. Empty is an older file: one path, or two columns from `ratio`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) heights: Vec<usize>,
    /// Each column's share of the width. Empty with `heights`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) colr: Vec<f32>,
    /// Each pane's share of its column. Empty with `heights`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) rowr: Vec<Vec<f32>>,
    /// Pinned tabs stay at the top of the list and are spared by "Close other tabs".
    /// The tab menu calls this Lock: one flag, the stored key stays `pinned` so older
    /// sessions still load.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) pinned: bool,
    /// Soft row tint, `0xRRGGBB`, or none. Stored as `tint` so a later version's unknown
    /// `color` or `tab_color` value (any JSON shape) stays in `other`. Older sessions omit it.
    #[serde(default, rename = "tint", skip_serializing_if = "Option::is_none")]
    pub(crate) color: Option<u32>,
    /// The name a pinned tab was given, shown instead of its folder's (older files have none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    /// Dual pane: browsing in one side repeats in the other.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) synced: bool,
    /// Home was shown over this tab's folder, so it comes back on Home (#98).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) home: bool,
    /// Settings or the Recycle Bin was this tab's page, so the tab comes back as that page (#598).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lenient::page"
    )]
    pub(crate) page: Option<SessionPage>,
    /// The folders expanded in each pane's Details list, by their path below the pane's folder
    /// (`sub\deeper`), so a saved workspace opens them again (#760). Only saved workspaces fill
    /// it; the last session leaves it empty. Older files have none.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "lenient::expanded"
    )]
    pub(crate) expanded: Vec<Vec<String>>,
    /// How each pane was showing its folder (view, sort, selection, scroll), in pane order.
    /// Empty when every pane matches the defaults with nothing selected and the list at the top.
    /// Older files have none.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "lenient::views"
    )]
    pub(crate) views: Vec<PaneView>,
    /// What each pane was searched for, so the search comes back with its tab (#1174): one per
    /// pane, `None` for one showing its folder; empty when no pane was searched. Older files have
    /// none, and older versions keep it as a key they don't know.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "lenient::searches"
    )]
    pub(crate) searches: Vec<Option<SessionSearch>>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// What a pane of a saved tab was searched for: the conditions only, never what was found, which
/// the search finds again once the tab is shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SessionSearch {
    /// The search box's text: its filters (`type:image`) and the words typed.
    pub(crate) text: String,
    #[serde(default, deserialize_with = "lenient::scope")]
    pub(crate) scope: crate::explorer::scope::Scope,
    /// The folder "Search in this folder" searched, when it isn't the pane's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) within: Option<PathBuf>,
}

/// A page other than Home that a saved tab was showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SessionPage {
    Settings,
    Recycle,
}

const fn half() -> f32 {
    0.5
}

/// The tabs of one window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Session {
    pub(crate) tabs: Vec<SessionTab>,
    pub(crate) active: usize,
    /// The saved workspace the window showed (#269), so its name comes back with the tabs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) workspace: Option<SessionWorkspace>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is. In a [`SessionWindow`] these are the window's own unknown
    /// keys too, since the session is flattened into it.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// The saved workspace a window showed: its name and which of the session's tabs came from it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SessionWorkspace {
    pub(crate) name: String,
    /// Indices into [`Session::tabs`].
    pub(crate) tabs: Vec<usize>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// One window of the last session: its tabs and where it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SessionWindow {
    /// Holds the window's unknown keys too ([`Session::other`]): a flattened map takes every key
    /// the fields don't, so a second one here would get the session's keys over again.
    #[serde(flatten)]
    pub(crate) session: Session,
    pub(crate) place: Option<WindowPlace>,
    /// Its place in the taskbar, which is the order the windows opened in; the list itself goes by
    /// last use. Older files have none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) taskbar: Option<u32>,
}

impl SessionTab {
    /// Whether the two show the same: the same page or none, over the same folders, however they
    /// are spelled.
    pub(crate) fn shows_same(&self, other: &Self) -> bool {
        (self.home, self.page) == (other.home, other.page)
            && self.panes.len() == other.panes.len()
            && (self.panes.iter())
                .zip(&other.panes)
                .all(|(a, b)| arke_core::path::same(a, b))
    }

    /// Whether the two are the same tab to pin: they show the same, or the same page of those
    /// open once in a window (Settings, the Recycle Bin, the shelf), whatever folder is under it.
    pub(crate) fn same_pin(&self, other: &Self) -> bool {
        self.shows_same(other) || (self.page.is_some() && self.page == other.page)
    }
}

impl Session {
    /// Puts `tabs` in front of the others; the one shown stays the one shown.
    pub(crate) fn put_in_front(&mut self, tabs: Vec<SessionTab>) {
        let by = tabs.len();
        if !self.tabs.is_empty() {
            self.active += by;
        }
        if let Some(workspace) = &mut self.workspace {
            for ix in &mut workspace.tabs {
                *ix += by;
            }
        }
        self.tabs.splice(0..0, tabs);
    }
}

impl SessionWindow {
    /// The folder its first tab opens on; `None` for a window with nothing to restore.
    pub(crate) fn first_folder(&self) -> Option<&PathBuf> {
        self.session.tabs.first().and_then(|t| t.panes.first())
    }

    /// The indices of `windows` (the session's, the one used last first) in the order they had
    /// in the taskbar (#1730). Those saved by older versions keep the order of the list.
    pub(crate) fn taskbar_order(windows: &[Self]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..windows.len()).collect();
        order.sort_by_key(|&ix| windows[ix].taskbar.unwrap_or(u32::MAX));
        order
    }

    /// The index of the first of `windows` in the taskbar; 0 when there are none.
    pub(crate) fn first_in_taskbar(windows: &[Self]) -> usize {
        Self::taskbar_order(windows).first().copied().unwrap_or(0)
    }

    /// Takes the unknown keys of the saved windows these were restored from. A window is matched
    /// to the first saved one not yet taken that shares a tab with it (the same folders), and then
    /// keeps its session's keys ([`Session::keep_unknown_keys_of`]) and its place's.
    pub(crate) fn keep_unknown_keys_of(windows: &mut [Self], saved: &[Self]) {
        let mut taken = vec![false; saved.len()];
        for window in windows {
            let shares_a_tab = |old: &Self| {
                window
                    .session
                    .tabs
                    .iter()
                    .any(|tab| old.session.tabs.iter().any(|t| t.panes == tab.panes))
            };
            let Some(ix) = (0..saved.len()).find(|&ix| !taken[ix] && shares_a_tab(&saved[ix]))
            else {
                continue;
            };
            taken[ix] = true;
            window.session.keep_unknown_keys_of(&saved[ix].session);
            if let Some(place) = &mut window.place {
                place.keep_unknown_keys_of(saved[ix].place.as_ref());
            }
        }
    }
}

impl Session {
    /// Takes the unknown keys `saved` had, when this session was built from the tabs on screen to
    /// replace it: its own, each tab's from the first saved tab not yet taken on the same folders,
    /// and the workspace's when it has the same name.
    pub(crate) fn keep_unknown_keys_of(&mut self, saved: &Self) {
        keep_unknown_keys(&saved.other, &mut self.other);
        let mut taken = vec![false; saved.tabs.len()];
        for tab in &mut self.tabs {
            let Some(ix) =
                (0..saved.tabs.len()).find(|&ix| !taken[ix] && saved.tabs[ix].panes == tab.panes)
            else {
                continue;
            };
            taken[ix] = true;
            tab.keep_unknown_keys_of(Some(&saved.tabs[ix]));
            for (view, old) in tab.views.iter_mut().zip(&saved.tabs[ix].views) {
                view.keep_unknown_keys_of(Some(old));
            }
        }
        if let Some(workspace) = &mut self.workspace {
            workspace.keep_unknown_keys_of(
                saved
                    .workspace
                    .as_ref()
                    .filter(|w| w.name == workspace.name),
            );
        }
    }
}

/// A saved object that keeps the keys this version doesn't know in its `other` map.
pub(crate) trait KeepsUnknownKeys {
    fn unknown_keys(&self) -> &serde_json::Map<String, serde_json::Value>;
    fn unknown_keys_mut(&mut self) -> &mut serde_json::Map<String, serde_json::Value>;

    /// Takes the unknown keys `saved` had that this one lacks: an object rebuilt from what is on
    /// screen keeps them when it replaces the saved one.
    fn keep_unknown_keys_of(&mut self, saved: Option<&Self>) {
        if let Some(saved) = saved {
            keep_unknown_keys(saved.unknown_keys(), self.unknown_keys_mut());
        }
    }
}

macro_rules! keeps_unknown_keys {
    ($($kind:ty),* $(,)?) => {$(
        impl KeepsUnknownKeys for $kind {
            fn unknown_keys(&self) -> &serde_json::Map<String, serde_json::Value> {
                &self.other
            }
            fn unknown_keys_mut(&mut self) -> &mut serde_json::Map<String, serde_json::Value> {
                &mut self.other
            }
        }
    )*};
}

keeps_unknown_keys!(
    SessionTab,
    PaneView,
    SessionWorkspace,
    WindowPlace,
    PropertiesPlace,
    RemotePlace,
    ColumnViewWidths,
    TableTime,
);

/// Adds the entries of `from` whose key `into` doesn't have.
fn keep_unknown_keys(
    from: &serde_json::Map<String, serde_json::Value>,
    into: &mut serde_json::Map<String, serde_json::Value>,
) {
    for (key, value) in from {
        if !into.contains_key(key) {
            into.insert(key.clone(), value.clone());
        }
    }
}

/// Where the Properties window was last, in logical pixels. The height is only kept when the user
/// sized the window; otherwise it fits its content.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct PropertiesPlace {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    #[serde(default)]
    pub(crate) height: Option<f32>,
    /// Scale of the monitor the size was saved on; absent in older files (then used as is).
    #[serde(default)]
    pub(crate) scale: Option<f32>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// Last window position and size in logical pixels. When maximized this is the restored size.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WindowPlace {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
    #[serde(default)]
    pub(crate) maximized: bool,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// What back and forward move through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum NavScope {
    /// Every step in the order it happened, switching tabs when needed (`core::timeline`).
    #[default]
    AcrossTabs,
    /// Only the current tab's folders, as in File Explorer.
    WithinTab,
}

/// Default sort column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SortBy {
    #[default]
    Name,
    Modified,
    Type,
    Size,
    Created,
    Extension,
    Attributes,
    Dimensions,
    Length,
    Bitrate,
    Tags,
}

impl SortBy {
    /// The list column this sorts by.
    pub(crate) const fn column(self) -> SortColumn {
        match self {
            Self::Name => SortColumn::Name,
            Self::Modified => SortColumn::Modified,
            Self::Type => SortColumn::Type,
            Self::Size => SortColumn::Size,
            Self::Created => SortColumn::Created,
            Self::Extension => SortColumn::Extension,
            Self::Attributes => SortColumn::Attributes,
            Self::Dimensions => SortColumn::Dimensions,
            Self::Length => SortColumn::Length,
            Self::Bitrate => SortColumn::Bitrate,
            Self::Tags => SortColumn::Tags,
        }
    }

    /// The stored name for a list column (`SortColumn` lives in core and has no serde).
    pub(crate) const fn from_column(column: SortColumn) -> Self {
        match column {
            SortColumn::Name => Self::Name,
            SortColumn::Modified => Self::Modified,
            SortColumn::Type => Self::Type,
            SortColumn::Size => Self::Size,
            SortColumn::Created => Self::Created,
            SortColumn::Extension => Self::Extension,
            SortColumn::Attributes => Self::Attributes,
            SortColumn::Dimensions => Self::Dimensions,
            SortColumn::Length => Self::Length,
            SortColumn::Bitrate => Self::Bitrate,
            SortColumn::Tags => Self::Tags,
        }
    }
}

/// A saved SFTP or WebDAV location.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct RemotePlace {
    /// Canonical URL (`sftp://user@host:port/path`, `https://host/path`).
    pub(crate) url: PathBuf,
    /// SFTP private key file; `None` signs in with a password or an SSH agent.
    pub(crate) key_file: Option<PathBuf>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// User-resized column widths in pixels (`None` is the default). For Name this is a cap; it still shrinks in narrow windows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ColumnWidths {
    pub(crate) name: Option<u16>,
    pub(crate) modified: Option<u16>,
    pub(crate) created: Option<u16>,
    #[serde(rename = "type")]
    pub(crate) kind: Option<u16>,
    pub(crate) size: Option<u16>,
    pub(crate) extension: Option<u16>,
    pub(crate) attributes: Option<u16>,
    pub(crate) link_target: Option<u16>,
    pub(crate) dimensions: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) length: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) bitrate: Option<u16>,
    pub(crate) location: Option<u16>,
    pub(crate) tags: Option<u16>,
    /// Those of a zip, written once the user sized them: most files never have them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) packed: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ratio: Option<u16>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

impl ColumnWidths {
    pub(crate) const fn get(&self, col: crate::prefs::Col) -> Option<u16> {
        use crate::prefs::Col;
        match col {
            Col::Name => self.name,
            Col::Modified => self.modified,
            Col::Created => self.created,
            Col::Type => self.kind,
            Col::Size => self.size,
            Col::Extension => self.extension,
            Col::Attributes => self.attributes,
            Col::LinkTarget => self.link_target,
            Col::Dimensions => self.dimensions,
            Col::Length => self.length,
            Col::Bitrate => self.bitrate,
            Col::Location => self.location,
            Col::Tags => self.tags,
            Col::Packed => self.packed,
            Col::Ratio => self.ratio,
        }
    }

    pub(crate) const fn set(&mut self, col: crate::prefs::Col, width: Option<u16>) {
        use crate::prefs::Col;
        let slot = match col {
            Col::Name => &mut self.name,
            Col::Modified => &mut self.modified,
            Col::Created => &mut self.created,
            Col::Type => &mut self.kind,
            Col::Size => &mut self.size,
            Col::Extension => &mut self.extension,
            Col::Attributes => &mut self.attributes,
            Col::LinkTarget => &mut self.link_target,
            Col::Dimensions => &mut self.dimensions,
            Col::Length => &mut self.length,
            Col::Bitrate => &mut self.bitrate,
            Col::Location => &mut self.location,
            Col::Tags => &mut self.tags,
            Col::Packed => &mut self.packed,
            Col::Ratio => &mut self.ratio,
        };
        *slot = width;
    }
}

/// Column view widths the user dragged or fitted, in pixels (`None`: the default). One set for
/// every folder, so the columns don't jump while browsing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ColumnViewWidths {
    /// The parent folder's column.
    pub(crate) parent: Option<u16>,
    /// The current folder's column; the preview takes the rest. `None`: it fills what the
    /// preview leaves.
    pub(crate) current: Option<u16>,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

/// Where folders sort.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum FolderOrder {
    /// Before files, as in File Explorer: first when ascending, last when descending.
    #[default]
    First,
    /// Always first: on top in both directions (#499).
    AlwaysFirst,
    /// Mixed with files.
    Mixed,
}

impl FolderOrder {
    /// `spec` with its folders placed this way.
    pub(crate) const fn apply(self, mut spec: SortSpec) -> SortSpec {
        spec.mixed = matches!(self, Self::Mixed);
        spec.always_first = matches!(self, Self::AlwaysFirst);
        spec
    }

    /// How `spec` places its folders.
    pub(crate) const fn of(spec: &SortSpec) -> Self {
        if spec.mixed {
            Self::Mixed
        } else if spec.always_first {
            Self::AlwaysFirst
        } else {
            Self::First
        }
    }
}

/// UI language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Language {
    #[default]
    System,
    En,
    Ja,
    Ko,
    ZhTw,
    ZhCn,
    De,
    Es,
    PtBr,
    Ru,
    Fr,
    Th,
}

impl Language {
    /// Locale for this option. `ARKE_LANG` always wins (tests, debugging).
    pub(crate) fn locale(self) -> String {
        if std::env::var_os("ARKE_LANG").is_some() {
            return crate::platform::sys::ui_locale();
        }
        match self {
            Self::System => crate::platform::sys::ui_locale(),
            Self::En => "en".into(),
            Self::Ja => "ja".into(),
            Self::Ko => "ko".into(),
            Self::ZhTw => "zh-TW".into(),
            Self::ZhCn => "zh-CN".into(),
            Self::De => "de".into(),
            Self::Es => "es".into(),
            Self::PtBr => "pt-BR".into(),
            Self::Ru => "ru".into(),
            Self::Fr => "fr".into(),
            Self::Th => "th".into(),
        }
    }
}

// The density setting is the theme's: it sets row heights and the room around the paper.
pub(crate) use arke_ui::theme::Density;

/// How long reading a drive's whole file table through the index service took (Properties).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TableTime {
    pub(crate) ms: u64,
    /// Read to the end. Otherwise it was stopped: a walk that had run `ms` (the read starting
    /// part way through) was done first, so the table isn't worth starting before `ms`. That is
    /// under twice the table's time: the read started no later than the table takes, and hadn't
    /// ended.
    pub(crate) done: bool,
    /// Keys this version doesn't know, such as a later version's: kept and written back as they
    /// were, as [`Settings::other`] is.
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

impl TableTime {
    /// Keeps what is known best: a read to the end replaces anything, a stopped read only raises
    /// a lower bound.
    pub(crate) fn learn(
        times: &mut std::collections::BTreeMap<String, Self>,
        volume: String,
        new: Self,
    ) {
        let known = times.get(&volume);
        if new.done || known.is_none_or(|k| !k.done && new.ms > k.ms) {
            let mut new = new;
            new.keep_unknown_keys_of(known);
            times.insert(volume, new);
        }
    }
}

/// Every setting. Written by serde, read by `settings/read.rs`, which names each one.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one bool per on/off setting in settings.json"
)]
pub(crate) struct Settings {
    /// Schema version of the file (see [`SETTINGS_VERSION`]); 0 when the file has none, while
    /// new settings are of this version.
    pub(crate) version: u32,
    /// The old favorites list under the tiles. Since version 10 the favorites live in
    /// `bookmarks` alone; this mirrors its root folder links past the tiles (all of
    /// them while the known folders are derived) so a downgrade still shows them.
    pub(crate) pinned: Vec<PathBuf>,
    /// Favorites that are files (#348, #375): root file links of `bookmarks`, mirrored
    /// here for a downgrade (and read back in from a file written before the
    /// unification). Their rows open the file instead of listing a folder, and they
    /// stay in the list, off the tiles.
    pub(crate) favorite_files: Vec<PathBuf>,
    /// `None` while the known folders (Desktop, Downloads, Documents, Pictures,
    /// Music, Videos) are derived as the favorites; `Some` once the list is the
    /// user's own, mirroring the first [`FAVORITES_MAX`] root folder links of
    /// `bookmarks` for a downgrade (empty while [`Self::favorites_as_list`], as the
    /// version before the unification wrote it).
    pub(crate) favorites: Option<Vec<PathBuf>>,
    /// Every favorite is a row of the sidebar's list, none a tile ("Show all as
    /// list", #924). The order is the one tree's, as with the tiles.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) favorites_as_list: bool,
    /// Folders pinned to Quick Access in File Explorer as of the last read (#45). `None`
    /// until the first read. The fixed Quick access group shows them; they are not copied
    /// into the favorites. Kept so a root favorite that is only such a copy (made before
    /// version 11) can be told from one the user added, and so the old favorites keys a
    /// downgrade wrote cannot copy them back in (`unify_favorites`).
    pub(crate) quick_access_seen: Option<Vec<PathBuf>>,
    /// Recycle Bin row at the end of the pinned list.
    pub(crate) recycle_pinned: bool,
    pub(crate) tab_layout: TabLayout,
    /// Where the tab strip is drawn with the tabs on top (layout edit mode).
    pub(crate) tab_strip_place: TabStripPlace,
    /// Opening a folder in a new tab switches to a tab already showing it instead.
    pub(crate) one_tab_per_folder: bool,
    /// What Ctrl+T does (#90).
    pub(crate) new_tab: NewTabAction,
    /// What closing the last tab does (#253, #255).
    pub(crate) last_tab: LastTabAction,
    pub(crate) density: Density,
    /// Preview pane on the right.
    pub(crate) preview_pane: bool,
    /// External preview program: Space hands the item to this command line instead of opening
    /// Tetra's Quick Look (`external.rs`). Empty: off. Before 0.10 `space_quicklook` (see
    /// `legacy_tools::migrate`).
    pub(crate) external_preview: String,
    /// What the external preview program is sent when the selection moves to another item while
    /// its preview is open: a line for the pipe of `external_preview`, with `{file}` and `{sid}`
    /// (`external.rs`). Empty: nothing is sent (#145).
    pub(crate) external_preview_switch: String,
    /// Where the search box searches when Ctrl+F opens it (#513).
    pub(crate) search_default: crate::explorer::scope::Scope,
    /// Ctrl+T searches the whole PC. Needs an index, off by default.
    pub(crate) global_search: bool,
    /// Global search skips build and package cache folders (`node_modules`, Rust `target`, ...).
    pub(crate) search_skip_build_dirs: bool,
    /// Remember opened files and visited folders to rank "This PC" results
    /// (`search_history.rs`). Local only.
    pub(crate) search_history: bool,
    /// Remember the folders visited, for the path bar's list, the palette and the jump list; off
    /// stops recording them (#977).
    pub(crate) remember_folders: bool,
    /// Remember the commands run from the palette, which it lists first; off stops recording
    /// them (#977).
    pub(crate) remember_commands: bool,
    /// Home lists the files recently used (Windows' own list), unless this is off (#710 #1021).
    pub(crate) home_recent_files: bool,
    /// Markdown body at full width instead of PoitoMark2's centered 840px card
    /// (`preview_full_width` there, on by default, F7 in the viewer).
    pub(crate) markdown_full_width: bool,
    /// Per-kind choices for what a double-click (or Enter) opens a file with
    /// (`open_choices.rs`): Tetra's viewer, the Windows default app, or a named program,
    /// for PDF, Markdown, images and Office documents. Windows by default, so existing
    /// behavior is unchanged. Tetra-internal only; no Windows file association is touched.
    pub(crate) open_pdf: crate::open_choices::OpenChoice,
    pub(crate) open_markdown: crate::open_choices::OpenChoice,
    pub(crate) open_image: crate::open_choices::OpenChoice,
    pub(crate) open_office: crate::open_choices::OpenChoice,
    /// Network locations added to global search by the user. One index each; the last index is used when offline.
    pub(crate) search_network: Vec<PathBuf>,
    /// Also add network drives and recently opened shares to global search automatically.
    /// Off by default: a shared file server must not be walked by every Tetra that can
    /// reach it. Locations the user adds by hand (`search_network`) are unaffected.
    pub(crate) search_network_auto: bool,
    /// Auto-added network locations the user removed.
    pub(crate) search_network_excluded: Vec<PathBuf>,
    /// Local drives global search does not index (`D:\`).
    pub(crate) search_skipped_drives: Vec<PathBuf>,
    /// Folders global search does not index. The folder itself is still found, its contents are not.
    pub(crate) search_excluded: Vec<PathBuf>,
    /// Ids of the default exclusions the user added back (`temp`, `tetra`, …). Empty: every
    /// default rule that applies on this system stays in force.
    pub(crate) search_defaults_added_back: Vec<String>,
    /// Shares the user took out of the Network list: opening one no longer puts it back. The
    /// list itself, the shares opened lately, is kept with the session (`session_state.rs`): it
    /// changes as shares are opened.
    pub(crate) net_places_removed: Vec<PathBuf>,
    /// Saved SFTP, WebDAV and FTP locations (sidebar Network section). Never holds a password:
    /// those stay in Windows Credential Manager.
    pub(crate) remote_places: Vec<RemotePlace>,
    /// Origins (`http://user@host:port`, `ftp://user@host`) the user allowed to connect to
    /// without encryption (plain http, FTP), where the password crosses the network as it is. Per
    /// location and per user, never per network. (Named for http, which came first.)
    pub(crate) insecure_http: Vec<String>,
    /// By location (origin, as [`Self::insecure_http`]), the other servers (`https://host:port`)
    /// the user allowed its requests to be sent on to, without the sign-in (#381, #1404).
    pub(crate) dav_redirects: std::collections::BTreeMap<String, Vec<String>>,
    /// Names the user gave mapped drives, network places and saved remote locations, shown
    /// instead of the default ones (`place_names.rs`). Windows' own labels are never changed.
    pub(crate) place_names: crate::place_names::Names,
    /// Names the user gave favorites (#259). A stored favorite carries its name in
    /// `bookmarks`; this mirrors the root links' names for a downgrade and holds a
    /// derived known folder's name until it is stored.
    pub(crate) favorite_names: crate::place_names::Names,
    /// The favorites, one tree for the bar, the sidebar and Home: groups, folder
    /// links and file links. Absent until the user favorites something or the old
    /// favorites are merged in (`migrate_to_10`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) bookmarks: Option<Vec<crate::bookmarks::Bookmark>>,
    /// The bookmarks bar is drawn. A file without the key keeps it on.
    pub(crate) show_bookmarks_bar: bool,
    /// Where the bookmarks bar is drawn: the top bar or a tree column on either side.
    pub(crate) bookmarks_bar_place: BookmarksBarPlace,
    /// Dragged bookmarks tree width at 100% scale; 0 is the default (180). Clamped to 140..=480
    /// when applied.
    pub(crate) bookmarks_bar_width: f32,
    /// Quick access, This PC and Network expanded in the bookmarks tree column. The user
    /// groups keep their state in each bookmark's `open`.
    pub(crate) bookmarks_tree_fixed_open: [bool; 3],
    /// This PC known folders the user hid from the favorites (`desktop`, `downloads`, ...).
    /// They stay in the bookmark manager, faint, where they can be shown again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) hidden_pc_folders: Vec<String>,
    pub(crate) theme: ThemeMode,
    /// Background of the dark theme.
    pub(crate) dark_shade: DarkShade,
    /// The sidebar is collapsed to a column of icons (Ctrl+B).
    pub(crate) sidebar_collapsed: bool,
    /// The collapsed sidebar opens over the content while the pointer rests on it (#122).
    pub(crate) sidebar_peek: bool,
    /// ... but only while it rests at the window's left edge, beside the icons (#1154).
    pub(crate) sidebar_peek_edge: bool,
    /// This PC's tree opens down to the current folder and scrolls to it (#241); off, the tree
    /// only opens where the user opens it (#299). Off for new installs, as in File Explorer
    /// (#416); a settings file that stores a value keeps it.
    pub(crate) sidebar_follow: bool,
    /// Sidebar sections collapsed to their heading. Before 0.8 only This PC could collapse
    /// (`this_pc_collapsed`, see [`Settings::migrate_this_pc_collapsed`]).
    pub(crate) collapsed_sections: Vec<SidebarSection>,
    /// Sidebar sections hidden from their heading's menu, shown again from the menu of the
    /// sidebar's empty space (#323).
    pub(crate) hidden_sections: Vec<SidebarSection>,
    /// Places taken off the sidebar one by one from their menu (#670, #688, #855, #947, #376): a
    /// drive, the user folder, a cloud folder, a WSL distribution, a Windows folder. Shown again
    /// from "Show hidden items" in the sidebar's menus; Home and the path bar still list them.
    pub(crate) hidden_places: Vec<PathBuf>,
    /// The sidebar's sections in the order arranged (`layout.rs` keys: `home`, `favorites`,
    /// `this_pc`, `network`, `tabs`), empty for the built-in order. Unknown keys are skipped and a
    /// section it doesn't name keeps its built-in place, as in [`Settings::menu_order`].
    pub(crate) sidebar_order: Vec<String>,
    /// The pane bar's buttons in the order arranged, the actions' and the view tools' together
    /// (`layout.rs` keys), empty for the built-in order.
    pub(crate) pane_bar_order: Vec<String>,
    /// The pane bar's buttons taken off it (`layout.rs` keys): their keys, menus and commands
    /// still work.
    pub(crate) pane_bar_hidden: Vec<String>,
    /// The title bar menu, in order (`title_menu_layout.rs` keys, `"|"` a separator). Empty is
    /// the built-in row. A command not listed is off the bar. Locked commands are put back when
    /// the list is read, even if a hand edit left one out. Copied once from the old pane bar
    /// (`migrate_to_5`); `pane_bar_order` and `pane_bar_hidden` stay for a downgrade.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "string_list"
    )]
    pub(crate) title_menu: Vec<String>,
    /// The navigation group's buttons taken off it (`refresh`, `edit_layout`); Back and Forward
    /// always show.
    pub(crate) nav_hidden: Vec<String>,
    /// The navigation group's buttons in the sidebar's top row, in their order (`layout.rs`
    /// keys: `back`, `forward`, `refresh`, `edit_layout`); one in neither list goes here after
    /// the one before it in the built-in order. Both lists empty: all four here, as built
    /// (`layout::nav_order`).
    pub(crate) nav_sidebar_top: Vec<String>,
    /// The navigation group's buttons at the start of each pane's bar, in their order.
    pub(crate) nav_pane_bar: Vec<String>,
    /// The layout editor has shown, once, the tip on how it works (`workspace/edit_layout.rs`).
    pub(crate) layout_tip_seen: bool,
    pub(crate) accent: Accent,
    pub(crate) tint: Tint,
    /// Stored as `mica` plus `backdrop: "acrylic"` for Acrylic, see [`downgrade_material`].
    pub(crate) material: Material,
    /// UI font name; empty means default.
    pub(crate) font: String,
    /// How text is fitted to the pixel grid (Text clarity).
    pub(crate) text_rendering: TextRendering,
    /// The weight of ordinary text (Text clarity).
    pub(crate) text_weight: TextWeight,
    /// Image drawn under the file list.
    pub(crate) background_image: Option<PathBuf>,
    /// Background image opacity in percent.
    pub(crate) background_opacity: u8,
    /// Interface scale in percent (80..=150), on top of the Windows DPI scale.
    pub(crate) ui_scale: u32,
    /// Dragged sidebar width at 100% scale; 0 is the default width.
    pub(crate) sidebar_width: f32,
    /// Dragged tab-column width at 100% scale; 0 is the default (160). Clamped to 96..=320
    /// when applied. Only the vertical tab column uses it.
    pub(crate) tab_column_width: f32,
    /// Older files may still say the vertical tab column was narrowed to its icons. The
    /// control is gone, so applying the look ignores this and the column stays expanded.
    /// The key stays so those files keep loading.
    pub(crate) tab_column_collapsed: bool,
    /// The folder tree column beside the panes is shown (Ctrl+Shift+E).
    pub(crate) show_folder_tree: bool,
    /// Dragged folder-tree width at 100% scale; 0 is the default (240). Clamped to 140..=480
    /// when applied.
    pub(crate) folder_tree_width: f32,
    /// Where the file basket opens, remembered from the last place it was opened or moved to.
    pub(crate) basket_place: BasketPlace,
    /// Dragged height of the basket's bottom panel at 100% scale; 0 is the default (180).
    /// Clamped to 168..=480 when applied.
    pub(crate) basket_bottom_height: f32,
    /// Dragged width of the basket's right panel at 100% scale; 0 is the default (320).
    /// Clamped to 220..=560 when applied.
    pub(crate) basket_right_width: f32,
    /// Height of the sidebar's places (favorites, This PC, Network) above the tabs, dragged on
    /// the line between them, at 100% scale; 0 shares the room by itself (the tabs give way first).
    pub(crate) sidebar_split: f32,
    /// Show hidden items (Ctrl+H, applies to all tabs).
    pub(crate) show_hidden: bool,
    pub(crate) start_location: StartLocation,
    /// Show file extensions. When off the list shows only the stem; rename still edits the full name.
    pub(crate) show_extensions: bool,
    /// Thumbnails for images in grid view; type icons when off.
    pub(crate) show_thumbnails: bool,
    /// Thumbnails on network locations too. Reads images from the server, off by default.
    pub(crate) network_thumbnails: bool,
    /// Default sort for new tabs; changes also apply to tabs that have not picked their own sort.
    pub(crate) sort_by: SortBy,
    pub(crate) sort_descending: bool,
    pub(crate) folders: FolderOrder,
    /// View mode for new tabs.
    pub(crate) default_view: ViewMode,
    /// Icon size of the Icons view for new tabs and folders with no view of their own (#477).
    /// Older files and older versions have none: it stays the size Icons always had.
    pub(crate) default_icon_size: IconSize,
    /// Remember the view and sort for each folder (`folder_views.rs`), like Windows File Explorer.
    /// Off: every tab keeps its own view and sort, following the defaults until changed.
    pub(crate) remember_folder_views: bool,
    /// Keep running in the background after the last window closes, for faster reopening.
    pub(crate) keep_running: bool,
    /// Show folders opened from anywhere in Tetra instead of File Explorer (`platform/src/windows/takeover.rs`).
    /// Only while Tetra runs in the background; needs `keep_running`.
    pub(crate) open_folders_in_arke: bool,
    /// With `open_folders_in_arke`, Win+E and File Explorer started from the taskbar or Start
    /// (the same verb) open Tetra too. Off: File Explorer started on purpose stays File Explorer.
    pub(crate) win_e_opens_arke: bool,
    /// One window: folders from other programs (#11), Win+E, Tetra started again, Ctrl+N, "Open in
    /// new window", the jump list and `--new-window` open as a tab of the window used last, and a
    /// saved session comes back in that one window. Off, each of those opens a window and every
    /// window of the last session comes back. The Settings switch shows the opposite ("Allow
    /// multiple windows"). Before 0.7 `open_external_in_tab` (see
    /// [`Settings::migrate_single_window`]).
    pub(crate) single_window: bool,
    /// Alt+Z opens the folder or file path on the clipboard (`clipboard_hotkey.rs`). On when the
    /// file doesn't say: a settings file from before this switch keeps the key.
    pub(crate) clipboard_hotkey: bool,
    /// Ctrl+Alt+G lists the folders open here in another app's Open or Save dialog
    /// (`dialog_jump.rs`). On when the file doesn't say. The key is registered only while that
    /// dialog is in front.
    pub(crate) dialog_jump: bool,
    /// What back and forward move through.
    pub(crate) nav_scope: NavScope,
    /// A two-finger swipe left or right on a precision touchpad goes back or forward (#70).
    pub(crate) swipe_nav: bool,
    /// Same-drive Recycle Bin moves done directly instead of through the Windows
    /// engine (`platform/src/windows/fast_recycle.rs`).
    pub(crate) fast_recycle: bool,
    /// Copies of new items on local SSDs done by Tetra, several files at once, instead of the
    /// Windows engine (`platform/src/windows/fast_copy.rs`).
    pub(crate) fast_copy: bool,
    pub(crate) language: Language,
    /// What a drag of files with no key held does: File Explorer's rule (a move on the same
    /// drive, a copy to another) or always a copy, as in Total Commander and Double Commander
    /// (`explorer/drop_policy.rs`). No row in Settings yet; the setup guide's preset sets it.
    pub(crate) drag_default: crate::explorer::drop_policy::DragDefault,
    /// Ask before moving to the Recycle Bin. Permanent deletes are always confirmed by Windows.
    pub(crate) confirm_recycle: bool,
    /// Ask when a rename changes the extension.
    pub(crate) warn_extension_change: bool,
    /// Copies, moves and deletes on the same physical drive run one after another.
    pub(crate) queue_same_drive: bool,
    /// Read copies back and compare them with their sources.
    pub(crate) verify_copies: bool,
    /// External copy program: copies and moves go to this command line instead of Tetra's engine
    /// (`external.rs`). Empty: off. Before 0.10 `use_teracopy` (see
    /// `legacy_tools::migrate`).
    pub(crate) external_copy: String,
    /// Double-click on empty space in the file list goes up one level. On by
    /// default. A file that omits the key loads with it on; `false` stays off.
    pub(crate) double_click_up: bool,
    /// Compute folder sizes in the background (local disks only).
    pub(crate) folder_sizes: bool,
    /// Treat dot-prefixed items (`.git`, `.vscode`) as hidden.
    pub(crate) hide_dotfiles: bool,
    /// Show protected system files (hidden + system). Hidden by default even when hidden items are shown.
    pub(crate) show_protected: bool,
    /// Open with a single click instead of double.
    pub(crate) single_click: bool,
    /// With [`single_click`](Self::single_click): resting the pointer on an item selects it, as
    /// Windows' "Single-click to open an item (point to select)" (#46). Off: it only highlights,
    /// as File Explorer on Windows 11 does.
    pub(crate) point_to_select: bool,
    /// An archive that is opened is a folder in Tetra even when another program is the default for
    /// its type (#2069).
    pub(crate) archives_as_folders: bool,
    /// Selection checkboxes to the left of items.
    pub(crate) show_checkboxes: bool,
    /// The item count and the selection's summary in a thin status row under the list (#528).
    /// On by default; files from before it load with it on.
    pub(crate) status_chip: bool,
    /// Group rows in details view by the sort column.
    pub(crate) group_rows: bool,
    /// Details view: folders get an expand arrow and list their contents indented below them.
    pub(crate) details_tree: bool,
    /// Full date and time (`yyyy/MM/dd HH:mm`) instead of the short form ("Today 07:49").
    /// On unless a settings file of this version turns it off.
    pub(crate) full_dates: bool,
    /// Visible columns in details view.
    pub(crate) show_modified: bool,
    /// Created column in details view, hidden by default.
    pub(crate) show_created: bool,
    /// Resized column widths, shared app-wide.
    pub(crate) column_widths: ColumnWidths,
    /// Width the preview pane was dragged to, app-wide (`None`: follows the window).
    pub(crate) preview_width: Option<u16>,
    /// Share of the preview pane's height the dragged preview content takes above its details, in
    /// thousandths (`None`: automatic, from the content's shape).
    pub(crate) preview_split: Option<u16>,
    /// The preview pane's details under the preview are folded away, so the preview takes their
    /// room (#180).
    pub(crate) preview_info_hidden: bool,
    /// Size Quick Look's card was dragged to, app-wide (`None`: follows the window).
    pub(crate) look_width: Option<u16>,
    pub(crate) look_height: Option<u16>,
    /// The volume videos and audio files were last played at in Quick Look, in percent, and
    /// whether they were muted: the next one starts the same way (#1482).
    pub(crate) video_volume: u8,
    pub(crate) video_muted: bool,
    /// Column view: the parent and current folder columns' widths.
    pub(crate) column_view_widths: ColumnViewWidths,
    pub(crate) show_type: bool,
    pub(crate) show_size: bool,
    /// Extension, Attributes (R/H/S/A), Link target and Dimensions columns, hidden by default.
    pub(crate) show_extension: bool,
    pub(crate) show_attributes: bool,
    pub(crate) show_link_target: bool,
    pub(crate) show_dimensions: bool,
    pub(crate) show_length: bool,
    pub(crate) show_bitrate: bool,
    /// Tags column, directly right of Name. On unless the file says otherwise.
    pub(crate) show_tags: bool,
    /// Details columns after Name, left to right, as dragged in the header (`prefs::Col` keys).
    /// Unknown keys are ignored and missing columns keep their default place, so files from
    /// other versions still load.
    pub(crate) column_order: Vec<String>,
    /// Sizes in base 1000 instead of 1024 (the Windows default).
    pub(crate) decimal_sizes: bool,
    /// The Size column shows every size in KB, like File Explorer (#1049).
    pub(crate) kb_sizes: bool,
    /// Notification area icon while running in the background.
    pub(crate) tray_icon: bool,
    /// Tetra context menu entries turned off (keys from `workspace/menuprefs.rs`).
    pub(crate) menu_hidden: Vec<String>,
    /// Tetra context menu entries in the order dragged to in Settings › Context menu (keys from
    /// `menu_order::DEFAULT`), empty for the built-in order. Unknown keys are ignored and missing
    /// entries keep their built-in place, so files from other versions still load (#263).
    pub(crate) menu_order: Vec<String>,
    /// Windows commands pinned to the main menu from "More options" (`explorer_menu::pin_key` keys, in pin order).
    pub(crate) menu_pinned: Vec<String>,
    /// Where each pinned command comes from, learned from the menus seen
    /// (`shell::MenuHandler::owner`): an extension's class id, `verb:<verb>` for a
    /// registry command, `command:{CLSID}` for a packaged app's, `-` for none of those (left to
    /// the whole Windows menu). Empty: learned by an older version, learned again. Lets a pinned
    /// command show before the whole Windows menu is read (#129, #278).
    pub(crate) menu_pin_owners: std::collections::BTreeMap<String, String>,
    /// Pinned commands, by pin key: the canonical verb of the row that was pinned. Two programs
    /// may name a command alike; this tells them apart when the menu's order changes (#2445).
    pub(crate) menu_pin_verbs: std::collections::BTreeMap<String, String>,
    /// Packaged apps' pinned commands (`command:{CLSID}` owners): the item kinds they are for,
    /// from the app's manifest and the menus they were seen in (`item_kind` in
    /// `platform/src/windows/menu_parts.rs`).
    pub(crate) menu_pin_types: std::collections::BTreeMap<String, Vec<String>>,
    /// Extensions' pinned commands, by pin key: the item kinds (`item_kind` in
    /// `platform/src/windows/menu_parts.rs`) the extension showed them for when last read. An
    /// extension decides for itself whether it adds an item, so its row is drawn ahead only where
    /// it showed last time (#278). For a packaged app's command, the kinds its app registered it
    /// for (`menu_pin_types`) where it wasn't there last time, each with a `!` before it.
    pub(crate) menu_pin_seen: std::collections::BTreeMap<String, Vec<String>>,
    /// "More options" has shown, once, the line saying its pins keep a command in the main menu.
    pub(crate) pin_hint_seen: bool,
    /// The Windows and other programs' items of the context menu are shown in the main menu,
    /// under a line, instead of inside "More options".
    pub(crate) expand_more_options: bool,
    /// How "Copy path" writes paths: in quotes, as they are, or with forward slashes (#408 #391).
    pub(crate) copy_path_style: CopyPathStyle,
    /// How many rows those items had when last read, by kind of target (`file`, `folder`,
    /// `background`): the main menu keeps that many empty rows for them while they are read, so
    /// it doesn't jump when they arrive.
    pub(crate) more_options_rows: std::collections::BTreeMap<String, u32>,
    /// How long reading each drive's whole file table through the index service took (`C:\`
    /// keys), as last measured by Properties: a folder walk that has taken longer than that is
    /// overtaken by a read of the table (`properties.rs`).
    pub(crate) mft_list: std::collections::BTreeMap<String, TableTime>,
    /// Shortcuts changed in Settings: command id (`commands.rs`) to its keys, empty when the
    /// command has none. Only changes are stored; a command that is absent keeps its defaults.
    pub(crate) shortcuts: std::collections::BTreeMap<String, Vec<String>>,
    /// Commands run from the command palette, newest first.
    pub(crate) recent_commands: Vec<String>,
    /// Auto update: channel (`None` follows this build's channel), whether to check automatically,
    /// and the last check time (Unix seconds).
    pub(crate) update_channel_choice: Option<crate::build_info::Channel>,
    pub(crate) update_auto: bool,
    pub(crate) update_checked: Option<u64>,
    /// The update whose notice bar was closed (`Some("0.4.0")`): it doesn't come back for that
    /// version, only for a newer one.
    pub(crate) update_dismissed: Option<String>,
    /// Download route for updates (`update_route.rs`): empty for GitHub directly, an https prefix
    /// or an HTTP proxy `host:port`. Only update checks and downloads use it.
    pub(crate) update_route: String,
    /// Windows' RedirectionGuard is on for every program on this PC (a policy): the copy Tetra
    /// started again through the desktop shell still had it, so later starts don't try that
    /// (`platform/src/windows/redirection_guard.rs`). Cleared by a start without it. Per machine:
    /// not exported.
    pub(crate) redirection_guard_by_policy: bool,
    /// The AppUserModelID Tetra last gave the user's pinned shortcuts to it (#589,
    /// `platform/src/windows/app_id.rs`); done again only for another ID. Per machine: not
    /// exported.
    pub(crate) taskbar_pins_id: Option<String>,
    /// What's new (`whats_new.rs`): open it after an update, and the version it last saw (`None`
    /// before Tetra 0.4 recorded it).
    pub(crate) whats_new_auto: bool,
    pub(crate) whats_new_seen: Option<String>,
    /// The update whose page was read before it was installed (`Some("0.12.0")`, from its
    /// notice, the Updates card or the tray): after restarting into it, only a notice says so.
    pub(crate) whats_new_previewed: Option<String>,
    /// "Open with": the apps (exe paths) the user added.
    pub(crate) open_with_extra: Vec<PathBuf>,
    /// Start in the background at Windows sign-in, via a shortcut in the Startup folder (no registry).
    pub(crate) autostart: bool,
    /// A shortcut in the Start menu (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Tetra.lnk`),
    /// rewritten at every start so it follows a moved exe. No registry.
    pub(crate) start_menu: bool,
    /// The first-run card offering the Start menu shortcut was answered or dismissed.
    pub(crate) start_menu_offered: bool,
    /// The welcome page (`workspace/welcome.rs`) was finished or left, so it isn't offered again;
    /// it still opens from Settings › About and the command palette.
    pub(crate) onboarding_done: bool,
    /// What's new has shown, once, the entry offering the welcome page to someone who updated.
    pub(crate) onboarding_offered: bool,
    // The recent folders, the last session's windows and the places of the windows are kept
    // apart, in `session.json` (`session_state.rs`): they change with every folder opened.
    /// Keys this version doesn't know, such as a later version's settings: kept and written back
    /// as they were, so those settings survive going back to this version and forward again.
    /// Never holds [`HANDLED_KEYS`].
    #[serde(flatten)]
    pub(crate) other: serde_json::Map<String, serde_json::Value>,
}

impl Default for Settings {
    #[expect(clippy::too_many_lines, reason = "one line per setting")]
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            pinned: Vec::new(),
            favorites: None,
            favorites_as_list: false,
            quick_access_seen: None,
            recycle_pinned: true,
            tab_layout: TabLayout::default(),
            tab_strip_place: TabStripPlace::default(),
            one_tab_per_folder: true,
            new_tab: NewTabAction::default(),
            last_tab: LastTabAction::default(),
            density: Density::default(),
            preview_pane: false,
            external_preview: String::new(),
            external_preview_switch: String::new(),
            search_default: crate::explorer::scope::Scope::default(),
            global_search: false,
            search_network: Vec::new(),
            search_network_auto: false,
            search_network_excluded: Vec::new(),
            search_skipped_drives: Vec::new(),
            search_excluded: Vec::new(),
            search_defaults_added_back: Vec::new(),
            search_skip_build_dirs: false,
            search_history: true,
            remember_folders: true,
            remember_commands: true,
            home_recent_files: true,
            markdown_full_width: true,
            open_pdf: crate::open_choices::OpenChoice::Windows,
            open_markdown: crate::open_choices::OpenChoice::Windows,
            open_image: crate::open_choices::OpenChoice::Windows,
            open_office: crate::open_choices::OpenChoice::Windows,
            net_places_removed: Vec::new(),
            remote_places: Vec::new(),
            insecure_http: Vec::new(),
            dav_redirects: std::collections::BTreeMap::new(),
            place_names: crate::place_names::Names::new(),
            favorite_names: crate::place_names::Names::new(),
            favorite_files: Vec::new(),
            bookmarks: None,
            show_bookmarks_bar: true,
            bookmarks_bar_place: BookmarksBarPlace::default(),
            bookmarks_bar_width: 0.,
            bookmarks_tree_fixed_open: [false; 3],
            hidden_pc_folders: Vec::new(),
            theme: ThemeMode::default(),
            accent: Accent::default(),
            tint: Tint::default(),
            material: Material::default(),
            dark_shade: DarkShade::default(),
            sidebar_collapsed: false,
            sidebar_peek: false,
            sidebar_peek_edge: false,
            sidebar_follow: false,
            collapsed_sections: Vec::new(),
            hidden_sections: Vec::new(),
            hidden_places: Vec::new(),
            sidebar_order: Vec::new(),
            pane_bar_order: Vec::new(),
            pane_bar_hidden: Vec::new(),
            title_menu: Vec::new(),
            nav_hidden: vec![crate::layout::Item::EditLayout.key().to_owned()],
            nav_sidebar_top: Vec::new(),
            nav_pane_bar: Vec::new(),
            layout_tip_seen: false,
            font: String::new(),
            text_rendering: TextRendering::default(),
            text_weight: TextWeight::default(),
            background_image: None,
            background_opacity: 20,
            ui_scale: 100,
            sidebar_width: 0.,
            tab_column_width: 0.,
            tab_column_collapsed: false,
            show_folder_tree: false,
            folder_tree_width: 0.,
            basket_place: BasketPlace::default(),
            basket_bottom_height: 0.,
            basket_right_width: 0.,
            sidebar_split: 0.,
            show_hidden: false,
            start_location: StartLocation::default(),
            show_extensions: true,
            show_thumbnails: true,
            network_thumbnails: false,
            sort_by: SortBy::default(),
            sort_descending: false,
            folders: FolderOrder::default(),
            default_view: ViewMode::default(),
            default_icon_size: IconSize::default(),
            remember_folder_views: true,
            keep_running: false,
            open_folders_in_arke: false,
            win_e_opens_arke: false,
            single_window: true,
            clipboard_hotkey: true,
            dialog_jump: true,
            nav_scope: NavScope::AcrossTabs,
            swipe_nav: true,
            fast_recycle: true,
            fast_copy: true,
            language: Language::default(),
            drag_default: crate::explorer::drop_policy::DragDefault::Explorer,
            confirm_recycle: false,
            warn_extension_change: true,
            queue_same_drive: true,
            verify_copies: false,
            external_copy: String::new(),
            double_click_up: true,
            folder_sizes: true,
            // As every Linux file manager does: the home folder is full of them.
            hide_dotfiles: cfg!(unix),
            show_protected: false,
            single_click: false,
            point_to_select: true,
            archives_as_folders: false,
            full_dates: true,
            show_modified: true,
            show_created: false,
            column_widths: ColumnWidths::default(),
            preview_width: None,
            preview_split: None,
            preview_info_hidden: false,
            look_width: None,
            look_height: None,
            video_volume: 100,
            video_muted: false,
            column_view_widths: ColumnViewWidths::default(),
            show_type: false,
            show_size: true,
            show_extension: false,
            show_attributes: false,
            show_link_target: false,
            show_dimensions: false,
            show_length: false,
            show_bitrate: false,
            show_tags: true,
            column_order: Vec::new(),
            decimal_sizes: false,
            kb_sizes: false,
            tray_icon: true,
            menu_hidden: Vec::new(),
            menu_order: Vec::new(),
            menu_pinned: Vec::new(),
            menu_pin_owners: std::collections::BTreeMap::new(),
            menu_pin_verbs: std::collections::BTreeMap::new(),
            menu_pin_types: std::collections::BTreeMap::new(),
            menu_pin_seen: std::collections::BTreeMap::new(),
            pin_hint_seen: false,
            expand_more_options: false,
            copy_path_style: CopyPathStyle::default(),
            more_options_rows: std::collections::BTreeMap::new(),
            mft_list: std::collections::BTreeMap::new(),
            shortcuts: std::collections::BTreeMap::new(),
            recent_commands: Vec::new(),
            update_channel_choice: None,
            update_auto: true,
            update_checked: None,
            update_dismissed: None,
            update_route: String::new(),
            redirection_guard_by_policy: false,
            taskbar_pins_id: None,
            whats_new_auto: true,
            whats_new_seen: None,
            whats_new_previewed: None,
            open_with_extra: Vec::new(),
            show_checkboxes: false,
            status_chip: true,
            group_rows: false,
            details_tree: false,
            autostart: false,
            start_menu: false,
            start_menu_offered: false,
            onboarding_done: false,
            onboarding_offered: false,
            other: serde_json::Map::new(),
        }
    }
}

/// Max entries in the sidebar Network section.
pub(crate) const NET_PLACES_MAX: usize = 6;
/// Most removed shares remembered; the oldest removal is forgotten first.
const NET_PLACES_REMOVED_MAX: usize = 100;

impl Settings {
    /// Where resting the pointer opens the collapsed sidebar, if at all.
    pub(crate) const fn peek_at(&self) -> PeekAt {
        match (self.sidebar_peek, self.sidebar_peek_edge) {
            (false, _) => PeekAt::Off,
            (true, false) => PeekAt::Column,
            (true, true) => PeekAt::Edge,
        }
    }

    /// Off keeps where it was, for the column's own menu to turn it on again there.
    pub(crate) const fn set_peek_at(&mut self, at: PeekAt) {
        self.sidebar_peek = !matches!(at, PeekAt::Off);
        if self.sidebar_peek {
            self.sidebar_peek_edge = matches!(at, PeekAt::Edge);
        }
    }

    /// Default sort from settings.
    pub(crate) fn default_sort(&self) -> SortSpec {
        SortSpec::by(
            self.sort_by.column(),
            !self.sort_descending,
            self.folders == FolderOrder::Mixed,
        )
        .with_always_first(self.folders == FolderOrder::AlwaysFirst)
    }

    /// A share typed in the path bar: no longer removed, so opening it lists it again. Only
    /// visits by other ways (a link, history) leave a removed share out.
    pub(crate) fn unforget_share(&mut self, path: &Path) {
        if let Some(share) = arke_core::net::share_root(path) {
            self.net_places_removed
                .retain(|p| !arke_core::path::same(p, &share));
        }
    }

    /// Keeps a share out of the Network list for good (the list itself is the session's,
    /// [`SettingsStore::forget_share`] takes it out of both): visiting it later does not add it
    /// again, unless it is typed in the path bar (`unforget_share`).
    pub(crate) fn forget_share(&mut self, share: &Path) {
        if !self
            .net_places_removed
            .iter()
            .any(|p| arke_core::path::same(p, share))
        {
            self.net_places_removed.push(share.to_path_buf());
            let extra = self
                .net_places_removed
                .len()
                .saturating_sub(NET_PLACES_REMOVED_MAX);
            self.net_places_removed.drain(..extra);
        }
        self.place_names.remove(&crate::place_names::key(share));
    }

    /// Adds or updates a saved remote location (same URL replaces), newest first.
    pub(crate) fn save_remote_place(&mut self, mut place: RemotePlace) {
        let saved = self.remote_places.iter().position(|p| p.url == place.url);
        let saved = saved.map(|ix| self.remote_places.remove(ix));
        place.keep_unknown_keys_of(saved.as_ref());
        self.remote_places.retain(|p| p.url != place.url);
        self.remote_places.insert(0, place);
    }

    /// The web page `typed` is the address of, as typed, for the browser to open as it does from
    /// File Explorer's address bar (#1627). `None` for anything else, and for an address on a
    /// WebDAV server the user has: a saved one, or the one `current` is on. A new WebDAV server is
    /// added in the dialog for it, or typed as `davs://`.
    pub(crate) fn web_page(&self, typed: &str, current: Option<&Path>) -> Option<String> {
        let typed = arke_core::path::unquote(typed);
        let page = arke_core::remote::web_address(typed)?;
        let same_server = |place: &Path| {
            arke_core::remote::RemoteUrl::from_path(place).is_some_and(|url| {
                url.scheme.is_dav() && url.host == page.host && url.port == page.port
            })
        };
        let known = current.is_some_and(same_server)
            || self.remote_places.iter().any(|p| same_server(&p.url));
        (!known).then(|| typed.to_owned())
    }

    pub(crate) fn forget_remote_place(&mut self, url: &Path) {
        self.remote_places.retain(|p| p.url != url);
        self.place_names.remove(&crate::place_names::key(url));
    }

    /// Allows or takes back plain-http sign-in for a server (`origin`, see `RemoteUrl::origin`).
    pub(crate) fn set_insecure_http(&mut self, origin: &str, allowed: bool) {
        self.insecure_http.retain(|o| o != origin);
        if allowed {
            self.insecure_http.push(origin.to_owned());
        }
    }

    /// Allows or takes back a location's (`origin`) requests being sent on to `server`.
    pub(crate) fn set_dav_redirect(&mut self, origin: &str, server: &str, allowed: bool) {
        let servers = self.dav_redirects.entry(origin.to_owned()).or_default();
        servers.retain(|s| s != server);
        if allowed {
            servers.push(server.to_owned());
        }
        if servers.is_empty() {
            self.dav_redirects.remove(origin);
        }
    }

    /// The known folders shown as favorites until the user makes the list their own
    /// (`favorites` still `None`): derived, never stored, and not on the favorites bar.
    pub(crate) fn default_tiles(places: &[crate::shell::Place]) -> Vec<PathBuf> {
        use crate::shell::{KnownFolder, PlaceKind};
        places
            .iter()
            .filter(|p| matches!(p.kind, PlaceKind::Folder(kf) if kf != KnownFolder::Profile))
            .map(|p| p.path.clone())
            .take(FAVORITES_MAX)
            .collect()
    }

    /// The stored root folder links, in tree order: the one favorites list behind the
    /// sidebar's tiles and list and Home's top section.
    pub(crate) fn loose_favorites(&self) -> Vec<PathBuf> {
        self.bookmarks
            .as_deref()
            .map_or_else(Vec::new, crate::bookmarks::loose_folders)
    }

    /// The favorites sequence the sidebar shows: the derived known folders while the
    /// list was never made the user's own (skipping any already stored in the tree,
    /// wherever they sit), then the stored root folder links. The first
    /// [`FAVORITES_MAX`] are the tiles, the rest the list under them.
    pub(crate) fn favorite_sequence(&self, places: &[crate::shell::Place]) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if self.favorites.is_none() {
            for path in Self::default_tiles(places) {
                if !self.in_tree(&path) {
                    out.push(path);
                }
            }
        }
        out.extend(self.loose_favorites());
        out
    }

    /// Folders on the tiles: the head of [`Self::favorite_sequence`], or none
    /// while every favorite is shown as a list ([`Self::favorites_in_list`]).
    pub(crate) fn tiles(&self, places: &[crate::shell::Place]) -> Vec<PathBuf> {
        if self.favorites_in_list() {
            return Vec::new();
        }
        self.favorite_sequence(places)
            .into_iter()
            .take(FAVORITES_MAX)
            .collect()
    }

    /// The root file links, in tree order: file favorites, which live in the
    /// sidebar's list and on Home, never on the tiles (#348).
    pub(crate) fn file_favorites(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = self.bookmarks.as_deref().map_or_else(Vec::new, |tree| {
            tree.iter()
                .filter(|node| node.is_file() && !node.launches() && !node.path.is_empty())
                .map(crate::bookmarks::Bookmark::path_buf)
                .collect()
        });
        // A file favorite a pre-unification file left in `favorite_files` alone
        // still shows, until `unify_favorites` puts it in the tree.
        for path in &self.favorite_files {
            if !out.iter().any(|have| arke_core::path::same(have, path)) {
                out.push(path.clone());
            }
        }
        out
    }

    /// The list under the tiles: the rest of [`Self::favorite_sequence`] (all of
    /// it while every favorite is shown as a list), then the file favorites.
    pub(crate) fn list_favorites(&self, places: &[crate::shell::Place]) -> Vec<PathBuf> {
        let sequence = self.favorite_sequence(places);
        let mut out: Vec<PathBuf> = if self.favorites_in_list() {
            sequence
        } else {
            sequence.into_iter().skip(FAVORITES_MAX).collect()
        };
        for path in self.file_favorites() {
            if !out.iter().any(|have| arke_core::path::same(have, &path)) {
                out.push(path);
            }
        }
        out
    }

    /// Whether the tree holds a link to `path`, in a group or at the root.
    pub(crate) fn in_tree(&self, path: &Path) -> bool {
        self.bookmarks
            .as_deref()
            .is_some_and(|tree| crate::bookmarks::contains_path(tree, &path.to_string_lossy()))
    }

    /// Whether `path` is a favorite anywhere: in the tree (a group counts), or one of
    /// the derived known folders while those are shown.
    pub(crate) fn is_pinned(&self, path: &Path, places: &[crate::shell::Place]) -> bool {
        self.in_tree(path)
            || (self.favorites.is_none()
                && Self::default_tiles(places)
                    .iter()
                    .any(|p| arke_core::path::same(p, path)))
    }

    /// The tree, made when absent. Every favorite the user adds lands in it, wherever
    /// it was added from.
    pub(crate) fn tree_mut(&mut self) -> &mut Vec<crate::bookmarks::Bookmark> {
        self.bookmarks.get_or_insert_with(Vec::new)
    }

    /// Makes the derived known folders stored root links and ends the derivation, so
    /// they can be reordered, renamed or removed one by one. `except` is left out
    /// (the one being removed). Nothing happens once the list is the user's own.
    pub(crate) fn materialize_defaults(
        &mut self,
        places: &[crate::shell::Place],
        except: Option<&Path>,
    ) {
        if self.favorites.is_some() {
            return;
        }
        let defaults: Vec<PathBuf> = Self::default_tiles(places)
            .into_iter()
            .filter(|path| except.is_none_or(|skip| !arke_core::path::same(path, skip)))
            .filter(|path| !self.in_tree(path))
            .collect();
        self.favorites = Some(Vec::new());
        let names = self.favorite_names.clone();
        let tree = self.tree_mut();
        // The derived folders stood before the stored root links; keep that order by
        // putting them in front of the first root folder link.
        let at = tree
            .iter()
            .position(crate::bookmarks::is_loose_folder)
            .unwrap_or(tree.len());
        for (offset, path) in defaults.into_iter().enumerate() {
            let name = crate::place_names::shown_name(&names, &path).unwrap_or_default();
            tree.insert(
                at + offset,
                crate::bookmarks::Bookmark::leaf(&path.to_string_lossy(), &name, false),
            );
        }
        self.sync_legacy_mirror();
    }

    /// Rewrites the root folder links to `sequence` (paths), keeping each link's node
    /// (its name and extra keys) and leaving groups, file links and launchers where
    /// they are: the new links take the old links' places, and any beyond those go at
    /// the end. A path not stored yet becomes a plain link.
    fn set_loose_sequence(&mut self, sequence: &[PathBuf]) {
        let tree = self.tree_mut();
        let mut nodes: Vec<crate::bookmarks::Bookmark> = Vec::new();
        let mut slots: Vec<usize> = Vec::new();
        for (ix, node) in tree.iter().enumerate() {
            if crate::bookmarks::is_loose_folder(node) {
                slots.push(ix);
                nodes.push(node.clone());
            }
        }
        let mut ordered: Vec<crate::bookmarks::Bookmark> = Vec::new();
        for path in sequence {
            match nodes
                .iter()
                .position(|node| arke_core::path::same(&node.path_buf(), path))
            {
                Some(at) => ordered.push(nodes.remove(at)),
                None => ordered.push(crate::bookmarks::Bookmark::leaf(
                    &path.to_string_lossy(),
                    "",
                    false,
                )),
            }
        }
        let mut ordered = ordered.into_iter();
        let mut surplus = Vec::new();
        for slot in slots {
            match ordered.next() {
                Some(node) => tree[slot] = node,
                None => surplus.push(slot),
            }
        }
        for slot in surplus.into_iter().rev() {
            tree.remove(slot);
        }
        tree.extend(ordered);
        self.sync_legacy_mirror();
    }

    /// Adds `path` as a root folder link. Already a favorite (in the tree, or a
    /// derived known folder) stays put. Returns where it went in the sequence;
    /// with every favorite shown as a list it joins the list, as the user chose.
    pub(crate) fn pin(&mut self, path: &Path, places: &[crate::shell::Place]) -> PinPlace {
        if self.is_pinned(path, places) {
            return PinPlace::Already;
        }
        let at = self.favorite_sequence(places).len();
        let tree = self.tree_mut();
        crate::bookmarks::add_named(tree, &path.to_string_lossy(), "", false);
        self.sync_legacy_mirror();
        if self.favorites_in_list() {
            PinPlace::AsList
        } else if at < FAVORITES_MAX {
            PinPlace::Tiles
        } else {
            PinPlace::List
        }
    }

    /// The sequence index a slot names. While every favorite is a list row, the
    /// list's indexes are the sequence's own.
    fn slot_index(&self, slot: PinSlot) -> usize {
        match slot {
            PinSlot::Tile(at) => at,
            PinSlot::List(at) if self.favorites_in_list() => at,
            PinSlot::List(at) => FAVORITES_MAX.saturating_add(at),
        }
    }

    /// Drags a favorite to `slot` in the sequence, reordering it. A favorite that is
    /// only in a group, or not a favorite at all, is not added by dragging.
    pub(crate) fn place_pin(&mut self, path: &Path, slot: PinSlot, places: &[crate::shell::Place]) {
        // A file stays in the list (#348): it reorders among the file favorites,
        // and a tile slot leaves it where it is.
        if self.is_favorite_file(path) {
            if let PinSlot::List(at) = slot {
                self.place_file_favorite(path, at, places);
            }
            return;
        }
        if !self
            .favorite_sequence(places)
            .iter()
            .any(|p| arke_core::path::same(p, path))
        {
            return;
        }
        self.materialize_defaults(places, None);
        let mut sequence = self.loose_favorites();
        let Some(from) = sequence.iter().position(|p| arke_core::path::same(p, path)) else {
            return;
        };
        // A list entry dropped on full tiles swaps with that tile, as before:
        // the tile takes its place in the list instead of everything shifting.
        if !self.favorites_in_list()
            && from >= FAVORITES_MAX
            && let PinSlot::Tile(to) = slot
            && sequence.len() > FAVORITES_MAX
        {
            let to = to.min(FAVORITES_MAX - 1);
            sequence.swap(from, to);
            self.set_loose_sequence(&sequence);
            return;
        }
        let moved = sequence.remove(from);
        let at = self.slot_index(slot).min(sequence.len());
        sequence.insert(at, moved);
        self.set_loose_sequence(&sequence);
    }

    /// Puts a folder in at `slot`, an insertion point in the sequence (past the end
    /// means last), whether or not it was a favorite: one already in the sequence
    /// moves there, and one in a group moves out to the root. Returns where the
    /// folder ended up.
    pub(crate) fn insert_pin(
        &mut self,
        path: &Path,
        slot: PinSlot,
        places: &[crate::shell::Place],
    ) -> PinSlot {
        // A file stays in the list (#348): a tile slot puts it back where it
        // sits there (or adds it at the list's end, for Undo of its removal).
        if self.is_favorite_file(path)
            || !self.in_tree(path)
                && self
                    .favorite_files
                    .iter()
                    .any(|p| arke_core::path::same(p, path))
        {
            let at = match slot {
                PinSlot::List(at) => at,
                PinSlot::Tile(_) => usize::MAX,
            };
            return PinSlot::List(self.place_file_favorite(path, at, places));
        }
        self.materialize_defaults(places, None);
        // Where it sits in the sequence now: the insertion point is counted with
        // the folder still there.
        let from = self
            .loose_favorites()
            .iter()
            .position(|p| arke_core::path::same(p, path));
        // Out of its group first, so the sequence holds it once; its node (name,
        // extra keys) is kept and put back at the new place.
        let kept = self.bookmarks.as_deref().and_then(|tree| {
            crate::bookmarks::find_id(tree, &path.to_string_lossy())
                .and_then(|id| crate::bookmarks::node_ref(tree, &id).cloned())
        });
        if let Some(tree) = self.bookmarks.as_mut() {
            crate::bookmarks::remove_path(tree, &path.to_string_lossy());
        }
        let mut sequence = self.loose_favorites();
        sequence.retain(|p| !arke_core::path::same(p, path));
        let mut at = self.slot_index(slot);
        if let Some(from) = from
            && from < at
        {
            at -= 1;
        }
        // Onto the tiles means onto them even when they are full: the last other
        // tile makes room at the top of the list.
        if !self.favorites_in_list()
            && matches!(slot, PinSlot::Tile(_))
            && sequence.len() >= FAVORITES_MAX
        {
            at = at.min(FAVORITES_MAX - 1);
        }
        let at = at.min(sequence.len());
        sequence.insert(at, path.to_path_buf());
        self.set_loose_sequence(&sequence);
        if let Some(node) = kept
            && let Some(tree) = self.bookmarks.as_mut()
            && let Some(id) = crate::bookmarks::find_id(tree, &path.to_string_lossy())
            && id.len() == 1
        {
            tree[id[0]] = node;
            self.sync_legacy_mirror();
        }
        if self.favorites_in_list() {
            PinSlot::List(at)
        } else if at < FAVORITES_MAX {
            PinSlot::Tile(at)
        } else {
            PinSlot::List(at - FAVORITES_MAX)
        }
    }

    /// Puts dragged `items` (each with whether it is a folder) in at `slot`, in their order
    /// ([`Self::insert_pin`]). A file has no tile (#348): at the tiles it goes to the end of the
    /// list, as from its menu ([`Self::pin_file`]); in the list it joins the file favorites at
    /// its end, in the order dragged. Folders and files advance their own place: a folder put
    /// in the list shifts the file rows after it down one, and a file put in doesn't move where
    /// the next folder goes.
    pub(crate) fn insert_pins(
        &mut self,
        items: &[(PathBuf, bool)],
        slot: PinSlot,
        places: &[crate::shell::Place],
    ) {
        let mut folder_at = slot;
        let mut file_at = match slot {
            PinSlot::List(at) => Some(at),
            PinSlot::Tile(_) => None,
        };
        for (path, folder) in items {
            if *folder {
                let landed = self.insert_pin(path, folder_at, places);
                folder_at = match landed {
                    PinSlot::Tile(ix) => PinSlot::Tile(ix + 1),
                    PinSlot::List(ix) => PinSlot::List(ix + 1),
                };
                if matches!(landed, PinSlot::List(_))
                    && let Some(at) = file_at.as_mut()
                {
                    *at = at.saturating_add(1);
                }
            } else if let Some(at) = file_at {
                if !self.is_favorite_file(path) {
                    self.favorite_files.push(path.clone());
                }
                if let PinSlot::List(row) = self.insert_pin(path, PinSlot::List(at), places) {
                    file_at = Some(row + 1);
                }
            } else {
                self.pin_file(path);
            }
        }
    }

    /// Takes `path` out of the favorites, from a group or the root. A derived known
    /// folder is removed by making the rest stored. Its given name goes with it.
    pub(crate) fn unpin(&mut self, path: &Path, places: &[crate::shell::Place]) {
        if self.favorites.is_none()
            && Self::default_tiles(places)
                .iter()
                .any(|p| arke_core::path::same(p, path))
        {
            self.materialize_defaults(places, Some(path));
        }
        if let Some(tree) = self.bookmarks.as_mut() {
            crate::bookmarks::remove_path(tree, &path.to_string_lossy());
        }
        self.favorite_files
            .retain(|p| !arke_core::path::same(p, path));
        self.favorite_names.remove(&crate::place_names::key(path));
        self.sync_legacy_mirror();
    }

    /// [`Self::unpin`], returning what [`Self::put_back_favorite`] puts back. `None` when `path`
    /// isn't a favorite. The slot is where the sidebar showed it; a favorite inside a bookmarks
    /// group has no slot there, so Undo puts it back at the end of the list.
    pub(crate) fn take_favorite(
        &mut self,
        path: &Path,
        places: &[crate::shell::Place],
    ) -> Option<RemovedFavorite> {
        let file = self.is_favorite_file(path);
        let slot = if file || self.favorites_in_list() {
            self.list_favorites(places)
                .iter()
                .position(|p| arke_core::path::same(p, path))
                .map(PinSlot::List)
        } else {
            self.favorite_sequence(places)
                .iter()
                .position(|p| arke_core::path::same(p, path))
                .map(|at| {
                    if at < FAVORITES_MAX {
                        PinSlot::Tile(at)
                    } else {
                        PinSlot::List(at - FAVORITES_MAX)
                    }
                })
        }
        .or_else(|| {
            self.in_tree(path)
                .then(|| PinSlot::List(self.list_favorites(places).len()))
        })?;
        let removed = RemovedFavorite {
            slot,
            path: path.to_path_buf(),
            name: self.favorite_name(path),
            file,
            default_tiles: self.favorites.is_none(),
        };
        self.unpin(path, places);
        Some(removed)
    }

    /// Undoes [`Self::take_favorite`]: the favorite goes back to its slot as it was, a file or a
    /// folder, with its name, in the bookmarks tree (the legacy mirror follows). Tiles that were
    /// the defaults, and hold the same again, are unset again.
    pub(crate) fn put_back_favorite(
        &mut self,
        removed: &RemovedFavorite,
        places: &[crate::shell::Place],
    ) {
        if removed.file {
            self.pin_file(&removed.path);
            self.place_pin(&removed.path, removed.slot, places);
        } else {
            self.insert_pin(&removed.path, removed.slot, places);
        }
        if removed.default_tiles {
            let tiles = self.favorites.take();
            if tiles.as_ref() != Some(&self.tiles(places)) {
                self.favorites = tiles;
            }
        }
        if let Some(name) = removed.name.clone() {
            let default = removed
                .path
                .file_name()
                .map_or_default(|n| n.to_string_lossy().into_owned());
            self.rename_favorite(&removed.path, &name, &default);
        }
        self.sync_legacy_mirror();
    }

    /// Pins or unpins a folder. Returns where the pin went, or `None` when unpinned.
    pub(crate) fn toggle_pin(
        &mut self,
        path: &Path,
        places: &[crate::shell::Place],
    ) -> Option<PinPlace> {
        if self.is_pinned(path, places) {
            self.unpin(path, places);
            None
        } else {
            Some(self.pin(path, places))
        }
    }

    /// Moves a tile to the front of the list below it. With no list yet (the tiles
    /// are not full) it goes last on the tiles: the list is only their overflow.
    pub(crate) fn move_to_list(&mut self, path: &Path, places: &[crate::shell::Place]) {
        if self.favorites_in_list() {
            return;
        }
        let sequence = self.favorite_sequence(places);
        if !sequence
            .iter()
            .take(FAVORITES_MAX)
            .any(|p| arke_core::path::same(p, path))
        {
            return;
        }
        let at = FAVORITES_MAX.min(sequence.len().saturating_sub(1));
        self.place_pin(path, PinSlot::Tile(at), places);
    }

    /// Moves a list entry onto the tiles, last. Returns `false` when it is not in
    /// the list.
    pub(crate) fn move_to_tiles(&mut self, path: &Path, places: &[crate::shell::Place]) -> bool {
        // A file has no tile (#348), and neither does anything while every
        // favorite is shown as a list.
        if self.favorites_in_list() || self.is_favorite_file(path) {
            return false;
        }
        let sequence = self.favorite_sequence(places);
        if !sequence
            .iter()
            .skip(FAVORITES_MAX)
            .any(|p| arke_core::path::same(p, path))
        {
            return false;
        }
        self.place_pin(path, PinSlot::Tile(FAVORITES_MAX - 1), places);
        true
    }

    /// Every favorite is a row of the list, none a tile: "Show all as list" in the
    /// Favorites heading's menu (#924, #522), the compact look that was there all
    /// along but hard to find.
    pub(crate) fn favorites_in_list(&self) -> bool {
        self.favorites_as_list
    }

    /// "Show all as list": the tiles become the top rows of the list, in their
    /// order; picked again, the first rows go back to the tiles. The one tree's
    /// order and names are kept either way; the derived known folders are stored
    /// first, so they can be rows like the rest.
    pub(crate) fn set_favorites_in_list(&mut self, list: bool, places: &[crate::shell::Place]) {
        self.unify_favorites();
        if list {
            self.materialize_defaults(places, None);
        }
        self.favorites_as_list = list;
        self.sync_legacy_mirror();
    }

    /// Whether the favorite at `path` is a file (#348): a file link in the tree,
    /// or one a pre-unification file left in `favorite_files`.
    pub(crate) fn is_favorite_file(&self, path: &Path) -> bool {
        self.favorite_files
            .iter()
            .any(|p| arke_core::path::same(p, path))
            || self.bookmarks.as_deref().is_some_and(|tree| {
                crate::bookmarks::find_id(tree, &path.to_string_lossy())
                    .and_then(|id| crate::bookmarks::node_ref(tree, &id))
                    .is_some_and(crate::bookmarks::Bookmark::is_file)
            })
    }

    /// Adds a file to the favorites (#348): a root file link, shown at the end
    /// of the sidebar's list and on Home, never on the tiles.
    pub(crate) fn pin_file(&mut self, path: &Path) -> PinPlace {
        if self.in_tree(path) {
            return PinPlace::Already;
        }
        let name = self
            .favorite_names
            .get(&crate::place_names::key(path))
            .cloned()
            .unwrap_or_default();
        let tree = self.tree_mut();
        crate::bookmarks::add_named(tree, &path.to_string_lossy(), &name, true);
        self.sync_legacy_mirror();
        PinPlace::AsList
    }

    /// Moves a file favorite to row `at` of the sidebar's list, among the file
    /// favorites at its end (a row among the folders puts it first of the
    /// files). Adds it when it is not one yet (Undo of its removal). Returns
    /// the row it landed on.
    fn place_file_favorite(
        &mut self,
        path: &Path,
        at: usize,
        places: &[crate::shell::Place],
    ) -> usize {
        if !self.in_tree(path) {
            self.pin_file(path);
        }
        let folders = self.list_favorites(places).len() - self.file_favorites().len();
        let mut files = self.file_favorites();
        let Some(from) = files.iter().position(|p| arke_core::path::same(p, path)) else {
            return folders + files.len().saturating_sub(1);
        };
        let moved = files.remove(from);
        let to = at.saturating_sub(folders).min(files.len());
        files.insert(to, moved);
        // Rewrite the root file links in that order, keeping each node.
        if let Some(tree) = self.bookmarks.as_mut() {
            let mut nodes: Vec<crate::bookmarks::Bookmark> = Vec::new();
            let mut slots: Vec<usize> = Vec::new();
            for (ix, node) in tree.iter().enumerate() {
                if node.is_file() && !node.launches() && !node.path.is_empty() {
                    slots.push(ix);
                    nodes.push(node.clone());
                }
            }
            let mut ordered = files.iter().filter_map(|want| {
                nodes
                    .iter()
                    .position(|node| arke_core::path::same(&node.path_buf(), want))
                    .map(|at| nodes.remove(at))
            });
            for slot in slots {
                if let Some(node) = ordered.next() {
                    tree[slot] = node;
                }
            }
        }
        self.sync_legacy_mirror();
        folders + to
    }

    /// Moves a favorite card to card `to` of its group (`parent`, empty at the
    /// root), as Home's drag and keyboard reorder do. A derived known folder is
    /// stored first, with the others, so the order can be kept.
    pub(crate) fn move_favorite_card(
        &mut self,
        path: &Path,
        parent: &[usize],
        to: usize,
        places: &[crate::shell::Place],
    ) {
        if !self.in_tree(path) {
            self.materialize_defaults(places, None);
        }
        let Some(tree) = self.bookmarks.as_mut() else {
            return;
        };
        let Some(id) = crate::bookmarks::find_id(tree, &path.to_string_lossy()) else {
            return;
        };
        if id[..id.len().saturating_sub(1)] != *parent {
            return;
        }
        crate::bookmarks::move_leaf_to_card(tree, &id, to);
        self.sync_legacy_mirror();
    }

    /// Merges the old home/sidebar favorites (`favorites` and `pinned`, as a file
    /// from before the unification or a pre-load change left them) into the tree,
    /// then mirrors the root links back into those keys for a downgrade. The
    /// derived known folders (`favorites` still `None`) stay derived.
    pub(crate) fn unify_favorites(&mut self) {
        // Before the unification, "show all as list" was written as no tiles and
        // every favorite in `pinned`. Only a file from before it (version 9 or
        // older, still carrying its own number here) means that: since then the
        // mirror itself writes no tiles when the last root folder link goes and
        // a file favorite is left in `pinned`, which is not the list look.
        if self.version < 10
            && self.favorites.as_ref().is_some_and(Vec::is_empty)
            && !self.pinned.is_empty()
        {
            self.favorites_as_list = true;
        }
        let files = self.favorite_files.clone();
        // A folder Windows has pinned to Quick Access is shown by the fixed
        // Quick access group, not copied into the favorites. The old keys can
        // still name one — a downgrade's mirror, or a file from before version
        // 11 — and merging it would put the copy back at the root. One already
        // in the tree is the user's (added, or kept in a group) and merges as
        // before, which only fills in a name it lacks.
        let quick_access = self.quick_access_seen.clone().unwrap_or_default();
        // Keyed sets, not a scan per path: a file can carry thousands of old
        // favorites, and comparing each against all the others is quadratic.
        // `path::same` is key equality, so the sets decide the same.
        let file_keys: std::collections::HashSet<String> = files
            .iter()
            .map(|file| arke_core::path::key(file))
            .collect();
        let quick_keys: std::collections::HashSet<String> = quick_access
            .iter()
            .map(|pinned| arke_core::path::key(pinned))
            .collect();
        let mut legacy: Vec<PathBuf> = Vec::new();
        let mut legacy_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
        for path in self.favorites.iter().flatten().chain(&self.pinned) {
            let key = arke_core::path::key(path);
            if file_keys.contains(&key) {
                continue;
            }
            if quick_keys.contains(&key) && !self.in_tree(path) {
                continue;
            }
            if legacy_keys.insert(key) {
                legacy.push(path.clone());
            }
        }
        if !legacy.is_empty() || self.favorites.is_some() {
            let names = self.favorite_names.clone();
            let tree = self.tree_mut();
            crate::bookmarks::unify_legacy(tree, &legacy, &names);
        }
        // File favorites join the tree as root file links, in their old order.
        for path in &files {
            if !self.in_tree(path) {
                let name = self
                    .favorite_names
                    .get(&crate::place_names::key(path))
                    .cloned()
                    .unwrap_or_default();
                let tree = self.tree_mut();
                crate::bookmarks::add_named(tree, &path.to_string_lossy(), &name, true);
            }
        }
        self.sync_legacy_mirror();
    }

    /// Writes the root folder links into the old `favorites`/`pinned` keys (and
    /// their names into `favorite_names`), so an older version still shows them on
    /// Home and the sidebar. While the known folders are derived (`favorites`
    /// `None`) that stays, and the root links mirror into `pinned`, where the old
    /// version showed them under its derived tiles.
    pub(crate) fn sync_legacy_mirror(&mut self) {
        let loose = self.loose_favorites();
        let files: Vec<PathBuf> = self.bookmarks.as_deref().map_or_else(Vec::new, |tree| {
            tree.iter()
                .filter(|node| node.is_file() && !node.launches() && !node.path.is_empty())
                .map(crate::bookmarks::Bookmark::path_buf)
                .collect()
        });
        if self.favorites_as_list {
            // As the version before the unification wrote "show all as list":
            // no tiles, every favorite (files among them) in `pinned`.
            self.favorites = Some(Vec::new());
            self.pinned = loose.into_iter().chain(files.iter().cloned()).collect();
        } else {
            match &mut self.favorites {
                None => self.pinned = loose,
                Some(tiles) => {
                    *tiles = loose.iter().take(FAVORITES_MAX).cloned().collect();
                    self.pinned = loose.into_iter().skip(FAVORITES_MAX).collect();
                }
            }
            // A downgrade shows file favorites in its list, as it did.
            for file in &files {
                if !self
                    .pinned
                    .iter()
                    .any(|have| arke_core::path::same(have, file))
                {
                    self.pinned.push(file.clone());
                }
            }
        }
        self.favorite_files = files;
        if let Some(tree) = &self.bookmarks {
            for node in tree
                .iter()
                .filter(|node| crate::bookmarks::is_loose_folder(node))
            {
                let key = crate::place_names::key(&node.path_buf());
                if node.name.trim().is_empty() {
                    self.favorite_names.remove(&key);
                } else {
                    self.favorite_names.insert(key, node.name.clone());
                }
            }
        }
    }

    /// Tetra renamed items: the favorites that are one of them, or inside one (in a group too),
    /// go on to the new path, in their place and with the names they were given. Where the new
    /// path is a favorite already (of an item long gone), one stays.
    pub(crate) fn follow_renames(&mut self, renames: &crate::workspace::Renames) {
        use crate::place_names::key;
        let mut names: Vec<(String, String)> = Vec::new();
        let mut moved = false;
        if let Some(tree) = self.bookmarks.as_mut() {
            moved = Self::rebase_links(tree, renames, &mut names);
            if moved {
                let mut seen = std::collections::HashSet::new();
                tree.retain(|node| {
                    node.is_group()
                        || node.launches()
                        || node.path.is_empty()
                        || seen.insert(key(&node.path_buf()))
                });
            }
        } else {
            // A file from before the unification: the old keys are all there is.
            let tiles = self.favorites.iter_mut().flatten();
            for path in tiles
                .chain(&mut self.pinned)
                .chain(&mut self.favorite_files)
            {
                if let Some(new) = renames.rebased(path) {
                    names.push((key(path), key(&new)));
                    *path = new;
                    moved = true;
                }
            }
        }
        if !moved {
            return;
        }
        // Put back once all are read: one may take the name another gave up.
        let given: Vec<(String, String)> = names
            .into_iter()
            .filter_map(|(old, new)| Some((new, self.favorite_names.remove(&old)?)))
            .collect();
        self.favorite_names.extend(given);
        if self.bookmarks.is_some() {
            self.sync_legacy_mirror();
        }
    }

    /// Points the links of `tree` (groups' too) that are one of the renamed items, or inside
    /// one, at the new path. `names` gets the old and new keys of each. Whether any moved.
    fn rebase_links(
        tree: &mut [crate::bookmarks::Bookmark],
        renames: &crate::workspace::Renames,
        names: &mut Vec<(String, String)>,
    ) -> bool {
        let mut moved = false;
        for node in tree {
            if !node.path.is_empty()
                && !node.launches()
                && let Some(new) = renames.rebased(&node.path_buf())
            {
                names.push((
                    crate::place_names::key(&node.path_buf()),
                    crate::place_names::key(&new),
                ));
                node.path = new.to_string_lossy().into_owned();
                moved = true;
            }
            moved |= Self::rebase_links(&mut node.children, renames, names);
        }
        moved
    }
}

pub(crate) struct SettingsStore {
    pub(crate) settings: Settings,
    /// The recent folders, the last session's windows and the windows' places, kept in their own
    /// file (`session_state.rs`): read with the settings, but never written with them, and
    /// changing them notifies no one.
    pub(crate) state: SessionKeeper,
    /// The settings file has been read; defaults are used until then.
    pub(crate) loaded: bool,
    /// Last folder before the previous exit (first recent entry at load time), for "Open at last location".
    pub(crate) last_session_folder: Option<PathBuf>,
    /// There was no settings file at startup: Tetra runs for the first time with this profile.
    pub(crate) first_run: bool,
    /// Top-level settings keys changed through [`Self::update`] before the file was read.
    /// The window opens on defaults when the read outlasts [`STARTUP_WAIT`], and what the
    /// user changes meanwhile (a theme, a pin, the window's place) is reapplied over the
    /// loaded file by [`Self::merge_loaded`] instead of being silently overwritten by it.
    pre_load_dirty: Vec<String>,
    path: Option<PathBuf>,
    save_task: Option<Task<()>>,
    /// Changes made so far; each write says which change it holds (see [`save_change`]).
    changes: u64,
    /// The newest change written to the file so far (see [`save_change`]).
    written: Arc<parking_lot::Mutex<u64>>,
    _quit: Option<Subscription>,
    /// The system going to sleep saves the session ([`crate::session_state::save_soon`]).
    _sleep: Option<Subscription>,
}

/// What the settings-load thread hands over: the settings, whether there was no file (a first
/// run), and the session state.
type LoadedFiles = (Settings, bool, crate::session_state::Loaded);

/// Reads the settings file and the session file at startup, off the UI thread. A settings file
/// that still held the session state (an older version's) is written again without it once the
/// session file has it.
fn read_files_at_start(path: &Path) -> LoadedFiles {
    let (settings, first_run, bytes) = read_settings_at_start(path);
    let state = crate::session_state::read_at_start(
        &crate::session_state::path_beside(path),
        bytes.as_deref(),
    );
    if state.moved_out_of_settings
        && let Err(err) = save(path, &settings)
    {
        // The settings file keeps it: the next start finds it there and moves it again.
        log::warn!("failed to write settings {}: {err}", path.display());
    }
    (settings, first_run, state)
}

pub(crate) struct GlobalSettings(pub(crate) Entity<SettingsStore>);

impl Global for GlobalSettings {}

impl SettingsStore {
    /// Creates the global settings and reads the file in the background. With `path` `None` it is memory only (tests).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let store = Self::unread(path.clone(), cx);
        // Tests compare whole menus: the one-time line in More options is left to its own test.
        #[cfg(test)]
        store.update(cx, |s, _| s.settings.pin_hint_seen = true);
        if let Some(path) = path {
            let (tx, rx) = flume::bounded::<LoadedFiles>(1);
            let spawned = std::thread::Builder::new()
                .name("settings-load".into())
                .spawn(move || {
                    // No file (first run) still has to report "loaded" with defaults, otherwise nothing is saved until the next launch.
                    let _ = tx.send(read_files_at_start(&path));
                });
            if spawned.is_ok() {
                // Wait briefly. The UI thread does not touch the file, it only waits for the background result.
                if let Ok((loaded, first_run, state)) = rx.recv_timeout(STARTUP_WAIT) {
                    store.update(cx, |store, cx| {
                        store.first_run = first_run;
                        store.merge_loaded(loaded, state, cx);
                    });
                    return store;
                }
                let weak = store.downgrade();
                cx.spawn(async move |cx| {
                    if let Ok((loaded, first_run, state)) = rx.recv_async().await {
                        let _ = weak.update(cx, |store, cx| {
                            store.first_run = first_run;
                            store.merge_loaded(loaded, state, cx);
                        });
                    }
                })
                .detach();
            }
        }
        store
    }

    /// The global settings on `path`, at the defaults until the file is read.
    fn unread(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let state = SessionKeeper::new(path.as_deref().map(crate::session_state::path_beside));
        if path.is_some() {
            // A panic about to end the process saves what changed of the session.
            let keeper = state.clone();
            crate::crashlog::on_panic(move || keeper.save_after_panic());
        }
        let store = cx.new(|cx| Self {
            settings: Settings::default(),
            state,
            loaded: false,
            last_session_folder: None,
            first_run: false,
            pre_load_dirty: Vec::new(),
            _quit: path
                .is_some()
                .then(|| cx.on_app_quit(Self::save_before_quit)),
            _sleep: path
                .is_some()
                .then(|| cx.on_system_sleep(crate::session_state::save_soon)),
            path,
            save_task: None,
            changes: 0,
            written: Arc::default(),
        });
        cx.set_global(GlobalSettings(store.clone()));
        store
    }

    /// Settings on `path` whose file is read only when the test calls [`Self::finish_reading`]
    /// (a slow disk).
    #[cfg(test)]
    pub(crate) fn reading_slowly(path: PathBuf, cx: &mut App) -> Entity<Self> {
        Self::unread(Some(path), cx)
    }

    /// The file read at last for [`Self::reading_slowly`].
    #[cfg(test)]
    pub(crate) fn finish_reading(&mut self, path: &Path, cx: &mut Context<Self>) {
        let (loaded, _, state) = read_files_at_start(path);
        self.merge_loaded(loaded, state, cx);
    }

    /// Global settings. Creates a memory-only copy when not initialized (unit tests).
    pub(crate) fn global(cx: &mut App) -> Entity<Self> {
        match cx.try_global::<GlobalSettings>() {
            Some(g) => g.0.clone(),
            None => Self::init(None, cx),
        }
    }

    /// Global settings if they were set up, for callers that can't create them.
    pub(crate) fn try_global(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<GlobalSettings>().map(|g| g.0.clone())
    }

    /// Applies the loaded files, keeping folders visited in the few milliseconds since startup
    /// (saved with the session, at its next save) and settings changed meanwhile, and writes the
    /// settings if this start changed them.
    fn merge_loaded(
        &mut self,
        mut loaded: Settings,
        state: crate::session_state::Loaded,
        cx: &mut Context<Self>,
    ) {
        self.loaded = true;
        self.last_session_folder = state.state.recent.first().cloned();
        self.state.set_loaded(state, loaded.remember_folders);
        self.state
            .change_if(|st| st.tidy_shares(&loaded.net_places_removed));
        let file = loaded.clone();
        // What this start found out about RedirectionGuard, written like any change.
        loaded.redirection_guard_by_policy =
            crate::platform::sys::remembered_redirection_policy(loaded.redirection_guard_by_policy);
        // Changed before the file arrived: those keys win over the file's, the rest of
        // the file stands. Recent folders are the session's (`session_state.rs`), merged
        // when it is loaded above.
        let dirty = std::mem::take(&mut self.pre_load_dirty);
        if !dirty.is_empty() {
            loaded = reapply_pre_load(loaded, &self.settings, &dirty);
        }
        let merged = loaded != file;
        self.settings = loaded;
        cx.notify();
        if merged {
            self.schedule_save(cx);
        }
    }

    /// Pretends the settings file was read (tests use memory-only settings).
    #[cfg(test)]
    pub(crate) fn mark_loaded(&mut self, cx: &mut Context<Self>) {
        self.loaded = true;
        self.state.mark_loaded();
        cx.notify();
    }

    /// Changes settings: applies now, writes the file in the background shortly after. Until the
    /// file is read only memory changes: a write then would replace the user's settings with the
    /// defaults (the keys changed meanwhile are kept by [`Self::merge_loaded`]). The session
    /// state (recent folders, windows) changes through [`Self::state`] instead, which writes
    /// nothing and notifies no one.
    pub(crate) fn update(&mut self, f: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let before = self.settings.clone();
        f(&mut self.settings);
        if self.settings == before {
            return;
        }
        if !self.loaded {
            for key in changed_keys(&before, &self.settings) {
                if !self.pre_load_dirty.contains(&key) {
                    self.pre_load_dirty.push(key);
                }
            }
        }
        cx.notify();
        if self.loaded {
            self.schedule_save(cx);
        }
    }

    /// A network location was opened: its share goes first in the Network list, in the session
    /// state (written with the session, not now). What draws the list or follows it (the sidebar,
    /// Home, global search's auto mode) is notified when it changed, which is only when another
    /// share than the one used last is opened.
    pub(crate) fn remember_share(&mut self, path: &Path, cx: &mut Context<Self>) {
        let on = self.settings.remember_folders;
        let removed = &self.settings.net_places_removed;
        if self
            .state
            .change_if(|st| st.remember_share(path, on, removed))
        {
            cx.notify();
        }
    }

    /// Takes a share out of the Network list for good: out of the list (the session's) and into
    /// the removed ones (a setting, written as any).
    pub(crate) fn forget_share(&mut self, share: &Path, cx: &mut Context<Self>) {
        if self.state.change_if(|st| st.forget_share(share)) {
            cx.notify();
        }
        self.update(|st| st.forget_share(share), cx);
    }

    /// Writes the settings shortly, as one write with any change that follows.
    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        self.changes += 1;
        let written = Arc::clone(&self.written);
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let Ok((snapshot, change)) =
                this.read_with(cx, |store, _| (store.settings.clone(), store.changes))
            else {
                return;
            };
            let _ = std::thread::Builder::new()
                .name("settings-save".into())
                .spawn(move || save_change(&path, &snapshot, change, &written));
        });
        // A newer change replaces the pending write.
        self.save_task = Some(task);
    }

    /// Quitting (the notification area's Quit, the last window closing, Windows ending the
    /// session) within the write delay of a change, such as a window closed just before: write it
    /// now instead of losing it. Nothing before the file is read, which would write the defaults.
    /// The session is written too, when it changed since it was last.
    ///
    /// Written here, on this thread, not in the returned future: GPUI waits only
    /// `SHUTDOWN_TIMEOUT` (200 ms) for quit futures, and a slow disk or security software
    /// scanning the write outlasts that, which left the previous session in the file and the
    /// tabs open at quit gone at the next start. The windows' tabs were snapshotted into the
    /// state just before this runs (`session::snapshot_all_windows`).
    fn save_before_quit(&mut self, _cx: &mut Context<Self>) -> impl Future<Output = ()> + use<> {
        self.state.save_blocking();
        if self.loaded
            && self.save_task.take().is_some()
            && let Some(path) = self.path.clone()
        {
            save_change(&path, &self.settings, self.changes, &self.written);
        }
        async {}
    }
}

/// Keys [`SettingsStore::merge_loaded`] never reapplies from before the load: `version`
/// is the file's. The session (recent folders, windows) is not a setting (`session_state.rs`).
const PRE_LOAD_KEPT_FROM_FILE: [&str; 1] = ["version"];

/// The top-level keys whose saved form differs between two settings, for remembering
/// what changed before the file was read. Only called in that brief window.
fn changed_keys(before: &Settings, after: &Settings) -> Vec<String> {
    let (Ok(before), Ok(after)) = (serde_json::to_value(before), serde_json::to_value(after))
    else {
        return Vec::new();
    };
    let (Some(before), Some(after)) = (before.as_object(), after.as_object()) else {
        return Vec::new();
    };
    before
        .keys()
        .chain(after.keys())
        .filter(|key| before.get(*key) != after.get(*key))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// `loaded` with the `dirty` keys taken from `current` (changed before the file was
/// read, on top of the defaults): a key `current` no longer writes is removed. Anything
/// that does not round-trip leaves `loaded` as it was.
///
/// The pinned folders, tiles and bookmark tree merge instead of replacing: changed on
/// the defaults, they can only hold additions the user just made (a pin, a bookmark),
/// and replacing would drop everything the file had.
fn reapply_pre_load(loaded: Settings, current: &Settings, dirty: &[String]) -> Settings {
    fn union(dst: &mut Vec<PathBuf>, src: &[PathBuf]) {
        for path in src {
            if !dst.contains(path) {
                dst.push(path.clone());
            }
        }
    }
    const MERGED: [&str; 4] = ["pinned", "favorites", "quick_access_seen", "bookmarks"];
    let (Ok(mut merged), Ok(current_json)) =
        (serde_json::to_value(&loaded), serde_json::to_value(current))
    else {
        return loaded;
    };
    let (Some(merged), Some(current_json)) = (merged.as_object_mut(), current_json.as_object())
    else {
        return loaded;
    };
    for key in dirty {
        if PRE_LOAD_KEPT_FROM_FILE.contains(&key.as_str()) || MERGED.contains(&key.as_str()) {
            continue;
        }
        match current_json.get(key) {
            Some(value) => {
                merged.insert(key.clone(), value.clone());
            }
            None => {
                merged.remove(key);
            }
        }
    }
    let mut settings: Settings =
        match serde_json::from_value(serde_json::Value::Object(merged.clone())) {
            Ok(settings) => settings,
            Err(err) => {
                log::warn!("settings changed before the file was read could not be kept: {err}");
                return loaded;
            }
        };
    if dirty.iter().any(|key| key == "pinned") {
        union(&mut settings.pinned, &current.pinned);
    }
    if dirty.iter().any(|key| key == "favorites") {
        match (&mut settings.favorites, &current.favorites) {
            (Some(dst), Some(src)) => union(dst, src),
            (dst @ None, Some(src)) => *dst = Some(src.clone()),
            _ => {}
        }
    }
    if dirty.iter().any(|key| key == "quick_access_seen") {
        match (&mut settings.quick_access_seen, &current.quick_access_seen) {
            (Some(dst), Some(src)) => union(dst, src),
            (dst @ None, Some(src)) => *dst = Some(src.clone()),
            _ => {}
        }
    }
    if dirty.iter().any(|key| key == "bookmarks")
        && let Some(src) = &current.bookmarks
    {
        match &mut settings.bookmarks {
            Some(dst) => crate::bookmarks::merge_missing(dst, src),
            None => settings.bookmarks = Some(src.clone()),
        }
    }
    // A favorite added before the file was read may sit in the old keys alone
    // (a mirror written by the change itself): fold it into the one tree.
    if dirty
        .iter()
        .any(|key| key == "pinned" || key == "favorites" || key == "bookmarks")
    {
        settings.unify_favorites();
    }
    settings
}

/// Writes the settings as of change number `change`, unless a newer change is already written
/// (`written`): a write of an older one that finishes later is skipped, so the write at quit is
/// never overwritten by one that started before it.
fn save_change(path: &Path, settings: &Settings, change: u64, written: &parking_lot::Mutex<u64>) {
    let mut written = written.lock();
    if change <= *written {
        return;
    }
    match save(path, settings) {
        Ok(()) => *written = change,
        Err(err) => log::warn!("failed to write settings {}: {err}", path.display()),
    }
}

/// `%APPDATA%\Tetra\settings.json` (string handling only).
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::settings_file()
}

/// Turns "Open folders in Tetra" off in the settings file (for `--restore-explorer`, which runs
/// without the UI). A missing file counts as off; an unreadable one is left untouched.
pub(crate) fn turn_off_takeover(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    let Some(mut settings) = load(path) else {
        return false;
    };
    if !settings.open_folders_in_arke {
        return true;
    }
    settings.open_folders_in_arke = false;
    // The write leaves out what an older version kept of the session in the file: it goes to
    // the session file first, as at a start.
    if let Ok(bytes) = std::fs::read(path) {
        crate::session_state::read_at_start(&crate::session_state::path_beside(path), Some(&bytes));
    }
    save(path, &settings).is_ok()
}

/// The "Win+E opens Tetra too" switch, read straight from the settings
/// file before anything else starts (the folder handler deciding where Home goes). Off when the
/// file is missing or unreadable; nothing is written.
pub(crate) fn home_opens_arke() -> bool {
    file_switch("win_e_opens_arke")
}

/// `redirection_guard_by_policy`, read straight from the settings file like [`home_opens_arke`]:
/// startup decides with it before the settings are loaded, and only when RedirectionGuard is on.
pub(crate) fn redirection_guard_by_policy() -> bool {
    file_switch("redirection_guard_by_policy")
}

/// One on/off setting from the settings file, without loading the rest. Off when the file is
/// missing or unreadable.
fn file_switch(key: &str) -> bool {
    default_path()
        .and_then(|path| std::fs::read(path).ok())
        .is_some_and(|bytes| switch(&bytes, key))
}

fn switch(bytes: &[u8], key: &str) -> bool {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()
        .and_then(|v| v.get(key).and_then(serde_json::Value::as_bool))
        .unwrap_or(false)
}

/// The settings in the file at `path`; `None` when it is missing or can't be read. Not for the UI
/// thread.
pub(crate) fn load(path: &Path) -> Option<Settings> {
    let bytes = std::fs::read(path).ok()?;
    parse_settings(&bytes, path)
}

/// Reads the settings file at startup, off the UI thread: the settings, and whether there was no
/// file (a first run). A file that is there but can't be read is not a first run: defaults are
/// used, as before, but the file is copied aside first ([`keep_unreadable`]), since the next change
/// saves the defaults over it. This runs once per start, so a start makes at most one copy.
#[cfg(test)]
fn read_at_start(path: &Path) -> (Settings, bool) {
    let (settings, first_run, _) = read_settings_at_start(path);
    (settings, first_run)
}

/// [`read_at_start`], with the file's contents when it could be read (what an older version kept
/// of the session in it is moved out from them, `session_state.rs`).
fn read_settings_at_start(path: &Path) -> (Settings, bool, Option<Vec<u8>>) {
    if let Ok(bytes) = read_retry(path)
        && let Some((settings, unread)) = parse_noting(&bytes, path)
    {
        if !unread.is_empty() {
            keep_unreadable(path);
        }
        return (settings, false, Some(bytes));
    }
    if !path.exists() {
        return (Settings::default(), true, None);
    }
    keep_unreadable(path);
    (Settings::default(), false, None)
}

/// Most `settings.json.unreadable-*` copies kept beside the settings file.
const UNREADABLE_COPIES_MAX: usize = 3;

/// The copies [`keep_unreadable`] left beside `path`, oldest first by the time in their
/// names. Only names it would have made (`<file>.unreadable-<seconds>`, then `-<n>` for
/// more than one in a second) count, so pruning never touches anything else.
fn unreadable_copies(path: &Path) -> Vec<PathBuf> {
    let Some(file_name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return Vec::new();
    };
    let prefix = format!("{file_name}.unreadable-");
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut copies: Vec<((u64, u64), PathBuf)> = {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let stamp = name.strip_prefix(&prefix)?;
                let (secs, nth) = match stamp.split_once('-') {
                    Some((secs, nth)) => (secs.parse().ok()?, nth.parse().ok()?),
                    None => (stamp.parse().ok()?, 0),
                };
                Some(((secs, nth), entry.path()))
            })
            .collect()
    };
    copies.sort();
    copies.into_iter().map(|(_, copy)| copy).collect()
}

/// Drops the oldest unreadable copies past [`UNREADABLE_COPIES_MAX`].
fn prune_unreadable(path: &Path, what: &str) {
    let copies = unreadable_copies(path);
    let excess = copies.len().saturating_sub(UNREADABLE_COPIES_MAX);
    for copy in copies.into_iter().take(excess) {
        if let Err(err) = std::fs::remove_file(&copy) {
            log::warn!(
                "{what}: could not remove old unreadable copy {}: {err}",
                copy.display()
            );
        }
    }
}

/// Copies a settings file this version can't read (broken JSON, not an object, a field of a type
/// it doesn't expect) to `settings.json.unreadable-<unix seconds>` beside it: it holds the user's
/// settings, perhaps a later version's, and the defaults used instead are saved over it at the
/// next change. Returns where the copy went.
///
/// A file that stays unreadable (read-only, a newer version's field) is copied once, not
/// once per start: a copy with the same bytes already there is the copy, and older copies
/// past [`UNREADABLE_COPIES_MAX`] are pruned either way.
fn keep_unreadable(path: &Path) -> Option<PathBuf> {
    keep_unreadable_as(path, "settings")
}

/// [`keep_unreadable`] for the other JSON files Tetra keeps (the shelf, folder views, search
/// history, the session, tags): true when a copy is kept beside the file, so saving defaults
/// over it loses nothing. False when no copy could be made: the caller must not save over
/// the file this run.
pub(crate) fn keep_unreadable_file(path: &Path, what: &str) -> bool {
    keep_unreadable_as(path, what).is_some()
}

/// Reads a file Tetra keeps, trying again through a brief lock or a drive that is still
/// coming back: only a missing file, or one still unreadable after the tries, is an error.
/// For background threads; it waits between tries.
pub(crate) fn read_retry(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut attempt = 0;
    loop {
        match std::fs::read(path) {
            Ok(bytes) => return Ok(bytes),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound || attempt == 2 => {
                return Err(err);
            }
            Err(_) => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
    }
}

/// What a JSON file Tetra keeps held that this version doesn't understand: its version when
/// it is a later one's, top-level keys it doesn't know, and list entries it couldn't read
/// (a later version's, a mangled hand edit). Written back as they were, so saving here
/// doesn't throw a later version's data away. Values are kept as JSON text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeptJson {
    version: u32,
    other: Vec<(String, String)>,
    skipped: Vec<String>,
}

impl KeptJson {
    /// Splits a parsed file into its `list` entries and what is kept of the rest. `version` is
    /// this version's: only a later file's number is kept, so a file this version wrote reads
    /// back as nothing kept.
    pub(crate) fn split(
        value: serde_json::Value,
        list: &str,
        version: u32,
    ) -> (Vec<serde_json::Value>, Self) {
        let mut kept = Self::default();
        let serde_json::Value::Object(mut keys) = value else {
            return (Vec::new(), kept);
        };
        kept.version = keys
            .remove("version")
            .and_then(|v| v.as_u64())
            .and_then(|v| u32::try_from(v).ok())
            .filter(|file_version| *file_version > version)
            .unwrap_or(0);
        let entries = match keys.remove(list) {
            Some(serde_json::Value::Array(entries)) => entries,
            _ => Vec::new(),
        };
        kept.other = keys
            .into_iter()
            .filter_map(|(key, value)| serde_json::to_string(&value).ok().map(|text| (key, text)))
            .collect();
        (entries, kept)
    }

    /// An entry this version couldn't read, kept for writing back.
    pub(crate) fn skip(&mut self, entry: &serde_json::Value) {
        if let Ok(text) = serde_json::to_string(entry) {
            self.skipped.push(text);
        }
    }

    /// The user cleared the list itself: its kept entries go too. Kept keys stay.
    pub(crate) fn clear_entries(&mut self) {
        self.skipped.clear();
    }

    /// Whether anything is kept.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.version == 0 && self.other.is_empty() && self.skipped.is_empty()
    }

    /// The file to write: `entries` this version made, the kept entries after them, the kept
    /// keys, and the later of the two versions.
    pub(crate) fn file(
        &self,
        version: u32,
        list: &str,
        entries: Vec<serde_json::Value>,
    ) -> serde_json::Value {
        let mut entries = entries;
        entries.extend(
            self.skipped
                .iter()
                .filter_map(|text| serde_json::from_str(text).ok()),
        );
        let mut keys = serde_json::Map::new();
        for (key, text) in &self.other {
            if let Ok(value) = serde_json::from_str(text) {
                keys.insert(key.clone(), value);
            }
        }
        keys.insert(
            "version".into(),
            serde_json::Value::from(self.version.max(version)),
        );
        keys.insert(list.into(), serde_json::Value::Array(entries));
        serde_json::Value::Object(keys)
    }
}

fn keep_unreadable_as(path: &Path, what: &str) -> Option<PathBuf> {
    // Read for the same-bytes check only when it is a size settings could be; a larger
    // file is copied by streaming below, never held whole.
    let bytes = std::fs::metadata(path)
        .ok()
        .filter(|meta| usize::try_from(meta.len()).is_ok_and(|len| len <= SETTINGS_BYTES_MAX))
        .and_then(|_| std::fs::read(path).ok());
    if let Some(bytes) = &bytes
        && let Some(copy) = unreadable_copies(path).into_iter().find(|copy| {
            std::fs::metadata(copy)
                .is_ok_and(|meta| usize::try_from(meta.len()).is_ok_and(|len| len == bytes.len()))
                && std::fs::read(copy).is_ok_and(|kept| kept == *bytes)
        })
    {
        log::warn!(
            "{what} file {} can't be read, using defaults; it was already copied to {}",
            path.display(),
            copy.display()
        );
        prune_unreadable(path, what);
        return Some(copy);
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let file_name = path.file_name()?.to_os_string();
    // A second unreadable file inside the same second gets its own name, not the first's.
    let copy = (0..1_000)
        .map(|nth| {
            let mut name = file_name.clone();
            if nth == 0 {
                name.push(format!(".unreadable-{secs}"));
            } else {
                name.push(format!(".unreadable-{secs}-{nth}"));
            }
            path.with_file_name(name)
        })
        .find(|copy| !copy.exists())?;
    match std::fs::copy(path, &copy) {
        Ok(_) => {
            log::warn!(
                "{what} file {} can't be read, using defaults; it was copied to {}",
                path.display(),
                copy.display()
            );
            prune_unreadable(path, what);
            Some(copy)
        }
        Err(err) => {
            log::error!(
                "{what} file {} can't be read, using defaults; copying it to {} failed: {err}",
                path.display(),
                copy.display()
            );
            None
        }
    }
}

/// Parses the settings file. Strips a leading BOM first: Notepad and PowerShell add one for UTF-8 and
/// serde_json rejects it, which would fall back to defaults and overwrite the user's settings on next save.
fn parse_settings(bytes: &[u8], path: &Path) -> Option<Settings> {
    parse_noting(bytes, path).map(|(settings, _)| settings)
}

/// Parses the settings file: the settings, and the keys of the ones that can't be read (only
/// those are at their defaults). Strips a leading BOM first: Notepad and PowerShell add one for
/// UTF-8 and serde_json rejects it, which would fall back to defaults and overwrite the user's
/// settings on next save.
fn parse_noting(bytes: &[u8], path: &Path) -> Option<(Settings, Vec<String>)> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match decode_noting(bytes) {
        Ok(read) => Some(read),
        Err(err) => {
            // A broken file must not stop startup: keep it for the user and use defaults.
            log::warn!(
                "invalid settings file, using defaults {}: {err}",
                path.display()
            );
            None
        }
    }
}

/// Schema version of the settings file, written in it as `version`. A file without one is version
/// 0: written by 0.11.0 or earlier, or by any version that doesn't know the key and so drops it.
/// Raising it means adding the step to [`MIGRATIONS`].
const SETTINGS_VERSION: u32 = 17;

/// The migrations, in order: `MIGRATIONS[n]` brings a version-n file to version n + 1. Each gets
/// the file's bytes (without a BOM) for keys that are no longer fields.
const MIGRATIONS: [fn(&mut Settings, &[u8]); SETTINGS_VERSION as usize] = [
    Settings::migrate_to_1,
    Settings::migrate_to_2,
    Settings::migrate_to_3,
    Settings::migrate_to_4,
    Settings::migrate_to_5,
    Settings::migrate_to_6,
    Settings::migrate_to_7,
    Settings::migrate_to_8,
    Settings::migrate_to_9,
    Settings::migrate_to_10,
    Settings::migrate_to_11,
    Settings::migrate_to_12,
    Settings::migrate_to_13,
    Settings::migrate_to_14,
    Settings::migrate_to_15,
    Settings::migrate_to_16,
    Settings::migrate_to_17,
];

/// Reads a settings file's contents (without a BOM): the fields, leniently, then the migrations
/// from the file's version up to this one. Shared by the settings file and imported backups.
fn decode(bytes: &[u8]) -> serde_json::Result<Settings> {
    decode_noting(bytes).map(|(settings, _)| settings)
}

/// [`decode`], and the keys of the settings that can't be read.
fn decode_noting(bytes: &[u8]) -> serde_json::Result<(Settings, Vec<String>)> {
    if bytes.len() > SETTINGS_BYTES_MAX {
        return Err(<serde_json::Error as serde::de::Error>::custom(format!(
            "settings file is {} bytes, over the {SETTINGS_BYTES_MAX} this version reads",
            bytes.len()
        )));
    }
    let (mut settings, unread) = read::from_slice(bytes)?;
    // Not a migration: every version writes Acrylic this way, for 0.10's sake.
    settings.read_backdrop(bytes);
    settings.keep_folders_opening(bytes);
    let from = usize::try_from(settings.version).unwrap_or(usize::MAX);
    for migrate in MIGRATIONS.iter().skip(from) {
        migrate(&mut settings, bytes);
    }
    // A file from a later version (a higher number) loads as this version understands it and
    // keeps its number when saved here, so that version doesn't run its migrations again on
    // settings it already migrated (its own are kept in `other`). The fields this version knows
    // are written as it understands them: a later version's migration must not change what an
    // existing key means, only move it to a new key.
    settings.version = settings.version.max(SETTINGS_VERSION);
    // Bound first, so the merge below never works on more than the caps allow
    // (a corrupt file's thousands of old favorites made it quadratic), and
    // again after, for what the merge itself added.
    settings.cap_collections();
    // Whatever the file's version, the old favorites keys merge into the one tree:
    // a downgrade may have edited them alone, and saving mirrors the tree back over
    // them, which would otherwise drop a favorite only they held.
    settings.unify_favorites();
    settings.cap_collections();
    Ok((settings, unread))
}

impl Settings {
    /// Bounds every collection a settings file can carry, after the migrations (which can
    /// add to them): the bookmark tree, and the plain lists and maps. What is past a bound
    /// is dropped with a log line; the bounds sit far above what the UI accumulates, so a
    /// file this version wrote is untouched. Restored tabs, panes and recent folders are
    /// bounded with the session (`session_state.rs`).
    #[expect(
        clippy::too_many_lines,
        reason = "one bound per collection the file can carry, in one place"
    )]
    fn cap_collections(&mut self) {
        fn cap<T>(list: &mut Vec<T>, max: usize, what: &str) {
            if list.len() > max {
                log::warn!(
                    "settings: {what} has {} entries, keeping the first {max}",
                    list.len()
                );
                list.truncate(max);
            }
        }
        fn cap_map<K: Ord, V>(map: &mut std::collections::BTreeMap<K, V>, max: usize, what: &str) {
            if map.len() > max {
                log::warn!("settings: {what} has {} entries, keeping {max}", map.len());
                while map.len() > max {
                    map.pop_last();
                }
            }
        }
        if let Some(tree) = &mut self.bookmarks
            && crate::bookmarks::cap_tree(tree)
        {
            log::warn!(
                "settings: bookmarks past {} nodes or {} levels were dropped",
                crate::bookmarks::BOOKMARKS_MAX,
                crate::bookmarks::BOOKMARK_DEPTH_MAX
            );
        }
        cap(&mut self.pinned, LIST_MAX, "pinned folders");
        if let Some(favorites) = &mut self.favorites {
            cap(favorites, LIST_MAX, "favorite tiles");
        }
        if let Some(seen) = &mut self.quick_access_seen {
            cap(seen, LIST_MAX, "quick access folders");
        }
        cap(
            &mut self.search_network,
            LIST_MAX,
            "search network locations",
        );
        cap(
            &mut self.search_network_excluded,
            LIST_MAX,
            "excluded search locations",
        );
        cap(
            &mut self.search_skipped_drives,
            LIST_MAX,
            "skipped search drives",
        );
        cap(
            &mut self.search_excluded,
            LIST_MAX,
            "excluded search folders",
        );
        cap(
            &mut self.search_defaults_added_back,
            LIST_MAX,
            "default exclusions added back",
        );
        cap(
            &mut self.net_places_removed,
            LIST_MAX,
            "removed network places",
        );
        cap(&mut self.remote_places, LIST_MAX, "remote places");
        cap(&mut self.insecure_http, LIST_MAX, "insecure http origins");
        cap_map(&mut self.place_names, MAP_MAX, "place names");
        cap_map(&mut self.favorite_names, MAP_MAX, "favorite names");
        cap(&mut self.collapsed_sections, 16, "collapsed sections");
        cap(&mut self.hidden_sections, 16, "hidden sections");
        cap(&mut self.sidebar_order, 512, "sidebar order");
        cap(&mut self.pane_bar_order, 512, "pane bar order");
        cap(&mut self.pane_bar_hidden, 512, "hidden pane bar buttons");
        cap(&mut self.title_menu, 512, "title menu");
        cap(&mut self.nav_hidden, 512, "hidden navigation buttons");
        cap(&mut self.nav_sidebar_top, 512, "sidebar navigation buttons");
        cap(&mut self.nav_pane_bar, 512, "pane bar navigation buttons");
        cap(&mut self.column_order, 512, "column order");
        cap(&mut self.menu_hidden, 512, "hidden menu entries");
        cap(&mut self.menu_order, 512, "menu order");
        cap(&mut self.menu_pinned, 512, "pinned menu entries");
        cap_map(&mut self.menu_pin_owners, MAP_MAX, "menu pin owners");
        cap_map(&mut self.menu_pin_types, MAP_MAX, "menu pin types");
        cap_map(&mut self.menu_pin_seen, MAP_MAX, "menu pin sightings");
        for kinds in self
            .menu_pin_types
            .values_mut()
            .chain(self.menu_pin_seen.values_mut())
        {
            cap(kinds, 64, "menu pin item kinds");
        }
        cap_map(&mut self.more_options_rows, MAP_MAX, "more options rows");
        cap_map(&mut self.mft_list, MAP_MAX, "drive table times");
        cap_map(&mut self.shortcuts, MAP_MAX, "shortcuts");
        for keys in self.shortcuts.values_mut() {
            cap(keys, 16, "keys of a shortcut");
        }
        cap(&mut self.recent_commands, 100, "recent commands");
        cap(&mut self.open_with_extra, 100, "open-with programs");
        if self.other.len() > 512 {
            log::warn!(
                "settings: {} keys this version doesn't know, keeping 512",
                self.other.len()
            );
            let excess: Vec<String> = self.other.keys().skip(512).cloned().collect();
            for key in excess {
                self.other.remove(&key);
            }
        }
    }
}

fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // The old favorites keys mirror the tree's root links, whatever edited it.
    let mut settings = settings.clone();
    settings.sync_legacy_mirror();
    let mut value = serde_json::to_value(&settings).map_err(std::io::Error::other)?;
    downgrade_material(&mut value);
    let json = serde_json::to_vec_pretty(&value).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    arke_core::fs::replace_file(path, &tmp, json)
}

/// Whether the settings object has `key`. A file that isn't an object hasn't.
fn json_has_key(bytes: &[u8], key: &str) -> bool {
    serde_json::from_slice::<serde_json::Value>(bytes)
        .ok()
        .and_then(|value| value.as_object().map(|map| map.contains_key(key)))
        .unwrap_or(false)
}

/// "Open folders from other apps in a tab" before 0.7 (see [`Settings::migrate_single_window`]).
const OLD_TAB_SWITCH: &str = "open_external_in_tab";
/// This PC collapsed, before 0.8 (see [`Settings::migrate_this_pc_collapsed`]).
const OLD_THIS_PC_COLLAPSED: &str = "this_pc_collapsed";

/// Keys a map of custom names saved by settings version 1 or earlier again, in the form
/// [`crate::place_names::key`] saves (see [`Settings::migrate_to_2`]).
fn rekey_paths<V>(names: &mut std::collections::BTreeMap<String, V>) {
    // New keys whose entry came from an old key without `\\?\`.
    let mut plain = std::collections::HashSet::new();
    for (old, value) in std::mem::take(names) {
        // An old drive root `z:` stays `z:`, which is also the saved form.
        let new = crate::place_names::key(Path::new(&old));
        let is_plain = !old.starts_with(r"\\?\");
        if names.contains_key(&new) && (!is_plain || plain.contains(&new)) {
            continue;
        }
        if is_plain {
            plain.insert(new.clone());
        }
        names.insert(new, value);
    }
}

/// `D:\` for a drive written bare (`D:`, any letter case), which older versions took as the
/// drive's root. Windows only: elsewhere `D:` is a name like any other.
fn bare_drive_root(text: &str) -> Option<PathBuf> {
    let bytes = text.as_bytes();
    (cfg!(windows) && bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
        .then(|| PathBuf::from(format!(r"{text}\")))
}

impl Settings {
    /// Version 0 to 1: the conversions every file got when files had no version (0.11.0 and
    /// earlier), unchanged, so such a file loads as before.
    fn migrate_to_1(&mut self, bytes: &[u8]) {
        // The one window's tabs of before 0.7 become the last session, and the WSL paths older
        // versions remembered as network shares are left out, where the session is read now
        // (`session_state.rs`).
        self.migrate_single_window(bytes);
        self.migrate_this_pc_collapsed(bytes);
        self.migrate_pin_owners(bytes);
        // The TeraCopy and QuickLook switches of 0.9, which ran only on Windows.
        #[cfg(windows)]
        crate::legacy_tools::migrate(self, bytes);
    }

    /// Version 1 to 2: paths compare by one rule, [`arke_core::path::key`], where each feature
    /// had its own. The custom names are keyed again in the form they are now saved under
    /// ([`crate::place_names::key`]): the old key kept a `\\?\` prefix, and a hand-edited file
    /// may hold `/` or capitals. A drive root stays `z:`, the form older versions read, so a
    /// downgrade still finds the name. Two old keys of one place keep the entry of the one
    /// without `\\?\` (what a lookup found before), else the first.
    ///
    /// Lists of folders keep their paths as written, except a drive written bare (`D:`): the old
    /// rules took it as the drive's root, the new one as the current folder on the drive, so it
    /// becomes `D:\`.
    fn migrate_to_2(&mut self, _bytes: &[u8]) {
        rekey_paths(&mut self.place_names);
        rekey_paths(&mut self.favorite_names);
        let lists = [
            &mut self.pinned,
            &mut self.search_skipped_drives,
            &mut self.search_excluded,
        ]
        .into_iter()
        .chain(self.favorites.as_mut())
        .chain(self.quick_access_seen.as_mut());
        for path in lists.flatten() {
            if let Some(root) = path.to_str().and_then(bare_drive_root) {
                *path = root;
            }
        }
    }

    /// Version 2 to 3: `start_location: "home"` was the default, so a file that still says it
    /// never chose it. It becomes last tabs once. Choosing home afterwards writes this version,
    /// and that choice is kept.
    fn migrate_to_3(&mut self, _bytes: &[u8]) {
        if self.start_location == StartLocation::Home {
            self.start_location = StartLocation::LastSession;
        }
    }

    /// Version 3 to 4: an explicit favorites list (and the pinned folders under it) becomes the
    /// bookmarks bar. A file with no favorites list stays unset, and the first folder view copies
    /// the default tiles once (`bookmarks::ensure`). Running again leaves an existing tree alone.
    /// The old keys stay, so Home and a downgrade still see them.
    fn migrate_to_4(&mut self, _bytes: &[u8]) {
        if self.bookmarks.is_some() {
            return;
        }
        let Some(tiles) = self.favorites.clone() else {
            return;
        };
        self.bookmarks = Some(crate::bookmarks::from_legacy(
            &tiles,
            &self.pinned,
            &self.favorite_names,
        ));
    }

    /// Version 4 to 5: the title bar menu takes over the buttons that used to be arranged on the
    /// pane bar. A file that already has `title_menu` is only normalized (locked buttons put
    /// back). A file that never arranged the pane bar keeps the built-in row. Otherwise the pane
    /// bar's order and hidden set are copied once. The old keys stay on disk. Running again
    /// writes the same list.
    fn migrate_to_5(&mut self, bytes: &[u8]) {
        if json_has_key(bytes, "title_menu") {
            self.title_menu = crate::title_menu_layout::canonical(&self.title_menu);
            return;
        }
        if self.pane_bar_order.is_empty() && self.pane_bar_hidden.is_empty() {
            return;
        }
        let scratch = Self {
            pane_bar_order: self.pane_bar_order.clone(),
            pane_bar_hidden: self.pane_bar_hidden.clone(),
            ..Self::default()
        };
        let keys = |region| -> Vec<String> {
            crate::layout::order(region, &scratch)
                .into_iter()
                .map(|item| item.key().to_owned())
                .collect()
        };
        self.title_menu = crate::title_menu_layout::migrate_pane_bar(
            &keys(crate::layout::Region::PaneActions),
            &keys(crate::layout::Region::PaneTools),
            &self.pane_bar_hidden,
        );
    }

    /// Version 5 to 6: the Type column starts hidden, and file name extensions start shown, once.
    /// Settings files store every field explicitly, so without this step an existing file would
    /// keep the old defaults forever. The values are set once; a file already at version 6 keeps
    /// whatever the user chose.
    fn migrate_to_6(&mut self, _bytes: &[u8]) {
        self.show_type = false;
        self.show_extensions = true;
    }

    /// Version 6 to 7: the layout editor's pen starts hidden, once. Settings files store every
    /// field explicitly, so without this step an existing file would keep showing it. The key is
    /// added once; a file already at version 7 keeps whatever the user chose.
    fn migrate_to_7(&mut self, _bytes: &[u8]) {
        let pen = crate::layout::Item::EditLayout.key();
        if !self.nav_hidden.iter().any(|key| key == pen) {
            self.nav_hidden.push(pen.to_owned());
        }
    }

    /// Version 7 to 8: modified dates show `yyyy/MM/dd HH:mm`, once. Files store every field, so
    /// without this step an existing file would keep the old short default. A file already at
    /// version 8 keeps whatever the user chose.
    fn migrate_to_8(&mut self, _bytes: &[u8]) {
        self.full_dates = true;
    }

    /// Version 8 to 9: a new tab opens Home (favorites, drives, recent files) instead of the
    /// "Go to folder" box, once. The box stays a choice in Settings, and a file already at
    /// version 9 keeps whatever the user chose there.
    fn migrate_to_9(&mut self, _bytes: &[u8]) {
        if self.new_tab == NewTabAction::GoToFolder {
            self.new_tab = NewTabAction::Home;
        }
    }

    /// Version 9 to 10: the favorites are one tree. The old home/sidebar favorites
    /// (`favorites` and `pinned`) merge into `bookmarks`: one already in a group the
    /// user made stays there, one only in the auto-made "Previous favorites" group
    /// comes back to the root, and the rest are appended at the root, in their old
    /// order and with their names, without duplicates. Wherever a favorite is added
    /// from now on — a tab, a folder, Home — it lands in this tree. The old keys
    /// stay as a mirror of the root links for a downgrade, and a file that never
    /// made the list its own keeps deriving the known folders.
    fn migrate_to_10(&mut self, _bytes: &[u8]) {
        self.unify_favorites();
    }

    /// Version 10 to 11: Quick Access pins are no longer copied into the favorites.
    /// Before, a folder newly pinned in Windows was added at the favorites root, and
    /// the version 10 unification merged the old keys the same way, so the root can
    /// hold copies of the fixed Quick access group (Desktop, Downloads, Documents,
    /// a profile or repos folder, ...) that the user never favorited, shown twice:
    /// once as favorites, once in the group. Those root folder links — the ones
    /// `quick_access_seen` names — come out, once. Groups and what is in them, file
    /// links, launchers and root links Windows does not have pinned stay, and the
    /// old keys are mirrored again so a downgrade does not keep the copies either.
    /// Adding the same folder at the root afterwards is the user's own favorite and
    /// stays: this runs once, and `unify_favorites` only refuses to merge a copy
    /// the tree does not already hold.
    fn migrate_to_11(&mut self, _bytes: &[u8]) {
        let seen = self.quick_access_seen.clone().unwrap_or_default();
        if seen.is_empty() {
            return;
        }
        let copied = |path: &Path| {
            seen.iter()
                .any(|pinned| arke_core::path::same(pinned, path))
        };
        if let Some(tree) = self.bookmarks.as_mut() {
            tree.retain(|node| {
                !crate::bookmarks::is_loose_folder(node) || !copied(&node.path_buf())
            });
            self.sync_legacy_mirror();
        } else {
            // No tree yet (a file the unification never reached): the copies can
            // only sit in the old keys, so take them out of those directly. The
            // mirror would clear the keys altogether, unseen favorites with them.
            if let Some(tiles) = self.favorites.as_mut() {
                tiles.retain(|path| !copied(path));
            }
            self.pinned.retain(|path| !copied(path));
        }
    }

    /// Version 11 to 12: the bundled Pretendard JP is the default font, so a stored
    /// font naming it — "Pretendard JP" from a system install, or the bundled
    /// family's own name — becomes the default (empty). The plain name resolved to
    /// nothing on a machine without the font file, and the UI fell back to the
    /// system font instead of the bundled one.
    fn migrate_to_12(&mut self, _bytes: &[u8]) {
        if crate::theme::is_bundled_font(&self.font) {
            self.font.clear();
        }
    }

    /// Version 12 to 13: Settings › Open files chose per extension (`open_choices`, a
    /// map by extension); it chooses by kind now — PDF, Markdown, images — one setting
    /// each (`open_pdf` and its siblings). The old map is read from the raw file, each
    /// kind taking the choice most of its extensions held (`open_choices::migrated`).
    fn migrate_to_13(&mut self, bytes: &[u8]) {
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(bytes) else {
            return;
        };
        let Some(old) = map.get("open_choices") else {
            return;
        };
        let Ok(per_extension) = serde_json::from_value::<
            std::collections::BTreeMap<String, crate::open_choices::OpenChoice>,
        >(old.clone()) else {
            return;
        };
        (self.open_pdf, self.open_markdown, self.open_image) =
            crate::open_choices::migrated(&per_extension);
    }

    /// Version 13 to 14: the standard text weight is 450, once. Settings
    /// files store every field explicitly, so a file written while 400 was
    /// the standard would keep it forever without this step — the choice
    /// only existed for one release candidate, and "Slightly thinner" stays
    /// a choice in Settings for anyone who wants 400 back. A file already
    /// at version 14 keeps whatever the user chose, and 500 is untouched.
    fn migrate_to_14(&mut self, _bytes: &[u8]) {
        if self.text_weight == TextWeight::Thinner {
            self.text_weight = TextWeight::Standard;
        }
    }

    /// Version 14 to 15: new windows open the last session's tabs, once, whatever the
    /// file said. The default was already the last session, but the welcome page's
    /// Explorer and Finder presets set the Home page, so an existing file can say
    /// `home_page` without the user ever choosing where Tetra starts — and then the
    /// previous tabs are gone for good at the next quit. Every existing file is reset
    /// to the last session this once; a file already at version 15 keeps whatever
    /// the user chose in Settings afterwards.
    fn migrate_to_15(&mut self, _bytes: &[u8]) {
        self.start_location = StartLocation::LastSession;
    }

    /// Version 15 to 16: Settings › Open files gains Office documents (`open_office`).
    /// A version-15 file has no such key, so the default stands — the Windows default
    /// app, as Office files opened before; a key found in an older file (written by
    /// hand) is not a choice the user made in Settings and is reset the same way.
    fn migrate_to_16(&mut self, _bytes: &[u8]) {
        self.open_office = crate::open_choices::OpenChoice::Windows;
    }

    /// Version 16 to 17: network drives and recently opened shares are no longer added
    /// to global search automatically, once, whatever the file said. It was on by
    /// default, and settings files store every field explicitly, so an existing file
    /// would keep walking a shared file server — from every PC that uses it — without
    /// the user ever choosing that. Locations added by hand stay; a file already at
    /// version 17 keeps whatever the user chose in Settings afterwards.
    fn migrate_to_17(&mut self, _bytes: &[u8]) {
        self.search_network_auto = false;
    }

    /// What a double-click opens `path` with (`open_choices.rs`); the Windows default
    /// app for a kind Tetra has no viewer for.
    pub(crate) fn open_choice_for(&self, path: &Path) -> &crate::open_choices::OpenChoice {
        use crate::open_choices::OpenKind;
        match OpenKind::of_path(path) {
            Some(OpenKind::Pdf) => &self.open_pdf,
            Some(OpenKind::Markdown) => &self.open_markdown,
            Some(OpenKind::Image) => &self.open_image,
            Some(OpenKind::Office) => &self.open_office,
            None => &crate::open_choices::OpenChoice::Windows,
        }
    }

    /// Sets what a double-click opens `kind` with.
    pub(crate) fn set_open_choice(
        &mut self,
        kind: crate::open_choices::OpenKind,
        choice: crate::open_choices::OpenChoice,
    ) {
        use crate::open_choices::OpenKind;
        match kind {
            OpenKind::Pdf => self.open_pdf = choice,
            OpenKind::Markdown => self.open_markdown = choice,
            OpenKind::Image => self.open_image = choice,
            OpenKind::Office => self.open_office = choice,
        }
    }

    /// "Open folders from other apps in a tab" (`open_external_in_tab`, before 0.7) became single
    /// window mode: a file that has only the old switch keeps its choice. The old key is read here
    /// rather than as an alias, which would fail the whole file (and so fall back to the defaults)
    /// when both keys are in it.
    fn migrate_single_window(&mut self, bytes: &[u8]) {
        const OLD: &str = OLD_TAB_SWITCH;
        if !bytes.windows(OLD.len()).any(|w| w == OLD.as_bytes()) {
            return;
        }
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(bytes) else {
            return;
        };
        if !map.contains_key("single_window")
            && let Some(old) = map.get(OLD).and_then(serde_json::Value::as_bool)
        {
            self.single_window = old;
        }
    }

    /// `backdrop: "acrylic"` wins over `material` (written as `mica` for 0.10's sake). Read for
    /// every version's file, not as a migration: it is how Acrylic is stored.
    fn read_backdrop(&mut self, bytes: &[u8]) {
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice::<serde_json::Value>(bytes)
        else {
            return;
        };
        if map.get(BACKDROP_KEY).and_then(serde_json::Value::as_str) == Some(BACKDROP_ACRYLIC) {
            self.material = Material::Acrylic;
        }
    }

    /// Before 0.14.2 folders opened in Tetra with "Keep running" off too, when a file had the two
    /// that way; since then they need it. Such a file has it on, so they still open after the
    /// update (#2542). Told by the file rather than by its version, which 0.14.2 didn't raise: in
    /// one of its own the two are as the user left them.
    fn keep_folders_opening(&mut self, bytes: &[u8]) {
        if self.open_folders_in_arke
            && !self.keep_running
            && crate::session_state::in_old_settings(bytes)
        {
            self.keep_running = true;
        }
    }

    /// Before 0.8 only This PC could collapse (`this_pc_collapsed`): a file that has only the old
    /// switch keeps This PC collapsed. Read here like [`Self::migrate_single_window`]; the key is
    /// dropped on the next save.
    fn migrate_this_pc_collapsed(&mut self, bytes: &[u8]) {
        const OLD: &str = OLD_THIS_PC_COLLAPSED;
        if !bytes.windows(OLD.len()).any(|w| w == OLD.as_bytes()) {
            return;
        }
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(bytes) else {
            return;
        };
        if !map.contains_key("collapsed_sections")
            && map.get(OLD).and_then(serde_json::Value::as_bool) == Some(true)
            && !self.is_collapsed(SidebarSection::ThisPc)
        {
            self.collapsed_sections.push(SidebarSection::ThisPc);
        }
    }

    /// Before 0.8.0-rc.2 a pinned command in a cascading menu made in the registry was learned to
    /// have no source of its own (`-`, left to the whole Windows menu) and waited for it on every
    /// menu (#278). A file written before then (no `menu_pin_seen` yet) learns those again: an
    /// empty owner is learned anew at the next menu.
    fn migrate_pin_owners(&mut self, bytes: &[u8]) {
        const SINCE: &str = "menu_pin_seen";
        if bytes.windows(SINCE.len()).any(|w| w == SINCE.as_bytes()) {
            return;
        }
        for owner in self.menu_pin_owners.values_mut() {
            if owner == "-" {
                owner.clear();
            }
        }
    }

    /// Whether a sidebar section is collapsed to its heading.
    pub(crate) fn is_collapsed(&self, section: SidebarSection) -> bool {
        self.collapsed_sections.contains(&section)
    }

    /// Collapses a sidebar section, or expands it again.
    pub(crate) fn toggle_collapsed(&mut self, section: SidebarSection) {
        if let Some(ix) = self.collapsed_sections.iter().position(|s| *s == section) {
            self.collapsed_sections.remove(ix);
        } else {
            self.collapsed_sections.push(section);
        }
    }

    /// Whether a sidebar section is hidden (#323). The Recycle Bin is shown while it is pinned
    /// (`recycle_pinned`, which Settings and its page's pin button set too).
    pub(crate) fn is_hidden(&self, section: SidebarSection) -> bool {
        if section == SidebarSection::RecycleBin {
            return !self.recycle_pinned;
        }
        self.hidden_sections.contains(&section)
    }

    /// Whether folders other programs open go to Tetra now: the choice, while Tetra stays in the
    /// background to answer them (#2233). With "Keep running" off the choice is kept as the user
    /// made it, and the registration, the watcher and the hook stand down until it is back on.
    /// Every part that acts on the choice asks here, none reads the two switches on its own.
    pub(crate) fn folders_open_in_arke(&self) -> bool {
        self.open_folders_in_arke && self.keep_running
    }

    /// Turns [`Self::folders_open_in_arke`] on or off, as every switch for it does. On keeps Tetra
    /// in the background as well, which it needs (#2542); off leaves that as it is.
    pub(crate) const fn open_folders(&mut self, on: bool) {
        self.open_folders_in_arke = on;
        self.keep_running |= on;
    }

    /// Whether Win+E and the File Explorer icon go to Tetra now: [`Self::folders_open_in_arke`] and
    /// the choice of this one.
    pub(crate) fn win_e_opens_arke_now(&self) -> bool {
        self.folders_open_in_arke() && self.win_e_opens_arke
    }

    /// Whether the place at `path` (a drive, a folder of This PC) was taken off the sidebar.
    pub(crate) fn is_place_hidden(&self, path: &Path) -> bool {
        self.hidden_places
            .iter()
            .any(|p| arke_core::path::same(p, path))
    }

    /// Takes the place at `path` off the sidebar, or puts it back.
    pub(crate) fn set_place_hidden(&mut self, path: &Path, hidden: bool) {
        self.hidden_places
            .retain(|p| !arke_core::path::same(p, path));
        if hidden {
            self.hidden_places.push(path.to_path_buf());
        }
    }

    /// Hides a sidebar section, or shows it again.
    pub(crate) fn set_hidden(&mut self, section: SidebarSection, hidden: bool) {
        if section == SidebarSection::RecycleBin {
            self.recycle_pinned = !hidden;
            return;
        }
        let at = self.hidden_sections.iter().position(|s| *s == section);
        match (hidden, at) {
            (true, None) => self.hidden_sections.push(section),
            (false, Some(ix)) => {
                self.hidden_sections.remove(ix);
            }
            _ => {}
        }
    }

    /// Whether auto mode adds `path` to global search: it is a network drive in `drives` or a recent
    /// share (`shares`, the session's network list), and not on a WebDAV server (`unc` says where
    /// a mapped drive points). Walking one of those whole gets the connection throttled and
    /// dropped (#1592); the user can still add it by hand. The one place that decides what auto
    /// mode covers.
    pub(crate) fn auto_covers(
        &self,
        path: &Path,
        drives: &[PathBuf],
        shares: &[PathBuf],
        unc: impl Fn(&Path) -> Option<PathBuf>,
    ) -> bool {
        self.search_network_auto
            && (drives.iter().chain(shares).any(|p| p == path))
            && !arke_core::net::is_webdav_location(path, unc)
    }

    /// Network locations global search actually indexes: user-added ones plus, when auto is on, network
    /// drives `drives` and recent shares `shares` (see [`Self::auto_covers`]), minus exclusions.
    pub(crate) fn searched_network(
        &self,
        drives: &[PathBuf],
        shares: &[PathBuf],
        unc: impl Fn(&Path) -> Option<PathBuf>,
    ) -> Vec<PathBuf> {
        let mut out = self.search_network.clone();
        for p in drives.iter().chain(shares) {
            if !out.contains(p) && self.auto_covers(p, drives, shares, &unc) {
                out.push(p.clone());
            }
        }
        out.retain(|p| !self.search_network_excluded.contains(p));
        out
    }

    pub(crate) fn update_channel(&self) -> crate::build_info::Channel {
        if let Some(choice) = self.update_channel_choice {
            return choice;
        }
        if let Some(built) = crate::build_info::built_channel() {
            return built;
        }
        // A stamped pre-release (`0.13.0-beta.10`) follows that tag, so the next
        // beta is offered. A plain dev version stays on stable and ignores betas.
        crate::update::Version::parse(crate::build_info::VERSION)
            .map(|version| version.channel())
            .filter(|channel| *channel != crate::build_info::Channel::Stable)
            .unwrap_or_default()
    }
}

// --- Export and import ---

/// Why exporting or importing a settings backup failed. Display is the reason shown in the
/// Backup card.
#[derive(Debug, thiserror::Error)]
pub(crate) enum BackupError {
    /// Settings could not be serialized.
    #[error("{0}")]
    Serialize(#[source] serde_json::Error),
    /// The file to import does not exist.
    #[error("{}", t!("backup.missing"))]
    Missing {
        /// The file that was asked for.
        path: PathBuf,
    },
    /// The file to import could not be read.
    #[error("{source}")]
    Read {
        /// The file being read.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },
    /// The export could not be written.
    #[error("{source}")]
    Write {
        /// The file being written.
        path: PathBuf,
        /// Underlying error.
        #[source]
        source: std::io::Error,
    },
    /// The file is not JSON.
    #[error("{}", t!("backup.not_json"))]
    NotJson(#[source] serde_json::Error),
    /// The file is JSON but not Tetra settings.
    #[error("{}", t!("backup.not_arke"))]
    NotTetra,
    /// The file looks like Tetra settings but a field does not fit.
    #[error("{}", t!("backup.broken", error = .0))]
    Broken(#[source] serde_json::Error),
}

/// What imported settings would have Tetra run that the user's own don't: only taken over once
/// they were shown it and said so ([`Settings::offered_by`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Programs {
    pub(crate) external_copy: Option<String>,
    /// The external preview program, and what it is sent as the selection moves.
    pub(crate) external_preview: Option<(String, String)>,
    /// Programs for "Open with".
    pub(crate) open_with: Vec<PathBuf>,
}

/// Marker in exported files so import only accepts Tetra settings, not arbitrary JSON.
const EXPORT_MARK: &str = "arke_settings_export";

impl Settings {
    /// Strips per-machine state for export. The tabs, window places and recent folders aren't
    /// settings at all (`session_state.rs`), so neither exported nor imported.
    fn for_export(&self) -> Self {
        let mut out = self.clone();
        out.redirection_guard_by_policy = false;
        out.taskbar_pins_id = None;
        out.sync_legacy_mirror();
        out
    }

    /// Applies imported settings while keeping this machine's own. What would run a program
    /// stays as it is too: the file's are only taken over when the user says so, having seen
    /// them ([`Self::offered_by`], `settings_panel/backup.rs`).
    pub(crate) fn imported(&self, mut from: Self) -> Self {
        let offered = self.offered_by(&from);
        from.open_with_extra.clone_from(&self.open_with_extra);
        from.open_pdf = crate::open_choices::imported(&self.open_pdf, &from.open_pdf);
        from.open_markdown =
            crate::open_choices::imported(&self.open_markdown, &from.open_markdown);
        from.open_image = crate::open_choices::imported(&self.open_image, &from.open_image);
        from.open_office = crate::open_choices::imported(&self.open_office, &from.open_office);
        if offered.external_copy.is_some() {
            from.external_copy.clone_from(&self.external_copy);
        }
        if offered.external_preview.is_some() {
            from.external_preview.clone_from(&self.external_preview);
            from.external_preview_switch
                .clone_from(&self.external_preview_switch);
        }
        from.redirection_guard_by_policy = self.redirection_guard_by_policy;
        from.taskbar_pins_id.clone_from(&self.taskbar_pins_id);
        from
    }

    /// What of `from`, imported settings, runs a program and isn't here.
    pub(crate) fn offered_by(&self, from: &Self) -> Programs {
        let preview = |s: &Self| {
            (
                s.external_preview.clone(),
                s.external_preview_switch.clone(),
            )
        };
        // Without a program nothing is run: turned off as any setting is.
        let some = |line: &str| !line.trim().is_empty();
        Programs {
            external_copy: Some(from.external_copy.clone())
                .filter(|theirs| some(theirs) && *theirs != self.external_copy),
            external_preview: Some(preview(from))
                .filter(|theirs| some(&theirs.0) && *theirs != preview(self)),
            open_with: (from.open_with_extra.iter())
                .filter(|theirs| !self.open_with_extra.contains(theirs))
                .cloned()
                .collect(),
        }
    }

    /// Takes over what an imported file offered, once the user said so.
    pub(crate) fn take_programs(&mut self, offered: Programs) {
        if let Some(line) = offered.external_copy {
            self.external_copy = line;
        }
        if let Some((line, switch)) = offered.external_preview {
            self.external_preview = line;
            self.external_preview_switch = switch;
        }
        for program in offered.open_with {
            if !self.open_with_extra.contains(&program) {
                self.open_with_extra.push(program);
            }
        }
    }

    /// Undoes an import: the settings as they were `before` it, what runs programs too.
    pub(crate) fn before_import(&self, before: Self) -> Self {
        let own = before.clone();
        Self {
            external_copy: own.external_copy,
            external_preview: own.external_preview,
            external_preview_switch: own.external_preview_switch,
            open_with_extra: own.open_with_extra,
            open_pdf: own.open_pdf,
            open_markdown: own.open_markdown,
            open_image: own.open_image,
            ..self.imported(before)
        }
    }
}

/// Serializes settings for export (pure).
pub(crate) fn export_json(settings: &Settings) -> Result<Vec<u8>, BackupError> {
    let mut value = serde_json::to_value(settings.for_export()).map_err(BackupError::Serialize)?;
    if let Some(object) = value.as_object_mut() {
        object.insert(EXPORT_MARK.into(), serde_json::Value::from(1));
    }
    downgrade_material(&mut value);
    serde_json::to_vec_pretty(&value).map_err(BackupError::Serialize)
}

/// Parses an exported file (pure). Also accepts Tetra's own `settings.json` (marker present, or settings-only fields).
pub(crate) fn parse_export(bytes: &[u8]) -> Result<Settings, BackupError> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(BackupError::NotJson)?;
    let arke = value.get(EXPORT_MARK).is_some()
        || (value.get("tab_layout").is_some() && value.get("density").is_some());
    if !value.is_object() || !arke {
        return Err(BackupError::NotTetra);
    }
    decode(bytes).map_err(BackupError::Broken)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.10's enum: three variants, same rename rule. It must read what this version saves.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Material010 {
        Mica,
        MicaAlt,
        Solid,
    }

    /// The part of 0.10's settings that a file it can't read would fail on. Like 0.10's, it
    /// ignores keys it doesn't know, such as `version` and the keys kept unread.
    #[derive(Deserialize)]
    struct Look010 {
        material: Material010,
    }

    /// Global search network locations: user-added plus, when auto is on, network drives and recent shares,
    /// minus exclusions, without duplicates.
    #[test]
    fn searched_network_merges_auto_and_exclusions() {
        let p = PathBuf::from;
        let mut s = Settings {
            search_network: vec![p(r"\\nas\manual")],
            search_network_auto: true,
            search_network_excluded: vec![p(r"\\nas\recent")],
            ..Settings::default()
        };
        let shares = [p(r"\\nas\recent"), p(r"\\nas\manual")];
        assert_eq!(
            s.searched_network(&[p(r"X:\"), p(r"Y:\")], &shares, |_| None),
            [p(r"\\nas\manual"), p(r"X:\"), p(r"Y:\")]
        );
        s.search_network_auto = false;
        assert_eq!(
            s.searched_network(&[p(r"X:\")], &shares, |_| None),
            [p(r"\\nas\manual")]
        );
    }

    /// Network auto-add is off by default, and an existing (version 16) file that
    /// carries the old default is switched off once by the migration, while locations
    /// added by hand stay and a version 17 file keeps the user's own choice.
    #[test]
    fn network_auto_add_defaults_off_and_migrates_existing_files_off() {
        assert!(!Settings::default().search_network_auto);
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(
            br#"{"version": 16, "search_network_auto": true, "search_network": ["\\\\nas\\manual"]}"#,
        );
        assert!(!old.search_network_auto, "the old default is switched off");
        assert_eq!(old.search_network.len(), 1, "hand-added locations stay");
        assert_eq!(old.version, SETTINGS_VERSION);
        let chosen = read(br#"{"version": 17, "search_network_auto": true}"#);
        assert!(
            chosen.search_network_auto,
            "a later choice in Settings stays"
        );
    }

    /// Auto mode leaves WebDAV locations out (mapped drives and recent shares alike), while one the
    /// user added by hand is indexed as before (#1592).
    #[test]
    fn auto_mode_skips_webdav_locations() {
        let p = PathBuf::from;
        let dav_drive = p(r"W:\");
        let unc = |path: &Path| {
            (path == Path::new(r"W:\")).then(|| p(r"\\corp.sharepoint.com@SSL\DavWWWRoot\docs"))
        };
        let s = Settings {
            search_network: vec![p(r"\\h@SSL\DavWWWRoot\mine")],
            search_network_auto: true,
            ..Settings::default()
        };
        let shares = [p(r"\\nas\recent"), p(r"\\h@SSL\DavWWWRoot\recent")];
        let drives = [p(r"X:\"), dav_drive.clone()];
        assert_eq!(
            s.searched_network(&drives, &shares, unc),
            [p(r"\\h@SSL\DavWWWRoot\mine"), p(r"X:\"), p(r"\\nas\recent")]
        );
        assert!(!s.auto_covers(&dav_drive, &drives, &shares, unc));
        assert!(s.auto_covers(Path::new(r"X:\"), &drives, &shares, unc));
        assert!(!s.auto_covers(
            Path::new(r"\\h@SSL\DavWWWRoot\recent"),
            &drives,
            &shares,
            unc
        ));
        // Tetra's FTP and phone (MTP) roots are scheme URLs, never drives or recent shares, so
        // auto mode never picks them up either.
        assert!(!s.auto_covers(Path::new("ftp://nas/docs"), &drives, &shares, unc));
        assert!(!s.auto_covers(Path::new("mtp://phone/Internal"), &drives, &shares, unc));
    }

    /// A UTF-8 BOM from Notepad or PowerShell still loads instead of falling back to defaults,
    /// which would overwrite the settings on the next save.
    #[test]
    fn settings_with_a_byte_order_mark_still_load() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(br#"{"global_search": true, "show_hidden": true}"#);
        let s = parse_settings(&bytes, Path::new("settings.json")).unwrap();
        assert!(s.global_search && s.show_hidden);
    }

    /// #499: "first", as 0.10 saved it, now means "before files" (File Explorer); "always_first" is
    /// the new choice, and each gives its own sort spec.
    #[test]
    fn folder_order_is_read_and_reaches_the_sort_spec() {
        let path = Path::new("settings.json");
        let load = |json: &[u8]| parse_settings(json, path).unwrap();
        let before = load(br#"{"folders": "first"}"#);
        assert_eq!(before.folders, FolderOrder::First);
        let spec = before.default_sort();
        assert!(!spec.mixed && !spec.always_first);
        assert!(
            !SortSpec {
                ascending: false,
                ..spec
            }
            .folders_lead()
        );
        let always = load(br#"{"folders": "always_first"}"#);
        assert_eq!(always.folders, FolderOrder::AlwaysFirst);
        let spec = always.default_sort();
        assert!(!spec.mixed && spec.always_first);
        assert!(
            SortSpec {
                ascending: false,
                ..spec
            }
            .folders_lead()
        );
        let mixed = load(br#"{"folders": "mixed"}"#);
        assert!(mixed.default_sort().mixed);
        assert_eq!(
            load(b"{}").folders,
            FolderOrder::First,
            "File Explorer's by default"
        );
    }

    /// One value that can't be read resets only that setting; the rest of the file is kept
    /// (f4ef3876).
    #[test]
    fn one_bad_value_resets_only_that_setting() {
        // A file of this version: an older one would have `show_extensions` set by its
        // migration to version 6, whatever it says.
        let json = format!(
            r#"{{"version": {SETTINGS_VERSION}, "show_hidden": "yes", "show_extensions": false}}"#
        );
        let (s, unread) = parse_noting(json.as_bytes(), Path::new("settings.json")).unwrap();
        assert_eq!(unread, ["show_hidden"]);
        assert_eq!(s.show_hidden, Settings::default().show_hidden);
        assert!(!s.show_extensions);
    }

    /// Changed shortcuts are written to the file and read back; files from before have none.
    #[test]
    fn changed_shortcuts_survive_a_save() {
        let mut s = Settings::default();
        s.shortcuts
            .insert("go_up".to_owned(), vec!["ctrl-alt-u".to_owned()]);
        s.shortcuts.insert("refresh".to_owned(), Vec::new());
        s.recent_commands = vec!["refresh".to_owned()];
        let bytes = serde_json::to_vec(&s).unwrap();
        let back = parse_settings(&bytes, Path::new("settings.json")).unwrap();
        assert_eq!(back.shortcuts, s.shortcuts);
        assert_eq!(back.recent_commands, s.recent_commands);
        let old = parse_settings(br#"{"show_hidden": true}"#, Path::new("settings.json")).unwrap();
        assert!(old.shortcuts.is_empty() && old.recent_commands.is_empty());
    }

    /// #604: a command cleared in Settings is stored as an empty list of keys and stays cleared
    /// after a save.
    #[test]
    fn a_cleared_shortcut_is_stored_as_an_empty_list() {
        let mut s = Settings::default();
        crate::commands::clear(&mut s.shortcuts, "refresh");
        assert_eq!(s.shortcuts.get("refresh"), Some(&Vec::new()));
        let bytes = serde_json::to_vec(&s).unwrap();
        let back = parse_settings(&bytes, Path::new("settings.json")).unwrap();
        assert_eq!(back.shortcuts, s.shortcuts);
        let refresh = crate::commands::find("refresh").unwrap();
        assert!(crate::commands::keys_of(refresh, &back.shortcuts).is_empty());
        crate::commands::clear(&mut s.shortcuts, "no_such_command");
        assert_eq!(s.shortcuts.len(), 1);
    }

    /// #278: pinned commands learned to have no source of their own before 0.8.0-rc.2 (a file
    /// without `menu_pin_seen`) are learned again; once it is written by this version, they keep it.
    #[test]
    fn ownerless_pins_are_learned_again_once() {
        let path = Path::new("settings.json");
        let old = parse_settings(
            br#"{"menu_pin_owners": {"Tools / 01_one": "-", "Edit": "verb:Edit"}}"#,
            path,
        )
        .unwrap();
        assert_eq!(old.menu_pin_owners["Tools / 01_one"], "", "learned again");
        assert_eq!(old.menu_pin_owners["Edit"], "verb:Edit", "kept");
        let saved = serde_json::to_vec(&old).unwrap();
        let mut back = parse_settings(&saved, path).unwrap();
        back.menu_pin_owners
            .insert("Tools / 01_one".into(), "-".into());
        let again = parse_settings(&serde_json::to_vec(&back).unwrap(), path).unwrap();
        assert_eq!(again.menu_pin_owners["Tools / 01_one"], "-", "only once");
    }

    /// Each kind of history can be turned off on its own, and all are on until then (#977).
    #[test]
    fn each_kind_of_history_has_its_own_switch() {
        let old = parse_settings(b"{}", Path::new("settings.json")).unwrap();
        assert!(old.remember_folders && old.remember_commands && old.home_recent_files);
        assert!(old.search_history);
        let mut s = Settings::default();
        let mut state = crate::session_state::SessionState::default();
        state.remember(Path::new(r"C:\a"), s.remember_folders);
        assert_eq!(state.recent, [PathBuf::from(r"C:\a")]);
        s.remember_folders = false;
        state.remember(Path::new(r"C:\b"), s.remember_folders);
        state.remember_share(
            Path::new(r"\\nas\share\x"),
            s.remember_folders,
            &s.net_places_removed,
        );
        assert_eq!(
            state.recent,
            [PathBuf::from(r"C:\a")],
            "nothing new while off"
        );
        assert!(state.net_places.is_empty());
        let off = parse_settings(
            br#"{"remember_folders": false, "home_recent_files": false}"#,
            Path::new("settings.json"),
        )
        .unwrap();
        assert!(!off.remember_folders && !off.home_recent_files && off.remember_commands);
    }

    /// "Copy path" keeps its quotes unless the setting says otherwise (#408 #391).
    #[test]
    fn copy_path_styles_write_paths_as_named() {
        assert_eq!(CopyPathStyle::Quoted.format(r"C:\a b\c"), r#""C:\a b\c""#);
        assert_eq!(CopyPathStyle::Plain.format(r"C:\a b\c"), r"C:\a b\c");
        assert_eq!(CopyPathStyle::Slash.format(r"C:\a b\c"), "C:/a b/c");
        let old = parse_settings(b"{}", Path::new("settings.json")).unwrap();
        assert_eq!(old.copy_path_style, CopyPathStyle::Quoted);
        let slash = parse_settings(
            br#"{"copy_path_style": "slash"}"#,
            Path::new("settings.json"),
        )
        .unwrap();
        assert_eq!(slash.copy_path_style, CopyPathStyle::Slash);
    }

    /// Settings from before 0.5 get the new near-black dark theme; the gray one is a choice.
    #[test]
    fn dark_shade_defaults_to_black() {
        let old = parse_settings(br#"{"theme": "dark"}"#, Path::new("settings.json")).unwrap();
        assert_eq!(old.dark_shade, DarkShade::Black);
        let gray =
            parse_settings(br#"{"dark_shade": "gray"}"#, Path::new("settings.json")).unwrap();
        assert_eq!(gray.dark_shade, DarkShade::Gray);
    }

    /// The recent folders, the last session and the window places an older version kept in the
    /// settings are no settings any more (`session_state.rs` moves them): not kept as unknown
    /// keys, so a settings file written by this version never has them, and the other settings
    /// of such a file read as before.
    #[test]
    fn the_session_an_older_version_kept_is_no_part_of_the_settings() {
        let old = br#"{
            "show_hidden": true,
            "recent": ["C:\\a"],
            "net_places": ["\\\\nas\\docs"],
            "net_places_removed": ["\\\\nas\\old"],
            "session": {"tabs": [{"panes": ["C:\\a", "C:\\b"]}, {"panes": ["C:\\c"]}], "active": 1},
            "session_windows": [{"tabs": [{"panes": ["C:\\a"]}], "active": 0, "place": null}],
            "window": {"x": 10, "y": 20, "width": 900, "height": 700},
            "properties_window": {"x": 5, "y": 6, "width": 700},
            "future_switch": true
        }"#;
        let s = parse_settings(old, Path::new("settings.json")).unwrap();
        assert!(s.show_hidden);
        assert_eq!(
            s.net_places_removed,
            [PathBuf::from(r"\\nas\old")],
            "the shares removed stay a setting"
        );
        assert_eq!(
            s.other.keys().collect::<Vec<_>>(),
            ["future_switch"],
            "only the later version's key is kept"
        );
        let text = String::from_utf8(serde_json::to_vec(&s).unwrap()).unwrap();
        for key in crate::session_state::OLD_KEYS {
            assert!(!text.contains(&format!("\"{key}\":")), "{key} in {text}");
        }
    }

    /// A start with an older version's settings file: its session goes to the session file, and
    /// the settings file is written again without it, every setting kept.
    #[test]
    fn a_start_moves_the_session_out_of_an_older_settings_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(
            &path,
            br#"{"show_hidden": true, "recent": ["C:\\a", "C:\\b"],
                "session_windows": [{"tabs": [{"panes": ["C:\\a"]}], "active": 0, "place": null}]}"#,
        )
        .unwrap();
        let (settings, first_run, state) = read_files_at_start(&path);
        assert!(!first_run && settings.show_hidden);
        assert!(state.moved_out_of_settings);
        assert_eq!(
            state.state.recent,
            [PathBuf::from(r"C:\a"), PathBuf::from(r"C:\b")]
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("\"recent\"") && !text.contains("session_windows"),
            "{text}"
        );
        assert!(load(&path).unwrap().show_hidden, "the settings stay");
        let session = std::fs::read_to_string(crate::session_state::path_beside(&path)).unwrap();
        assert!(session.contains(r"C:\\b"), "{session}");
        // The next start finds nothing more to move, and the same session.
        let (_, _, again) = read_files_at_start(&path);
        assert!(!again.moved_out_of_settings);
        assert_eq!(again.state, state.state);
    }

    /// "Open folders from other apps in a tab" turned off before 0.7 keeps single window mode off.
    #[test]
    fn the_old_tab_switch_carries_over_to_single_window() {
        let off = parse_settings(
            br#"{"open_external_in_tab": false}"#,
            Path::new("settings.json"),
        )
        .unwrap();
        assert!(!off.single_window);
        let default = parse_settings(b"{}", Path::new("settings.json")).unwrap();
        assert!(default.single_window);
        assert!(
            default.clipboard_hotkey,
            "Alt+Z stays on when the file omits it"
        );
        let off = parse_settings(
            br#"{"clipboard_hotkey": false}"#,
            Path::new("settings.json"),
        )
        .unwrap();
        assert!(!off.clipboard_hotkey);
        assert!(
            default.dialog_jump,
            "dialog jump stays on when the file omits it"
        );
        let jump_off =
            parse_settings(br#"{"dialog_jump": false}"#, Path::new("settings.json")).unwrap();
        assert!(!jump_off.dialog_jump);
        // A file that never chose a start location opens the last session.
        assert_eq!(default.start_location, StartLocation::LastSession);
        // The old key isn't written back.
        let json = serde_json::to_string(&off).unwrap();
        assert!(!json.contains("open_external_in_tab"), "{json}");
    }

    /// The last session is the default start location, and every file from before
    /// version 15 is reset to it once — including one the welcome preset set to the
    /// Home page. A choice written at version 15, whatever it is, is kept.
    #[test]
    fn an_existing_start_becomes_last_tabs_once() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        assert_eq!(
            Settings::default().start_location,
            StartLocation::LastSession,
            "a new install starts on the last tabs"
        );
        for (saved, chosen) in [
            ("home", StartLocation::Home),
            ("home_page", StartLocation::HomePage),
            ("last_folder", StartLocation::LastFolder),
            ("last_session", StartLocation::LastSession),
        ] {
            for version in [0, 2, 3, 14] {
                let old = read(
                    format!(r#"{{"version": {version}, "start_location": "{saved}"}}"#).as_bytes(),
                );
                assert_eq!(
                    old.start_location,
                    StartLocation::LastSession,
                    "version {version} saying {saved} is reset once"
                );
                assert_eq!(old.version, SETTINGS_VERSION);
            }
            let kept =
                read(format!(r#"{{"version": 15, "start_location": "{saved}"}}"#).as_bytes());
            assert_eq!(
                kept.start_location, chosen,
                "a choice at version 15 ({saved}) is kept"
            );
        }
        assert_eq!(
            read(br#"{"start_location": "home_page"}"#).start_location,
            StartLocation::LastSession,
            "a file from before versions is reset too"
        );

        // Choosing another start after the reset sticks across a save and reload.
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings.json");
        let mut chosen = read(br#"{"version": 14, "start_location": "home_page"}"#);
        assert_eq!(chosen.start_location, StartLocation::LastSession);
        chosen.start_location = StartLocation::HomePage;
        save(&path, &chosen).unwrap();
        let again = load(&path).unwrap();
        assert_eq!(again.start_location, StartLocation::HomePage);
        assert_eq!(again.version, SETTINGS_VERSION);
    }

    /// Office documents join Settings › Open files at version 16: an older file keeps
    /// opening them with the Windows default app (the behavior before), a choice made at
    /// version 16 is kept, and the other kinds' choices are untouched either way.
    #[test]
    fn office_open_choice_defaults_to_windows_and_keeps_a_choice() {
        use crate::open_choices::OpenChoice;
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        assert_eq!(Settings::default().open_office, OpenChoice::Windows);
        for version in [0, 13, 15] {
            let old = read(
                format!(
                    r#"{{"version": {version}, "open_pdf": {{"kind": "tetra"}}, "open_office": {{"kind": "tetra"}}}}"#
                )
                .as_bytes(),
            );
            assert_eq!(
                old.open_office,
                OpenChoice::Windows,
                "version {version} had no Office choice to keep"
            );
            assert_eq!(old.open_pdf, OpenChoice::Tetra, "other kinds stand");
            assert_eq!(old.version, SETTINGS_VERSION);
        }
        let kept = read(br#"{"version": 16, "open_office": {"kind": "tetra"}}"#);
        assert_eq!(kept.open_office, OpenChoice::Tetra);
        assert_eq!(
            kept.open_choice_for(Path::new("a.docx")),
            &OpenChoice::Tetra
        );
        assert_eq!(
            kept.open_choice_for(Path::new("a.dotx")),
            &OpenChoice::Windows,
            "templates have no Tetra viewer"
        );
        // A choice sticks across a save and reload.
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings.json");
        save(&path, &kept).unwrap();
        let again = load(&path).unwrap();
        assert_eq!(again.open_office, OpenChoice::Tetra);
        assert_eq!(again.version, SETTINGS_VERSION);
    }

    /// Version 6 hides Type and shows file name extensions once. A file already at version 6
    /// keeps the user's choices.
    #[test]
    fn the_type_column_and_extensions_defaults_apply_once() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(br#"{"version": 5, "show_type": true, "show_extensions": false}"#);
        assert!(!old.show_type, "an existing file gets the new defaults");
        assert!(old.show_extensions);
        assert_eq!(old.version, SETTINGS_VERSION);

        let current = Settings {
            version: 6,
            show_type: true,
            show_extensions: false,
            ..Settings::default()
        };
        let current = read(&serde_json::to_vec(&current).unwrap());
        assert!(current.show_type && !current.show_extensions, "not again");
    }

    /// Version 7 hides the layout editor's pen once. A file already at version 7 keeps the
    /// user's choice, whether that is hidden or shown.
    #[test]
    fn the_pen_starts_hidden_once() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let pen = crate::layout::Item::EditLayout.key();
        let old = read(br#"{"version": 6, "nav_hidden": []}"#);
        assert_eq!(
            old.nav_hidden,
            [pen],
            "an existing file gets the new default"
        );
        assert_eq!(old.version, SETTINGS_VERSION);
        assert_eq!(
            old.nav_hidden
                .iter()
                .filter(|key| key.as_str() == pen)
                .count(),
            1,
            "once"
        );

        let current = read(br#"{"version": 7, "nav_hidden": []}"#);
        assert!(current.nav_hidden.is_empty(), "a v7 file keeps it shown");

        let other =
            read(br#"{"version": 6, "nav_hidden": ["refresh"], "nav_sidebar_top": ["back"]}"#);
        assert_eq!(other.nav_hidden, ["refresh", pen], "the other keys stay");
        assert_eq!(other.nav_sidebar_top, ["back"]);

        // Saving the migrated file, then reading it back, keeps the pen hidden.
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings.json");
        save(&path, &old).unwrap();
        assert_eq!(load(&path).unwrap().nav_hidden, [pen]);
    }

    /// A version 3 file's old favorites end up as root links of the one tree
    /// (copied into a group at version 4, unified back to the root at version 10),
    /// keeping their order and names, with the old keys mirroring them.
    #[test]
    fn migration_to_4_wraps_old_favorites_in_one_group() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        // The name is stored under the path's key, whose form is the system's own.
        let work_key = crate::place_names::key(Path::new("/work")).replace('\\', "\\\\");
        let old = read(
            format!(
                r#"{{
                    "version": 3,
                    "favorites": ["/home/u/Desktop"],
                    "pinned": ["/work", "/home/u/Desktop"],
                    "favorite_names": {{"{work_key}": "Work"}}
                }}"#
            )
            .as_bytes(),
        );
        let tree = old.bookmarks.as_ref().expect("migrated");
        let paths: Vec<&str> = tree.iter().map(|n| n.path.as_str()).collect();
        assert_eq!(paths, ["/home/u/Desktop", "/work"]);
        assert!(tree.iter().all(|n| !n.is_group()));
        assert_eq!(tree[1].name, "Work");
        assert_eq!(
            old.favorites,
            Some(vec![
                PathBuf::from("/home/u/Desktop"),
                PathBuf::from("/work")
            ]),
            "the old keys mirror the root links"
        );
        assert!(old.pinned.is_empty());
    }

    /// Version 9 to 10: the old home favorites merge into the tree. One already in
    /// a group the user made stays there, the auto-made group gives its links back
    /// to the root, and a file whose known folders were still derived keeps them
    /// derived.
    #[test]
    fn migration_to_10_unifies_the_favorites() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(
            br#"{
                "version": 9,
                "favorites": ["C:\\tile", "C:\\grouped"],
                "pinned": ["C:\\listed"],
                "bookmarks": [
                    {"name": "Work", "children": [{"path": "C:\\grouped"}]},
                    {"name": "Previous favorites", "children": [{"path": "C:\\tile"}]}
                ]
            }"#,
        );
        let tree = old.bookmarks.as_ref().expect("migrated");
        assert_eq!(tree.len(), 3, "Work group, then the root links: {tree:?}");
        assert_eq!(tree[0].children[0].path, r"C:\grouped");
        let root: Vec<&str> = tree[1..].iter().map(|n| n.path.as_str()).collect();
        assert_eq!(root, [r"C:\tile", r"C:\listed"]);

        let derived = read(br#"{"version": 9, "pinned": ["C:\\listed"], "bookmarks": []}"#);
        assert_eq!(derived.favorites, None, "known folders stay derived");
        assert_eq!(derived.loose_favorites(), [PathBuf::from(r"C:\listed")]);
        assert_eq!(derived.pinned, [PathBuf::from(r"C:\listed")]);

        // "Show all as list" with a file favorite, as 0.13 wrote them: no tiles,
        // the folder and the file in `pinned`, the file named in `favorite_files`.
        let listed = read(
            br#"{
                "version": 9,
                "favorites": [],
                "pinned": ["C:\\folder", "C:\\notes.txt"],
                "favorite_files": ["C:\\notes.txt"],
                "bookmarks": []
            }"#,
        );
        assert!(listed.favorites_in_list());
        assert!(listed.tiles(&[]).is_empty());
        assert_eq!(
            listed.list_favorites(&[]),
            [PathBuf::from(r"C:\folder"), PathBuf::from(r"C:\notes.txt")]
        );
        assert!(listed.is_favorite_file(Path::new(r"C:\notes.txt")));
    }

    /// Version 10 to 11: the Quick Access copies at the favorites root come out, once.
    /// A group and what is in it (even a folder Windows has pinned), a file link, a
    /// launcher and a root link Windows does not have pinned stay, and the old keys
    /// mirror what is left. The same folder added at the root afterwards stays.
    #[test]
    fn migration_to_11_removes_the_quick_access_copies() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let mut old = read(
            br#"{
                "version": 10,
                "favorites": ["C:\\Users\\u\\Desktop", "D:\\mine"],
                "pinned": ["C:\\Users\\u\\Downloads", "C:\\notes.txt"],
                "favorite_files": ["C:\\notes.txt"],
                "quick_access_seen": ["C:\\Users\\u\\Desktop", "C:\\Users\\u\\Downloads", "D:\\grouped"],
                "bookmarks": [
                    {"path": "C:\\Users\\u\\Desktop"},
                    {"path": "D:\\mine"},
                    {"name": "Work", "children": [{"path": "D:\\grouped"}]},
                    {"path": "C:\\Users\\u\\Downloads"},
                    {"path": "C:\\notes.txt", "file": true},
                    {"name": "Tool", "path": "C:\\Users\\u\\Desktop", "kind": "command"}
                ]
            }"#,
        );
        assert_eq!(old.version, SETTINGS_VERSION);
        let tree = old.bookmarks.as_ref().expect("kept");
        assert_eq!(tree.len(), 4, "group, mine, file and launcher: {tree:?}");
        assert_eq!(tree[0].path, r"D:\mine");
        assert_eq!(tree[1].name, "Work");
        assert_eq!(tree[1].children[0].path, r"D:\grouped", "in a group, kept");
        assert!(tree[2].is_file());
        assert!(tree[3].launches());
        assert_eq!(old.loose_favorites(), [PathBuf::from(r"D:\mine")]);
        assert_eq!(
            old.favorites,
            Some(vec![PathBuf::from(r"D:\mine")]),
            "the mirror is cleaned with the tree"
        );
        assert_eq!(old.pinned, [PathBuf::from(r"C:\notes.txt")]);

        // The user favorites Desktop themselves now: a version 11 file keeps it,
        // and unifying the mirror does not take it back out.
        old.pin(Path::new(r"C:\Users\u\Desktop"), &[]);
        assert!(old.in_tree(Path::new(r"C:\Users\u\Desktop")));
        old.unify_favorites();
        assert!(old.in_tree(Path::new(r"C:\Users\u\Desktop")));

        // Only copies and a file favorite left: no tiles, and not the list look.
        let bare = read(
            br#"{
                "version": 10,
                "favorites": ["C:\\Users\\u\\Desktop"],
                "pinned": ["C:\\notes.txt"],
                "favorite_files": ["C:\\notes.txt"],
                "quick_access_seen": ["C:\\Users\\u\\Desktop"],
                "bookmarks": [
                    {"path": "C:\\Users\\u\\Desktop"},
                    {"path": "C:\\notes.txt", "file": true}
                ]
            }"#,
        );
        assert!(bare.loose_favorites().is_empty());
        assert_eq!(bare.file_favorites(), [PathBuf::from(r"C:\notes.txt")]);
        assert!(!bare.favorites_in_list(), "the mirror is not the list look");
    }

    /// The old keys cannot copy a Quick Access pin back into the favorites: a
    /// downgrade's mirror (or an old file) naming one the tree does not hold is
    /// merged without it, while one the user holds in a group stays there.
    #[test]
    fn unify_does_not_readd_quick_access_pins() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        // As a downgrade left it: version 11, the tree without Desktop, but the
        // mirror naming it again.
        let downgraded = read(
            br#"{
                "version": 11,
                "favorites": ["C:\\Users\\u\\Desktop", "D:\\mine"],
                "pinned": ["C:\\Users\\u\\Downloads"],
                "quick_access_seen": ["C:\\Users\\u\\Desktop", "C:\\Users\\u\\Downloads"],
                "bookmarks": [{"path": "D:\\mine"}]
            }"#,
        );
        assert_eq!(downgraded.loose_favorites(), [PathBuf::from(r"D:\mine")]);
        assert_eq!(
            downgraded.favorites,
            Some(vec![PathBuf::from(r"D:\mine")]),
            "the mirror is rewritten without the copies"
        );
        assert!(downgraded.pinned.is_empty());

        // Before the unification too: the old list's Quick Access entries do not
        // become root favorites, and one in the user's group is not duplicated.
        let old = read(
            br#"{
                "version": 9,
                "favorites": ["C:\\Users\\u\\Desktop"],
                "pinned": ["D:\\grouped", "D:\\listed"],
                "quick_access_seen": ["C:\\Users\\u\\Desktop", "D:\\grouped"],
                "bookmarks": [
                    {"name": "Work", "children": [{"path": "D:\\grouped"}]}
                ]
            }"#,
        );
        assert_eq!(old.loose_favorites(), [PathBuf::from(r"D:\listed")]);
        let tree = old.bookmarks.as_ref().expect("migrated");
        assert_eq!(
            tree[0].children[0].path, r"D:\grouped",
            "stays in its group"
        );
    }

    /// One window (the default) restores every saved window's tabs into the window used last,
    /// without dropping a tab that shows the same folder. Allowing several windows keeps them.
    #[test]
    fn one_window_merges_a_saved_session() {
        let tab = |path: &str| SessionTab {
            panes: vec![PathBuf::from(path)],
            active_pane: 0,
            ratio: 0.5,
            pinned: false,
            color: None,
            name: None,
            synced: false,
            home: false,
            page: None,
            expanded: Vec::new(),
            searches: Vec::new(),
            heights: Vec::new(),
            colr: Vec::new(),
            rowr: Vec::new(),
            views: Vec::new(),
            other: serde_json::Map::new(),
        };
        let window = |paths: &[&str], active: usize| SessionWindow {
            session: Session {
                tabs: paths.iter().map(|path| tab(path)).collect(),
                active,
                workspace: None,
                other: serde_json::Map::new(),
            },
            place: None,
            taskbar: None,
        };
        let state = crate::session_state::SessionState {
            session_windows: vec![
                window(&[r"C:\a", r"C:\b"], 1),
                window(&[r"C:\a", r"C:\c"], 0),
            ],
            ..crate::session_state::SessionState::default()
        };
        let merged = state.windows_to_restore(true);
        assert_eq!(merged.len(), 1);
        let panes: Vec<_> = merged[0]
            .session
            .tabs
            .iter()
            .map(|t| t.panes[0].as_os_str())
            .collect();
        assert_eq!(
            panes,
            [
                Path::new(r"C:\a").as_os_str(),
                Path::new(r"C:\b").as_os_str(),
                Path::new(r"C:\a").as_os_str(),
                Path::new(r"C:\c").as_os_str(),
            ]
        );
        assert_eq!(
            merged[0].session.active, 1,
            "the last window's tab stays active"
        );
        assert_eq!(state.windows_to_restore(false).len(), 2);
    }

    /// A pane view round-trips, a bad entry is skipped, and an empty one is left out of the file.
    #[test]
    fn a_pane_view_round_trips_and_a_blank_one_is_omitted() {
        let mut tab = SessionTab {
            panes: vec![PathBuf::from(r"C:\a")],
            active_pane: 0,
            ratio: 0.5,
            pinned: false,
            color: None,
            name: None,
            synced: false,
            home: false,
            page: None,
            expanded: Vec::new(),
            searches: Vec::new(),
            heights: Vec::new(),
            colr: Vec::new(),
            rowr: Vec::new(),
            views: vec![PaneView {
                view: Some(ViewMode::Icons),
                sort_by: Some(SortBy::Size),
                descending: true,
                selected: Some("note.txt".to_owned()),
                other: object(serde_json::json!({"later": 1})),
                ..PaneView::default()
            }],
            other: serde_json::Map::new(),
        };
        let json = serde_json::to_string(&tab).unwrap();
        let back: SessionTab = serde_json::from_str(&json).unwrap();
        assert_eq!(back.views[0].view, Some(ViewMode::Icons));
        assert_eq!(back.views[0].sort_by, Some(SortBy::Size));
        assert!(back.views[0].descending);
        assert_eq!(back.views[0].selected.as_deref(), Some("note.txt"));
        assert_eq!(
            back.views[0]
                .other
                .get("later")
                .and_then(serde_json::Value::as_i64),
            Some(1)
        );
        let messy: SessionTab = serde_json::from_str(
            r#"{"panes":["C:\\a"],"views":[{"view":"nope"},{"view":"icons","selected":"a.txt"}]}"#,
        )
        .unwrap();
        assert_eq!(messy.views.len(), 1);
        assert_eq!(messy.views[0].selected.as_deref(), Some("a.txt"));
        tab.views.clear();
        let bare = serde_json::to_string(&tab).unwrap();
        assert!(!bare.contains("views"), "{bare}");
    }

    /// Before 0.8 only This PC collapsed: a file with `this_pc_collapsed: true` keeps it collapsed,
    /// the old key isn't written back, and a section name from a later version is skipped rather
    /// than failing the file.
    #[test]
    fn collapsed_this_pc_carries_over_to_the_sections() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(br#"{"this_pc_collapsed": true, "show_hidden": true}"#);
        assert_eq!(old.collapsed_sections, vec![SidebarSection::ThisPc]);
        assert!(old.show_hidden, "the rest of the file too");
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("this_pc_collapsed"), "{json}");
        assert!(
            json.contains(r#""collapsed_sections":["this_pc"]"#),
            "{json}"
        );

        assert!(
            read(br#"{"this_pc_collapsed": false}"#)
                .collapsed_sections
                .is_empty()
        );
        // The new key wins once it is there.
        let both = read(br#"{"this_pc_collapsed": true, "collapsed_sections": ["network"]}"#);
        assert_eq!(both.collapsed_sections, vec![SidebarSection::Network]);
        // The tabs collapsed for a while during 0.8's development; that's dropped.
        assert!(
            read(br#"{"collapsed_sections": ["tabs"]}"#)
                .collapsed_sections
                .is_empty()
        );
        let later = read(br#"{"collapsed_sections": ["network", "someday", "network"]}"#);
        assert_eq!(later.collapsed_sections, vec![SidebarSection::Network]);

        let mut s = Settings::default();
        s.toggle_collapsed(SidebarSection::Favorites);
        assert!(s.is_collapsed(SidebarSection::Favorites));
        assert!(!s.is_collapsed(SidebarSection::ThisPc));
        s.toggle_collapsed(SidebarSection::Favorites);
        assert!(s.collapsed_sections.is_empty());
    }

    /// The arranged regions (`layout.rs`): a file from before them loads with the built-in
    /// arrangement (the pen hidden, `Settings::default`), one that has them keeps them as
    /// written, and a list of another shape (edited by hand, a later version's) is left out
    /// alone instead of failing the file.
    #[test]
    fn the_arranged_regions_load_from_old_and_odd_files() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(br#"{"show_hidden": true, "hidden_sections": ["network"]}"#);
        assert!(old.show_hidden);
        assert!(old.sidebar_order.is_empty() && old.pane_bar_order.is_empty());
        assert!(old.pane_bar_hidden.is_empty());
        assert_eq!(old.nav_hidden, [crate::layout::Item::EditLayout.key()]);
        assert_eq!(old.hidden_sections, vec![SidebarSection::Network]);

        let arranged = read(
            br#"{"sidebar_order": ["tabs", "home", "someday"],
                "pane_bar_order": ["delete"], "pane_bar_hidden": ["cut"],
                "nav_hidden": ["refresh"]}"#,
        );
        assert_eq!(arranged.sidebar_order, ["tabs", "home", "someday"]);
        assert_eq!(arranged.pane_bar_order, ["delete"]);
        assert_eq!(arranged.pane_bar_hidden, ["cut"]);
        assert_eq!(
            arranged.nav_hidden,
            ["refresh", crate::layout::Item::EditLayout.key()]
        );
        assert!(
            !arranged.title_menu.iter().any(|k| k == "new_file"),
            "the old pane bar had no New file button: {:?}",
            arranged.title_menu
        );
        // Cut was hidden on the pane bar, so it stays off the title bar.
        assert!(
            !arranged.title_menu.iter().any(|k| k == "cut"),
            "{:?}",
            arranged.title_menu
        );
        let json = serde_json::to_string(&arranged).unwrap();
        assert!(json.contains(r#""pane_bar_hidden":["cut"]"#), "{json}");

        let odd = read(
            br#"{"show_hidden": true, "sidebar_order": "tabs", "pane_bar_hidden": ["cut", 3, null]}"#,
        );
        assert!(odd.show_hidden, "the rest of the file loads");
        assert!(odd.sidebar_order.is_empty());
        assert_eq!(odd.pane_bar_hidden, ["cut"]);
        assert_eq!(odd.nav_hidden, [crate::layout::Item::EditLayout.key()]);
    }

    /// Hidden sidebar sections are kept, once each; a name from a later version is skipped.
    #[test]
    fn hidden_sections_are_kept() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        assert!(Settings::default().hidden_sections.is_empty());
        let later =
            read(br#"{"hidden_sections": ["home", "someday", "this_pc", "home", "network"]}"#);
        assert_eq!(
            later.hidden_sections,
            vec![
                SidebarSection::Home,
                SidebarSection::ThisPc,
                SidebarSection::Network
            ]
        );
        let json = serde_json::to_string(&later).unwrap();
        assert!(
            json.contains(r#""hidden_sections":["home","this_pc","network"]"#),
            "{json}"
        );
        // The Shelf (0.11) is kept; the name 0.10 doesn't know is skipped without losing the rest.
        let shelf = read(br#"{"hidden_sections": ["shelf", "someday"]}"#);
        assert_eq!(shelf.hidden_sections, vec![SidebarSection::Shelf]);
        let json = serde_json::to_string(&shelf).unwrap();
        assert!(json.contains(r#""hidden_sections":["shelf"]"#), "{json}");

        let mut s = Settings::default();
        s.set_hidden(SidebarSection::Favorites, true);
        s.set_hidden(SidebarSection::Favorites, true);
        assert_eq!(s.hidden_sections, vec![SidebarSection::Favorites]);
        assert!(s.is_hidden(SidebarSection::Favorites));
        assert!(
            !s.is_collapsed(SidebarSection::Favorites),
            "hidden isn't collapsed"
        );
        s.set_hidden(SidebarSection::Favorites, false);
        assert!(s.hidden_sections.is_empty());
    }

    /// A file with both the old switch and single window mode (an older Tetra ran after 0.7 and
    /// kept the key it knew) is read, not replaced by the defaults; the new key wins.
    #[test]
    fn both_tab_switches_in_one_file_still_read() {
        let both =
            br#"{"single_window": false, "open_external_in_tab": true, "show_hidden": true}"#;
        let s = parse_settings(both, Path::new("settings.json")).expect("read");
        assert!(!s.single_window);
        assert!(s.show_hidden, "the rest of the file too");
        let both = br#"{"open_external_in_tab": false, "single_window": true}"#;
        assert!(
            parse_settings(both, Path::new("settings.json"))
                .unwrap()
                .single_window
        );
    }

    /// Writes finishing out of order: a write of an older change that ends after a newer one
    /// leaves the newer one in the file.
    #[test]
    fn an_older_write_never_replaces_a_newer_one() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let path = dir.join("settings.json");
        let written = parking_lot::Mutex::new(0);
        // A favorite lives in the bookmarks tree; `pinned` alone is only its mirror,
        // which saving rewrites from the tree.
        let with_pin = |p: &str| Settings {
            bookmarks: Some(vec![crate::bookmarks::Bookmark::leaf(p, "", false)]),
            ..Settings::default()
        };
        save_change(&path, &with_pin(r"C:\new"), 2, &written);
        save_change(&path, &with_pin(r"C:\old"), 1, &written);
        assert_eq!(load(&path).unwrap().pinned, [PathBuf::from(r"C:\new")]);
        // The same change again is no newer either.
        save_change(&path, &with_pin(r"C:\again"), 2, &written);
        assert_eq!(load(&path).unwrap().pinned, [PathBuf::from(r"C:\new")]);
        save_change(&path, &with_pin(r"C:\newer"), 3, &written);
        assert_eq!(load(&path).unwrap().pinned, [PathBuf::from(r"C:\newer")]);
        assert_eq!(*written.lock(), 3);
    }

    /// Settings saved before the Recycle Bin moved into the pinned list keep it pinned.
    #[test]
    fn recycle_bin_is_pinned_unless_unpinned() {
        let old = parse_settings(br#"{"pinned": []}"#, Path::new("settings.json")).unwrap();
        assert!(old.recycle_pinned);
        let unpinned =
            parse_settings(br#"{"recycle_pinned": false}"#, Path::new("settings.json")).unwrap();
        assert!(!unpinned.recycle_pinned);
    }

    /// #416: the tree doesn't follow the folder on a new install, and a file that stores the
    /// switch keeps it, either way.
    #[test]
    fn sidebar_follow_is_off_unless_the_file_says_otherwise() {
        assert!(!Settings::default().sidebar_follow);
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        assert!(!read(b"{}").sidebar_follow, "no value stored");
        assert!(read(br#"{"sidebar_follow": true}"#).sidebar_follow);
        assert!(!read(br#"{"sidebar_follow": false}"#).sidebar_follow);
        let on = Settings {
            sidebar_follow: true,
            ..Settings::default()
        };
        let bytes = serde_json::to_vec(&on).unwrap();
        assert!(
            read(&bytes).sidebar_follow,
            "written, so stored from then on"
        );
    }

    #[test]
    fn export_and_import_round_trip() {
        let mine = Settings {
            density: Density::Compact,
            show_hidden: true,
            taskbar_pins_id: Some("mine".into()),
            ..Settings::default()
        };
        let bytes = export_json(&mine).unwrap();
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.contains(EXPORT_MARK));
        // The recent folders and tabs aren't settings: never in an export.
        for key in crate::session_state::OLD_KEYS {
            assert!(!text.contains(&format!("\"{key}\":")), "{key} in {text}");
        }
        let back = parse_export(&bytes).unwrap();
        assert_eq!(back.density, Density::Compact);
        assert!(back.show_hidden);
        assert_eq!(back.taskbar_pins_id, None, "per machine");
        // A backup an older version made has them: they are left out.
        let old = br#"{"tab_layout": "top", "density": "compact", "recent": ["C:\\work"],
            "session_windows": [{"tabs": [{"panes": ["C:\\tab"]}], "active": 0, "place": null}]}"#;
        let old = parse_export(old).unwrap();
        assert!(old.other.is_empty(), "{:?}", old.other);

        let other = Settings {
            taskbar_pins_id: Some("other".into()),
            ..Settings::default()
        };
        let applied = other.imported(back);
        assert_eq!(applied.density, Density::Compact);
        assert_eq!(applied.taskbar_pins_id.as_deref(), Some("other"));

        assert!(matches!(
            parse_export(b"{\"name\": \"package\"}"),
            Err(BackupError::NotTetra)
        ));
        assert!(matches!(
            parse_export(b"not json"),
            Err(BackupError::NotJson(_))
        ));
        assert!(matches!(
            parse_export(b"[1, 2]"),
            Err(BackupError::NotTetra)
        ));
    }

    /// What an imported file would run is named in full before any of it is taken over: not what
    /// is here already, and turning a program off is not offered.
    #[test]
    fn an_import_offers_what_runs_programs() {
        let theirs = Settings {
            external_copy: "copy.exe {sources}".into(),
            external_preview: "look.exe {file}".into(),
            external_preview_switch: "Go|{file}".into(),
            open_with_extra: vec!["a.exe".into(), "b.exe".into()],
            ..Settings::default()
        };
        let mine = Settings {
            external_copy: "copy.exe {sources}".into(),
            open_with_extra: vec!["a.exe".into()],
            ..Settings::default()
        };
        let offered = mine.offered_by(&theirs);
        let expected = Programs {
            external_preview: Some(("look.exe {file}".into(), "Go|{file}".into())),
            open_with: vec!["b.exe".into()],
            ..Programs::default()
        };
        assert_eq!(offered, expected);
        let mut applied = mine.imported(theirs.clone());
        assert_eq!(applied, mine, "nothing of theirs is run");
        applied.take_programs(offered);
        assert_eq!(applied.offered_by(&theirs), Programs::default());
        assert_eq!(applied.before_import(mine.clone()), mine);
        assert_eq!(mine.offered_by(&Settings::default()), Programs::default());
    }

    /// Pinning fills the tiles first, then the list. Unpinning works from either. Entries can move
    /// between the two, but not onto full tiles.
    #[test]
    fn pin_fills_tiles_then_the_list() {
        use crate::shell::{KnownFolder, Place, PlaceKind};
        let places = vec![
            Place {
                label: "User".into(),
                path: PathBuf::from(r"C:\home"),
                kind: PlaceKind::Folder(KnownFolder::Profile),
            },
            Place {
                label: "Desktop".into(),
                path: PathBuf::from(r"C:\home\Desktop"),
                kind: PlaceKind::Folder(KnownFolder::Desktop),
            },
        ];
        let p = |n: usize| PathBuf::from(format!(r"D:\p{n}"));
        let mut s = Settings::default();
        // Default tiles (Desktop) count as pinned; the profile folder is not a tile.
        assert!(s.is_pinned(Path::new(r"C:\home\Desktop"), &places));
        assert!(!s.is_pinned(Path::new(r"C:\home"), &places));

        for n in 1..FAVORITES_MAX {
            s.pin(&p(n), &places);
        }
        assert_eq!(s.tiles(&places).len(), FAVORITES_MAX);
        assert!(s.list_favorites(&places).is_empty());
        // Tiles full: further pins go to the list; pinning twice changes nothing.
        s.pin(&p(100), &places);
        s.pin(&p(100), &places);
        s.pin(&p(1), &places);
        assert_eq!(s.list_favorites(&places), [p(100)]);
        assert_eq!(s.tiles(&places).len(), FAVORITES_MAX);
        assert!(s.is_pinned(&p(100), &places));

        // The list is the tiles' overflow: moving a list entry up swaps the last
        // tile into its place, and moving a tile down puts it at the list's front.
        assert!(s.move_to_tiles(&p(100), &places));
        assert_eq!(s.tiles(&places).last(), Some(&p(100)));
        assert_eq!(s.list_favorites(&places).len(), 1);
        s.move_to_list(&p(3), &places);
        assert_eq!(s.list_favorites(&places), [p(3)]);
        assert!(s.move_to_tiles(&p(3), &places));
        assert_eq!(s.tiles(&places).last(), Some(&p(3)));

        // Unpinning works for tiles, list entries and defaults.
        s.toggle_pin(&p(3), &places);
        s.toggle_pin(&p(100), &places);
        s.unpin(Path::new(r"C:\home\Desktop"), &places);
        assert!(s.pinned.is_empty());
        assert!(!s.is_pinned(&p(100), &places));
        assert!(!s.is_pinned(Path::new(r"C:\home\Desktop"), &places));
        // Three favorites went: p3, p100 and Desktop; the list entry came up.
        assert_eq!(s.tiles(&places).len(), FAVORITES_MAX - 2);
    }

    /// "Show all as list" puts the tiles at the top of the list in their order; a pin then joins
    /// the list instead of making a tile; picked again, the first of the list go back to the
    /// tiles (#924).
    #[test]
    fn favorites_can_all_be_shown_as_a_list() {
        let p = |n: usize| PathBuf::from(format!(r"D:\p{n}"));
        let mut s = Settings {
            favorites: Some(vec![p(1), p(2)]),
            pinned: vec![p(3)],
            ..Settings::default()
        };
        assert!(!s.favorites_in_list());
        s.set_favorites_in_list(true, &[]);
        assert_eq!(s.pinned, [p(1), p(2), p(3)]);
        assert_eq!(s.favorites, Some(Vec::new()));
        assert!(s.favorites_in_list());
        assert!(s.tiles(&[]).is_empty());
        assert_eq!(s.list_favorites(&[]), [p(1), p(2), p(3)]);
        assert_eq!(s.pin(&p(4), &[]), PinPlace::AsList);
        assert_eq!(s.pinned, [p(1), p(2), p(3), p(4)]);
        assert_eq!(s.list_favorites(&[]), [p(1), p(2), p(3), p(4)]);
        // Reordering in the list reorders the one sequence.
        s.place_pin(&p(4), PinSlot::List(0), &[]);
        assert_eq!(s.list_favorites(&[]), [p(4), p(1), p(2), p(3)]);
        s.set_favorites_in_list(false, &[]);
        assert_eq!(s.favorites, Some(vec![p(4), p(1), p(2), p(3)]));
        assert!(s.pinned.is_empty());
        assert!(!s.favorites_in_list());
        assert_eq!(s.tiles(&[]), [p(4), p(1), p(2), p(3)]);
        // The default tiles are tiles, whatever places they come from.
        let s = Settings {
            pinned: vec![p(1)],
            ..Settings::default()
        };
        assert!(!s.favorites_in_list());
    }

    /// A file is a favorite of the list (#348): never a tile, whether moved, dragged or the list
    /// shown as tiles again; unpinned, it is forgotten as a file too.
    #[test]
    fn a_favorite_file_stays_in_the_list() {
        let p = |n: &str| PathBuf::from(format!(r"D:\{n}"));
        let mut s = Settings {
            favorites: Some(vec![p("a")]),
            ..Settings::default()
        };
        s.unify_favorites();
        assert_eq!(s.pin_file(&p("notes.txt")), PinPlace::AsList);
        assert_eq!(s.pin_file(&p("notes.txt")), PinPlace::Already);
        assert_eq!(s.pinned, [p("notes.txt")]);
        assert_eq!(s.list_favorites(&[]), [p("notes.txt")]);
        assert!(s.is_favorite_file(&p("notes.txt")));
        assert!(!s.move_to_tiles(&p("notes.txt"), &[]));
        s.place_pin(&p("notes.txt"), PinSlot::Tile(0), &[]);
        assert_eq!(
            s.insert_pin(&p("notes.txt"), PinSlot::Tile(0), &[]),
            PinSlot::List(0)
        );
        assert_eq!(s.favorites, Some(vec![p("a")]));
        s.set_favorites_in_list(true, &[]);
        s.set_favorites_in_list(false, &[]);
        assert_eq!(s.favorites, Some(vec![p("a")]));
        assert_eq!(s.pinned, [p("notes.txt")]);
        let removed = s.take_favorite(&p("notes.txt"), &[]).unwrap();
        assert!(s.pinned.is_empty() && s.favorite_files.is_empty());
        s.put_back_favorite(&removed, &[]);
        assert_eq!(s.pinned, [p("notes.txt")]);
        assert!(s.is_favorite_file(&p("notes.txt")), "still a file");
    }

    /// Folders and programs dragged in together: the folder goes in where it is let go, and the
    /// programs join the file favorites at the end of the list in their order (#348, #1444); at
    /// the tiles the programs go to the end of the list, once.
    #[test]
    fn dragged_programs_go_in_the_list() {
        let p = |n: &str| PathBuf::from(format!(r"D:\{n}"));
        let tiles: Vec<PathBuf> = (0..FAVORITES_MAX).map(|n| p(&format!("t{n}"))).collect();
        let mut s = Settings {
            favorites: Some(tiles.clone()),
            pinned: vec![p("b"), p("c")],
            ..Settings::default()
        };
        s.unify_favorites();
        let items = [(p("tool.exe"), false), (p("d"), true), (p("e.lnk"), false)];
        s.insert_pins(&items, PinSlot::List(1), &[]);
        assert_eq!(s.favorites, Some(tiles.clone()));
        assert_eq!(
            s.pinned,
            [p("b"), p("d"), p("c"), p("tool.exe"), p("e.lnk")]
        );
        assert_eq!(s.list_favorites(&[]), s.pinned);
        assert_eq!(s.favorite_files, [p("tool.exe"), p("e.lnk")]);
        let items = [(p("x.exe"), false), (p("f"), true), (p("e.lnk"), false)];
        s.insert_pins(&items, PinSlot::Tile(0), &[]);
        let mut want_tiles = vec![p("f")];
        want_tiles.extend(tiles[..FAVORITES_MAX - 1].iter().cloned());
        assert_eq!(s.favorites, Some(want_tiles));
        assert_eq!(
            s.pinned,
            [
                tiles[FAVORITES_MAX - 1].clone(),
                p("b"),
                p("d"),
                p("c"),
                p("tool.exe"),
                p("e.lnk"),
                p("x.exe")
            ]
        );
        assert_eq!(s.favorite_files, [p("tool.exe"), p("e.lnk"), p("x.exe")]);
    }

    /// A place taken off the sidebar on its own is known in any letter case, once, and comes
    /// back (#670); the Recycle Bin's section is its pin (#1026).
    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn places_and_the_recycle_bin_hide_on_their_own() {
        let mut s = Settings::default();
        s.set_place_hidden(Path::new(r"D:\"), true);
        s.set_place_hidden(Path::new(r"d:\"), true);
        assert_eq!(s.hidden_places, [PathBuf::from(r"d:\")]);
        assert!(s.is_place_hidden(Path::new(r"D:\")));
        s.set_place_hidden(Path::new(r"D:\"), false);
        assert!(s.hidden_places.is_empty());
        s.set_hidden(SidebarSection::RecycleBin, true);
        assert!(!s.recycle_pinned && s.is_hidden(SidebarSection::RecycleBin));
        assert!(s.hidden_sections.is_empty(), "kept as its pin");
        s.set_hidden(SidebarSection::RecycleBin, false);
        assert!(s.recycle_pinned);
    }

    /// Dragging reorders within an area and moves across areas; onto full tiles a list entry swaps.
    #[test]
    fn dragging_pins_reorders_and_moves_between_areas() {
        let p = |n: usize| PathBuf::from(format!(r"D:\p{n}"));
        let mut s = Settings {
            favorites: Some(vec![p(0), p(1), p(2)]),
            pinned: vec![p(10), p(11)],
            ..Settings::default()
        };
        s.unify_favorites();
        // Dragging forward within the tiles lands on that slot.
        s.place_pin(&p(0), PinSlot::Tile(2), &[]);
        assert_eq!(s.loose_favorites(), [p(1), p(2), p(0), p(10), p(11)]);
        // An entry from below the tiles onto them: inserted before that slot.
        s.place_pin(&p(11), PinSlot::Tile(0), &[]);
        assert_eq!(s.loose_favorites(), [p(11), p(1), p(2), p(0), p(10)]);
        // Tile to the end of the sequence: with room on the tiles it stays a tile,
        // last; the list is only the tiles' overflow.
        s.place_pin(&p(1), PinSlot::List(usize::MAX), &[]);
        assert_eq!(s.favorites, Some(vec![p(11), p(2), p(0), p(10), p(1)]));
        assert!(s.pinned.is_empty());
        // Dragging does not add unpinned folders.
        s.place_pin(&p(99), PinSlot::Tile(0), &[]);
        assert!(!s.is_pinned(&p(99), &[]));

        // Tiles full: a list entry dragged onto them swaps with that tile.
        let mut full = Settings {
            favorites: Some((0..FAVORITES_MAX).map(p).collect()),
            pinned: vec![p(50), p(51)],
            ..Settings::default()
        };
        full.unify_favorites();
        full.place_pin(&p(51), PinSlot::Tile(3), &[]);
        let tiles = full.favorites.clone().unwrap();
        assert_eq!(tiles.len(), FAVORITES_MAX);
        assert_eq!(tiles[3], p(51));
        assert_eq!(full.pinned, [p(50), p(3)]);
    }

    /// Folders dragged onto the sidebar go in at an insertion point, whether pinned before or not.
    #[test]
    fn inserting_pins_adds_or_moves_them_to_the_insertion_point() {
        let p = |n: usize| PathBuf::from(format!(r"D:\p{n}"));
        let mut s = Settings {
            favorites: Some(vec![p(0), p(1), p(2)]),
            pinned: vec![p(10)],
            ..Settings::default()
        };
        s.unify_favorites();
        // A new folder between the first two tiles.
        assert_eq!(s.insert_pin(&p(5), PinSlot::Tile(1), &[]), PinSlot::Tile(1));
        assert_eq!(s.loose_favorites(), [p(0), p(5), p(1), p(2), p(10)]);
        // A tile moved forward: the point is counted with it still there.
        assert_eq!(s.insert_pin(&p(0), PinSlot::Tile(3), &[]), PinSlot::Tile(2));
        assert_eq!(s.loose_favorites(), [p(5), p(1), p(0), p(2), p(10)]);
        // A list entry onto the tiles leaves the list; a tile into the list leaves the tiles.
        s.insert_pin(&p(10), PinSlot::Tile(0), &[]);
        assert_eq!(s.favorites, Some(vec![p(10), p(5), p(1), p(0), p(2)]));
        assert!(s.pinned.is_empty());
        s.insert_pin(&p(1), PinSlot::List(usize::MAX), &[]);
        assert_eq!(s.favorites, Some(vec![p(10), p(5), p(0), p(2), p(1)]));
        assert!(s.pinned.is_empty());

        // Full tiles: the last other tile makes room, to the top of the list.
        let mut full = Settings {
            favorites: Some((0..FAVORITES_MAX).map(p).collect()),
            pinned: vec![p(50)],
            ..Settings::default()
        };
        full.unify_favorites();
        full.insert_pin(&p(99), PinSlot::Tile(usize::MAX), &[]);
        let tiles = full.favorites.clone().unwrap();
        assert_eq!(tiles.len(), FAVORITES_MAX);
        assert_eq!(tiles.last(), Some(&p(99)));
        assert_eq!(full.pinned, [p(FAVORITES_MAX - 1), p(50)]);
    }

    /// Acrylic saves so 0.10 still reads the file: `material` keeps a value 0.10 knows and the
    /// backdrop goes in a field 0.10 ignores.
    #[test]
    fn acrylic_saves_so_0_10_can_read_the_file() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        let acrylic = Settings {
            material: Material::Acrylic,
            ..Settings::default()
        };
        save(&path, &acrylic).unwrap();
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["material"], "mica");
        assert_eq!(json["backdrop"], "acrylic");
        assert_eq!(load(&path).unwrap().material, Material::Acrylic);
        for material in [
            Material::Mica,
            Material::MicaAlt,
            Material::Acrylic,
            Material::Solid,
        ] {
            let saved = Settings {
                material,
                ..Settings::default()
            };
            save(&path, &saved).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            let old: Look010 = serde_json::from_slice(&bytes).unwrap();
            let read_as_expected = match material {
                Material::Mica | Material::Acrylic => matches!(old.material, Material010::Mica),
                Material::MicaAlt => matches!(old.material, Material010::MicaAlt),
                Material::Solid => matches!(old.material, Material010::Solid),
            };
            assert!(read_as_expected, "0.10 reads {material:?}");
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                json.get("backdrop").is_some(),
                material == Material::Acrylic,
                "backdrop only for Acrylic"
            );
            assert_eq!(load(&path).unwrap().material, material);
        }
        // A pre-release that wrote `acrylic` into `material`, and a name nobody knows.
        std::fs::write(&path, br#"{"material":"acrylic"}"#).unwrap();
        assert_eq!(load(&path).unwrap().material, Material::Acrylic);
        std::fs::write(&path, br#"{"material":"glass","tint":"accent"}"#).unwrap();
        let odd = load(&path).unwrap();
        assert_eq!(
            (odd.material, odd.tint),
            (Material::default(), Tint::Accent)
        );
        std::fs::write(&path, br#"{"material":"solid","backdrop":"vibrant"}"#).unwrap();
        assert_eq!(load(&path).unwrap().material, Material::Solid);
    }

    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one file, each setting read back in order"
    )]
    fn round_trips_and_tolerates_missing_fields() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.toggle_pin(Path::new(r"C:\a"), &[]);
        s.density = Density::Compact;
        save(&path, &s).unwrap();
        assert_eq!(load(&path), Some(s.clone()));
        // Old settings files with missing fields get defaults.
        std::fs::write(&path, br#"{"pinned":["D:\\x"]}"#).unwrap();
        let old = load(&path).unwrap();
        assert_eq!(old.pinned, [PathBuf::from(r"D:\x")]);
        assert_eq!(old.tab_layout, TabLayout::Vertical);
        assert!(
            !old.show_type
                && old.show_extensions
                && old.show_thumbnails
                && !old.keep_running
                && old.fast_recycle
                && old.fast_copy,
            "the new defaults"
        );
        assert!(
            !old.open_folders_in_arke,
            "taking over Explorer is opt-in, never on by default"
        );
        // `--restore-explorer` flips only that switch in the file.
        std::fs::write(
            &path,
            br#"{"pinned":["D:\\x"],"open_folders_in_arke":true}"#,
        )
        .unwrap();
        assert!(turn_off_takeover(&path));
        let off = load(&path).unwrap();
        assert!(!off.open_folders_in_arke);
        assert_eq!(off.pinned, [PathBuf::from(r"D:\x")], "other settings stay");
        // An older version's file: its recent folders go to the session file, not away.
        std::fs::write(
            &path,
            br#"{"recent":["C:\\kept"],"open_folders_in_arke":true}"#,
        )
        .unwrap();
        assert!(turn_off_takeover(&path));
        let session = crate::session_state::path_beside(&path);
        assert!(
            std::fs::read_to_string(&session)
                .unwrap()
                .contains(r"C:\\kept")
        );
        assert!(!std::fs::read_to_string(&path).unwrap().contains("kept"));
        std::fs::write(&path, b"{ broken").unwrap();
        assert!(
            !turn_off_takeover(&path),
            "an unreadable file is left alone"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"{ broken");
        // Accent is a string; unknown values fall back to the default and other settings still load.
        std::fs::write(&path, br##"{"accent":"#0078D4","density":"compact"}"##).unwrap();
        let blue = load(&path).unwrap();
        assert_eq!(blue.accent, Accent::Color(0x0078d4));
        assert_eq!(blue.density, Density::Compact);
        std::fs::write(&path, br#"{"accent":"sparkly","density":"compact"}"#).unwrap();
        let odd = load(&path).unwrap();
        assert_eq!(odd.accent, Accent::Tetra);
        assert_eq!(odd.density, Density::Compact);
        let windows = Settings {
            accent: Accent::Windows,
            ..Settings::default()
        };
        save(&path, &windows).unwrap();
        assert_eq!(load(&path).unwrap().accent, Accent::Windows);
        std::fs::write(&path, br#"{"tint":"accent","material":"mica_alt"}"#).unwrap();
        let look = load(&path).unwrap();
        assert_eq!(
            (look.tint, look.material),
            (Tint::Accent, Material::MicaAlt)
        );
        // Acrylic is stored where 0.10 can read it: `mica` plus a `backdrop`.
        std::fs::write(&path, br##"{"tint":"#102030"}"##).unwrap();
        assert_eq!(load(&path).unwrap().tint, Tint::Color(0x10_2030));
        // The file list's color for the frame (#576) is read back as it was chosen.
        std::fs::write(&path, br#"{"tint":"paper"}"#).unwrap();
        assert_eq!(load(&path).unwrap().tint, Tint::Paper);
        // So is the white file list.
        save(
            &path,
            &Settings {
                tint: Tint::White,
                ..Settings::default()
            },
        )
        .unwrap();
        assert_eq!(load(&path).unwrap().tint, Tint::White);
        assert_eq!(Accent::parse_hex("#0af"), Some(0x00aaff));
        assert_eq!(Accent::parse_hex("0078d4"), Some(0x0078d4));
        assert_eq!(Accent::parse_hex("#0078d"), None);
        assert_eq!(Accent::parse_hex("zzzzzz"), None);
        // What a drag does with no key: read back, and a later version's value is the default.
        std::fs::write(&path, br#"{"drag_default":"copy","density":"compact"}"#).unwrap();
        let copies = load(&path).unwrap();
        assert_eq!(
            copies.drag_default,
            crate::explorer::drop_policy::DragDefault::Copy
        );
        std::fs::write(&path, br#"{"drag_default":"ask","density":"compact"}"#).unwrap();
        let later = load(&path).unwrap();
        assert_eq!(
            later.drag_default,
            crate::explorer::drop_policy::DragDefault::Explorer
        );
        assert_eq!(later.density, Density::Compact);
        // A corrupt file does not panic.
        std::fs::write(&path, b"{not json").unwrap();
        assert_eq!(load(&path), None);
    }

    #[test]
    fn plain_http_allowances_are_per_origin_and_persist() {
        let mut s = Settings::default();
        assert!(s.insecure_http.is_empty(), "nothing is allowed by default");
        s.set_insecure_http("http://u@nas", true);
        s.set_insecure_http("http://u@nas", true);
        s.set_insecure_http("http://u@other", true);
        assert_eq!(s.insecure_http, ["http://u@nas", "http://u@other"]);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.insecure_http, s.insecure_http);
        s.set_insecure_http("http://u@nas", false);
        assert_eq!(s.insecure_http, ["http://u@other"]);
    }

    /// The other servers a location may be sent on to (#381) are per location, kept once each,
    /// and persist.
    #[test]
    fn redirect_allowances_are_per_location_and_persist() {
        let mut s = Settings::default();
        assert!(s.dav_redirects.is_empty(), "nothing is allowed by default");
        let cdn = "https://cdn.example.net:443";
        s.set_dav_redirect("https://u@nas:443", cdn, true);
        s.set_dav_redirect("https://u@nas:443", cdn, true);
        s.set_dav_redirect("https://u@other:443", cdn, true);
        assert_eq!(s.dav_redirects["https://u@nas:443"], [cdn]);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.dav_redirects, s.dav_redirects);
        s.set_dav_redirect("https://u@nas:443", cdn, false);
        assert!(!s.dav_redirects.contains_key("https://u@nas:443"));
        assert_eq!(s.dav_redirects.len(), 1);
    }

    /// #528: the status chip is on by default, also in a settings file from before it, and
    /// turned off it stays off.
    #[test]
    fn the_status_chip_is_on_unless_turned_off() {
        assert!(Settings::default().status_chip);
        let old: Settings = serde_json::from_str(r#"{"show_checkboxes": true}"#).unwrap();
        assert!(old.status_chip && old.show_checkboxes);
        let off = Settings {
            status_chip: false,
            ..Settings::default()
        };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert!(!back.status_chip);
    }

    #[test]
    fn saved_remote_places_replace_by_url_and_hold_no_password() {
        let mut s = Settings::default();
        let place = |url: &str, key: Option<&str>| RemotePlace {
            url: PathBuf::from(url),
            key_file: key.map(PathBuf::from),
            other: serde_json::Map::new(),
        };
        s.save_remote_place(place("sftp://a@nas", None));
        s.save_remote_place(place("https://dav.example.com/files", None));
        s.save_remote_place(place("sftp://a@nas", Some(r"C:\k\id_ed25519")));
        assert_eq!(s.remote_places.len(), 2, "same URL replaces");
        assert_eq!(
            s.remote_places[0],
            place("sftp://a@nas", Some(r"C:\k\id_ed25519"))
        );
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("remote_places") && !json.contains("password"));
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.remote_places, s.remote_places);
        s.forget_remote_place(Path::new("sftp://a@nas"));
        assert_eq!(
            s.remote_places,
            [place("https://dav.example.com/files", None)]
        );
    }

    /// A share taken out of the Network list is a setting: kept once, whatever the spelling.
    /// (The list itself, and that visiting a removed share doesn't bring it back:
    /// `session_state.rs`'s tests.)
    #[test]
    #[cfg_attr(not(windows), ignore = "UNC paths")]
    fn a_removed_share_is_kept_once() {
        let mut s = Settings::default();
        s.forget_share(Path::new(r"\\nas\docs"));
        s.forget_share(Path::new(r"\\NAS\Docs\"));
        assert_eq!(
            s.net_places_removed.len(),
            1,
            "removed once, whatever the spelling"
        );
        s.unforget_share(Path::new(r"\\nas\docs\sub"));
        assert!(s.net_places_removed.is_empty(), "typed in the path bar");
    }

    #[test]
    fn the_win_e_switch_is_read_without_loading_the_rest() {
        assert!(switch(
            br#"{"win_e_opens_arke":true,"pinned":[]}"#,
            "win_e_opens_arke"
        ));
        assert!(switch(
            b"\xEF\xBB\xBF{\"win_e_opens_arke\":true}",
            "win_e_opens_arke"
        ));
        assert!(!switch(
            br#"{"win_e_opens_arke":false}"#,
            "win_e_opens_arke"
        ));
        assert!(
            !switch(br#"{"open_folders_in_arke":true}"#, "win_e_opens_arke"),
            "off unless set"
        );
        assert!(!switch(b"{ broken", "win_e_opens_arke"));
    }

    #[test]
    fn the_redirection_guard_policy_is_off_by_default_and_per_machine() {
        let key = "redirection_guard_by_policy";
        assert!(!Settings::default().redirection_guard_by_policy);
        let old = parse_settings(br#"{"pinned":[]}"#, Path::new("settings.json")).unwrap();
        assert!(!old.redirection_guard_by_policy, "missing in older files");
        let on = Settings {
            redirection_guard_by_policy: true,
            ..Settings::default()
        };
        let json = serde_json::to_vec(&on).unwrap();
        assert!(switch(&json, key), "read early without loading the rest");
        assert!(!switch(br#"{"pinned":[]}"#, key));
        let back: Settings = serde_json::from_slice(&json).unwrap();
        assert!(back.redirection_guard_by_policy);
        // A policy of this PC: not exported, and an import keeps this PC's.
        let exported = export_json(&on).unwrap();
        assert!(!parse_export(&exported).unwrap().redirection_guard_by_policy);
        assert!(on.imported(Settings::default()).redirection_guard_by_policy);
        assert!(!Settings::default().imported(on).redirection_guard_by_policy);
    }

    #[test]
    fn uninstall_keeps_settings_but_turns_takeover_off() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let dir = tmp_dir.path().to_path_buf();
        let path = dir.join("settings.json");
        assert!(turn_off_takeover(&path), "no file, nothing to do");
        let settings = Settings {
            open_folders_in_arke: true,
            show_hidden: true,
            ..Settings::default()
        };
        save(&path, &settings).unwrap();
        assert!(turn_off_takeover(&path));
        let kept = load(&path).unwrap();
        assert!(!kept.open_folders_in_arke);
        assert!(kept.show_hidden, "other settings stay");
    }

    /// A file from a later version: unknown enum values (also nested, and a value of another
    /// shape), unknown top-level keys (one holding nested objects), unknown keys inside known
    /// structs (kept in their objects) and a higher version.
    const FUTURE: &str = r##"{
        "version": 99,
        "material": "glass",
        "theme": "sepia",
        "update_channel_choice": "beta",
        "tint": {"gradient": ["#102030", "#405060"]},
        "density": "compact",
        "show_hidden": true,
        "accent": "#0078d4",
        "pinned": ["D:\\work"],
        "hidden_sections": ["shelf", "someday"],
        "column_widths": {"name": 300, "rating": 80},
        "future_switch": true,
        "future_look": {"glow": {"strength": 3, "colors": ["#fff", "#000"]}}
    }"##;

    /// The keys of [`FUTURE`] this version doesn't know, kept as they were.
    fn future_keys() -> serde_json::Map<String, serde_json::Value> {
        object(serde_json::json!({
            "future_switch": true,
            "future_look": {"glow": {"strength": 3, "colors": ["#fff", "#000"]}}
        }))
    }

    /// The map of a JSON object, as a struct's kept keys hold it.
    fn object(value: serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
        serde_json::from_value(value).unwrap()
    }

    /// A later version's file loads with every setting this version knows, falls back to the
    /// default only for the values it doesn't know, and saves back with its unknown keys and its
    /// version, in a file 0.10 still reads.
    #[test]
    fn a_later_versions_file_loads_and_keeps_what_this_version_does_not_know() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        std::fs::write(&path, FUTURE).unwrap();
        let loaded = load(&path).expect("a later version's file loads");
        let expected = Settings {
            version: 99,
            density: Density::Compact,
            show_hidden: true,
            accent: Accent::Color(0x0078d4),
            pinned: vec![PathBuf::from(r"D:\work")],
            bookmarks: Some(vec![crate::bookmarks::Bookmark::leaf(
                r"D:\work", "", false,
            )]),
            hidden_sections: vec![SidebarSection::Shelf],
            column_widths: ColumnWidths {
                name: Some(300),
                other: object(serde_json::json!({"rating": 80})),
                ..ColumnWidths::default()
            },
            // `material`, `theme`, `update_channel_choice` and `tint`: their defaults.
            other: future_keys(),
            ..Settings::default()
        };
        assert_eq!(loaded, expected);

        save(&path, &loaded).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(saved["version"], 99, "a later version's number is kept");
        assert_eq!(saved["future_switch"], true);
        assert_eq!(saved["future_look"], future_keys()["future_look"]);
        assert_eq!(saved["column_widths"]["rating"], 80);
        assert_eq!(saved["show_hidden"], true);
        assert_eq!(saved["density"], "compact");
        assert_eq!(saved["material"], "mica");
        assert!(saved.get("backdrop").is_none());
        assert!(
            serde_json::from_slice::<Look010>(&bytes).is_ok(),
            "0.10 reads it"
        );
        assert_eq!(load(&path), Some(loaded), "and it reads back the same");
    }

    /// A later version's keys inside each nested object of the file: a remote place, the column
    /// widths, the column view widths and a drive's table time. (Those of the session's objects
    /// are in `session_state.rs`'s tests.)
    const FUTURE_NESTED: &str = r#"{
        "show_hidden": true,
        "remote_places": [{"url": "sftp://a@nas", "port_knock": [1, 2, 3]}],
        "column_widths": {"name": 300, "rating": 80},
        "column_view_widths": {"parent": 200, "preview": 400},
        "mft_list": {"C:\\": {"ms": 900, "done": true, "method": "usn"}}
    }"#;

    /// Where each of [`FUTURE_NESTED`]'s unknown keys is (a JSON pointer).
    const FUTURE_NESTED_KEYS: [&str; 4] = [
        "/remote_places/0/port_knock",
        "/column_widths/rating",
        "/column_view_widths/preview",
        "/mft_list/C:\\/method",
    ];

    /// A later version's keys inside nested objects load into the object they were in and are
    /// written back there when an unrelated setting changes: going back to an older version (a
    /// nightly or rc to stable) and forward again loses nothing.
    #[test]
    fn a_later_versions_keys_inside_nested_settings_are_kept() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        std::fs::write(&path, FUTURE_NESTED).unwrap();
        let mut loaded = load(&path).expect("a later version's file loads");
        let keys = |map: &serde_json::Map<String, serde_json::Value>| {
            map.keys().cloned().collect::<Vec<_>>()
        };
        assert_eq!(keys(&loaded.remote_places[0].other), ["port_knock"]);
        assert_eq!(keys(&loaded.column_widths.other), ["rating"]);
        assert_eq!(loaded.column_widths.name, Some(300));
        assert_eq!(keys(&loaded.column_view_widths.other), ["preview"]);
        assert_eq!(keys(&loaded.mft_list[r"C:\"].other), ["method"]);
        assert!(loaded.other.is_empty(), "none of them at the top level");

        // An unrelated change is saved.
        loaded.show_hidden = false;
        save(&path, &loaded).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let future: serde_json::Value = serde_json::from_str(FUTURE_NESTED).unwrap();
        for pointer in FUTURE_NESTED_KEYS {
            assert!(saved.pointer(pointer).is_some(), "{pointer} is lost");
            assert_eq!(saved.pointer(pointer), future.pointer(pointer), "{pointer}");
        }
        assert_eq!(saved["show_hidden"], false);
        assert!(
            serde_json::from_slice::<Look010>(&bytes).is_ok(),
            "0.10 reads it"
        );
        assert_eq!(load(&path), Some(loaded), "and it reads back the same");
    }

    /// A file of this version with nothing unknown in it saves byte for byte as it was, and its
    /// nested objects hold their fields and nothing more: an empty map of kept keys writes
    /// nothing.
    #[test]
    fn a_current_file_saves_byte_for_byte_as_it_was() {
        let settings = Settings {
            show_hidden: true,
            remote_places: vec![RemotePlace {
                url: PathBuf::from("sftp://a@nas"),
                key_file: Some(PathBuf::from(r"C:\k\id_ed25519")),
                other: serde_json::Map::new(),
            }],
            column_widths: ColumnWidths {
                name: Some(300),
                ..ColumnWidths::default()
            },
            column_view_widths: ColumnViewWidths {
                parent: Some(200),
                ..ColumnViewWidths::default()
            },
            mft_list: [(
                r"C:\".to_owned(),
                TableTime {
                    ms: 900,
                    done: true,
                    other: serde_json::Map::new(),
                },
            )]
            .into(),
            ..Settings::default()
        };
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        save(&path, &settings).unwrap();
        let first = std::fs::read(&path).unwrap();

        let value: serde_json::Value = serde_json::from_slice(&first).unwrap();
        let keys = |pointer: &str| -> Vec<String> {
            let mut keys: Vec<String> = value
                .pointer(pointer)
                .and_then(serde_json::Value::as_object)
                .unwrap()
                .keys()
                .cloned()
                .collect();
            keys.sort();
            keys
        };
        assert_eq!(keys("/remote_places/0"), ["key_file", "url"]);
        assert_eq!(
            keys("/column_widths"),
            [
                "attributes",
                "created",
                "dimensions",
                "extension",
                "link_target",
                "location",
                "modified",
                "name",
                "size",
                "tags",
                "type"
            ]
        );
        assert_eq!(keys("/column_view_widths"), ["current", "parent"]);
        assert_eq!(keys("/mft_list/C:\\"), ["done", "ms"]);

        let loaded = load(&path).unwrap();
        assert_eq!(loaded, settings);
        save(&path, &loaded).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), first, "byte for byte");
    }

    /// The widths of a zip's two columns are in the file once the user sized them, and gone again
    /// with the default width.
    #[test]
    fn a_zip_s_column_widths_are_written_once_sized() {
        use crate::prefs::Col;
        let mut widths = ColumnWidths::default();
        let written = |widths: &ColumnWidths| serde_json::to_value(widths).unwrap();
        for col in Col::OF_ZIP {
            assert!(written(&widths).get(col.key()).is_none());
            widths.set(col, Some(90));
            let value = written(&widths);
            assert_eq!(value[col.key()], 90);
            assert_eq!(
                serde_json::from_value::<ColumnWidths>(value).unwrap(),
                widths
            );
            widths.set(col, None);
            assert!(written(&widths).get(col.key()).is_none());
        }
    }

    /// The keys read or written by code of their own are not kept unread: `backdrop` is written
    /// once, for Acrylic only, and doesn't bring Acrylic back after it was turned off; the old
    /// switches the migrations read and the export marker are dropped.
    #[test]
    fn handled_keys_are_not_kept_or_written_twice() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        std::fs::write(
            &path,
            br#"{
                "material": "mica", "backdrop": "acrylic",
                "open_external_in_tab": false, "this_pc_collapsed": true,
                "use_teracopy": false, "space_quicklook": false,
                "arke_settings_export": 1, "future_switch": true
            }"#,
        )
        .unwrap();
        let mut s = load(&path).unwrap();
        assert_eq!(s.material, Material::Acrylic);
        assert!(!s.single_window);
        assert_eq!(s.collapsed_sections, vec![SidebarSection::ThisPc]);
        assert_eq!(
            s.other.keys().collect::<Vec<_>>(),
            ["future_switch"],
            "only the key nothing reads"
        );

        save(&path, &s).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("\"backdrop\"").count(), 1, "{text}");
        for old in HANDLED_KEYS.iter().filter(|k| **k != BACKDROP_KEY) {
            assert!(!text.contains(old), "{old} in {text}");
        }
        assert_eq!(load(&path).unwrap().material, Material::Acrylic);

        s.material = Material::Mica;
        save(&path, &s).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("backdrop"), "{text}");
        assert_eq!(
            load(&path).unwrap().material,
            Material::Mica,
            "not brought back"
        );
    }

    /// A file that exists but doesn't parse, even leniently, is copied aside when it is read at
    /// startup, before the defaults it gets can be saved over it; a missing or readable file is
    /// not copied.
    #[test]
    fn an_unreadable_file_is_copied_aside_before_anything_is_written() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        let copies = || -> Vec<PathBuf> {
            std::fs::read_dir(tmp_dir.path())
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|p| {
                    p.file_name().is_some_and(|n| {
                        n.to_string_lossy().starts_with("settings.json.unreadable-")
                    })
                })
                .collect()
        };
        let broken: [&[u8]; 3] = [b"{ broken", b"[1, 2]", b"null"];
        for bytes in broken {
            std::fs::write(&path, bytes).unwrap();
            let (settings, first_run) = read_at_start(&path);
            assert!(!first_run, "a broken file is not a first run");
            assert_eq!(settings, Settings::default());
            let copies = copies();
            assert_eq!(copies.len(), 1, "one copy");
            assert_eq!(std::fs::read(&copies[0]).unwrap(), bytes);
            assert_eq!(
                std::fs::read(&path).unwrap(),
                bytes,
                "the file is left as it was"
            );
            // The defaults saved over it later leave the copy alone.
            save(&path, &settings).unwrap();
            assert_eq!(std::fs::read(&copies[0]).unwrap(), bytes);
            std::fs::remove_file(&copies[0]).unwrap();
        }

        // One broken value resets only itself: the rest is read, and the file is still
        // copied aside before anything is written over it.
        let partial: &[u8] = br#"{"show_hidden": "yes", "pinned": ["D:\\x"]}"#;
        std::fs::write(&path, partial).unwrap();
        let (settings, first_run) = read_at_start(&path);
        assert!(!first_run);
        assert_eq!(settings.show_hidden, Settings::default().show_hidden);
        assert_eq!(settings.pinned, [PathBuf::from("D:\\x")]);
        let partial_copies = copies();
        assert_eq!(partial_copies.len(), 1, "one copy");
        assert_eq!(std::fs::read(&partial_copies[0]).unwrap(), partial);
        std::fs::remove_file(&partial_copies[0]).unwrap();

        std::fs::remove_file(&path).unwrap();
        let (settings, first_run) = read_at_start(&path);
        assert!(first_run, "no file: a first run");
        assert_eq!(settings, Settings::default());
        std::fs::write(&path, br#"{"show_hidden": true, "material": "glass"}"#).unwrap();
        let (settings, first_run) = read_at_start(&path);
        assert!(settings.show_hidden && !first_run);
        assert!(
            copies().is_empty(),
            "nothing copied for a missing or readable file"
        );
    }

    /// A file that stays unreadable is copied once, not once per start, and the copies
    /// beside it are pruned to the newest few.
    #[test]
    fn unreadable_copies_do_not_accumulate() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        std::fs::write(&path, b"{ broken").unwrap();
        for _ in 0..5 {
            read_at_start(&path);
        }
        assert_eq!(unreadable_copies(&path).len(), 1, "same bytes, one copy");
        // Older copies from earlier starts: pruned to the newest UNREADABLE_COPIES_MAX,
        // and a name keep_unreadable would not have made is left alone.
        for secs in [1, 2, 3, 4] {
            std::fs::write(
                tmp_dir
                    .path()
                    .join(format!("settings.json.unreadable-{secs}")),
                format!("old {secs}"),
            )
            .unwrap();
        }
        std::fs::write(
            tmp_dir.path().join("settings.json.unreadable-notes"),
            "mine",
        )
        .unwrap();
        read_at_start(&path);
        let copies = unreadable_copies(&path);
        assert_eq!(copies.len(), UNREADABLE_COPIES_MAX);
        assert!(
            tmp_dir
                .path()
                .join("settings.json.unreadable-notes")
                .exists(),
            "not a copy this version made"
        );
        // A different unreadable file gets its own copy, still within the bound.
        std::fs::write(&path, b"{ broken differently").unwrap();
        read_at_start(&path);
        let copies = unreadable_copies(&path);
        assert_eq!(copies.len(), UNREADABLE_COPIES_MAX);
        assert!(
            copies
                .iter()
                .any(|copy| std::fs::read(copy).unwrap() == b"{ broken differently"),
            "the newest copy is kept: {copies:?}"
        );
    }

    /// A corrupt or imported file cannot make startup walk unbounded bookmarks or list
    /// entries: reading it bounds every collection the settings still hold. Tabs, panes
    /// and recent folders are bounded with the session (`session_state.rs`).
    #[test]
    fn reading_a_file_bounds_its_collections() {
        let file = serde_json::json!({
            "version": SETTINGS_VERSION,
            "pinned": (0..5000).map(|n| format!(r"C:\p{n}")).collect::<Vec<_>>(),
            "bookmarks": (0..crate::bookmarks::BOOKMARKS_MAX + 10)
                .map(|n| serde_json::json!({ "name": "", "path": format!(r"C:\b{n}") }))
                .collect::<Vec<_>>(),
        });
        let settings = decode(&serde_json::to_vec(&file).unwrap()).unwrap();
        assert_eq!(settings.pinned.len(), LIST_MAX);
        assert_eq!(
            settings.bookmarks.as_ref().unwrap().len(),
            crate::bookmarks::BOOKMARKS_MAX
        );
        // A file past the size bound is not read at all.
        assert!(decode(&vec![b' '; SETTINGS_BYTES_MAX + 1]).is_err());
    }

    /// Settings changed before the file was read win over the file for the keys that
    /// changed; pinned folders and bookmarks merge, and the session stays the file's.
    #[test]
    fn changes_before_the_load_are_reapplied_over_the_file() {
        let loaded = Settings {
            show_hidden: true,
            theme: ThemeMode::Light,
            pinned: vec![PathBuf::from(r"C:\old")],
            bookmarks: Some(vec![crate::bookmarks::Bookmark::leaf(
                r"C:\old", "old", false,
            )]),
            ..Settings::default()
        };
        let current = Settings {
            theme: ThemeMode::Dark,
            pinned: vec![PathBuf::from(r"C:\new")],
            bookmarks: Some(vec![crate::bookmarks::Bookmark::leaf(
                r"C:\new", "new", false,
            )]),
            ..Settings::default()
        };
        let dirty = changed_keys(&Settings::default(), &current);
        let merged = reapply_pre_load(loaded, &current, &dirty);
        assert_eq!(merged.theme, ThemeMode::Dark, "changed before the load");
        assert!(merged.show_hidden, "the file's, untouched meanwhile");
        assert_eq!(
            merged.pinned,
            [PathBuf::from(r"C:\old"), PathBuf::from(r"C:\new")],
            "the pin joins the file's instead of replacing them"
        );
        let labels: Vec<String> = merged
            .bookmarks
            .as_ref()
            .unwrap()
            .iter()
            .map(crate::bookmarks::label_of)
            .collect();
        assert_eq!(labels, ["old", "new"]);
    }

    /// What 0.11.0 wrote for `settings`: this version's file without the `version` it added (and
    /// no kept keys, which 0.11.0 didn't have).
    fn as_0_11_0_wrote(settings: &Settings) -> serde_json::Value {
        assert!(settings.other.is_empty());
        let mut value = serde_json::to_value(settings).unwrap();
        downgrade_material(&mut value);
        value.as_object_mut().unwrap().remove("version");
        // Through text, as a file is read.
        serde_json::from_slice(&serde_json::to_vec_pretty(&value).unwrap()).unwrap()
    }

    /// Files of 0.10 and of 0.11 with Acrylic load as they did, through the migrations of a file
    /// without a version, and save the same apart from the `version` now written, in a file 0.10
    /// still reads.
    #[test]
    #[cfg_attr(not(windows), ignore = "UNC paths")]
    fn files_of_0_10_and_0_11_load_and_save_as_before() {
        let p = PathBuf::from;
        // Their recent folders and windows: `session_state.rs`'s tests.
        let mut v0_11 = Settings {
            material: Material::Acrylic,
            tint: Tint::Paper,
            accent: Accent::Color(0x0078d4),
            theme: ThemeMode::Dark,
            dark_shade: DarkShade::Gray,
            density: Density::Comfortable,
            tab_layout: TabLayout::Horizontal,
            new_tab: NewTabAction::Home,
            last_tab: LastTabAction::Home,
            hidden_sections: vec![SidebarSection::Shelf],
            collapsed_sections: vec![SidebarSection::ThisPc],
            search_default: crate::explorer::scope::Scope::Subfolders,
            status_chip: false,
            start_location: StartLocation::LastSession,
            sort_by: SortBy::Modified,
            folders: FolderOrder::AlwaysFirst,
            default_view: ViewMode::Columns,
            nav_scope: NavScope::WithinTab,
            language: Language::Ja,
            update_channel_choice: Some(crate::build_info::Channel::Rc),
            pinned: vec![p(r"D:\projects")],
            favorites: Some(vec![p(r"C:\Users\u\Desktop")]),
            net_places_removed: vec![p(r"\\nas\old")],
            column_widths: ColumnWidths {
                name: Some(320),
                ..ColumnWidths::default()
            },
            menu_pin_owners: [("Edit".to_owned(), "verb:Edit".to_owned())].into(),
            ..Settings::default()
        };
        // 0.10: no Acrylic, no Shelf, and none of the fields 0.11 added.
        let mut v0_10 = Settings {
            material: Material::MicaAlt,
            hidden_sections: vec![SidebarSection::Network],
            search_default: crate::explorer::scope::Scope::default(),
            status_chip: true,
            taskbar_pins_id: None,
            ..v0_11.clone()
        };
        let mut file_0_10 = as_0_11_0_wrote(&v0_10);
        for added in ["search_default", "status_chip", "taskbar_pins_id"] {
            file_0_10.as_object_mut().unwrap().remove(added);
        }
        let file_0_11 = as_0_11_0_wrote(&v0_11);
        // Unified into the one tree: root links, in their old order.
        let migrated = vec![
            crate::bookmarks::Bookmark::leaf(r"C:\Users\u\Desktop", "", false),
            crate::bookmarks::Bookmark::leaf(r"D:\projects", "", false),
        ];
        v0_11.bookmarks = Some(migrated.clone());
        v0_10.bookmarks = Some(migrated);
        // Unified: both favorites are tiles of the one sequence, the list mirror empty.
        for expected in [&mut v0_11, &mut v0_10] {
            expected.pinned = Vec::new();
            expected.favorites = Some(vec![p(r"C:\Users\u\Desktop"), p(r"D:\projects")]);
        }
        assert_eq!(file_0_11["material"], "mica");
        assert_eq!(file_0_11["backdrop"], "acrylic");

        let tmp_dir = tempfile::tempdir().unwrap();
        let path = tmp_dir.path().join("settings.json");
        for (file, expected) in [(file_0_10, v0_10), (file_0_11, v0_11)] {
            std::fs::write(&path, serde_json::to_vec_pretty(&file).unwrap()).unwrap();
            let loaded = load(&path).unwrap();
            assert_eq!(loaded, expected);
            assert_eq!(loaded.version, SETTINGS_VERSION);
            save(&path, &loaded).unwrap();
            let bytes = std::fs::read(&path).unwrap();
            assert!(
                serde_json::from_slice::<Look010>(&bytes).is_ok(),
                "0.10 reads it"
            );
            let mut saved: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            let version = saved.as_object_mut().unwrap().remove("version");
            assert_eq!(version, Some(SETTINGS_VERSION.into()));
            assert_eq!(saved, as_0_11_0_wrote(&expected));
            assert_eq!(load(&path), Some(loaded));
        }
    }

    /// The migrations run for a file below this version only; a file of this version or later
    /// is read as it is, and a later number is kept.
    #[test]
    fn migrations_run_only_for_older_files() {
        let read = |json: &[u8]| parse_settings(json, Path::new("settings.json")).unwrap();
        let old = read(br#"{"open_external_in_tab": false, "menu_pin_owners": {"x": "-"}}"#);
        assert!(!old.single_window);
        assert_eq!(old.menu_pin_owners["x"], "");
        assert_eq!(old.version, SETTINGS_VERSION, "migrated to this version");
        assert!(
            old.double_click_up,
            "a file that omits double-click-up loads with it on"
        );
        assert!(
            !read(br#"{"version": 2, "double_click_up": false}"#).double_click_up,
            "an explicit off stays off"
        );
        let current = read(
            br#"{"version": 3, "open_external_in_tab": false, "menu_pin_owners": {"x": "-"}}"#,
        );
        assert!(current.single_window);
        assert_eq!(current.menu_pin_owners["x"], "-");
        assert!(current.other.is_empty(), "the old key is still dropped");
        assert!(read(br#"{"version": 7, "full_dates": false}"#).full_dates);
        assert_eq!(read(br#"{"version": 9}"#).version, SETTINGS_VERSION);
        assert_eq!(read(br#"{"version": 10}"#).version, SETTINGS_VERSION);
        assert_eq!(read(br#"{"version": 11}"#).version, SETTINGS_VERSION);
        assert_eq!(
            read(br#"{"version": 11, "font": "Pretendard JP"}"#).font,
            "",
            "the bundled font by its plain name becomes the default"
        );
        assert_eq!(
            read(br#"{"version": 11, "font": "Pretendard JP Variable"}"#).font,
            ""
        );
        assert_eq!(
            read(br#"{"version": 11, "font": "Yu Gothic UI"}"#).font,
            "Yu Gothic UI",
            "a font of the user's own stays"
        );
        // Text clarity: absent is the default look (the standard weight,
        // 450), a choice is kept, and a value this version doesn't know
        // falls back on its own.
        let plain = read(br#"{"version": 11}"#);
        assert_eq!(plain.text_rendering, TextRendering::Default);
        assert_eq!(plain.text_weight, TextWeight::Standard);
        assert_eq!(plain.text_weight.value(), 450);
        let sharp = read(br#"{"text_rendering": "explorer", "text_weight": "between"}"#);
        assert_eq!(sharp.text_rendering, TextRendering::Explorer);
        assert_eq!(sharp.text_weight.value(), 450);
        let odd = read(br#"{"text_rendering": "crisp", "text_weight": "heavy"}"#);
        assert_eq!(odd.text_rendering, TextRendering::Default);
        assert_eq!(odd.text_weight, TextWeight::Standard);
        // 450 became the standard at version 14: a version 13 file still on
        // the old standard (400, stored as "regular") moves to it once,
        // 500 is left alone, and choosing 400 again at version 14 sticks.
        assert_eq!(
            read(br#"{"version": 13, "text_weight": "regular"}"#).text_weight,
            TextWeight::Standard
        );
        assert_eq!(
            read(br#"{"version": 13, "text_weight": "medium"}"#).text_weight,
            TextWeight::Bolder
        );
        assert_eq!(
            read(br#"{"version": 14, "text_weight": "regular"}"#).text_weight,
            TextWeight::Thinner
        );
        assert!(!read(br#"{"version": 8, "full_dates": false}"#).full_dates);
        assert_eq!(
            read(br#"{"version": 8, "new_tab": "go_to_folder"}"#).new_tab,
            NewTabAction::Home,
            "a new tab opens Home from version 9"
        );
        assert_eq!(
            read(br#"{"version": 9, "new_tab": "go_to_folder"}"#).new_tab,
            NewTabAction::GoToFolder,
            "choosing the box again in Settings sticks"
        );
        assert_eq!(
            Settings::default().version,
            SETTINGS_VERSION,
            "new settings"
        );
        assert_eq!(MIGRATIONS.len(), SETTINGS_VERSION as usize);
    }

    /// Names saved under the path keys of version 1 (a drive root as `z:`, a `\\?\` path, letter
    /// case) are found after loading, and a drive root stays `z:` so older versions still find it;
    /// a file already at version 2 is read as it is.
    #[cfg(windows)]
    #[test]
    fn path_keyed_maps_are_keyed_again() {
        let read =
            |json: &str| parse_settings(json.as_bytes(), Path::new("settings.json")).unwrap();
        let old = read(
            r#"{
                "version": 1,
                "place_names": {
                    "z:": "Media",
                    "\\\\?\\z:": "Media (verbatim)",
                    "\\\\?\\c:\\users\\me\\nas": "Verbatim",
                    "\\\\?\\unc\\nas\\docs": "Docs (verbatim)",
                    "\\\\nas\\docs": "Docs",
                    "sftp://nas/Home": "Home"
                },
                "favorite_names": {"C:\\Work": "Work"},
                "pinned": ["D:", "C:\\Work"],
                "search_excluded": ["e:"]
            }"#,
        );
        assert_eq!(old.version, SETTINGS_VERSION);
        assert_eq!(old.place_name(Path::new(r"Z:\")), Some("Media"));
        assert_eq!(
            old.place_names["z:"], "Media",
            "a renamed drive keeps the key older versions look up"
        );
        assert!(!old.place_names.contains_key(r"z:\"));
        assert_eq!(
            old.place_name(Path::new(r"C:\Users\Me\NAS")),
            Some("Verbatim")
        );
        assert_eq!(
            old.place_name(Path::new(r"\\NAS\Docs\")),
            Some("Docs"),
            "the key a lookup found before wins"
        );
        assert_eq!(old.place_name(Path::new("sftp://nas/Home")), Some("Home"));
        assert_eq!(old.place_name(Path::new("sftp://nas/home")), None);
        assert_eq!(old.place_names.len(), 4);
        assert_eq!(
            old.favorite_name(Path::new(r"c:\work\")).as_deref(),
            Some("Work")
        );
        assert_eq!(
            old.pinned,
            [PathBuf::from(r"D:\"), PathBuf::from(r"C:\Work")]
        );
        assert_eq!(old.search_excluded, [PathBuf::from(r"e:\")]);

        let current = read(
            r#"{"version": 2, "place_names": {"z:": "Media", "Y:/": "Mixed"}, "pinned": ["D:"]}"#,
        );
        assert_eq!(
            current.place_names["z:"], "Media",
            "a version 2 file keeps a drive root under `z:`, the old key"
        );
        assert_eq!(current.place_name(Path::new(r"Z:\")), Some("Media"));
        assert_eq!(current.place_names["Y:/"], "Mixed", "not migrated again");
        assert_eq!(current.pinned, [PathBuf::from(r"D:\")]);

        // Renaming a drive now writes the old key too.
        let mut renamed = Settings::default();
        renamed.rename_place(Path::new(r"X:\"), "Backup", "");
        assert_eq!(renamed.place_names["x:"], "Backup");
    }

    /// A backup exported from a later version's settings keeps its unknown keys and version
    /// through export and import; Acrylic survives a backup too.
    #[test]
    fn a_backup_of_a_later_versions_settings_keeps_its_unknown_keys() {
        let future = parse_settings(FUTURE.as_bytes(), Path::new("settings.json")).unwrap();
        let bytes = export_json(&future).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["future_switch"], true);
        assert_eq!(value["future_look"], future_keys()["future_look"]);
        assert_eq!(value["version"], 99);
        assert!(value.get(EXPORT_MARK).is_some());

        let back = parse_export(&bytes).unwrap();
        assert_eq!(back.other, future_keys(), "without the export marker");
        assert_eq!(back.version, 99);
        assert!(back.show_hidden && back.density == Density::Compact);
        let applied = Settings::default().imported(back);
        assert_eq!(applied.other, future_keys());
        assert_eq!(applied.version, 99);

        let acrylic = Settings {
            material: Material::Acrylic,
            ..Settings::default()
        };
        let back = parse_export(&export_json(&acrylic).unwrap()).unwrap();
        assert_eq!(back.material, Material::Acrylic);
        assert!(back.other.is_empty());
    }

    /// Reads `json` as a settings object, the way the file is read.
    fn from<T: serde::de::DeserializeOwned>(json: serde_json::Value) -> T {
        serde_json::from_value(json).unwrap()
    }

    /// A session built from the tabs on screen keeps the unknown keys of the session it replaces:
    /// its own, each tab's (found by its folders, wherever it moved), and its workspace's.
    #[test]
    fn a_rebuilt_session_keeps_the_saved_unknown_keys() {
        let saved: Session = from(serde_json::json!({
            "tabs": [
                {"panes": ["C:\\a"], "color": "red"},
                {"panes": ["C:\\b"], "group": 2},
            ],
            "active": 0,
            "workspace": {"name": "Work", "tabs": [0], "icon": "star"},
            "layout": "grid",
        }));
        let mut rebuilt: Session = from(serde_json::json!({
            "tabs": [
                {"panes": ["C:\\b"]},
                {"panes": ["C:\\c"]},
                {"panes": ["C:\\a"], "color": "blue"},
            ],
            "active": 1,
            "workspace": {"name": "Work", "tabs": [2]},
        }));
        rebuilt.keep_unknown_keys_of(&saved);
        assert_eq!(rebuilt.other["layout"], "grid");
        assert_eq!(rebuilt.tabs[0].other["group"], 2);
        assert!(rebuilt.tabs[1].other.is_empty());
        // A key the rebuilt tab has is its own.
        assert_eq!(rebuilt.tabs[2].other["color"], "blue");
        assert_eq!(rebuilt.workspace.unwrap().other["icon"], "star");
    }

    /// Two tabs on the same folder each take one saved tab's keys, and a workspace that was
    /// renamed takes none.
    #[test]
    fn saved_keys_go_to_one_tab_each_and_not_to_another_workspace() {
        let saved: Session = from(serde_json::json!({
            "tabs": [{"panes": ["C:\\a"], "n": 1}, {"panes": ["C:\\a"], "n": 2}],
            "active": 0,
            "workspace": {"name": "Old", "tabs": [0], "icon": "star"},
        }));
        let mut rebuilt: Session = from(serde_json::json!({
            "tabs": [{"panes": ["C:\\a"]}, {"panes": ["C:\\a"]}, {"panes": ["C:\\a"]}],
            "active": 0,
            "workspace": {"name": "New", "tabs": [0]},
        }));
        rebuilt.keep_unknown_keys_of(&saved);
        assert_eq!(rebuilt.tabs[0].other["n"], 1);
        assert_eq!(rebuilt.tabs[1].other["n"], 2);
        assert!(rebuilt.tabs[2].other.is_empty());
        assert!(rebuilt.workspace.unwrap().other.is_empty());
    }

    /// Each open window keeps the keys of the saved window that shares a tab with it: the
    /// window's own (kept in its session's map) and its place's.
    #[test]
    fn open_windows_keep_the_keys_of_the_saved_window_they_share_a_tab_with() {
        let saved: Vec<SessionWindow> = from(serde_json::json!([
            {
                "tabs": [{"panes": ["C:\\a"]}], "active": 0, "monitor": "left",
                "place": {"x": 0.0, "y": 0.0, "width": 800.0, "height": 600.0, "snapped": true},
            },
            {
                "tabs": [{"panes": ["C:\\b"], "color": "red"}], "active": 0, "monitor": "right",
                "place": {"x": 900.0, "y": 0.0, "width": 800.0, "height": 600.0, "snapped": false},
            },
        ]));
        let mut open: Vec<SessionWindow> = from(serde_json::json!([
            {
                "tabs": [{"panes": ["C:\\c"]}, {"panes": ["C:\\b"]}], "active": 0,
                "place": {"x": 10.0, "y": 0.0, "width": 800.0, "height": 600.0},
            },
            {"tabs": [{"panes": ["C:\\d"]}], "active": 0},
        ]));
        SessionWindow::keep_unknown_keys_of(&mut open, &saved);
        assert_eq!(open[0].session.other["monitor"], "right");
        assert_eq!(open[0].session.tabs[1].other["color"], "red");
        let place = open[0].place.as_ref().unwrap();
        assert_eq!(
            (place.x, &place.other["snapped"]),
            (10.0, &serde_json::json!(false))
        );
        assert!(open[1].session.other.is_empty());
    }

    /// A drive's table time learned anew keeps the keys the saved one had.
    #[test]
    fn a_learned_table_time_keeps_the_saved_unknown_keys() {
        let mut times = std::collections::BTreeMap::from([(
            "C:\\".to_owned(),
            from::<TableTime>(serde_json::json!({"ms": 50, "done": false, "disk": "ssd"})),
        )]);
        let took: TableTime = from(serde_json::json!({"ms": 40, "done": true}));
        TableTime::learn(&mut times, "C:\\".to_owned(), took);
        assert_eq!(times["C:\\"].ms, 40);
        assert_eq!(times["C:\\"].other["disk"], "ssd");
    }

    /// Signing in to a saved remote place again keeps the keys it was saved with.
    #[test]
    fn a_remote_place_saved_again_keeps_its_unknown_keys() {
        let mut settings = Settings {
            remote_places: vec![
                from(serde_json::json!({"url": "sftp://me@a/", "label": "A"})),
                from(serde_json::json!({"url": "sftp://me@b/", "port_knock": [1, 2]})),
            ],
            ..Settings::default()
        };
        settings.save_remote_place(from(serde_json::json!({"url": "sftp://me@b/"})));
        let urls: Vec<_> = settings
            .remote_places
            .iter()
            .map(|p| p.url.clone())
            .collect();
        assert_eq!(
            urls,
            [PathBuf::from("sftp://me@b/"), PathBuf::from("sftp://me@a/")]
        );
        assert_eq!(
            settings.remote_places[0].other["port_knock"],
            serde_json::json!([1, 2])
        );
        assert_eq!(settings.remote_places[1].other["label"], "A");
    }

    /// The folder tree column is off and its width the default until the user changes them.
    #[test]
    fn the_folder_tree_setting_round_trips() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(!old.show_folder_tree);
        assert_eq!(old.folder_tree_width, 0.);
        let settings = Settings {
            show_folder_tree: true,
            folder_tree_width: 300.,
            ..Settings::default()
        };
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["show_folder_tree"], true);
        assert_eq!(saved["folder_tree_width"], 300.);
        let back: Settings = serde_json::from_value(saved).unwrap();
        assert!(back.show_folder_tree);
        assert!((back.folder_tree_width - 300.).abs() < 1e-3);
    }

    /// The bookmarks bar is on top at the default width until the user moves or resizes it.
    #[test]
    fn the_bookmarks_bar_place_round_trips() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.bookmarks_bar_place, BookmarksBarPlace::Top);
        assert_eq!(old.bookmarks_bar_width, 0.);
        let settings = Settings {
            bookmarks_bar_place: BookmarksBarPlace::Left,
            bookmarks_bar_width: 300.,
            ..Settings::default()
        };
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["bookmarks_bar_place"], "left");
        assert_eq!(saved["bookmarks_bar_width"], 300.);
        let back: Settings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.bookmarks_bar_place, BookmarksBarPlace::Left);
        assert!((back.bookmarks_bar_width - 300.).abs() < 1e-3);
    }

    /// The file basket opens in its own window at the default panel sizes until the
    /// user moves it into a panel or drags a panel's edge.
    #[test]
    fn the_basket_place_round_trips() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.basket_place, BasketPlace::Window);
        assert_eq!(old.basket_bottom_height, 0.);
        assert_eq!(old.basket_right_width, 0.);
        let settings = Settings {
            basket_place: BasketPlace::Bottom,
            basket_bottom_height: 240.,
            basket_right_width: 400.,
            ..Settings::default()
        };
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["basket_place"], "bottom");
        assert_eq!(saved["basket_bottom_height"], 240.);
        assert_eq!(saved["basket_right_width"], 400.);
        let back: Settings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.basket_place, BasketPlace::Bottom);
        assert!((back.basket_bottom_height - 240.).abs() < 1e-3);
        assert!((back.basket_right_width - 400.).abs() < 1e-3);
    }

    /// Hidden This PC folders are absent until the user hides one, then round-trip.
    #[test]
    fn hidden_pc_folders_round_trip() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(old.hidden_pc_folders.is_empty());
        let settings = Settings {
            hidden_pc_folders: vec!["desktop".to_owned(), "music".to_owned()],
            ..Settings::default()
        };
        let saved = serde_json::to_value(&settings).unwrap();
        assert_eq!(saved["hidden_pc_folders"][0], "desktop");
        let back: Settings = serde_json::from_value(saved).unwrap();
        assert_eq!(back.hidden_pc_folders, ["desktop", "music"]);
    }
}

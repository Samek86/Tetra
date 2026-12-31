//! Window root view: the frame (title row and sidebar) plus the active tab's panes.
//!
//! Layout is a frame with one sheet of paper: the sidebar and top bar are drawn on the frame and the
//! file list is the only paper. The sidebar holds favorite tiles, This PC, then Arc-style vertical tabs.
//!
//! A tab has one to four panes in a column-row grid. Each pane is an independent `Explorer`
//! with its own directory service, history and filter. Only the active tab renders; background tabs keep watching.
//!
//! Ctrl+T opens the location palette (`palette.rs`): Enter opens a new tab, Shift+Enter opens a split.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, KeyBinding, SharedString, Subscription, Window,
    WindowControlArea, actions, div, prelude::*,
};

use crate::bench::Bench;
use crate::chrome::ChromeExt as _;
use crate::explorer::{Explorer, Services, StartClock};
use crate::palette::LocationPalette;
use crate::redraw::Stores;
use crate::settings::{SettingsStore, TabLayout};
use crate::theme::{self, UiFont as _};

mod arrange;
mod basket_panel;
mod bookmark_manager;
mod bookmarks_bar;
#[cfg(debug_assertions)]
mod debug_open;
mod dialogs;
mod drag_watch;
pub(crate) use drag_watch::drag_out_watch;
mod events;
mod folder_tree;
mod follow_rename;
mod grain;
pub(crate) mod grid;
mod home_page;
mod kept_search;
mod look;
pub(crate) mod menuprefs;
mod nav;
mod pages;
mod palette_overlay;
pub(crate) use palette_overlay::new_tab_label;
pub(crate) mod pane_drag;
mod panes;
pub(crate) mod pindrop;
mod place_rename;
mod rail;
mod recycle_page;
mod render;
mod report_page;
mod requests;
mod restore;
mod saved;
mod session_save;
mod settings_panel;
mod shelf_view;
mod sidebar;
mod sidebar_edge;
pub(crate) mod sidebar_keys;
mod status_read;
mod tab_rename;
mod tabdrag;
mod tabghost;
mod tabmove;
mod tabs;
mod tabstrip;
mod title_bar;
mod toolbar_edit;
mod toolbar_editor;
mod tooltips;
// The uninstaller is Windows-only (`crate::uninstall`).
#[cfg(windows)]
mod uninstall_page;
pub(crate) mod update_page;
mod welcome;
pub(crate) mod whats_new_page;
pub(crate) use follow_rename::{
    Renames, folder_gone_everywhere, follow_own_renames, follow_rename_everywhere, redraw_explorers,
};
pub(crate) use look::{apply_theme, chosen_accent};
pub(crate) use report_page::{ReportDraft, ReportNote};
// Tests read the Settings page's own state.
#[cfg(test)]
pub(crate) use settings_panel::CloseSettings;
#[cfg(test)]
pub(crate) use settings_panel::SettingsPanel;
pub(crate) use settings_panel::{OpenSettings, flyout_switch};
pub(crate) use sidebar::{
    DraggedPin, leave_drive_everywhere, reload_places_everywhere, reload_remote_everywhere,
    root_icon,
};
pub(crate) use tabmove::MovedTab;
// Tests check that tooltips stay hidden while a menu is open.
#[cfg(test)]
pub(crate) use tooltips::tooltips_hidden;
pub(crate) use tooltips::{Tooltip, TooltipBelowExt, tooltip};

/// The Arke window used last, where folders from other programs open as tabs (#11). gpui has no
/// window order on Windows (`window_stack` is `None` there), so each window records activation.
#[derive(Default)]
pub(crate) struct LastActiveWindow(pub(crate) Option<gpui::AnyWindowHandle>);

impl gpui::Global for LastActiveWindow {}

actions!(
    workspace,
    [
        NewTab,
        /// Another tab on this tab's folder, next to it (the tab menu's "Duplicate", #632).
        DuplicateTab,
        /// A terminal in the current folder, as the menu's "Open in Terminal" with nothing
        /// selected (#632).
        OpenTerminal,
        /// A terminal in the current folder, with administrator rights.
        OpenTerminalAdmin,
        /// Ctrl+N: another Arke window, on the folder of this tab.
        NewWindow,
        OpenPalette,
        /// Ctrl+Shift+P: the same box, searching commands.
        OpenCommandPalette,
        /// Ctrl+Shift+A: search open and recently closed tabs, as in Chrome.
        OpenTabSearch,
        /// Open the file basket window.
        OpenBasket,
        CloseTab,
        NextTab,
        PrevTab,
        ReopenClosedTab,
        /// Dual pane: browsing in one side repeats in the other (Ctrl+Shift+S).
        ToggleSyncBrowsing,
        /// Dual pane: mark what differs between the two folders.
        CompareFolders,
        /// Favorite the selection or the folder shown, choosing its group (Ctrl+D).
        AddFavorite,
        /// The folder and file watch (Ctrl+Shift+W).
        OpenFolderWatch,
        /// Dual pane: select the items the comparison marked, in both panes.
        SelectDifferences,
        /// Collapses the sidebar to a column of icons, or expands it (Ctrl+B, #91).
        ToggleSidebar,
        /// Shows or hides the bookmarks bar (Ctrl+Shift+B).
        ToggleBookmarksBar,
        /// Shows or hides the folder tree column (Ctrl+Shift+E).
        ToggleFolderTree,
        /// The bookmark manager, as a tab (Ctrl+Shift+O). A tab already showing it is focused.
        OpenBookmarkManager,
        /// The welcome page (`workspace/welcome.rs`), again, in a tab of its own.
        OpenSetupGuide,
        /// The HTML help in the default browser (F1, `help.rs`).
        OpenHelp,
        /// "Open folders in Tetra", on or off, as the notification area icon's menu has it (#2491).
        ToggleTakeover,
        /// Quits Tetra, the resident one too, as the same menu does (#2491).
        Quit,
        /// Shows Home in this tab (#878; no key by default, as in File Explorer).
        GoHome,
        /// Reads the active pane's status line out to a screen reader (#2206; no key by default).
        ReadStatusLine
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    crate::components::dialog::bind_keys(cx);
    settings_panel::bind_keys(cx);
    #[cfg(windows)]
    uninstall_page::bind_keys(cx);
    crate::net_dialog::bind_keys(cx);
    crate::archive_password::bind_keys(cx);
    crate::favorite_dialog::bind_keys(cx);
    crate::recycle_bin::bind_keys(cx);
    crate::home::bind_keys(cx);
    crate::page_filter::bind_keys(cx);
    let ctx = Some("Workspace");
    cx.bind_keys([
        KeyBinding::new("ctrl-t", OpenPalette, ctx),
        KeyBinding::new("ctrl-n", NewWindow, ctx),
        KeyBinding::new("ctrl-shift-p", OpenCommandPalette, ctx),
        KeyBinding::new("ctrl-shift-a", OpenTabSearch, ctx),
        KeyBinding::new("ctrl-w", CloseTab, ctx),
        KeyBinding::new("ctrl-shift-t", ReopenClosedTab, ctx),
        KeyBinding::new("ctrl-f4", CloseTab, ctx),
        KeyBinding::new("ctrl-tab", NextTab, ctx),
        KeyBinding::new("ctrl-pagedown", NextTab, ctx),
        KeyBinding::new("ctrl-shift-tab", PrevTab, ctx),
        KeyBinding::new("ctrl-pageup", PrevTab, ctx),
        KeyBinding::new("ctrl-shift-s", ToggleSyncBrowsing, ctx),
        KeyBinding::new("ctrl-shift-d", CompareFolders, ctx),
        KeyBinding::new("ctrl-d", AddFavorite, ctx),
        KeyBinding::new("ctrl-shift-w", OpenFolderWatch, ctx),
        KeyBinding::new("f1", OpenHelp, ctx),
    ]);
    crate::watch::bind_keys(cx);
    crate::basket::bind_keys(cx);
    crate::pdf_viewer::bind_keys(cx);
    crate::md_viewer::bind_keys(cx);
    crate::image_viewer::bind_keys(cx);
    crate::office_viewer::bind_keys(cx);
    crate::rename_batch::bind_keys(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-b", ToggleSidebar, ctx),
        KeyBinding::new("ctrl-shift-b", ToggleBookmarksBar, ctx),
        KeyBinding::new("ctrl-shift-e", ToggleFolderTree, ctx),
        KeyBinding::new("ctrl-shift-o", OpenBookmarkManager, ctx),
        KeyBinding::new("f6", sidebar_keys::FocusNextRegion, ctx),
        KeyBinding::new("shift-f6", sidebar_keys::FocusPrevRegion, ctx),
    ]);
    sidebar_keys::bind_keys(cx);
    // Shift+Alt with the arrows moves a favorite or a pinned command, as a drag does (#836).
    crate::key_reorder::bind_keys(cx, "Sidebar", crate::key_reorder::Layout::Tiles);
    crate::key_reorder::bind_keys(cx, "HomePage", crate::key_reorder::Layout::Grid);
    // Settings › Context menu's rows: a pinned command moves, Delete removes a row.
    crate::key_reorder::bind_keys(
        cx,
        menuprefs::ROW_CONTEXT,
        crate::key_reorder::Layout::Column,
    );
    menuprefs::bind_keys(cx);
    // The folder keys also work on the pages that cover a tab (Home, Settings, the Recycle Bin,
    // What's new), which step aside for the folder under them (#77).
    for page in ["HomePage", "SettingsPage", "RecycleBin", "WhatsNewPage"] {
        let page = Some(page);
        cx.bind_keys([
            KeyBinding::new("alt-left", crate::explorer::GoBack, page),
            KeyBinding::new("alt-right", crate::explorer::GoForward, page),
            KeyBinding::new("alt-up", crate::explorer::GoUp, page),
            KeyBinding::new("ctrl-l", crate::explorer::FocusPathBar, page),
            KeyBinding::new("alt-d", crate::explorer::FocusPathBar, page),
            KeyBinding::new("ctrl-f", crate::explorer::FocusFilter, page),
            KeyBinding::new("ctrl-shift-f", crate::explorer::FocusSearch, page),
            KeyBinding::new("ctrl-k", crate::explorer::FocusComputerSearch, page),
        ]);
    }
    // The manager keeps Ctrl+F for its own search box. The other folder keys stay on the folder.
    cx.bind_keys([KeyBinding::new(
        "ctrl-f",
        crate::explorer::FocusFilter,
        Some("BookmarkManager"),
    )]);
    bookmark_manager::bind_keys(cx);
}

struct Pane {
    view: Entity<Explorer>,
    /// Folder this pane last finished opening, to tell what kind of move the next one was
    /// (synchronized browsing repeats it in the other pane).
    last: Option<PathBuf>,
    /// The folder "Open folders in Tetra" opened here after ending File Explorer's launcher (#285),
    /// and the mark's place in order ([`requests::next_early_mark`]), until this side moves
    /// elsewhere or a File Explorer window that came anyway used it ([`Workspace::merge_early`]).
    early: Option<(PathBuf, u64)>,
    _subscriptions: [Subscription; 2],
}

struct Tab {
    /// Stable identity across reorders.
    id: u64,
    /// One pane, or up to four in `grid`.
    panes: Vec<Pane>,
    active_pane: usize,
    /// How `panes` are arranged. Length matches `panes`.
    grid: grid::Grid,
    /// Lock. The stored name stays `pinned`. The lock only keeps the tab from closing
    /// (middle click, close others, close all, Ctrl+W); navigation is unaffected. The menu
    /// says Lock. Locked tabs still sit at the top of the list (always a prefix of
    /// `Workspace::tabs`) and look compact.
    pinned: bool,
    /// Soft row tint, `0xRRGGBB`, or none.
    color: Option<u32>,
    /// The tab's own name, shown instead of its folder's. Kept when the folder changes, when
    /// the tab is split, and when the lock is cleared. `None` shows the folder's name.
    name: Option<String>,
    /// Dual pane: synchronized browsing.
    synced: bool,
    /// Dual pane: folder comparison is on (the marks live on each pane).
    compare: Option<saved::CompareState>,
    /// Panes that came from tabs dragged into this one (`panes::Merged`, #1300), so closing
    /// the split gives those tabs back.
    merged: Vec<panes::Merged>,
}

impl Tab {
    fn view(&self) -> &Entity<Explorer> {
        &self.panes[self.active_pane].view
    }

    const fn is_split(&self) -> bool {
        self.panes.len() > 1
    }

    /// Exactly two panes: copy, move, sync and compare have one other side.
    const fn is_pair(&self) -> bool {
        self.panes.len() == 2
    }

    /// Left column's share of a two-column tab. Any other arrangement paints as an even split
    /// until the grid is drawn.
    fn pair_ratio(&self) -> f32 {
        grid::legacy_ratio(&self.grid).unwrap_or(0.5)
    }

    /// A tab with one pane.
    fn new(pane: Pane) -> Self {
        Self {
            id: tabdrag::next_tab_id(),
            panes: vec![pane],
            active_pane: 0,
            grid: grid::Grid::single(),
            pinned: false,
            color: None,
            name: None,
            synced: false,
            compare: None,
            merged: Vec::new(),
        }
    }
}

thread_local! {
    /// Folder just pinned to the list (tiles were full) and its serial, so the sidebar row flashes
    /// and shows where it went.
    static PIN_FLASH: std::cell::RefCell<Option<(PathBuf, u32)>> =
        const { std::cell::RefCell::new(None) };
    static PIN_FLASH_SERIAL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Flashes this sidebar list row, e.g. after pinning overflowed from the tiles into the list.
pub(crate) fn flash_pin(path: PathBuf) {
    let serial = PIN_FLASH_SERIAL.with(|s| {
        s.set(s.get().wrapping_add(1));
        s.get()
    });
    PIN_FLASH.with(|f| *f.borrow_mut() = Some((path, serial)));
}

/// Animation serial if this row should flash.
pub(crate) fn pin_flash(path: &Path) -> Option<u32> {
    PIN_FLASH.with(|f| {
        f.borrow()
            .as_ref()
            .filter(|(p, _)| p == path)
            .map(|(_, serial)| *serial)
    })
}

/// A tab being dragged. Over another tab it reorders; over the right half of the content area it splits.
#[derive(Clone)]
struct DraggedTab {
    ix: usize,
    title: SharedString,
    /// The page it shows, if it shows one.
    page: Option<crate::assets::Icon>,
    /// The icon of the drive or server its active side is on.
    root: Option<crate::assets::Icon>,
}

impl Render for DraggedTab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Past the window's edge the tab is drawn beside the pointer instead (`tabghost`).
        if tabghost::shown() {
            return div().into_any_element();
        }
        // Over the favorites (the tiles or the list): what dropping there does.
        let pin = pindrop::current(window, cx).map(|_| {
            div()
                .flex()
                .items_center()
                .gap(theme::s_4())
                .pl(theme::s_4())
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(
                    gpui::svg()
                        .path(crate::assets::Icon::Pin.path())
                        .size(theme::icon_sm())
                        .text_color(theme::signal()),
                )
                .child(pindrop::action_label())
        });
        div()
            .h(theme::h_row())
            .px(theme::s_8())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .shadow(theme::elev_float())
            .ui_font()
            .text_size(theme::fs_14())
            .text_color(theme::text())
            .child(sidebar::page_or_root(self.page, self.root))
            .child(self.title.clone())
            .children(pin)
            .into_any_element()
    }
}

/// What a window does once settings are read ([`Workspace::start_from_settings`]); its tabs aren't
/// saved in the session before that, so the last session isn't overwritten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Startup {
    /// Nothing, or done.
    Done,
    /// Opened without a path: go where "New windows open to" says.
    Default,
    /// The first window, opened on a folder before the settings were read, or a window opened for
    /// a search: with "Last tabs" the last session comes back around it, otherwise only the pinned
    /// tabs.
    AroundAsked,
}

/// The window's dividers being dragged. Each drag starts on its divider's press and ends with
/// the drag; the window shows the resize cursor meanwhile.
#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one flag per divider being dragged"
)]
pub(crate) struct Dividers {
    /// Dragging the sidebar edge: the live width is kept in the theme and saved on release.
    pub(crate) sidebar: bool,
    /// The sidebar's dragged width (at 100%, 0 for the default) when the drag of its edge began:
    /// a drag that collapses it keeps that width for when it expands again (#772).
    pub(crate) sidebar_from: f32,
    /// Dragging the tab column's right edge.
    pub(crate) tab_column: bool,
    /// Dragging the folder tree column's right edge.
    pub(crate) folder_tree: bool,
    /// Dragging the bookmarks tree column's outer edge.
    pub(crate) bookmarks_bar: bool,
    /// Dragging the file basket panel's edge (its top edge at the bottom, its left edge
    /// on the right).
    pub(crate) basket: bool,
    /// Dragging a vertical divider between two columns.
    panes: bool,
    /// Dragging a horizontal divider between two rows of one column.
    pane_rows: bool,
}

/// The Ctrl+T palette over the window: the one open (and the window's subscription to it), and
/// a dismissed one fading out.
#[derive(Default)]
pub(crate) struct PaletteOverlay {
    pub(crate) open: Option<(Entity<LocationPalette>, Subscription)>,
    /// The dismissed palette fading out (see `motion::Leaving`).
    closing: Option<crate::motion::Leaving<Entity<LocationPalette>>>,
}

/// The keys an open sidebar, tab or history menu takes while it has the keyboard; any other key
/// closes it first.
/// Nothing in `window` has the keyboard any more, after something had it. In tests that is a
/// failure: whatever took the keyboard away should have put it somewhere (#795). A test that
/// means it (closing what had the keys on purpose) says so with [`allow_focus_loss`].
#[cfg(test)]
pub(crate) fn focus_lost(window: &Window) {
    assert!(
        FOCUS_LOSS_ALLOWED.get(),
        "the keyboard went nowhere in window {:?}: the last step left nothing focused",
        window.window_handle().window_id()
    );
}

/// See the test build's: outside tests the caller puts the keyboard back.
#[cfg(not(test))]
pub(crate) const fn focus_lost(_: &Window) {}

#[cfg(test)]
thread_local! {
    static FOCUS_LOSS_ALLOWED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// For the rest of this test, a window losing the keyboard is not a failure.
#[cfg(test)]
pub(crate) fn allow_focus_loss() {
    FOCUS_LOSS_ALLOWED.set(true);
}

const MENU_KEYS: &[&str] = &[
    "up", "down", "home", "end", "left", "right", "enter", "escape",
];

/// The file basket panel inside a window (`basket_panel.rs`).
#[derive(Default)]
pub(crate) struct BasketPanelState {
    /// Whether it is open (only while its remembered place is a panel).
    pub(crate) open: bool,
    /// A file drag is running while the basket is closed: its button peeks at the
    /// window's bottom centre. Cleared when the drag ends.
    pub(crate) peek: bool,
    /// The panel just opened: it slides in from its edge over `motion::BASE`.
    pub(crate) open_cue: crate::motion::Cue,
    /// The item picked in it, if any.
    pub(crate) selected: std::collections::HashSet<String>,
    /// Its size while its edge is dragged (height at the bottom, width on the
    /// right, at 100% scale); saved to the settings when the drag ends.
    pub(crate) live_size: Option<f32>,
}

pub(crate) struct Workspace {
    services: Services,
    tabs: Vec<Tab>,
    /// The panes drawn in the front tab last frame, so one that went behind is told.
    panes_drawn: Vec<gpui::WeakEntity<crate::explorer::Explorer>>,
    pub(crate) active: usize,
    /// Recently closed tabs, newest last (Ctrl+Shift+T).
    closed: Vec<tabs::ClosedTab>,
    /// The sidebar's own state: trees, menu, scrolling, keyboard, peek (`sidebar.rs` keeps it).
    sidebar: Entity<sidebar::Sidebar>,
    /// The bookmarks bar's menus and edit box (`bookmarks_bar.rs`).
    bookmarks: bookmarks_bar::BookmarksUi,
    /// The file basket panel inside this window (`basket_panel.rs`). The separate
    /// basket window keeps its own pick.
    basket: BasketPanelState,
    /// The window's small menu while open: a heading's or a bar's, a tab's, or the
    /// back or forward history. Drawn in a window of its own, which finds it here (`popup.rs`).
    menu: Option<sidebar::SidebarMenu>,
    /// The submenu open beside one of its rows.
    sub_menu: Option<sidebar::SubMenu>,
    /// The open menu of a folder, a drive or a file outside the file list, which a pane draws.
    place_menu: Option<sidebar::OpenPlaceMenu>,
    /// Where the keyboard was when that menu took it, given back once it closes (#795), and the
    /// menu's own focus, which the keyboard may still be on then.
    menu_return: Option<(gpui::FocusHandle, gpui::FocusHandle)>,
    /// A tab was just split: the new right pane (its view) slides in from the right as it fades in.
    split_cue: (Option<gpui::EntityId>, crate::motion::Cue),
    /// The window a settings dropdown's list was drawn in last frame, drawn again after this one.
    /// The Settings page sets it as it draws; it stays here so the list goes once the page does.
    dropdown_window: Rc<std::cell::Cell<Option<gpui::AnyWindowHandle>>>,
    /// The dividers being dragged: the sidebar's edge and the one between the panes (the line
    /// above the sidebar's tabs is the sidebar's own).
    pub(crate) dividers: Dividers,
    /// Which pane divider is moving: `(row, column or boundary, upper row)`.
    pane_drag_at: Option<(bool, usize, usize)>,
    /// Where each pane of the active tab was drawn, for a badge drag and a tab dropped on an edge.
    pane_slots: Rc<std::cell::RefCell<Vec<Option<gpui::Bounds<gpui::Pixels>>>>>,
    /// A press on a pane number that may become a drag.
    pane_press: Option<pane_drag::PanePress>,
    /// A tab held over another tab's edge, ready to dock there.
    pub(crate) tab_merge: Option<pane_drag::TabMerge>,
    /// A tab that flashes once (its id, and a serial so each flash animates anew): the folder a
    /// middle click asked for is already open there.
    tab_flash: Option<(u64, u32)>,
    /// Tabs opened in the background from the active tab's content, as a browser's "opener" run:
    /// the tab they were opened from and the last of them, so the next goes right after it. Cleared
    /// when another tab is shown.
    opener_run: Option<(u64, u64)>,
    /// The Ctrl+T palette, open or fading out.
    pub(crate) palette: PaletteOverlay,
    /// The network sign-in dialog and the archive password dialog (`dialogs.rs` keeps them).
    dialogs: dialogs::Dialogs,
    /// The pages open in this window's tabs: Home, Settings, Recycle Bin, What's new
    /// (`pages.rs` keeps them).
    pages: pages::Pages,
    /// What this window does once settings load.
    startup: Startup,
    /// Opened at the default place, before the settings were read: they say where it goes.
    opened_before_settings: bool,
    /// Opened on a folder asked for (on the command line, by another program): a first run's
    /// welcome page opens in a tab beside it instead of over it.
    opened_on_folder: bool,
    /// Where the title row above the panes was laid out (the active pane draws it).
    title_layout: crate::explorer::TitleLayout,
    /// Mouse buttons pressed in this window, to end presses whose release went elsewhere.
    held_buttons: crate::press_guard::HeldButtons,
    /// A finger pressed and held on a touch screen, working as the mouse (#378).
    touch_hold: crate::touch_hold::TouchHold,
    /// The dragged tab beside the pointer once it is outside the window.
    tab_ghost: Option<tabghost::TabGhost>,
    /// The tab being dragged, and the animation and hit testing that reorder the tabs
    /// (`tabdrag.rs` keeps it; the favorites' drag is the sidebar's).
    tab_drag: tabdrag::TabDrag,
    /// Where the tabs were drawn last, for a tab dropped here from another window.
    tab_layout: Rc<std::cell::RefCell<tabmove::TabLayoutCache>>,
    /// Tabs on top: the strip's scroll and hover (`tabstrip.rs` keeps it).
    strip: tabstrip::Strip,
    /// The title-bar menu editor while it is open (`toolbar_editor.rs`).
    toolbar_editor: Option<toolbar_editor::ToolbarEditor>,
    /// Redraws when the shared state the window draws from changes (any window may change it):
    /// the shelf, the saved workspaces (the sidebar and Ctrl+T), the preview's width, the update
    /// notice.
    _redraw: Vec<Subscription>,
    last_viewport_width: gpui::Pixels,
    /// What the window's title was last set to: it follows the active tab, so it's kept per
    /// window, not per pane.
    window_title: String,
    /// The active tab's shared preview at the last render (split view with the preview on).
    shared_preview: Option<crate::explorer::SharedPreview>,
    /// What the active tab showed last frame, as the place that takes the keyboard there (the
    /// page's, or the list's): when it gives way to another with the keyboard on it, the
    /// keyboard follows ([`Self::keys_follow_content`]).
    content_keys: Option<gpui::FocusHandle>,
    _appearance: Subscription,
    /// Rechecks network folders when Arke regains focus.
    _activation: Subscription,
    /// Any key in this window closes the sidebar, tab or history menu, wherever the focus is.
    _menu_keys: Subscription,
    /// Nothing left with the keyboard: it goes back where it can (`focus_lost`).
    _focus_lost: Subscription,
    _settings: Subscription,
    /// What the sidebar asks of the window.
    _sidebar_events: Subscription,
    /// Back and forward across tabs.
    nav: nav::NavState,
    /// What this window last saved of its tabs and place (`save_session_if_changed`,
    /// `remember_bounds`).
    session: session_save::SessionSave,
    /// While a restored session's panes are created, a missing folder falls back.
    restoring: std::cell::Cell<bool>,
    /// Where a press on the logo's manual drag area (`drag_area_quiet`) began, until it
    /// moves far enough to move the window or is released. Kept on the window, not in
    /// the element: the press itself can cause a re-render, and a press position kept in
    /// the element's closures would be lost with the old element.
    title_drag_press: Option<gpui::Point<gpui::Pixels>>,
    /// Look version this window last rendered ([`theme::look`]).
    look_seen: u32,
    /// How this window's start is timed; handed to the pane its first frame shows.
    start_clock: StartClock,
    /// What "Read status line" said last (`status_read.rs`).
    status_said: status_read::StatusSaid,
}

impl Workspace {
    /// Rechecks disk space in every tab's sidebar; each tab has its own place list.
    pub(crate) fn refresh_disk_space(&self, cx: &App) {
        for tab in &self.tabs {
            for pane in &tab.panes {
                pane.view.read(cx).refresh_disk_space();
            }
        }
    }

    /// Reads the places once for every pane of this window.
    pub(crate) fn reload_all_places(&self, cx: &App) {
        crate::explorer::reload_places_of(self.places_targets(cx));
    }

    /// Where each pane of this window takes a list of places.
    pub(crate) fn places_targets(&self, cx: &App) -> Vec<crate::explorer::PlacesTarget> {
        self.tabs
            .iter()
            .flat_map(|tab| &tab.panes)
            .map(|pane| pane.view.read(cx).places_target())
            .collect()
    }
}

impl Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "one initializer per field of the window's state"
    )]
    pub(crate) fn new(
        services: Services,
        start_path: PathBuf,
        start_default: bool,
        restore: Option<crate::settings::Session>,
        bench: Option<Bench>,
        started_at: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // Mode priority: ARKE_THEME (for screenshots and tests), then settings, then system.
        apply_theme(window, cx);
        let appearance =
            cx.observe_window_appearance(window, move |this: &mut Self, window, cx| {
                this.sync_look(window, cx);
                window.refresh();
                cx.notify();
            });
        // Any key closes the sidebar, tab or history menu first: what it does (Ctrl+W, Alt+Left,
        // Backspace) may change the tabs or history the menu's rows point at. Taken before the key
        // is dispatched, so it also works with the focus outside the workspace's elements.
        let this_window = window.window_handle();
        let weak = cx.entity().downgrade();
        let menu_keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() != this_window {
                return;
            }
            // Esc during a drag cancels it; spring-opened folders go back to where they were.
            // Taken here, before the list's or a menu's own Esc binding can take the key.
            if event.keystroke.key == "escape" && cx.has_active_drag() {
                // Live reorders go back to how they were when the drag started.
                let _ = weak.update(cx, Self::cancel_reorders);
                crate::explorer::stop_drag(window, cx);
                window.refresh();
                cx.stop_propagation();
                return;
            }
            // Ctrl, Shift or Alt pressed and let go on its own runs nothing, so the menu stays, as
            // the file list's does: a screen reader user presses Ctrl to quiet the speech (#795).
            if event.keystroke.is_modifier_key() {
                return;
            }
            // The window may be closing; then there is no menu to close. A menu with the keys
            // keeps its own (#795): the arrows, Enter and Esc walk, run and close it, and a
            // letter or digit runs the row it is the access key of.
            let key = event.keystroke.key.as_str();
            let mut chars = key.chars();
            let letter =
                matches!((chars.next(), chars.next()), (Some(c), None) if c.is_alphanumeric());
            let own_key =
                (MENU_KEYS.contains(&key) || letter) && !event.keystroke.modifiers.modified();
            let _ = weak.update(cx, |this, cx| {
                // The title-bar editor takes Escape while it is open (`toolbar_editor.rs`).
                if this.toolbar_editor_key(&event.keystroke, window, cx) {
                    cx.stop_propagation();
                    return;
                }
                if own_key && this.menu_has_keys(window, cx) {
                    return;
                }
                if this.menu.take().is_some() {
                    cx.notify();
                }
            });
        });
        // The control with the keyboard went away (replaced, closed, collapsed) and left nothing
        // focused: Tab and the shortcuts would have nowhere to start, and a screen reader says
        // nothing. The keyboard goes to the nearest place that is still there, else the folder
        // (#795). Tests fail instead (`focus_lost`), so each case gets its proper place.
        let focus_lost = cx.on_focus_lost(window, |this: &mut Self, window, cx| {
            let near = window.focus_lost_restore_target(cx);
            // A control that went away inside the page shown (a status line's Fix once fixed)
            // leaves the keyboard on the page, as a dialog keeps it: Tab goes on from there.
            if let Some(near) = near.as_ref()
                && this.page_focus(cx).as_ref() == Some(near)
            {
                window.focus(near, cx);
                return;
            }
            focus_lost(window);
            match near {
                Some(near) => window.focus(&near, cx),
                None => this.focus_active(window, cx),
            }
        });
        // On window activation, recheck visible network folders once. No polling; watchers cover the rest.
        let activation = cx.observe_window_activation(window, |this: &mut Self, window, cx| {
            if !window.is_window_active() {
                // Told after the window taking over was activated: none of Arke's is active
                // when another program came in front, and the session is saved then (not when
                // moving between Arke's own windows).
                if cx.active_window().is_none() {
                    crate::session_state::save_soon(cx);
                }
                return;
            }
            crate::session::activated(window.window_handle(), cx);
            crate::platform::sys::sync_ui_settings(cx);
            // "Follow Windows" accent: the system color may have just changed.
            this.sync_look(window, cx);
            this.recycle_refresh(cx);
            // Windows' recent files and Quick Access's pins are read again only when they changed
            // since they were (`recent_watch.rs`), not at every activation.
            crate::recent_watch::start(&this.services, cx);
            this.home_refresh(cx);
            // A drive may have come or gone without a notice (#1782).
            crate::drive_check::check(&this.services.shell, cx);
            // A folder pinned to Quick Access in File Explorer shows up in the favorites (#45).
            if crate::recent_watch::pins_unread(cx) {
                let places = this.active_view().read(cx).places.to_vec();
                crate::quick_access::refresh(&this.services.shell, places, cx);
            }
            // Another program may have added or deleted files.
            this.refresh_disk_space(cx);
            // Shelf items may have been moved or deleted outside Arke.
            let fs = Arc::clone(&this.services.fs);
            crate::shelf::ShelfStore::global(cx).update(cx, |s, cx| s.recheck(fs, cx));
            // Global search: probe network locations that were unreachable last time.
            if let Some(global) = crate::global_search::GlobalSearch::global(cx) {
                global.update(cx, super::global_search::GlobalSearch::recheck_network);
            }
            if let Some(tab) = this.tabs.get(this.active) {
                for pane in &tab.panes {
                    pane.view.read(cx).recheck_network();
                }
            }
        });
        // Repaint when settings change (pins, favorites, tab layout, ...).
        let store = SettingsStore::global(cx);
        let settings = cx.observe_in(&store, window, |this: &mut Self, store, window, cx| {
            this.sync_look(window, cx);
            this.start_from_settings(&store, window, cx);
            this.sync_nav_buttons(cx);
            this.tree_rehide(cx);
            this.check_pinned_leaves(cx);
            cx.notify();
        });
        let mut redraw = crate::redraw::follow(
            Stores::SHELF | Stores::PREFS | Stores::UPDATE | Stores::ADMIN_PROGRAMS,
            cx,
        );
        // Quick Access pins arrive after the window is up; the bookmarks bar draws them.
        redraw.push(cx.observe_global::<crate::quick_access::Pins>(|_, cx| cx.notify()));
        // Remember window position and size as they change (in memory, `session_state.rs`).
        let bounds = cx.observe_window_bounds(window, |_: &mut Self, window, cx| {
            Self::remember_bounds(window, cx);
        });
        // The sidebar's state is its own; what it asks of the window comes as events.
        let this_ws = cx.entity().downgrade();
        let sidebar = cx.new(|cx| sidebar::Sidebar::new(this_ws, cx));
        let sidebar_events = cx.subscribe_in(&sidebar, window, Self::on_sidebar_event);
        let mut this = Self {
            closed: Vec::new(),
            services,
            tabs: Vec::new(),
            panes_drawn: Vec::new(),
            active: 0,
            sidebar,
            bookmarks: bookmarks_bar::BookmarksUi::default(),
            basket: BasketPanelState::default(),
            menu: None,
            sub_menu: None,
            place_menu: None,
            menu_return: None,
            split_cue: (None, crate::motion::Cue::default()),
            dropdown_window: Rc::default(),
            tab_flash: None,
            opener_run: None,
            palette: PaletteOverlay::default(),
            dialogs: dialogs::Dialogs::default(),
            pages: pages::Pages::default(),
            startup: if start_default {
                Startup::Default
            } else {
                Startup::Done
            },
            opened_before_settings: bench.is_none() && !store.read(cx).loaded,
            opened_on_folder: false,
            dividers: Dividers::default(),
            pane_drag_at: None,
            pane_slots: Rc::default(),
            pane_press: None,
            tab_merge: None,
            title_layout: crate::explorer::TitleLayout::default(),
            held_buttons: crate::press_guard::HeldButtons::default(),
            touch_hold: crate::touch_hold::TouchHold::default(),
            tab_ghost: None,
            tab_drag: tabdrag::TabDrag::default(),
            tab_layout: Rc::default(),
            strip: tabstrip::Strip::default(),
            toolbar_editor: None,
            _redraw: redraw,
            last_viewport_width: crate::theme::scaled_px(1200.),
            window_title: String::new(),
            shared_preview: None,
            content_keys: None,
            _appearance: appearance,
            _activation: activation,
            _menu_keys: menu_keys,
            _focus_lost: focus_lost,
            _settings: settings,
            _sidebar_events: sidebar_events,
            nav: nav::NavState::default(),
            session: session_save::SessionSave::new(bounds, cx),
            restoring: std::cell::Cell::new(false),
            title_drag_press: None,
            look_seen: theme::look(),
            start_clock: StartClock::for_window(started_at),
            status_said: status_read::StatusSaid::default(),
        };
        if restore.is_some() {
            this.restoring.set(true);
        }
        let pane = this.make_pane(start_path, bench, started_at, window, cx);
        this.tabs.push(Tab::new(pane));
        if let Some(session) = restore {
            this.restore_session(&session, window, cx);
        }
        this.restoring.set(false);
        // Settings may already be read (a resident Arke), or finish reading before the observer
        // above was in place: then no notification comes, and the window would stay on the user
        // folder whatever Startup says (#116). Check once now; the observer covers a later read.
        if this.startup == Startup::Default {
            cx.defer_in(window, |this, window, cx| {
                let store = SettingsStore::global(cx);
                this.start_from_settings(&store, window, cx);
            });
        }
        // The folders pinned to the sidebar's list are checked for subfolders (#1585), once the
        // settings are there.
        cx.defer_in(window, |this, _, cx| this.check_pinned_leaves(cx));
        // The first switch to another tab is a step back to this one.
        this.note_active(cx);
        // Screenshots and manual checks: ARKE_DEBUG_OPEN=toolbar-editor opens the title-bar
        // editor as soon as the window is up. Debug builds only, so release builds carry
        // no trace of it (`toolbar_editor::debug_open_requested`).
        #[cfg(debug_assertions)]
        if toolbar_editor::debug_open_requested(std::env::var("ARKE_DEBUG_OPEN").ok().as_deref()) {
            cx.defer_in(window, |this, window, cx| {
                this.open_title_menu_editor(window, cx);
            });
        }
        // ARKE_DEBUG_OPEN=tab-search opens the tab search for screenshots.
        #[cfg(debug_assertions)]
        if std::env::var("ARKE_DEBUG_OPEN").ok().as_deref() == Some("tab-search") {
            cx.defer_in(window, |this, window, cx| {
                this.open_tab_search(&OpenTabSearch, window, cx);
            });
        }
        // ARKE_DEBUG_OPEN=help opens the HTML help for screenshots.
        #[cfg(debug_assertions)]
        if std::env::var("ARKE_DEBUG_OPEN").ok().as_deref() == Some("help") {
            cx.defer_in(window, |_, _, cx| crate::help::open(cx));
        }
        #[cfg(debug_assertions)]
        if bookmark_manager::debug_open_pc_requested(
            std::env::var("ARKE_DEBUG_OPEN").ok().as_deref(),
        ) {
            cx.defer_in(window, |this, window, cx| {
                this.debug_open_manager_pc(window, cx);
            });
        }
        // Help screenshots: the other ARKE_DEBUG_OPEN values (gear menu, context menus, search,
        // and so on). Registered after startup navigation, same as the hooks above. Debug builds
        // only (`debug_open`).
        #[cfg(debug_assertions)]
        debug_open::schedule(window, cx);
        this
    }

    /// Active pane of each tab.
    #[cfg(test)]
    pub(crate) fn tab_views(&self) -> impl Iterator<Item = &Entity<Explorer>> {
        self.tabs.iter().map(Tab::view)
    }

    /// Tests: the active tab's shared preview at the last render.
    #[cfg(test)]
    pub(crate) const fn shared_preview_for_test(&self) -> Option<crate::explorer::SharedPreview> {
        self.shared_preview
    }

    /// All panes of the active tab.
    #[cfg(test)]
    pub(crate) fn pane_views(&self) -> Vec<Entity<Explorer>> {
        self.tabs[self.active]
            .panes
            .iter()
            .map(|p| p.view.clone())
            .collect()
    }

    pub(crate) fn active_pane(&self) -> usize {
        self.tabs[self.active].active_pane
    }

    pub(crate) fn active_view(&self) -> &Entity<Explorer> {
        self.tabs[self.active].view()
    }

    /// The folder the active pane is showing, when it is a real folder. A page (Home, Settings,
    /// the Recycle Bin), a search, a shell place and a remote path are not.
    pub(crate) fn watchable_folder(&self, cx: &App) -> Option<PathBuf> {
        let view = self.active_view();
        if self.page_icon(view.entity_id()).is_some() {
            return None;
        }
        let explorer = view.read(cx);
        if explorer.search_place().is_some() {
            return None;
        }
        let path = explorer.current_path()?;
        if arke_core::site::off_disk(path) {
            return None;
        }
        crate::watch::is_watchable(path).then(|| path.to_path_buf())
    }

    /// Tab and pane index of this `Explorer`.
    pub(super) fn locate(&self, view: &Entity<Explorer>) -> Option<(usize, usize)> {
        self.tabs.iter().enumerate().find_map(|(t, tab)| {
            tab.panes
                .iter()
                .position(|p| p.view == *view)
                .map(|pane| (t, pane))
        })
    }

    fn make_pane(
        &mut self,
        path: PathBuf,
        bench: Option<Bench>,
        started_at: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Pane {
        let services = self.services.clone();
        // The sidebar and Home draw the active tab's places: a new tab starts with the ones
        // already known, not an empty list that shows for the frames until its own load ends
        // (#588).
        let known = self
            .tabs
            .get(self.active)
            .and_then(|tab| tab.panes.get(tab.active_pane))
            .map(|pane| Arc::clone(&pane.view.read(cx).places));
        let restore = self.restoring.get();
        let view = cx.new(|cx| {
            let mut explorer =
                Explorer::new(services, path, bench, started_at, restore, window, cx);
            if let Some(known) = known {
                explorer.set_places(known);
            }
            explorer
        });
        let events = cx.subscribe_in(&view, window, Self::on_explorer_event);
        // Tab titles and the sidebar follow the current folder.
        let observe = cx.observe(&view, |_, _, cx| cx.notify());
        Pane {
            view,
            last: None,
            early: None,
            _subscriptions: [events, observe],
        }
    }

    /// Tabs are on top (setting).
    fn horizontal_tabs(cx: &App) -> bool {
        cx.try_global::<crate::settings::GlobalSettings>()
            .is_some_and(|g| g.0.read(cx).settings.tab_layout == TabLayout::Horizontal)
    }
}

fn home() -> PathBuf {
    crate::platform::paths::home()
}

/// Window drag area (the system handles double click to maximize); right click opens Arke's window menu.
fn drag_area(id: &'static str, cx: &mut Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    drag_area_of(id, cx.entity().downgrade())
}

/// [`drag_area`] of window `ws`, for what draws itself apart from the window (the sidebar).
fn drag_area_of(id: &'static str, ws: gpui::WeakEntity<Workspace>) -> gpui::Stateful<gpui::Div> {
    drag_area_opening(id, ws, Workspace::open_window_menu)
}

/// Maximizes the window, or restores it to its previous size when it is maximized:
/// what a double click on the title bar does. The caption button's restore path,
/// since `zoom_window` only maximizes on Windows.
fn toggle_maximized(window: &Window) {
    if window.is_maximized() {
        match Explorer::owner_from(window) {
            Some(hwnd) => crate::platform::sys::restore_window(hwnd),
            // No native handle to restore by: zoom toggles there.
            None => window.zoom_window(),
        }
    } else {
        window.zoom_window();
    }
}

/// The logo in the title row: it still moves the window, and a right click opens nothing.
/// Not a `WindowControlArea::Drag` area: that is `HTCAPTION`, and Windows answers a right
/// click there with its own (empty) system menu no matter what the app does with the event.
/// The drag is started by hand instead, and a double click still maximizes or restores,
/// as on the system's caption. `zoom_window` alone only maximizes on Windows
/// (`SW_MAXIMIZE`), so a maximized window is restored the way the caption button does
/// it. Where the press began is kept on the window (`Workspace::title_drag_press`): the
/// press itself re-renders (the element's active state), so a position kept in these
/// closures would be gone before the first move arrives, and the drag would never start.
/// Occluded, so the empty stretch beside the brand takes the press itself instead of
/// letting it fall to whatever is drawn under the title row.
fn drag_area_quiet(id: &'static str, ws: gpui::WeakEntity<Workspace>) -> gpui::Stateful<gpui::Div> {
    let down = ws.clone();
    let moved = ws.clone();
    div()
        .id(id)
        .occlude()
        .on_mouse_down(
            gpui::MouseButton::Left,
            move |e: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
                let _ = down.update(cx, |this, cx| {
                    this.title_drag_press = Some(e.position);
                    let view = this.active_view().clone();
                    view.update(cx, |v, cx| v.cancel_path_edit(window, cx));
                });
            },
        )
        .on_mouse_move(
            move |e: &gpui::MouseMoveEvent, window: &mut Window, cx: &mut App| {
                let start = moved
                    .update(cx, |this, _| {
                        if e.pressed_button != Some(gpui::MouseButton::Left) {
                            this.title_drag_press = None;
                        }
                        this.title_drag_press
                    })
                    .ok()
                    .flatten();
                let Some(start) = start else {
                    return;
                };
                let delta = e.position - start;
                let threshold = cx.drag_threshold();
                if delta.x.abs() <= threshold.width && delta.y.abs() <= threshold.height {
                    return;
                }
                let _ = moved.update(cx, |this, _| this.title_drag_press = None);
                window.start_window_move();
            },
        )
        .on_mouse_up(
            gpui::MouseButton::Left,
            move |e: &gpui::MouseUpEvent, window: &mut Window, cx: &mut App| {
                let _ = ws.update(cx, |this, _| this.title_drag_press = None);
                if e.click_count == 2 {
                    toggle_maximized(window);
                }
            },
        )
        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
}

/// The tab strip's own row after its tabs: a drag area whose right click is the window menu with
/// "Edit layout…" at its end, so the editor is reachable from a place that can't be hidden.
fn strip_drag_area(cx: &mut Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    drag_area_opening(
        "strip-drag",
        cx.entity().downgrade(),
        Workspace::open_strip_menu,
    )
}

/// What a right click on a drag area opens: the menu at the pointer.
type OpenMenu = fn(&mut Workspace, gpui::Point<gpui::Pixels>, &Window, &mut Context<Workspace>);

/// A window drag area whose right click opens a menu with `open`.
fn drag_area_opening(
    id: &'static str,
    ws: gpui::WeakEntity<Workspace>,
    open: OpenMenu,
) -> gpui::Stateful<gpui::Div> {
    let up = ws.clone();
    div()
        .id(id)
        .caption_area(WindowControlArea::Drag)
        // Clicking empty title bar space ends path editing without blocking the window drag.
        .on_mouse_down(
            gpui::MouseButton::Left,
            move |_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App| {
                let _ = ws.update(cx, |this, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |v, cx| v.cancel_path_edit(window, cx));
                });
            },
        )
        .on_mouse_up(
            gpui::MouseButton::Right,
            move |e: &gpui::MouseUpEvent, window: &mut Window, cx: &mut App| {
                let _ = up.update(cx, |this, cx| {
                    open(this, e.position, window, cx);
                });
            },
        )
}

impl Focusable for Workspace {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.page_focus(cx)
            .unwrap_or_else(|| self.active_view().read(cx).focus_handle(cx))
    }
}

//! Help-capture hooks. `ARKE_DEBUG_OPEN` opens one UI state after the window is up, by the same
//! paths a key or a click uses. This module is compiled only for debug builds, so a release
//! build has none of these names.
//!
//! The four older values (`toolbar-editor`, `tab-search`, `help`, `bookmark-manager-pc`) stay
//! in their own hooks. Anything else, including an empty or unknown value, is ignored.

use std::time::Duration;

use gpui::{Context, Window, point, px};

use super::{OpenBookmarkManager, OpenCommandPalette, OpenSettings, Workspace};
use crate::explorer::Explorer;

/// How long to wait between checks while a folder list or the tag catalog is still loading.
const POLL: Duration = Duration::from_millis(50);
/// About three seconds, then the hook opens with whatever has loaded.
const TRIES: u32 = 60;

/// One capture state. The name is the `ARKE_DEBUG_OPEN` value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    GearMenu,
    ContextMenu,
    ContextMenuMore,
    TagMenu,
    ConvertMenu,
    ConvertPdfDialog,
    ConvertPagesDialog,
    Compress,
    CompressZip,
    CompressSevenZip,
    CompressTarGz,
    TabMenu,
    FavoritesManager,
    FavoritePopup,
    Settings,
    SettingsMenuOrder,
    SettingsOpenFiles,
    Search,
    TagSearch,
    CommandPalette,
    BatchRename,
    Properties,
    QuickLook,
    PdfViewer,
    MarkdownViewer,
    Home,
    Basket,
    BasketPeek,
    Watch,
    Onboarding,
    SplitDropTint,
}

/// The capture `ARKE_DEBUG_OPEN` asks for, or `None` when the value is absent, empty, unknown,
/// or one of the older hooks.
fn parse(value: Option<&str>) -> Option<Target> {
    let target = match value? {
        "gear-menu" => Target::GearMenu,
        "context-menu" => Target::ContextMenu,
        "context-menu-more" => Target::ContextMenuMore,
        "tag-menu" => Target::TagMenu,
        "convert-menu" => Target::ConvertMenu,
        "convert-pdf-dialog" => Target::ConvertPdfDialog,
        "convert-pages-dialog" => Target::ConvertPagesDialog,
        "compress" => Target::Compress,
        "compress-zip" => Target::CompressZip,
        "compress-7z" => Target::CompressSevenZip,
        "compress-tar-gz" => Target::CompressTarGz,
        "tab-menu" => Target::TabMenu,
        "favorites-manager" => Target::FavoritesManager,
        "favorite-popup" => Target::FavoritePopup,
        "settings" => Target::Settings,
        "settings-menu-order" => Target::SettingsMenuOrder,
        "settings-open-files" => Target::SettingsOpenFiles,
        "search" => Target::Search,
        "tag-search" => Target::TagSearch,
        "command-palette" => Target::CommandPalette,
        "batch-rename" => Target::BatchRename,
        "properties" => Target::Properties,
        "quick-look" => Target::QuickLook,
        "pdf-viewer" => Target::PdfViewer,
        "markdown-viewer" => Target::MarkdownViewer,
        "home" => Target::Home,
        "basket" => Target::Basket,
        "basket-peek" => Target::BasketPeek,
        "watch" => Target::Watch,
        "onboarding" => Target::Onboarding,
        "split-drop-tint" => Target::SplitDropTint,
        _ => return None,
    };
    Some(target)
}

/// Reads `ARKE_DEBUG_OPEN` (and `ARKE_DEBUG_QUERY`) and opens that state once the window's
/// startup navigation has run. No-op for any value this module does not own.
pub(super) fn schedule(window: &mut Window, cx: &mut Context<Workspace>) {
    let raw = std::env::var("ARKE_DEBUG_OPEN").ok();
    let Some(target) = parse(raw.as_deref()) else {
        return;
    };
    let query = std::env::var("ARKE_DEBUG_QUERY")
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty());
    if let Some(name) = raw.as_deref() {
        log::info!("debug open: {name}");
    }
    // Startup navigation (a path argument, session restore) can replace the first pane after
    // the constructor; wait for it to settle so the hook acts on the pane the user would see.
    cx.spawn_in(window, async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(1500))
            .await;
        let _ = this.update_in(cx, move |this, window, cx| {
            this.open_capture(target, query, window, cx);
        });
    })
    .detach();
}

impl Workspace {
    fn open_capture(
        &mut self,
        target: Target,
        query: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            Target::GearMenu => self.open_gear_menu(window, cx),
            Target::TabMenu => self.open_active_tab_menu(cx),
            Target::FavoritesManager => {
                self.open_bookmark_manager(&OpenBookmarkManager, window, cx);
            }
            Target::FavoritePopup => self.open_favorite(window, cx),
            Target::Settings => self.open_settings(&OpenSettings, window, cx),
            Target::SettingsMenuOrder => self.open_menu_order(window, cx),
            Target::SettingsOpenFiles => self.open_open_files(window, cx),
            Target::CommandPalette => self.open_command_palette(&OpenCommandPalette, window, cx),
            Target::Home => self.open_home(false, window, cx),
            Target::Basket => self.show_file_basket(cx),
            // The closed basket's peek button, held up with no drag behind it.
            Target::BasketPeek => {
                self.basket.peek = true;
                cx.notify();
            }
            Target::Watch => self.open_watch(cx),
            Target::Onboarding => self.open_welcome(true, None, window, cx),
            Target::SplitDropTint => self.open_split_drop_tint(window, cx),
            Target::Search => self.with_pane(window, cx, |explorer, window, cx| {
                explorer.debug_open_search(query.as_deref(), window, cx);
            }),
            Target::TagSearch => Self::open_tag_search_later(query, window, cx),
            Target::ContextMenu
            | Target::ContextMenuMore
            | Target::TagMenu
            | Target::ConvertMenu
            | Target::ConvertPdfDialog
            | Target::ConvertPagesDialog
            | Target::Compress
            | Target::CompressZip
            | Target::CompressSevenZip
            | Target::CompressTarGz
            | Target::BatchRename
            | Target::Properties
            | Target::QuickLook
            | Target::PdfViewer
            | Target::MarkdownViewer => self.open_after_listing(target, query, window, cx),
        }
    }

    /// Another tab held over the active pane's bottom edge, so the split drop tint shows
    /// where the new pane would open. A second tab on the same folder stands in for the
    /// dragged one when the window has only one.
    fn open_split_drop_tint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.len() < 2 {
            let path = self
                .active_view()
                .read(cx)
                .display_path()
                .map_or_else(super::home, std::path::Path::to_path_buf);
            let at = self.tabs.len();
            self.open_tab(path, at, false, window, cx);
        }
        let from = (0..self.tabs.len())
            .find(|&ix| ix != self.active)
            .unwrap_or(0);
        if self.tabs.get(from).is_none_or(|tab| tab.panes.len() != 1)
            || self.tabs[self.active].panes.len() >= super::grid::MAX_PANES
        {
            log::info!("debug open: split drop tint has no tab to dock");
            return;
        }
        self.tab_drag.tab = Some(from);
        self.tab_merge = Some(super::pane_drag::TabMerge {
            from,
            pane: 0,
            zone: super::grid::Zone::Bottom,
        });
        cx.notify();
    }

    /// The gear menu, near the top-right, so it opens downward and Help stays on screen.
    fn open_gear_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let size = window.viewport_size();
        let x = (size.width - px(280.)).max(px(8.));
        self.open_settings_menu(point(x, px(36.)), cx);
    }

    fn open_favorite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_view().read(cx).favorite_target().is_none() {
            log::info!("debug open: favorite popup has no folder or selection");
            return;
        }
        self.open_favorite_dialog(window, cx);
    }

    fn open_menu_order(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(&OpenSettings, window, cx);
        let Some(page) = self.pages.settings.as_ref() else {
            log::info!("debug open: settings did not open");
            return;
        };
        page.panel.update(
            cx,
            super::settings_panel::SettingsPanel::debug_show_menu_order,
        );
    }

    /// The watch window, then the current folder when it can be watched (the "this folder" button).
    fn open_open_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_settings(&OpenSettings, window, cx);
        let Some(page) = self.pages.settings.as_ref() else {
            log::info!("debug open: settings did not open");
            return;
        };
        page.panel.update(
            cx,
            super::settings_panel::SettingsPanel::debug_show_open_files,
        );
    }

    fn open_watch(&mut self, cx: &mut Context<Self>) {
        crate::watch::open(cx);
        let Some(path) = self.watchable_folder(cx) else {
            log::info!("debug open: watch window open, no current folder to add");
            return;
        };
        let text = path.to_string_lossy().into_owned();
        crate::watch::WatchStore::global(cx).update(cx, |store, cx| store.add_folder(&text, cx));
    }

    fn open_tag_search_later(query: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        defer_until(
            window,
            cx,
            |cx| {
                cx.update(|_, app| !crate::tags::all_tags(app).is_empty())
                    .unwrap_or(true)
            },
            move |this, window, cx| {
                if crate::tags::all_tags(cx).is_empty() {
                    log::info!("debug open: no tags loaded; opening the tag search anyway");
                }
                this.with_pane(window, cx, |explorer, window, cx| {
                    explorer.debug_open_tag_search(query.as_deref(), window, cx);
                });
            },
        );
    }

    fn open_after_listing(
        &mut self,
        target: Target,
        query: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.active_view().downgrade();
        defer_until(
            window,
            cx,
            move |cx| {
                view.update(cx, |explorer, _| explorer.debug_listing_ready())
                    .unwrap_or(true)
            },
            move |this, window, cx| this.open_listed(target, query.as_deref(), window, cx),
        );
    }

    fn open_listed(
        &mut self,
        target: Target,
        query: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.active_view().read(cx).debug_listing_ready() {
            log::info!("debug open: the folder list was still loading; opening with what is there");
        }
        self.with_pane(window, cx, |explorer, window, cx| match target {
            Target::ContextMenu => explorer.debug_open_context_menu(window, cx),
            Target::ContextMenuMore => explorer.debug_open_context_more(window, cx),
            Target::TagMenu => explorer.debug_open_tag_menu(window, cx),
            Target::ConvertMenu => explorer.debug_open_convert_menu(window, cx),
            Target::ConvertPdfDialog => explorer.debug_open_convert_pdf(window, cx),
            Target::ConvertPagesDialog => explorer.debug_open_convert_pages(window, cx),
            Target::Compress => explorer.debug_open_compress(
                crate::explorer::compress_dialog::CompressFormat::Zip,
                false,
                window,
                cx,
            ),
            Target::CompressZip => explorer.debug_open_compress(
                crate::explorer::compress_dialog::CompressFormat::Zip,
                true,
                window,
                cx,
            ),
            Target::CompressSevenZip => explorer.debug_open_compress(
                crate::explorer::compress_dialog::CompressFormat::SevenZip,
                true,
                window,
                cx,
            ),
            Target::CompressTarGz => explorer.debug_open_compress(
                crate::explorer::compress_dialog::CompressFormat::TarGz,
                true,
                window,
                cx,
            ),
            Target::BatchRename => explorer.debug_open_batch_rename(query, cx),
            Target::Properties => explorer.debug_open_properties(window, cx),
            Target::QuickLook => explorer.debug_open_quick_look(cx),
            Target::PdfViewer => explorer.debug_open_pdf_viewer(cx),
            Target::MarkdownViewer => explorer.debug_open_markdown_viewer(cx),
            Target::GearMenu
            | Target::TabMenu
            | Target::FavoritesManager
            | Target::FavoritePopup
            | Target::Settings
            | Target::SettingsMenuOrder
            | Target::SettingsOpenFiles
            | Target::Search
            | Target::TagSearch
            | Target::CommandPalette
            | Target::Home
            | Target::Basket
            | Target::BasketPeek
            | Target::Watch
            | Target::Onboarding
            | Target::SplitDropTint => {}
        });
    }

    /// Runs `apply` on the active pane. A missing pane is logged; it does not panic.
    fn with_pane(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        apply: impl FnOnce(&mut Explorer, &mut Window, &mut Context<Explorer>),
    ) {
        // A weak handle cannot find this pane's window (it is not the window root), so the
        // caller hands its window in and the strong handle updates with it.
        let view = self.active_view().clone();
        view.update(cx, |explorer, cx| apply(explorer, window, cx));
    }
}

/// Waits until `ready`, at least one poll, then runs `then` on the window. Gives up after
/// [`TRIES`] and runs `then` anyway. The first wait keeps this off the update that scheduled it.
fn defer_until(
    window: &mut Window,
    cx: &mut Context<Workspace>,
    mut ready: impl FnMut(&mut gpui::AsyncWindowContext) -> bool + 'static,
    then: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static,
) {
    cx.spawn_in(window, async move |this, cx| {
        for _ in 0..TRIES {
            cx.background_executor().timer(POLL).await;
            if ready(cx) {
                break;
            }
        }
        let _ = this.update_in(cx, then);
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{Target, parse};

    #[test]
    fn parses_every_capture_target() {
        let cases = [
            ("gear-menu", Target::GearMenu),
            ("context-menu", Target::ContextMenu),
            ("context-menu-more", Target::ContextMenuMore),
            ("tag-menu", Target::TagMenu),
            ("convert-menu", Target::ConvertMenu),
            ("convert-pdf-dialog", Target::ConvertPdfDialog),
            ("convert-pages-dialog", Target::ConvertPagesDialog),
            ("compress", Target::Compress),
            ("compress-zip", Target::CompressZip),
            ("compress-7z", Target::CompressSevenZip),
            ("compress-tar-gz", Target::CompressTarGz),
            ("tab-menu", Target::TabMenu),
            ("favorites-manager", Target::FavoritesManager),
            ("favorite-popup", Target::FavoritePopup),
            ("settings", Target::Settings),
            ("settings-menu-order", Target::SettingsMenuOrder),
            ("settings-open-files", Target::SettingsOpenFiles),
            ("search", Target::Search),
            ("tag-search", Target::TagSearch),
            ("command-palette", Target::CommandPalette),
            ("batch-rename", Target::BatchRename),
            ("properties", Target::Properties),
            ("quick-look", Target::QuickLook),
            ("pdf-viewer", Target::PdfViewer),
            ("home", Target::Home),
            ("basket", Target::Basket),
            ("basket-peek", Target::BasketPeek),
            ("watch", Target::Watch),
            ("onboarding", Target::Onboarding),
            ("split-drop-tint", Target::SplitDropTint),
        ];
        for (name, target) in cases {
            assert_eq!(parse(Some(name)), Some(target), "{name}");
        }
    }

    #[test]
    fn leaves_older_hooks_and_unknown_values_alone() {
        assert_eq!(parse(None), None);
        for name in [
            "",
            "toolbar-editor",
            "tab-search",
            "help",
            "bookmark-manager-pc",
            "gear",
            "GEAR-MENU",
            "context-menu ",
        ] {
            assert_eq!(parse(Some(name)), None, "{name}");
        }
    }
}

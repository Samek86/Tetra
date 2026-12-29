//! Home page. Opened from the top of the sidebar. One pane shows it over that folder, like the
//! Recycle Bin page; in a split tab it takes only the pane it was opened in (#1031).
//! The page itself is in `home.rs`; this handles open/close, the top bar, and yielding on navigation.

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, Subscription, Window, div, prelude::*, px,
};
use rust_i18n::t;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::home::{FavoriteGroup, FavoriteItem, HomeEvent, HomePage, MenuOf};
use crate::page_filter::FilterPage as _;
use crate::settings::SettingsStore;
use crate::theme;

pub(super) struct HomeView {
    view: Entity<HomePage>,
    /// Tab that owns the page.
    pub(super) owner: super::pages::Owner,
    _events: Subscription,
}

/// The favorites as Home shows them, in the favorites bar's order: its fixed Quick
/// access and This PC groups first, as sections of their own, then the root links
/// and each user group as a section, so Home shows everything the bar does in the
/// same order. The fixed sections are always open here; their sentinel ids match
/// no tree node, so a heading click or a card drag inside them changes nothing in
/// the tree.
fn home_favorites(
    ws: &Workspace,
    places: &[crate::shell::Place],
    cx: &mut App,
) -> Vec<FavoriteGroup> {
    use crate::home::FavoriteCard;
    let mut out = Vec::new();
    let fixed = [
        (
            t!("bookmarks.quick_access").into_owned(),
            vec![usize::MAX],
            super::bookmarks_bar::quick_links(cx),
        ),
        (
            t!("sidebar.this_pc").into_owned(),
            vec![usize::MAX - 1],
            ws.pc_entries(cx),
        ),
    ];
    for (title, id, links) in fixed {
        if links.is_empty() {
            continue;
        }
        out.push(FavoriteGroup {
            title: Some(title),
            open: true,
            depth: 0,
            items: links
                .into_iter()
                .map(|link| {
                    FavoriteItem::Card(FavoriteCard {
                        path: link.path,
                        label: link.label,
                        icon: link.icon,
                        file: false,
                        parent: id.clone(),
                        fixed: true,
                    })
                })
                .collect(),
            id,
        });
    }
    out.extend(super::sidebar::home_favorites(places, cx));
    // A folder in two sections (a Quick access pin that is also under This PC, a
    // favorite that is a known folder, the derived known folders themselves)
    // shows once, where it first sits: two cards of it would both claim the
    // keyboard's ring and the accessibility tree's active descendant.
    dedupe_groups(out, &mut std::collections::HashSet::new())
}

/// Every folder card in the sections, nested groups included, for their custom icons.
fn favorite_folders(groups: &[FavoriteGroup]) -> Vec<PathBuf> {
    fn walk(group: &FavoriteGroup, out: &mut Vec<PathBuf>) {
        for item in &group.items {
            match item {
                FavoriteItem::Card(card) if !card.file => out.push(card.path.clone()),
                FavoriteItem::Card(_) => {}
                FavoriteItem::Group(group) => walk(group, out),
            }
        }
    }
    let mut out = Vec::new();
    for group in groups {
        walk(group, &mut out);
    }
    out
}

/// The Home row at the top of the sidebar.
impl super::sidebar::Sidebar {
    /// Sidebar Home button. Shows as selected while open; clicking again closes it. `None` while
    /// Home is hidden (#323): a right click on it offers that. `in_list`: drawn among the places,
    /// where the sections were arranged to put it (R-10), rather than above them.
    pub(super) fn render_home_button(
        &self,
        in_list: bool,
        cx: &App,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        use crate::settings::SidebarSection;
        if super::sidebar::section_hidden(SidebarSection::Home, cx) {
            return None;
        }
        let open = self.props.home_open;
        // Lined up with the first row beside it, under the title row both share (#574): the tab
        // strip with tabs on top in their own row, the pane's row of buttons with tabs in the
        // sidebar or in the title bar. Centered on that row, so its text sits on the same line
        // as the tabs' or the path bar's.
        let beside = if Workspace::strip_own_row(cx) {
            theme::h_bar()
        } else {
            theme::h_ctx()
        };
        let lead = ((beside - theme::h_row_side()) / 2.).max(px(0.));
        let row = div()
            .id("open-home")
            .debug_selector(|| "open-home".to_owned())
            .a11y(gpui::Role::Link, t!("home.title"))
            // Where the layout editor finds Home's section (`layout/marks.rs`).
            .map(|d| {
                use crate::layout::marks::{Mark, mark};
                mark(d, Mark::Item(crate::layout::Item::Home))
            })
            .relative()
            .flex_none()
            .h(theme::h_row_side())
            // Among the places it is one of their rows, inside their padding.
            .when(!in_list, |d| {
                d.mt(lead)
                    // The places and tabs' left edge, so its icon and text line up with theirs
                    // (#686).
                    .ml(theme::s_12())
                    .mr(theme::s_8())
                    .mb(theme::s_4())
            })
            .pl(theme::s_8())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .when(open, |d| d.bg(theme::selection()).text_color(theme::text()))
            .when(!open, |d| {
                d.text_color(theme::text_muted())
                    .hover(|s| s.bg(theme::wash()).text_color(theme::text()))
            })
            .child(crate::assets::tinted(Icon::KfHome, theme::icon(), theme::text()))
            .child(t!("home.title").into_owned())
            .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
                // Home while it is shown stays: closing it would close the tab that was
                // opened for it (#581), and File Explorer's Home doesn't toggle either.
                if !this.ctrl_clicked_page(super::pages::PageKind::Home, e.modifiers(), window, cx) {
                    this.open_home(false, window, cx);
                }
            }))
            // Middle click opens it in a new tab behind.
            .on_mouse_down(
                gpui::MouseButton::Middle,
                self.on_window(|this, e: &gpui::MouseDownEvent, window, cx| {
                    this.open_page_in_background(super::pages::PageKind::Home, e.modifiers.control, window, cx);
                }),
            )
            .on_mouse_down(
                gpui::MouseButton::Right,
                self.on_window(|this, e: &gpui::MouseDownEvent, _, cx| {
                    let items = super::sidebar::section_menu(SidebarSection::Home, cx);
                    this.open_sidebar_menu(e.position, items, cx);
                }),
            );
        Some(row)
    }
}

impl Workspace {
    /// The Home page the active tab shows. Each tab that shows Home has its own page (#530).
    fn home_here(&self) -> Option<&HomeView> {
        self.pages.homes.iter().find(|p| self.shows(&p.owner))
    }

    /// Whether the active tab is showing Home.
    pub(super) fn home_open(&self) -> bool {
        self.home_here().is_some()
    }

    /// Removes the Home page the active tab shows and returns it.
    pub(super) fn take_home_here(&mut self) -> Option<HomeView> {
        let ix = self.pages.homes.iter().position(|p| self.shows(&p.owner))?;
        Some(self.pages.homes.remove(ix))
    }

    /// Whether tab `ix` shows Home (one of its panes owns a Home page).
    pub(super) fn tab_has_home(&self, ix: usize) -> bool {
        self.pages
            .homes
            .iter()
            .any(|p| self.tab_of(&p.owner) == Some(ix))
    }

    /// A new window opened for a folder another program (File Explorer) was asked to show: the
    /// folder is already loading; select what it was asked to select, or show Home / the Recycle Bin.
    pub(crate) fn show_taken_over(
        &mut self,
        target: arke_core::takeover::Target,
        select: Vec<std::sync::Arc<str>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use arke_core::takeover::Target;
        match target {
            // With nothing to select the folder may be in already (`Self::list_in_first_frame`);
            // with something it is still on its way.
            Target::Folder(_) => {
                self.active_view()
                    .update(cx, |explorer, _| explorer.select_on_arrival(select));
            }
            Target::Home => self.open_home_as(false, true, window, cx),
            Target::RecycleBin => self.open_recycle(false, window, cx),
        }
    }

    /// Tab or Shift+Tab inside the Home page: on to its next or previous section. `false` when
    /// the page has none left, so the keyboard goes on to the rest of the window.
    pub(super) fn home_tab_section(&self, forward: bool, cx: &mut Context<Self>) -> bool {
        self.home_here()
            .is_some_and(|p| p.view.update(cx, |home, cx| home.tab_section(forward, cx)))
    }

    /// Tab or Shift+Tab brings the keyboard to the Home page: its first or last section.
    pub(super) fn home_enter(&self, forward: bool, cx: &mut Context<Self>) {
        if let Some(p) = self.home_here() {
            p.view.update(cx, |home, cx| home.enter(forward, cx));
        }
    }

    /// The Home page the active tab shows, as the search box's interface sees it.
    pub(super) fn home_filter_page<'a>(
        &'a self,
        cx: &'a App,
    ) -> Option<&'a dyn crate::page_filter::FilterPage> {
        let page = self.home_here()?;
        Some(page.view.read(cx) as &dyn crate::page_filter::FilterPage)
    }

    /// Something was typed in Home's search box: Home gives way in this tab, even one opened for
    /// it (results show where the search began, as on File Explorer's Home), and the folder under
    /// it searches `scope` with the keyboard in its box to go on typing (#559). Back returns to
    /// Home.
    fn search_from_home(
        &mut self,
        scope: crate::explorer::scope::Scope,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.take_home_here().is_none() {
            return;
        }
        self.focus_active(window, cx);
        let view = self.active_view().clone();
        view.update(cx, |e, cx| e.search_from_page(scope, text, window, cx));
        cx.notify();
    }

    pub(super) fn home_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        use gpui::Focusable as _;
        self.home_here().map(|p| p.view.focus_handle(cx))
    }

    /// Switches to the tab that already has it open, otherwise opens it in a new or the current tab.
    pub(crate) fn open_home(&mut self, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open_home_as(new_tab, new_tab, window, cx);
    }

    /// Up from the root of `drive` (#878): Home opens in this tab, as the path bar's Home item
    /// opens it, with the keyboard on the card of the drive that was left, so a screen reader
    /// says where it landed.
    pub(super) fn open_home_from_drive(
        &mut self,
        drive: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_home(false, window, cx);
        if let Some(page) = self.home_here() {
            page.view.update(cx, |home, cx| home.pick_drive(drive, cx));
        }
    }

    /// Ctrl+T (and the New tab buttons) set to Home: always a new tab with Home, even when Home
    /// is already open somewhere. Every tab has its own Home page, so the others stay as they are.
    pub(super) fn open_home_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_home_fresh(true, true, window, cx);
    }

    /// [`Self::open_home`]; `start`: Home is where the tab starts (a new window or tab, or Home
    /// at startup), so nothing comes before it in the history.
    pub(super) fn open_home_as(
        &mut self,
        new_tab: bool,
        start: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Home in another tab is gone to; Home in another pane of this split tab isn't: going
        // there changed nothing, and this pane is the one Home was asked for (#1031).
        let existing = self
            .home_here()
            .or_else(|| {
                self.pages
                    .homes
                    .iter()
                    .find(|p| self.tab_of(&p.owner) != Some(self.active))
            })
            .map(|p| p.owner.clone());
        if self.go_to_page(existing.as_ref(), window, cx) {
            return;
        }
        self.open_home_fresh(new_tab, start, window, cx);
    }

    /// Shows Home in a new tab or the active one, whether or not another tab shows it.
    pub(super) fn open_home_fresh(
        &mut self,
        new_tab: bool,
        start: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if new_tab {
            self.open_page_tab(window, cx);
        } else {
            self.clear_pages_here();
        }
        self.show_home(new_tab, window, cx);
        let view = self.active_view().clone();
        if view.update(cx, |e, _| e.enter_page(arke_core::NavPage::Home, start)) {
            self.note_navigation(view.entity_id(), cx);
        }
    }

    /// Esc during a drag: a favorite card being dragged on a Home page goes back with the others
    /// to where they were.
    pub(super) fn cancel_home_card_drags(&self, cx: &mut Context<Self>) {
        for home in &self.pages.homes {
            home.view
                .update(cx, super::super::home::HomePage::cancel_card_drag);
        }
    }

    /// Shows the Home page over the active tab (`new_tab`: the tab was opened for it). The
    /// history is the caller's: this only draws the page.
    pub(super) fn show_home(&mut self, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shell = Arc::clone(&self.services.shell);
        // Its drives are those read last: one may have gone since without a notice (#1782).
        crate::drive_check::check(&shell, cx);
        let active = self.active_view().read(cx);
        // Or a server went away: its drive stays, marked as such (#3029).
        active.refresh_network_space();
        let places = Arc::clone(&active.places);
        let shares = SettingsStore::global(cx)
            .read(cx)
            .state
            .get()
            .net_places
            .clone();
        let favorites = home_favorites(self, &places, cx);
        let under = crate::spring::Target::Explorer(self.active_view().downgrade());
        let view = cx.new(|cx| {
            let mut page = HomePage::new(shell, places, favorites, shares, window, cx);
            page.set_drop_tab(under);
            page
        });
        let events = cx.subscribe_in(&view, window, Self::on_home_event);
        let owner = self.owner_here(new_tab, cx);
        // One page per tab: a page this tab already has is replaced.
        self.pages.homes.retain(|p| p.owner.view != owner.view);
        self.pages.homes.push(HomeView {
            view,
            owner,
            _events: events,
        });
        self.focus_active(window, cx);
        cx.notify();
    }

    pub(super) fn close_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.take_home_here() {
            self.dismiss_page(&page.owner, window, cx);
        }
    }

    /// Renames a favorite where it is shown: on the sidebar's tiles or list there,
    /// as before; one only in a group (or a file) on its Home card.
    pub(super) fn rename_favorite_anywhere(
        &mut self,
        path: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let places = Arc::clone(&self.active_view().read(cx).places);
        let on_sidebar = SettingsStore::global(cx)
            .read(cx)
            .settings
            .favorite_sequence(&places)
            .iter()
            .chain(
                SettingsStore::global(cx)
                    .read(cx)
                    .settings
                    .list_favorites(&places)
                    .iter(),
            )
            .any(|have| have == path);
        if on_sidebar {
            self.start_favorite_rename(path, window, cx);
        } else if let Some(page) = self.home_here() {
            let view = page.view.clone();
            view.update(cx, |home, cx| home.start_favorite_rename(path, window, cx));
        }
    }

    fn on_home_event(
        &mut self,
        home: &Entity<HomePage>,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_home_side(home, window, cx);
        // Right click on a card or a recent file: its menu, Home stays.
        match event {
            HomeEvent::ToggleGroup(id) => {
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| {
                            if let Some(tree) = settings.bookmarks.as_mut()
                                && let Some(node) = crate::bookmarks::node_ref(tree, id)
                            {
                                let open = !node.open;
                                crate::bookmarks::set_open(tree, id, open);
                            }
                        },
                        cx,
                    );
                });
                cx.notify();
                return;
            }
            HomeEvent::OpenFile(path) => {
                let action = super::sidebar::SidebarAction::OpenFile(path.clone());
                self.run_sidebar_action(action, window, cx);
                return;
            }
            HomeEvent::Menu {
                of,
                path,
                position,
                by_key,
            } => {
                use super::sidebar::MenuFor;
                let items = match of {
                    MenuOf::Place => self.tree_menu(path, 0, cx),
                    MenuOf::Favorite => self.folder_menu(path, MenuFor::HomeFavorite, cx),
                    MenuOf::FavoriteFile => {
                        let settings = &SettingsStore::global(cx).read(cx).settings;
                        super::sidebar::favorite_file_menu(path, settings)
                    }
                    MenuOf::File => {
                        let settings = &SettingsStore::global(cx).read(cx).settings;
                        super::sidebar::file_menu(path, false, settings)
                    }
                };
                self.open_folder_menu(*position, items, *by_key, window, cx);
                return;
            }
            HomeEvent::RenameFavorite(path) => {
                self.rename_favorite_anywhere(path, window, cx);
                return;
            }
            HomeEvent::RenameFavoriteTo { path, name } => {
                let places = Arc::clone(&self.active_view().read(cx).places);
                let default = places.iter().find(|place| place.path == *path).map_or_else(
                    || {
                        path.file_name().map_or_else(
                            || path.display().to_string(),
                            |name| name.to_string_lossy().into_owned(),
                        )
                    },
                    |place| place.label.clone(),
                );
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| settings.rename_favorite(path, name, &default),
                        cx,
                    );
                });
                cx.notify();
                return;
            }
            // Reordering a card on Home saves the tree's order, as the bar shows it.
            HomeEvent::MoveFavorite { path, parent, to } => {
                let places = Arc::clone(&self.active_view().read(cx).places);
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| settings.move_favorite_card(path, parent, *to, &places),
                        cx,
                    );
                });
                cx.notify();
                return;
            }
            HomeEvent::Search { scope, text } => {
                self.search_from_home(*scope, text.clone(), window, cx);
                return;
            }
            _ => {}
        }
        self.run_home_event(event, window, cx);
    }

    /// What a pick on Home does (also from a recent file's menu): opens the folder, here or
    /// elsewhere, or goes to the file.
    pub(super) fn run_home_event(
        &mut self,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Middle or Ctrl+click: a new tab, in the background (Home stays) or in front.
        if let HomeEvent::OpenInNewTab { path, activate } = event {
            self.open_child_tab(self.active, path.clone(), *activate, window, cx);
            return;
        }
        if self.home_opens_elsewhere(event, window, cx) {
            return;
        }
        // Home yields and the folder opens in the same tab, even if the tab was created for Home.
        // Back from that folder brings Home back: the history has Home as the place it came from.
        self.take_home_here();
        self.focus_active(window, cx);
        let view = self.active_view().clone();
        match event {
            HomeEvent::OpenFolder(path) => {
                let path = path.clone();
                view.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
            }
            HomeEvent::OpenRecycle => self.open_recycle(false, window, cx),
            HomeEvent::OpenInNewTab { .. }
            | HomeEvent::Menu { .. }
            | HomeEvent::RenameFavorite(_)
            | HomeEvent::RenameFavoriteTo { .. }
            | HomeEvent::ToggleGroup(_)
            | HomeEvent::OpenFile(_)
            | HomeEvent::MoveFavorite { .. }
            | HomeEvent::Search { .. } => {}
            HomeEvent::Reveal(path) => {
                let Some((parent, name)) = arke_core::path::folder_and_name(path) else {
                    return;
                };
                view.update(cx, |e, cx| {
                    e.navigate_selecting(parent, arke_core::NavKind::New, Some(name.into()), cx);
                });
            }
        }
    }

    /// A folder typed or picked in Home's path bar (#479): it opens as a folder picked on Home
    /// does, in this tab. Home already gone: the pane just goes there.
    pub(super) fn path_from_home(
        &mut self,
        source: &Entity<crate::explorer::Explorer>,
        path: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.home_open() && self.active_view().entity_id() == source.entity_id() {
            self.run_home_event(&HomeEvent::OpenFolder(path.to_path_buf()), window, cx);
        } else {
            let path = path.to_path_buf();
            source.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
        }
    }

    /// A folder picked on Home that doesn't open under it: with one tab per folder, a tab
    /// already showing it comes forward and Home gives way (a Home tab of its own, from
    /// Ctrl+T or "+", closes). Tetra's tab lock only stops closing, so no pinned-tab branch:
    /// activating the tab on the folder never changes a locked tab's folder. Returns whether
    /// it was handled.
    fn home_opens_elsewhere(
        &mut self,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (folder, select) = match event {
            HomeEvent::OpenFolder(path) => (path.clone(), Vec::new()),
            HomeEvent::Reveal(path) => match arke_core::path::folder_and_name(path) {
                Some((parent, name)) => (parent, vec![std::sync::Arc::from(name)]),
                None => return false,
            },
            HomeEvent::OpenRecycle
            | HomeEvent::OpenInNewTab { .. }
            | HomeEvent::Menu { .. }
            | HomeEvent::RenameFavorite(_)
            | HomeEvent::RenameFavoriteTo { .. }
            | HomeEvent::ToggleGroup(_)
            | HomeEvent::OpenFile(_)
            | HomeEvent::MoveFavorite { .. }
            | HomeEvent::Search { .. } => {
                return false;
            }
        };
        // Home in a tab of its own closes with it; Home over a folder's tab just gives way
        // ([`Self::dismiss_page`]), so the tab keeps its folder.
        let Some(view) = self
            .tab_showing(&folder, cx)
            .filter(|&(tab, _)| tab != self.active && Self::one_tab_per_folder(cx))
            .map(|(tab, pane)| self.tabs[tab].panes[pane].view.clone())
        else {
            return false;
        };
        if let Some(page) = self.take_home_here() {
            self.dismiss_page(&page.owner, window, cx);
        }
        if let Some((tab, pane)) = self.locate(&view) {
            self.activate_pane(tab, pane, window, cx);
        }
        if !select.is_empty() {
            self.active_view()
                .update(cx, |e, cx| e.select_in_folder(&folder, select, cx));
        }
        true
    }

    /// Called before paint: closes each Home once its tab is gone or has navigated elsewhere.
    /// Also follows drive changes of the one shown (the others catch up when their tab shows).
    pub(super) fn home_follow_navigation(&mut self, cx: &mut App) {
        if self.pages.homes.is_empty() {
            return;
        }
        if self
            .pages
            .homes
            .iter()
            .any(|p| !self.owner_alive(&p.owner, cx))
        {
            let pages = std::mem::take(&mut self.pages.homes);
            self.pages.homes = pages
                .into_iter()
                .filter(|p| self.owner_alive(&p.owner, cx))
                .collect();
        }
        let Some(page) = self.home_here() else {
            return;
        };
        let places = Arc::clone(&self.active_view().read(cx).places);
        let rename = self
            .sidebar
            .read(cx)
            .place_rename
            .as_ref()
            .map(|r| (r.path.clone(), r.input.clone()));
        let favorites = home_favorites(self, &places, cx);
        // This runs on every frame Home is shown: the settings are lent, not copied.
        page.view.update(cx, |home, cx| {
            let store = SettingsStore::global(cx).read(cx);
            home.set_locations(places, &store.state.get().net_places);
            home.set_favorites(favorites);
            home.set_names(&store.settings.place_names, rename);
        });
    }

    /// Gives the Home page shown the custom icons of the favorites that have one (#274), at the
    /// size its cards draw them, asked of the media cache each frame it is drawn (so it keeps
    /// them) as the sidebar's tiles ask for theirs. None while the favorites are hidden.
    pub(super) fn home_sync_favorite_images(&self, window: &Window, cx: &mut Context<Self>) {
        let Some(page) = self.home_here() else {
            return;
        };
        let places = Arc::clone(&self.active_view().read(cx).places);
        let favorites = home_favorites(self, &places, cx);
        let images = self.home_favorite_images(&favorites, window.scale_factor(), cx);
        page.view
            .update(cx, |home, cx| home.set_favorite_images(images, cx));
    }

    fn home_favorite_images(
        &self,
        favorites: &[FavoriteGroup],
        scale: f32,
        cx: &mut Context<Self>,
    ) -> HashMap<PathBuf, Arc<gpui::RenderImage>> {
        use crate::media::MediaKey;
        if favorites.is_empty()
            || super::sidebar::section_hidden(crate::settings::SidebarSection::Favorites, cx)
        {
            return HashMap::new();
        }
        let media = self.active_view().read(cx).media.clone();
        let px = crate::media::icon_source_px(f32::from(crate::home::card_icon()), scale);
        let folders = favorite_folders(favorites);
        let keys: Vec<(PathBuf, MediaKey)> = media.update(cx, |m, _| {
            folders
                .iter()
                // Drive roots have no desktop.ini of their own to show.
                .filter(|path| path.parent().is_some() && m.media_allowed(path))
                .map(|path| (path.clone(), MediaKey::favorite_icon(path.clone(), px)))
                .collect()
        });
        let workspace = cx.entity_id();
        let wanted: Vec<MediaKey> = keys.iter().map(|(_, key)| key.clone()).collect();
        media.update(cx, |m, cx| m.want(workspace, wanted, cx));
        let store = media.read(cx);
        keys.into_iter()
            .filter_map(|(path, key)| Some((path, store.get(&key)?)))
            .collect()
    }

    /// "Remove from recent files" (#696): the row goes at once, the shortcut after it.
    pub(in crate::workspace) fn remove_recent_on_home(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        if let Some(page) = self.home_here() {
            page.view
                .update(cx, |home, cx| home.remove_recent(path, cx));
        }
    }

    /// On window activation: the recent files are read again where they changed since the page
    /// read them (`recent_watch.rs`).
    pub(super) fn home_refresh(&self, cx: &mut App) {
        for page in &self.pages.homes {
            page.view.update(cx, HomePage::reload_if_changed);
        }
    }

    /// Home's favorite card `path` during a drag: whether it is the one lifted, and where it
    /// slides in from (`None` while closed).
    #[cfg(test)]
    pub(crate) fn home_card_drag_for_test(
        &self,
        path: &std::path::Path,
        cx: &App,
    ) -> Option<(bool, Option<(f32, f32)>)> {
        Some(self.home_here()?.view.read(cx).card_drag_for_test(path))
    }

    /// Home page for the content area, or `None` when closed. In a split tab Home takes only the
    /// pane it was opened in, which the panes draw (`render_home_side`, #1031).
    pub(super) fn render_home_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<super::title_bar::ContentLayout> {
        if self.tabs[self.active].is_split() {
            return None;
        }
        let page = self.home_here()?;
        let view = self.active_view().clone();
        let paper = Self::home_paper(page, &view, window, cx);
        // Tabs in the title bar: no title row of the page's own (the window's has the tabs); the
        // search box ends the path row, after the path box, as in File Explorer.
        let in_title = Self::tabs_in_title(cx);
        let (title, caption) = if in_title {
            self.render_title_tabs(window, cx)
        } else {
            let title = self.home_title_row(window, cx)?;
            (title, self.separate_caption(true, window, cx))
        };
        let body = div()
            .id("home-page")
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .when(in_title, |page| {
                page.child(self.render_command_row(window, cx))
            })
            .children(self.tab_strip_under_bar(window, cx))
            .when(Self::bookmarks_bar_shown(cx), |page| {
                page.child(self.render_bookmarks_bar(window, cx))
            })
            .child(paper)
            .into_any_element();
        Some(super::title_bar::ContentLayout::new(title, caption, body))
    }

    /// Pane `pane` of the active split tab when it shows Home: Home's paper in that pane (#1031).
    /// A press there makes it the active pane, as a press in a folder does.
    pub(super) fn render_home_side(
        &self,
        pane: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let tab = self.active;
        let view = self.tabs[tab].panes.get(pane)?.view.clone();
        let home = self.home_of(view.entity_id())?;
        let paper = Self::home_paper(home, &view, window, cx);
        let activate = cx.listener(move |this, _: &gpui::MouseDownEvent, window, cx| {
            if this.active == tab && this.tabs.get(tab).is_some_and(|t| t.active_pane != pane) {
                this.activate_pane(tab, pane, window, cx);
            }
        });
        Some(
            div()
                // Each side's own: with Home in both, their elements would share IDs, and a
                // screen reader would get only one of them.
                .id(("home-side", pane))
                .size_full()
                .flex()
                .flex_col()
                .capture_any_mouse_down(activate)
                .child(paper)
                .into_any_element(),
        )
    }

    /// What `home` asks acts on the pane of the split tab it shows in (#1031), which becomes the
    /// active one: a screen reader's click comes without the press that would have made it so.
    fn activate_home_side(
        &mut self,
        home: &Entity<HomePage>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(owner) = self
            .pages
            .homes
            .iter()
            .find(|p| p.view == *home)
            .map(|p| p.owner.view)
        else {
            return;
        };
        let tab = &self.tabs[self.active];
        let pane = tab.panes.iter().position(|p| p.view.entity_id() == owner);
        if let Some(pane) = pane.filter(|&p| p != tab.active_pane) {
            self.activate_pane(self.active, pane, window, cx);
        }
    }

    /// The Home page the pane `view` shows, in any tab.
    pub(super) fn home_of(&self, view: gpui::EntityId) -> Option<&HomeView> {
        self.pages.homes.iter().find(|p| p.owner.view == view)
    }

    /// Home's title segment while the active pane shows Home and the tabs aren't in the title bar
    /// (that bar has the tabs then, and Home's search sits in the path row). Home's name, its
    /// search box where a folder's is (#559), and the gear and window buttons. `None` otherwise.
    /// A split tab uses this for the content's title segment while Home's pane is the active one
    /// (#1031).
    pub(super) fn home_title_row(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if Self::tabs_in_title(cx) {
            return None;
        }
        let search = self.home_here()?.view.read(cx).search_box();
        let middle = Self::page_title_middle(
            t!("home.title").into_owned(),
            Icon::KfHome,
            search.map(IntoElement::into_any_element),
            ["home-drag", "home-drag-end"],
            &cx.entity().downgrade(),
            window,
            cx,
        );
        Some(
            div()
                .h_full()
                .w_full()
                .flex_none()
                .flex()
                .items_center()
                .gap(theme::s_2())
                .when(!Self::bookmarks_tree_right(cx), |d| d.pr(theme::s_8()))
                .children(Self::page_lead(cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .gap(theme::s_2())
                        .children(middle),
                )
                .children(self.page_caption(window, cx))
                .into_any_element(),
        )
    }

    /// Home's paper over the pane `view`: the pane's path row, the page, and the pane's notices.
    fn home_paper(
        page: &HomeView,
        view: &Entity<crate::explorer::Explorer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        use gpui::Focusable as _;
        // Tabs in the title bar: no title row of the page's own (the window's has the tabs); the
        // search box ends the path row, after the path box, as in File Explorer.
        let in_title = Self::tabs_in_title(cx);
        let in_row = page
            .view
            .read(cx)
            .search_box()
            .filter(|_| in_title)
            .map(IntoElement::into_any_element);
        // The path bar, where a folder's is (#479): the pane under Home draws it, and gives the
        // keyboard back to the page when done.
        let focus = page.view.focus_handle(cx);
        let path_row = view.update(cx, |e, cx| {
            e.render_home_path_row(focus, in_row, window, cx)
        });
        // The pane's notices, which Home covers: one about a drive ejected from its card, a
        // favorite taken off, or anything else done from here shows on Home too.
        let toasts = view.update(cx, |e, cx| e.render_toast_stack(cx));
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .mr(theme::paper_gap())
            .mb(theme::paper_gap())
            .rounded(theme::r_paper())
            .bg(theme::paper())
            .shadow(theme::elev_2())
            .overflow_hidden()
            .child(path_row)
            .child(div().flex().flex_1().min_h_0().child(page.view.clone()))
            .children(toasts)
    }
}

fn dedupe_groups(
    groups: Vec<FavoriteGroup>,
    seen: &mut std::collections::HashSet<String>,
) -> Vec<FavoriteGroup> {
    groups
        .into_iter()
        .filter_map(|mut group| {
            let was_open = group.open;
            group.items = group
                .items
                .into_iter()
                .filter_map(|item| match item {
                    FavoriteItem::Card(card) => seen
                        .insert(arke_core::path::key(&card.path))
                        .then_some(FavoriteItem::Card(card)),
                    FavoriteItem::Group(nested) => dedupe_groups(vec![nested], seen)
                        .pop()
                        .map(FavoriteItem::Group),
                })
                .collect();
            // A folded group keeps its heading, as in the tree; an open
            // section left with nothing in it goes.
            (!was_open || !group.items.is_empty()).then_some(group)
        })
        .collect()
}

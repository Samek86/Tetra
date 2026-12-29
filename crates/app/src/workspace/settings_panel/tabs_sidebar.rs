//! Settings › Tabs and windows › Tabs, and Sidebar and Home: where the tabs go and what opening
//! and closing them does, and how the sidebar behaves. Which of its sections show, and in what
//! order, is arranged in the sidebar itself (`layout.rs`, R-10). The Recycle Bin among the
//! favorites is also changed from the sidebar's own menus (#308); this is a second place for the
//! same setting. Home follows the sidebar: it hides the favorites and the network when the
//! sidebar does (#539, #584).

use std::borrow::Cow;

use gpui::{AnyElement, Context};

use super::registry::on_off;
use super::rows::{card, choice, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{BookmarksBarPlace, LastTabAction, NewTabAction, PeekAt, TabLayout};

/// Side or top.
pub(super) fn tab_layout_options() -> [(TabLayout, Cow<'static, str>); 2] {
    [
        (TabLayout::Vertical, t!("settings.tabs_side")),
        (TabLayout::Horizontal, t!("settings.tabs_top")),
    ]
}

pub(super) fn tab_layout(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabsSide,
        t!("settings.tabs"),
        None,
        choice(
            "tabs",
            &tab_layout_options(),
            p.s.tab_layout,
            |st, v| st.tab_layout = v,
            p.ui,
        ),
    )
}

pub(super) fn one_tab_per_folder(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabOpen,
        t!("settings.one_tab_per_folder"),
        None,
        switch("one-tab-per-folder", p.s.one_tab_per_folder, |st| {
            st.one_tab_per_folder = !st.one_tab_per_folder;
        }),
    )
}

/// What Ctrl+T does (#90).
pub(super) fn new_tab_options() -> [(NewTabAction, Cow<'static, str>); 3] {
    [
        (NewTabAction::Home, t!("settings.new_tab_home")),
        (NewTabAction::GoToFolder, t!("settings.new_tab_box")),
        (NewTabAction::CurrentFolder, t!("cmd.new_tab")),
    ]
}

pub(super) fn new_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::TabNew,
        t!("settings.new_tab"),
        None,
        choice(
            "new-tab",
            &new_tab_options(),
            p.s.new_tab,
            |st, v| st.new_tab = v,
            p.ui,
        ),
    )
}

/// What closing the last tab does (#253, #255).
pub(super) fn last_tab_options() -> [(LastTabAction, Cow<'static, str>); 2] {
    [
        (LastTabAction::CloseWindow, t!("settings.last_tab_close")),
        (LastTabAction::Home, t!("settings.last_tab_home")),
    ]
}

pub(super) fn last_tab(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Close,
        t!("settings.last_tab"),
        None,
        choice(
            "last-tab",
            &last_tab_options(),
            p.s.last_tab,
            |st, v| st.last_tab = v,
            p.ui,
        ),
    )
}

/// Where the pointer has to rest for the collapsed sidebar to open, if at all.
pub(super) fn sidebar_peek_options() -> [(PeekAt, Cow<'static, str>); 3] {
    [
        (PeekAt::Off, on_off(false)),
        (PeekAt::Column, t!("settings.sidebar_peek_column")),
        (PeekAt::Edge, t!("settings.sidebar_peek_edge")),
    ]
}

/// Also turned on and off from the right-click menu of the collapsed sidebar; off by default.
pub(super) fn sidebar_peek(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Sidebar,
        t!("settings.sidebar_peek"),
        None,
        choice(
            "sidebar-peek",
            &sidebar_peek_options(),
            p.s.peek_at(),
            crate::settings::Settings::set_peek_at,
            p.ui,
        ),
    )
}

pub(super) fn show_bookmarks_bar(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Star,
        t!("settings.show_bookmarks_bar"),
        None,
        switch("show-bookmarks-bar", p.s.show_bookmarks_bar, |st| {
            st.show_bookmarks_bar = !st.show_bookmarks_bar;
        }),
    )
}

/// Where the favorites bar goes: on top, or as a tree column on either side.
pub(super) fn bookmarks_bar_place_options() -> [(BookmarksBarPlace, Cow<'static, str>); 3] {
    [
        (BookmarksBarPlace::Top, t!("settings.bookmarks_bar_top")),
        (BookmarksBarPlace::Left, t!("settings.bookmarks_bar_left")),
        (BookmarksBarPlace::Right, t!("settings.bookmarks_bar_right")),
    ]
}

pub(super) fn bookmarks_bar_place(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Star,
        t!("settings.bookmarks_bar_place"),
        None,
        choice(
            "bookmarks-bar-place",
            &bookmarks_bar_place_options(),
            p.s.bookmarks_bar_place,
            |st, v| st.bookmarks_bar_place = v,
            p.ui,
        ),
    )
}

pub(super) fn sidebar_follow(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Subfolders,
        t!("settings.sidebar_follow"),
        None,
        switch("sidebar-follow", p.s.sidebar_follow, |st| {
            st.sidebar_follow = !st.sidebar_follow;
        }),
    )
}

/// The folder tree column beside the panes (Ctrl+Shift+E), following the active folder.
pub(super) fn show_folder_tree(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Subfolders,
        t!("settings.show_folder_tree"),
        None,
        switch("show-folder-tree", p.s.show_folder_tree, |st| {
            st.show_folder_tree = !st.show_folder_tree;
        }),
    )
}

/// The files recently used, on Home (#710 #1021); Windows' own "show recently used files" still
/// turns the list off for every program.
pub(super) fn home_recent_files(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::History,
        t!("settings.home_recent_files"),
        None,
        switch("home-recent-files", p.s.home_recent_files, |st| {
            st.home_recent_files = !st.home_recent_files;
        }),
    )
}

/// The Recycle Bin at the end of the favorites; its page's pin button and the sidebar's menus
/// change it too (#308).
pub(super) fn recycle_pinned(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Trash,
        t!("settings.recycle_pinned"),
        None,
        switch("recycle-pinned", p.s.recycle_pinned, |st| {
            st.recycle_pinned = !st.recycle_pinned;
        }),
    )
}

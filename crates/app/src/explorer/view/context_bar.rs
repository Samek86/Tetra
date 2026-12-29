//! The pane row's search box, and what the title menu and the status row ask the pane: whether
//! paste and new folder can run, which selection actions are present, and the folder's info text.

use std::path::{Path, PathBuf};

use arke_core::format::format_count;
use arke_core::search::MAX_HITS;
use arke_remote::mtp::Access;
use gpui::{
    AnyElement, App, ClickEvent, Context, Pixels, SharedString, Window, div, prelude::*, svg,
};

use super::super::DropPlace;
use super::super::Explorer;
use super::super::enter::{into_zip, is_zip};
use super::super::filters::unread_info;
use super::super::layout;
use super::super::toolbar::ToolbarStop as _;
use super::Tone;
use super::cells::lists_shares;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::layout::Item;
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

/// Below this pane width context bar buttons show icons only
fn compact_bar() -> gpui::Pixels {
    crate::theme::scaled_px(860.)
}
/// Below this pane width "Copy to/Move to the other side" show icons only (split view)
impl Explorer {
    /// The search box at `width` (see [`super::super::top_bar`]). At the width of a button it
    /// shows only its magnifier until clicked (or Ctrl+F). Its conditions are tokens before the
    /// text, counted in one when the box is too narrow for them (`search_tokens.rs`).
    ///
    /// `in_path`: drawn in the pane's path box (tabs in the title bar), which it fills: the scope
    /// chip ("Downloads ▾") starts it and a × ends it that clears the search and brings the path
    /// back; it has no magnifier and doesn't move the window when dragged.
    #[expect(
        clippy::too_many_lines,
        reason = "one box in two places, the title row and the path box"
    )]
    pub(in crate::explorer) fn render_filter_box(
        &mut self,
        state: layout::SearchBox,
        width: Pixels,
        in_path: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let focused = state == layout::SearchBox::Typing;
        let active = !self.query.is_empty() || self.search.mode || self.search.waiting.is_some();
        let collapsed = !in_path && width <= theme::h_ctl();
        // Not in use but holding text: it shows from its start and ends in "…"; the tooltip has
        // all of it.
        let summary = !focused && !collapsed && !self.query.is_empty();
        // The text after the tokens.
        let typed = SharedString::from(self.filter_input.read(cx).text().to_owned());
        let counted = !self.filter_terms.is_empty()
            && !self.tokens_fit(width, self.search_chrome_width(window), window, cx);
        let tokens = if collapsed {
            None
        } else {
            self.render_tokens(counted, cx)
        };
        // In the path box the scope chip leads, always shown, and opens the search panel.
        let lead_chip = if in_path {
            self.render_scope_chip(focused, true, cx)
        } else {
            None
        };
        let filter_box = div()
            .id("filter-box")
            .debug_selector(move || {
                if in_path {
                    "path-search-box".to_owned()
                } else {
                    "filter-box".to_owned()
                }
            })
            // In the path box: read as where it searches ("Search in Downloads").
            .when(in_path, |d| {
                d.a11y_lazy(gpui::Role::Group, || self.search_in_label())
            })
            .key_context("FilterBar")
            .on_action(cx.listener(Self::filter_to_list))
            // Backspace at the start of the text takes the last token.
            .capture_action(
                cx.listener(|this, _: &crate::text_input::Backspace, _, cx| {
                    if this.backspace_into_tokens(cx) {
                        cx.stop_propagation();
                    }
                }),
            )
            .w_full()
            .map(|d| Self::search_box_presses(d, collapsed, summary, !in_path, cx))
            .overflow_hidden()
            .when(collapsed, |d| {
                d.tooltip_below(if self.query.is_empty() {
                    crate::commands::with_key(t!("filter.placeholder"), "focus_filter", cx)
                } else {
                    self.query.clone()
                })
            })
            .when(summary, |d| d.tooltip_below(self.query.clone()))
            .h(theme::h_ctl())
            .flex()
            .items_center()
            .gap(theme::s_6())
            .when(collapsed, gpui::Styled::justify_center)
            .when(!collapsed && !in_path, |d| d.pl(theme::s_12()).pr(theme::s_4()))
            // The path bar's padding, so the chip sits where the breadcrumbs start.
            .when(in_path, |d| d.px(theme::s_4()))
            .rounded(theme::r_8())
            .border_1()
            .map(|d| {
                let (fill, line) = crate::components::search_field(focused, active);
                d.bg(fill).border_color(line)
            })
            .children(lead_chip)
            .when(!in_path, |d| {
                d.child(
                    svg()
                        .path(Icon::Search.path())
                        .size(theme::icon())
                        .flex_none()
                        .text_color(if active {
                            theme::text_muted()
                        } else {
                            theme::text_subtle()
                        }),
                )
            })
            .children(tokens)
            // Clip overflowing text so it doesn't draw under the scope chip.
            .when(!collapsed, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .when(summary, |d| {
                            d.relative()
                                .truncate()
                                .text_color(theme::text())
                                .child(self.search_summary_measure())
                                .child(typed)
                        })
                        .when(!summary, |d| d.child(self.filter_input.clone())),
                )
            })
            .when(!self.query.is_empty() && !collapsed && !in_path, |d| {
                d.child(Self::filter_clear(cx))
            })
            // Scope other than "this folder": show it on the right.
            .when(!collapsed && !in_path, |d| {
                d.children(self.render_scope_chip(focused, false, cx))
            })
            // In the path box: the × that clears the search and brings the path back.
            .when(in_path, |d| d.child(Self::path_search_close(cx)));
        let filter_box = Self::bind_scope_actions(filter_box, cx);
        div()
            .relative()
            .when(in_path, |d| d.flex_1().min_w_0())
            .when(!in_path, |d| d.flex_none().w(width).min_w(theme::h_ctl()))
            .child(filter_box)
            // While the box has focus, the scope strip shows below (this folder / subfolders / this
            // PC). It collapses once typing starts so it doesn't cover the list (Alt+Down or the
            // scope chip reopens it).
            // Not while the box's edit menu is open (right-click on the empty box): the menu is
            // what was asked for.
            .when(
                focused
                    && !self.panel.dismissed
                    && (self.query.is_empty() || self.panel.strip_open)
                    && !self.filter_input.read(cx).menu_open(),
                |d| d.child(self.render_scope_strip(width, window, cx)),
            )
    }

    /// The × in the filter box: clear the text and go back to "this folder".
    fn filter_clear(cx: &mut Context<Self>) -> impl IntoElement {
        crate::components::IconButton::new("filter-clear", Icon::Close, t!("a11y.clear_filter"))
            .size(crate::components::IconButtonSize::Small)
            .into_div()
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.reset_filter(cx);
                window.focus(&this.list_focus, cx);
                cx.notify();
            }))
    }

    // ───────────────────────── Context bar ─────────────────────────

    /// Shorter texts in the pane row (in split view or when the pane is narrow).
    pub(in crate::explorer) fn compact_bar(&self) -> bool {
        self.pane.split || self.measured.bar_width < compact_bar()
    }

    /// With nothing selected, the pane row's end before the view buttons: paste and new folder.
    /// The folder's item count is in the status row under the list (#528).
    /// Whether paste (the clipboard holds files) and new folder are drawn with nothing selected:
    /// a folder is loaded, not a server's share list (it takes no new items), and not searched.
    /// An archive that can't be changed takes nothing: the one being opened counts, as for paste,
    /// while the folder before it is still listed (its password may be asked for meanwhile). A
    /// device takes only what it said it takes there (#737).
    pub(crate) fn folder_buttons(&self) -> (bool, bool) {
        (
            self.lists_a_folder()
                && self.can_paste_here()
                && self.device_allows_here().is_none_or(|allows| allows.create),
            self.can_new_folder(),
        )
    }

    /// A folder's own items are listed: not a server's share list, and not searched.
    fn lists_a_folder(&self) -> bool {
        self.model.is_some() && !lists_shares(self.current_path()) && !self.search.mode
    }

    /// Whether "New folder" is drawn, with or without a selection (#2385). Apart from paste, so
    /// the selection's row doesn't ask the clipboard.
    fn can_new_folder(&self) -> bool {
        let takes = self.device_allows_here().is_none_or(|allows| allows.create);
        let fixed = self
            .display_path()
            .is_some_and(|opening| self.fixed_archive(opening).is_some());
        self.lists_a_folder() && !fixed && takes
    }

    /// With a selection, "New folder" is the first of the pane row's buttons to move into "⋯",
    /// whose menu (the selection's) has to offer it then.
    pub(in crate::explorer) fn new_folder_folded(
        &self,
        row: &super::super::fold::RowLayout,
    ) -> bool {
        row.selection.is_some_and(|selection| selection.hidden > 0)
            && self.selection_order().first() == Some(&Act::NewFolder)
    }

    /// The folder listed is in an archive that can't be changed.
    fn in_fixed_archive(&self) -> bool {
        self.current_path()
            .is_some_and(|here| self.fixed_archive(here).is_some())
    }

    /// What the device the folder shown is on said it allows there (#737); `None` off devices,
    /// and before it was asked.
    fn device_allows_here(&self) -> Option<Access> {
        let here = self.current_path()?;
        crate::remote_shell::device_allows(&self.services.remotes, here)
    }

    /// "Extract" in an archive, where File Explorer has "Extract all".
    pub(in crate::explorer) fn extract_button(
        &self,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.archive_to_extract()?;
        let button = action_button(
            "extract-all",
            Icon::Zip,
            t!("ctx.extract"),
            Tone::Normal,
            compact,
            cx.listener(|this, _: &ClickEvent, _, cx| this.extract_all(cx)),
        );
        Some(button.into_any_element())
    }

    /// The selection's buttons in the order they move into "⋯" ([`hide_order`]): of items in an
    /// archive that can't be changed, only the ones that leave it alone; on a device, only what
    /// it said it allows there (#737).
    fn selection_acts(&self) -> impl Iterator<Item = Act> + use<> {
        let fixed = self.in_fixed_archive();
        let allows = self.device_allows_here();
        let can_new = self.can_new_folder();
        hide_order(self.peer_target().is_some(), self.selection.len())
            .iter()
            .copied()
            .filter(move |act| *act != Act::NewFolder || can_new)
            .filter(move |act| {
                (!fixed || !act.changes()) && allows.is_none_or(|allows| act.allowed_by(allows))
            })
    }

    /// [`Self::selection_acts`] without the ones the user hid.
    fn selection_order(&self) -> Vec<Act> {
        self.selection_acts()
            .filter(|act| self.display.bar.shows(act.item()))
            .collect()
    }

    /// Whether Paste has something for this folder: files, or a picture or text to make a file of
    /// (#675), which a remote folder can't take. An archive that can't be changed takes neither.
    pub(in crate::explorer) fn can_paste_here(&self) -> bool {
        match self.display_path() {
            Some(dir) => self.can_paste_into(dir),
            None => self.services.shell.clipboard_can_paste(),
        }
    }

    /// The pane bar's actions drawn now, before the user's arrangement leaves any out: the
    /// selection's, or paste and new folder.
    pub(in crate::explorer) fn actions_present(&self) -> Vec<Item> {
        if !self.search.mode && !self.selection.is_empty() {
            let mut items: Vec<Item> = self.selection_acts().map(Act::item).collect();
            items.dedup();
            return items;
        }
        let (paste, new_folder) = self.folder_buttons();
        [(paste, Item::Paste), (new_folder, Item::NewFolder)]
            .into_iter()
            .filter_map(|(drawn, item)| drawn.then_some(item))
            .collect()
    }

    /// The other pane's folder, when copying or moving there makes sense: split view with the other
    /// side somewhere else. Both sides on the same folder would copy items onto themselves.
    fn peer_target(&self) -> Option<&Path> {
        let peer = self.pane.peer.as_deref()?;
        (self.current_path() != Some(peer)).then_some(peer)
    }

    /// Where a drop on item `ix` goes, and whether the item itself is that target (drawn as
    /// one). A folder takes drops itself, and so does a zip, into it (#1490). A file inside a
    /// folder expanded in the list passes them to that folder, which is where it sits (#260):
    /// dropped on the folder's own file, a file stays put instead of moving up a level. Other
    /// files take none (the list's folder does). Among search results only a folder or a zip
    /// found takes them; nothing else there does.
    pub(in crate::explorer) fn drop_dir(&self, ix: usize) -> Option<(PathBuf, bool)> {
        if self.search.mode {
            let (path, is_dir) = self.path_at(ix)?;
            let dir = if is_dir { Some(path) } else { into_zip(&path) };
            return dir.map(|dir| (dir, true));
        }
        let model = self.model.as_ref()?;
        let entry = self.view()?.get(ix)?.clone();
        if entry.is_dir_like() {
            return Some((model.path.join(&*entry.name), true));
        }
        // By the name first: this is asked for each row drawn.
        if is_zip(&entry.name)
            && let Some(zip) = into_zip(&model.path.join(&*entry.name))
        {
            return Some((zip, true));
        }
        arke_core::tree::parent(&entry.name).map(|parent| (model.path.join(parent), false))
    }

    /// Item `ix` as a place to drop on, if it is a program, a batch script or a shortcut, which
    /// opens files dropped on it (#458) unless the shortcut leads to a folder (#1786); `None` for
    /// any other item. Among search results only a shortcut to a folder takes any.
    pub(super) fn drop_program(&self, ix: usize, cx: &Context<Self>) -> Option<DropPlace> {
        if self.search.mode {
            let (path, _) = self.path_at(ix).filter(|(_, is_dir)| !is_dir)?;
            return DropPlace::shortcut(&path, None, Self::drop_tab(cx));
        }
        let model = self.model.as_ref()?;
        let view = self.view()?;
        let entry = view.get(ix)?;
        let takes_files = super::super::dnd::runs_dropped_files(&entry.name)
            || crate::type_facts::TAKES_FILES.of(entry.extension());
        (!entry.is_dir_like() && takes_files)
            .then(|| DropPlace::program(model.path.join(&*entry.name), Self::drop_tab(cx)))
    }

    /// Total size of the selection: its files, and its folders whose size is known (see
    /// [`Self::selection_totals`]).
    pub(crate) fn selected_size(&self) -> Option<u64> {
        self.selection_totals()?.size
    }

    /// What the status row under the list says about the folder or the search: the item
    /// count and the like (`explorer/status_chip.rs`).
    pub(crate) fn info_parts(&self, cx: &App) -> Vec<String> {
        let mut parts: Vec<String> = Vec::new();
        if self.search.global {
            return self.computer_info(cx);
        }
        if self.search.mode {
            if let Some(r) = &self.search.results {
                let mut s = tn!("info.matched", r.matched as usize).into_owned();
                if r.matched as usize > MAX_HITS {
                    s.push_str(&t!("info.showing_first", count = format_count(MAX_HITS)));
                }
                parts.push(s);
                let scanned = if r.contents {
                    tn!("info.content_read", r.read as usize).into_owned()
                } else {
                    t!("info.scanned", count = format_count(r.scanned as usize)).into_owned()
                };
                parts.push(if r.searching {
                    t!("info.searching", scanned = scanned).into_owned()
                } else {
                    scanned
                });
                if r.truncated {
                    parts.push(t!("info.truncated").into_owned());
                }
                if r.errors > 0 {
                    parts.push(tn!("info.unreadable", r.errors as usize).into_owned());
                }
                parts.extend(unread_info(r.unread));
                if let Some(missing) = super::super::search::missing_info(r.missing) {
                    parts.push(missing);
                }
            }
            return parts;
        }
        // Once the list says "Loading", the old folder's counts would read as the new one's.
        if let Some(model) = self.model.as_ref().filter(|_| !self.show_loading) {
            let total = format_count(model.entries.len());
            parts.push(if self.is_filtering() {
                let shown = self.view().map_or(0, |v| v.len());
                t!("info.filtered", shown = format_count(shown), total = total).into_owned()
            } else {
                tn!("info.items", model.entries.len()).into_owned()
            });
            if self.is_filtering() {
                parts.extend(self.content_info());
            }
            if self.hidden_count > 0 {
                let count = format_count(self.hidden_count);
                // The key the user gave "Show hidden items", not the default one; none, no hint.
                let shortcut =
                    crate::commands::key_now("toggle_hidden", cx).filter(|_| !self.compact_bar());
                parts.push(match shortcut {
                    Some(shortcut) => {
                        t!("info.hidden", count = count, shortcut = shortcut).into_owned()
                    }
                    None => t!("info.hidden_short", count = count).into_owned(),
                });
            }
            // Cached contents of a network folder: fresh data still loading or server unreachable.
            if self.showing_cached {
                parts.push(if self.error.is_some() {
                    t!("info.cached_offline").into_owned()
                } else {
                    t!("info.cached_refreshing").into_owned()
                });
            }
        }
        if self.pending.is_some() {
            parts.push(t!("info.loading").into_owned());
        }
        parts
    }
}

/// The selection row's buttons, as [`hide_order`] lists them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    NewFolder,
    Open,
    Rename,
    Cut,
    Copy,
    MoveToPeer,
    CopyToPeer,
    Delete,
}

impl Act {
    /// The item it is in the user's arrangement (`layout.rs`): Copy to and Move to are one.
    const fn item(self) -> Item {
        match self {
            Self::NewFolder => Item::NewFolder,
            Self::Open => Item::Open,
            Self::Rename => Item::Rename,
            Self::Cut => Item::Cut,
            Self::Copy => Item::Copy,
            Self::MoveToPeer | Self::CopyToPeer => Item::Peer,
            Self::Delete => Item::Delete,
        }
    }

    /// It changes the folder the items are in.
    const fn changes(self) -> bool {
        match self {
            Self::NewFolder | Self::Rename | Self::Cut | Self::MoveToPeer | Self::Delete => true,
            Self::Open | Self::Copy | Self::CopyToPeer => false,
        }
    }

    /// A device that allows `allows` where the items are lets it be done (#737).
    const fn allowed_by(self, allows: Access) -> bool {
        match self {
            Self::NewFolder => allows.create,
            Self::Rename => allows.rename,
            Self::Cut | Self::MoveToPeer | Self::Delete => allows.delete,
            Self::Open | Self::Copy | Self::CopyToPeer => true,
        }
    }
}

/// The selection row's buttons in the order they move into "⋯" as the pane row narrows (#528):
/// New folder before any of the selection's (#2385), then the least used first: Open (Enter and a
/// double click do it), Rename (F2), Cut, Copy, and Delete last. In split view Copy to/Move to
/// the other side take the place of Open, Cut, Copy and Rename; Move to goes before Copy to, as
/// Cut goes before Copy.
const fn hide_order(peer: bool, count: usize) -> &'static [Act] {
    match (peer, count) {
        (true, _) => &[
            Act::NewFolder,
            Act::MoveToPeer,
            Act::CopyToPeer,
            Act::Delete,
        ],
        (false, 1) => &[
            Act::NewFolder,
            Act::Open,
            Act::Rename,
            Act::Cut,
            Act::Copy,
            Act::Delete,
        ],
        (false, _) => &[Act::NewFolder, Act::Open, Act::Cut, Act::Copy, Act::Delete],
    }
}

/// Context bar action: icon plus label.
fn action_button(
    id: &'static str,
    icon: Icon,
    label: impl std::fmt::Display,
    tone: Tone,
    compact: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    use crate::components::{Button, ButtonVariant, IconButton, IconButtonSize};
    // Destructive actions look like the others until pointed at (`ButtonVariant::QuietDanger`).
    let danger = tone == Tone::Danger;
    let label = SharedString::from(label.to_string());
    // At half width keep only the icon and move the label to the tooltip.
    let button = if compact {
        IconButton::new(id, icon, label.clone())
            .size(IconButtonSize::Medium)
            .quiet()
            .danger(danger)
            .into_div()
            .tooltip_below(label)
    } else {
        Button::new(id, label)
            .icon(icon)
            .variant(if danger {
                ButtonVariant::QuietDanger
            } else {
                ButtonVariant::Quiet
            })
            .into_div()
    };
    button.toolbar_button(id, on_click)
}

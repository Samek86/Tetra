//! The pane bar as the user arranged it (`layout.rs`): the navigation group at its start when it
//! was moved here (#707), the menu each arrangeable button opens with a right click (Shift+F10 or
//! the Menu key from the keyboard), and Shift+Alt with Left or Right moving the button the
//! keyboard is on (R-2), with what screen readers are told ("Cut, 3 of 7").
//!
//! Both panes of a split tab draw the same arrangement. The menus themselves are the window's
//! (`workspace/arrange.rs`): the pane asks for one with [`ExplorerEvent::LayoutMenu`].

use gpui::{
    AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    Window, div, prelude::*,
};
use rust_i18n::t;

use super::view::buttons::{ghost_button, ghost_button_signal};
use super::{Explorer, ExplorerEvent, GoBack, GoForward, Refresh};
use crate::assets::Icon;
use crate::key_reorder::KeyMove;
use crate::layout::marks::{self, Mark};
use crate::layout::{Item, Region};
use crate::settings::SettingsStore;
use crate::theme;

/// An empty box the size of a pane number, for a path row that has no number of its own. The
/// number is the same square as Up and Back, so this keeps Home's path box where a folder's is.
pub(crate) fn pane_badge_gap() -> gpui::Div {
    div().flex_none().size(theme::h_ctl())
}

/// Tooltip of this pane's back or forward button: the folder it goes to, or the plain one when
/// the button is off. The sidebar's row uses the same wording (`Workspace::nav_tip`).
fn history_tip(explorer: &Explorer, back: bool) -> String {
    let plain = if back {
        t!("nav.back")
    } else {
        t!("nav.forward")
    }
    .into_owned();
    if !explorer.can_go(back) {
        return plain;
    }
    let Some(loc) = explorer.history_next(back) else {
        return plain;
    };
    let folder = match &loc {
        arke_core::Location::Folder(path) => path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ),
        arke_core::Location::Page(arke_core::NavPage::Home) => t!("home.title").into_owned(),
        arke_core::Location::Page(arke_core::NavPage::RecycleBin) => {
            t!("recycle.title").into_owned()
        }
    };
    if back {
        t!("nav.back_to", folder = folder)
    } else {
        t!("nav.forward_to", folder = folder)
    }
    .into_owned()
}

impl Explorer {
    /// Whether this pane notes where it draws what the layout editor arranges: the active side
    /// of a split tab only, which the editor's handles go over.
    pub(super) const fn marks_here(&self) -> bool {
        !self.pane.split || self.pane.active
    }

    /// `el`, noting where it is drawn as `mark` for the layout editor, from this pane only when
    /// it is the one the editor arranges ([`Self::marks_here`]).
    fn mark_here<E: ParentElement + Styled>(&self, el: E, mark: Mark) -> E {
        if self.marks_here() {
            marks::mark(el, mark)
        } else {
            el
        }
    }

    /// The pane's first row (`top_bar.rs`), after the navigation group while it was moved here
    /// (#707). The group's buttons are the row's first stops for the keyboard (`toolbar.rs`).
    pub(super) fn render_pane_bar(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The number is the first button of this row: in the navigation group when that group
        // sits here (so it shares that group's gap, in front of Back), otherwise the first of
        // the row itself (in front of Up, on the row's own gap). The row keeps the rest of the
        // pane's width, or the path bar sizes to the folder name and the buttons fold as if the
        // pane were narrow.
        let row_slot = |row| div().flex_1().min_w_0().flex().flex_col().child(row);
        let bar = if self.display.bar.nav_in_pane(marks::on()) {
            let held = self.toolbar.focus.is_focused(window);
            self.toolbar
                .begin_lead(held, held && window.last_input_was_keyboard());
            let nav = self.render_pane_nav(Some(self.pane_badge(cx)), cx);
            let row = self.render_pane_row(None, window, cx);
            div()
                .flex()
                .w_full()
                .min_w_0()
                .items_center()
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .pl(theme::s_8())
                        .children(nav)
                        .child(row_slot(row)),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .w_full()
                .min_w_0()
                .items_center()
                .child(row_slot(self.render_pane_row(
                    Some(self.pane_badge(cx)),
                    window,
                    cx,
                )))
                .into_any_element()
        };
        // Where the pages put their search box (`top_bar.rs`), from the bar's own edge.
        let measured = self.measure_pane_bar(cx);
        let wrap = || div().relative().flex().flex_col().flex_none();
        // The layout editor's place for the navigation group, and where it draws its own bar
        // (the other side of a split tab too, `layout/marks.rs`).
        if marks::on() {
            let mark = if self.marks_here() {
                Mark::PaneBar
            } else {
                match self.pane.bar_slot {
                    2 => Mark::OtherPaneBar2,
                    3 => Mark::OtherPaneBar3,
                    _ => Mark::OtherPaneBar,
                }
            };
            // As tall as the editor's bar over it, which wraps in a narrow pane, with the margin
            // it keeps above and below (`edit_layout.rs`, `bar_area`).
            let room = marks::bar_room() + theme::s_8();
            marks::mark(wrap().min_h(room).children(measured).child(bar), mark).into_any_element()
        } else if let Some(measured) = measured {
            wrap().child(measured).child(bar).into_any_element()
        } else {
            bar
        }
    }

    /// The pane's number, a rounded square the size of the row's icon buttons, with the digit
    /// centered in it. A short press focuses the pane; a drag moves it, and Ctrl copies it.
    fn pane_badge(&self, cx: &mut Context<Self>) -> AnyElement {
        let number = self.pane.number.max(1);
        let active = self.pane.active;
        div()
            .id(("pane-badge", number))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(theme::h_ctl())
            .rounded(theme::r_8())
            .border_1()
            .border_color(if active {
                theme::signal_line()
            } else {
                theme::line()
            })
            .text_size(theme::fs_12())
            .text_color(if active {
                theme::signal()
            } else {
                theme::text_muted()
            })
            .cursor_pointer()
            .child(number.to_string())
            .tooltip(crate::workspace::tooltip(t!("pane.drag_tip").into_owned()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    cx.emit(ExplorerEvent::BadgePress {
                        position: e.position,
                    });
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|_, e: &MouseUpEvent, _, cx| {
                    cx.stop_propagation();
                    cx.emit(ExplorerEvent::BadgeRelease {
                        control: e.modifiers.control,
                    });
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|_, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    cx.emit(ExplorerEvent::BadgeMenu {
                        position: e.position,
                    });
                }),
            )
            .into_any_element()
    }

    /// The navigation group's buttons put at the start of the pane bar, before Up (#707), in
    /// their order: Back and Forward for this pane's own history, Refresh and the pen, each
    /// unless hidden (while the layout editor is open the hidden ones too, faded). Their right
    /// click is the history (Back, Forward) or the group's menu, as in the sidebar. `lead` is
    /// drawn first, on this group's own gap: the pane number, or the empty box Home keeps so
    /// its path box stays where a folder's is.
    pub(super) fn render_pane_nav(
        &self,
        lead: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let editing = marks::on();
        let drawn = self.display.bar.nav_drawn(editing);
        if drawn.is_empty() && lead.is_none() {
            return None;
        }
        let (can_back, can_forward, can_refresh) = self.nav_state();
        // The active pane keeps the ids tests click ("back", "forward"). Another pane of a
        // split would otherwise paint over that same id, and a click would open its menu.
        let active_nav = !self.pane.split || self.pane.active;
        let back_id = if active_nav { "back" } else { "back-side" };
        let forward_id = if active_nav {
            "forward"
        } else {
            "forward-side"
        };
        let back_tip = history_tip(self, true);
        let forward_tip = history_tip(self, false);
        let history = |back: bool| {
            cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                cx.emit(ExplorerEvent::HistoryMenu {
                    back,
                    position: e.position,
                });
            })
        };
        let mut buttons: Vec<AnyElement> = Vec::new();
        if let Some(lead) = lead {
            buttons.push(lead);
        }
        buttons.extend(
            drawn
                .into_iter()
                .filter(|item| *item != Item::EditLayout)
                .map(|item| {
                    let el = match item {
                        Item::Back => self
                            .mark_here(div(), Mark::Item(Item::Back))
                            .on_mouse_down(MouseButton::Right, history(true))
                            .child(ghost_button(
                                back_id,
                                Icon::ArrowLeft,
                                can_back,
                                back_tip.clone(),
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.go_back(&GoBack, window, cx);
                                }),
                            ))
                            .into_any_element(),
                        Item::Forward => self
                            .mark_here(div(), Mark::Item(Item::Forward))
                            .on_mouse_down(MouseButton::Right, history(false))
                            .child(ghost_button(
                                forward_id,
                                Icon::ArrowRight,
                                can_forward,
                                forward_tip.clone(),
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.go_forward(&GoForward, window, cx);
                                }),
                            ))
                            .into_any_element(),
                        Item::Refresh => self.bar_item(
                            Item::Refresh,
                            ghost_button_signal(
                                "refresh",
                                Icon::Refresh,
                                self.refresh_tinted(),
                                can_refresh,
                                t!("nav.refresh"),
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.refresh(&Refresh, window, cx);
                                }),
                            ),
                            cx,
                        ),
                        _ => div().into_any_element(),
                    };
                    if self.display.bar.shows(item) {
                        el
                    } else {
                        div().opacity(0.35).child(el).into_any_element()
                    }
                }),
        );
        Some(
            div()
                .debug_selector(|| "pane-nav".to_owned())
                .flex()
                .flex_none()
                .items_center()
                .gap(theme::s_2())
                .children(buttons)
                .into_any_element(),
        )
    }

    /// `el`, the pane bar's button for `item`, with the right click that opens its menu.
    pub(super) fn bar_item(
        &self,
        item: Item,
        el: impl IntoElement,
        cx: &Context<Self>,
    ) -> AnyElement {
        // Where the layout editor finds it (`layout/marks.rs`).
        self.mark_here(div(), Mark::Item(item))
            .flex()
            .flex_none()
            .items_center()
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_bar_menu(Some(item), e.position, false, cx);
                }),
            )
            .child(el)
            .into_any_element()
    }

    /// A right click on the pane bar where no button of its own takes it (the room between its
    /// buttons, View options, "⋯"): the bar's menu, without the rows for one button.
    pub(super) fn bar_space(el: gpui::Div, cx: &Context<Self>) -> gpui::Div {
        el.on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_bar_menu(None, e.position, false, cx);
            }),
        )
    }

    /// The buttons of `region` drawn in this pane now, in their order, whether or not they fit
    /// (what folds into "⋯" keeps its place): where Shift+Alt and "Move left" or "Move right"
    /// move a button among them.
    pub(super) fn bar_shown(&self, region: Region) -> Vec<Item> {
        let bar = &self.display.bar;
        match region {
            Region::PaneActions => {
                let present = self.actions_present();
                bar.actions
                    .iter()
                    .copied()
                    .filter(|item| present.contains(item) && bar.shows(*item))
                    .collect()
            }
            Region::PaneTools => bar
                .tools
                .iter()
                .copied()
                .filter(|item| {
                    let present = match item {
                        Item::Sort => !self.search.mode,
                        Item::Sync => self.pane.pair_toggles && !self.locked,
                        Item::Compare => self.pane.pair_toggles,
                        _ => true,
                    };
                    // Hidden, the view switcher still has View options in its place.
                    present && (bar.shows(*item) || *item == Item::View)
                })
                .collect(),
            // The navigation group's buttons put here, which move among themselves.
            Region::Nav => bar.nav.iter().copied().filter(|i| bar.shows(*i)).collect(),
            Region::Sidebar => Vec::new(),
        }
    }

    /// Asks the window for the pane bar's menu at `position`, for `item` (or the bar itself).
    pub(super) fn open_bar_menu(
        &mut self,
        item: Option<Item>,
        position: Point<Pixels>,
        by_key: bool,
        cx: &mut Context<Self>,
    ) {
        let shown = item.map_or_else(Vec::new, |item| self.bar_shown(item.region()));
        cx.emit(ExplorerEvent::LayoutMenu {
            item,
            shown,
            position,
            by_key,
        });
    }

    /// Shift+Alt with Left, Right, Home or End on the pane bar's button `id`: it moves among the
    /// buttons of its segment drawn now, the keyboard stays on it, and screen readers are told
    /// where it went. `false` for a button that doesn't move (Up, the navigation group, "⋯").
    pub(super) fn move_bar_button(
        &mut self,
        id: &'static str,
        to: KeyMove,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(item) = Item::of_button(id).filter(|item| item.orderable()) else {
            return false;
        };
        let shown = self.bar_shown(item.region());
        let mut moved = None;
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(
                |st| moved = crate::layout::move_among(st, item, &shown, to),
                cx,
            );
        });
        if let Some((place, count)) = moved {
            self.tell_bar(crate::layout::moved_text(item, place, count), cx);
        }
        true
    }

    /// Tells screen readers `text` from the pane bar (a button moved, hidden or shown, the bar
    /// reset).
    pub(crate) fn tell_bar(&mut self, text: String, cx: &mut Context<Self>) {
        self.toolbar.said = Some(text);
        cx.notify();
    }
}

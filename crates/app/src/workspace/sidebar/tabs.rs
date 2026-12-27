//! The tab list's rows (the strip on top draws them too): a tab, its halves and buttons, and a
//! tab dropped past the last.

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, Context, Div, MouseButton, MouseDownEvent, Pixels,
    SharedString, Stateful, Window, div, prelude::*, px, svg,
};
use rust_i18n::t;

use super::{Sidebar, TabRow, here_layer, here_look};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{IconButton, IconButtonSize};
use crate::explorer::TakesDrops as _;
use crate::settings::SettingsStore;
use crate::theme;
use crate::workspace::{DraggedTab, TooltipBelowExt as _, Workspace};

impl Sidebar {
    /// The active tab is scrolled into view in the vertical tab list each time it changes (opened,
    /// switched to with keys), and again when the list changes height. Only as far as needed: a
    /// tab already in view stays where it is. Uses last frame's layout, like the tab strip on top.
    pub(super) fn reveal_tab(&self, active: usize) {
        let scroll = &self.tabs_scroll;
        let reveal = (active, scroll.bounds().size.height);
        if self.tabs_revealed.get() == Some(reveal) || reveal.1 <= px(0.) {
            return;
        }
        if scroll.bounds_for_item(active).is_some() {
            self.tabs_revealed.set(Some(reveal));
            scroll.scroll_to_item(active);
        } else {
            // Just opened, so not laid out yet: once more next frame (the list is drawn, so it
            // will be, and this doesn't repeat).
            self.frame_wanted.set(true);
        }
    }
}

/// The heading's tab-search button, where the collapse toggle used to sit: opens the
/// open-tabs and recently-closed-tabs search (Ctrl+Shift+A).
pub(in crate::workspace) fn tab_search_button(
    workspace: gpui::WeakEntity<Workspace>,
) -> Stateful<Div> {
    let label = t!("cmd.tab_search").to_string();
    IconButton::new("tab-search", Icon::Search, label.clone())
        .size(IconButtonSize::Compact)
        .icon_color(theme::text_subtle())
        .into_div()
        .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            let _ = workspace.update(cx, |this, cx| {
                this.open_tab_search(&crate::workspace::OpenTabSearch, window, cx);
            });
        })
        .tooltip_below(label)
}

/// Moves the tabs to `layout`, the one place a click on a tab layout button or menu item goes
/// through. Nothing else writes the layout while the window runs (splitting a tab, resizing the
/// window and folding the strip's buttons only draw differently), so the log line says which
/// control changed it when a report says the tabs moved on their own (#2105).
pub(in crate::workspace) fn set_tab_layout(
    layout: crate::settings::TabLayout,
    from: &str,
    cx: &mut App,
) {
    log::info!("tabs moved to {layout:?} from {from}");
    SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.tab_layout = layout, cx));
}

/// Toggles tabs between the sidebar and the top. `horizontal` is the current layout.
pub(in crate::workspace) fn tab_layout_button(horizontal: bool) -> Stateful<Div> {
    use crate::settings::TabLayout;
    let tip = if horizontal {
        t!("sidebar.tabs_to_side")
    } else {
        t!("sidebar.tabs_to_top")
    }
    .to_string();
    IconButton::new(
        "toggle-tab-layout",
        if horizontal {
            Icon::TabsSide
        } else {
            Icon::TabsTop
        },
        tip.clone(),
    )
    .size(IconButtonSize::Compact)
    .icon_color(theme::text_subtle())
    .into_div()
    // Apart from the Workspaces button beside it (two overlapping windows, which reads as a
    // split view): a click a little off it moved the tabs instead of opening the workspaces.
    .ml(theme::s_6())
    .on_click(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        let layout = if horizontal {
            TabLayout::Vertical
        } else {
            TabLayout::Horizontal
        };
        set_tab_layout(layout, "layout button", cx);
    })
    .tooltip_below(tip)
}

impl Workspace {
    /// Height the vertical tab list keeps when the window runs out of room: three tabs stay
    /// shown even in a short window, and the list scrolls past them. Fewer tabs keep just
    /// their rows.
    pub(super) fn tab_list_min_height(tabs: usize) -> Pixels {
        let shown = tabs.min(3) as f32;
        (theme::h_row_side() + theme::s_4()) * shown
    }

    /// Drops a tab onto empty space in the tab strip or list: moves it to the end.
    pub(in crate::workspace) fn drop_tab_at_end(
        &mut self,
        dragged: &DraggedTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The tab may already have moved during the drag; use its current index.
        let from = self.tab_drag.tab.take().unwrap_or(dragged.ix);
        let last = self.tabs.len().saturating_sub(1);
        // The tabs after it slide over, and it glides from under the pointer to the end.
        self.tab_drag.tabs.moving();
        if let Some(tab) = self.tabs.get(from) {
            self.tab_drag
                .tabs
                .settle(tab.id, window.mouse_position(), 1.);
        }
        self.move_tab(from, last, cx);
    }
}

impl Sidebar {
    /// What a tab is drawn with: its folder's own icon (#1176), as its favorite has it (#274),
    /// asked of the same cache each frame the tab is drawn, which reads it in the background;
    /// else its page's icon or a folder's. `None` from the cache under a page (the tab's
    /// `drop_folder` is none there), at a drive root, off the local disks, or until it is in.
    fn tab_icon_el(&self, tab: &TabRow, on_color: bool, cx: &mut Context<Self>) -> AnyElement {
        if let Some(folder) = &tab.drop_folder {
            let owner = cx.entity_id();
            let custom = self
                .folder_icons(owner, [folder.as_path()], theme::icon(), cx)
                .into_iter()
                .next()
                .flatten();
            if let Some(image) = custom {
                return gpui::img(image)
                    .size(theme::icon())
                    .flex_none()
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element();
            }
        }
        tab_icon(tab, on_color)
    }

    /// A tab of the narrowed column: its folder or page icon and a small pin mark. The name,
    /// paths and pin state are on hover and for screen readers.
    pub(super) fn render_tab_icon(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let tabs = &self.props.tabs;
        let Some(tab) = tabs.rows.get(ix) else {
            return div().into_any_element();
        };
        let active = ix == tabs.active;
        let row_h = theme::h_row_side();
        div()
            .id(gpui::ElementId::from(("tab-icon", tab.id)))
            .debug_selector(|| format!("tab-{ix}"))
            .h(row_h)
            .w_full()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::r_8())
            .cursor_pointer()
            .relative()
            .when_some(tab.color.filter(|_| !active), |d, color| {
                d.bg(theme::tab_row_tint(color))
            })
            .when(active && tab.color.is_some(), |d| {
                d.bg(theme::tab_row_selected(tab.color.unwrap_or_default()))
                    .text_color(theme::tab_on_color())
            })
            .when(active && tab.color.is_none(), |d| {
                let glide = &self.tabs_glide;
                d.when(!glide.moving(), |d| d.child(here_layer()))
                    .child(glide.mark(here_look()))
                    .text_color(theme::text())
            })
            .when(!active, |d| {
                d.text_color(theme::text_muted())
                    .hover(|s| s.bg(theme::wash()).text_color(theme::text()))
            })
            .on_click(self.on_window(move |this, _: &ClickEvent, window, cx| {
                this.activate(ix, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                self.on_window(move |this, e: &MouseDownEvent, _, cx| {
                    let items = this.tab_menu(ix, cx);
                    this.open_sidebar_menu(e.position, items, cx);
                }),
            )
            .a11y(gpui::Role::Tab, tab.full_title())
            .aria_selected(active)
            .when_some(
                tab.description(),
                gpui::StatefulInteractiveElement::aria_description,
            )
            .tooltip(crate::workspace::tooltip(tab.icon_hover_text()))
            .child(
                div()
                    .debug_selector(|| format!("tab-icon-{ix}"))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.tab_icon_el(tab, active && tab.color.is_some(), cx)),
            )
            // Pinned tabs are locked: a small pin says so where the name would have.
            .when(tab.pinned, |d| {
                d.child(
                    div().absolute().right_0().bottom_0().child(
                        gpui::svg()
                            .path(Icon::Pin.path())
                            .size(theme::icon_sm())
                            .text_color(if active && tab.color.is_some() {
                            theme::tab_on_color()
                        } else {
                            theme::text_subtle()
                        }),
                    ),
                )
            })
            .into_any_element()
    }

    /// "+" after the last tab: a full-width pill that opens Ctrl+T's "go to" (#301).
    pub(super) fn new_tab_button(&self, cx: &gpui::App) -> AnyElement {
        let (name, command) = crate::workspace::palette_overlay::new_tab_button_hint(cx);
        let tip = crate::commands::with_key(&name, command, cx);
        div()
            .id("new-tab")
            .debug_selector(|| "new-tab".to_owned())
            .mt(theme::s_4())
            .h(theme::h_row_side())
            .w_full()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::h_row_side() / 2.)
            .bg(theme::wash())
            .hover(|style| style.bg(theme::wash_strong()))
            .cursor_pointer()
            .a11y(gpui::Role::Button, name.to_string())
            .when_some(
                crate::commands::key_now(command, cx),
                gpui::StatefulInteractiveElement::aria_keyshortcuts,
            )
            .child(
                svg()
                    .path(Icon::Plus.path())
                    .size(theme::icon())
                    .text_color(theme::text_subtle()),
            )
            .on_click(self.on_window(|this, _: &ClickEvent, window, cx| {
                this.open_palette(&super::super::OpenPalette, window, cx);
            }))
            .tooltip_below(tip)
            .into_any_element()
    }

    fn tab_pin_button(&self, ix: usize, on_color: bool) -> IconButton {
        IconButton::new(
            ("tab-pin", ix),
            Icon::Lock,
            t!("sidebar.unpin_tab").into_owned(),
        )
        .size(IconButtonSize::Small)
        .icon_color(tab_button_ink(on_color))
        .lit_color(tab_button_ink(on_color))
        .tooltip(crate::workspace::tooltip(
            t!("sidebar.unpin_tab").to_string(),
        ))
        .on_click(self.on_window(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            this.toggle_pin(ix, cx);
        }))
    }

    fn tab_close_button(&self, ix: usize, on_color: bool) -> IconButton {
        IconButton::new(("tab-close", ix), Icon::Close, t!("sidebar.close_tab").into_owned())
            .size(IconButtonSize::Small)
            .icon_color(tab_button_ink(on_color))
            .lit_color(tab_button_ink(on_color))
            // Every icon-only button says what it does, as the pin beside it does.
            .tooltip(crate::workspace::tooltip(
                t!("sidebar.close_tab").to_string(),
            ))
            .on_click(self.on_window(move |this, _: &ClickEvent, window, cx| {
                cx.stop_propagation();
                this.close_tab_with_mouse(ix, window, cx);
            }))
    }

    /// What a press on tab `ix` does, wherever on it: go to it, close it (middle button) or open
    /// its menu.
    fn tab_presses(&self, ix: usize, el: Stateful<Div>) -> Stateful<Div> {
        el.on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
            let _ = e;
            this.activate(ix, window, cx);
        }))
        .on_mouse_down(
            MouseButton::Middle,
            self.on_window(move |this, _: &MouseDownEvent, window, cx| {
                // Pinned tabs don't close by accident; unpin first.
                if !this.tabs.get(ix).is_some_and(|t| t.pinned) {
                    this.close_tab_with_mouse(ix, window, cx);
                }
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            self.on_window(move |this, e: &MouseDownEvent, _, cx| {
                let items = this.tab_menu(ix, cx);
                this.open_sidebar_menu(e.position, items, cx);
            }),
        )
    }

    /// A sidebar tab with the space under it, which takes presses as the tab does and lights it,
    /// so nothing between two tabs is dead (#2414). The space is laid over the list's own gap:
    /// the tabs stay where they are. The `last` one has none under it, or the list would scroll by
    /// that much.
    fn with_gap(&self, ix: usize, id: u64, last: bool, tab: AnyElement) -> AnyElement {
        let group = SharedString::from(format!("tab-{ix}"));
        if last {
            return div().group(group).child(tab).into_any_element();
        }
        // The tab column's list gap (`render_tab_column`): the space covers it whole, or
        // its lower half stays dead.
        let gap = theme::s_4();
        let space = div()
            .id(("tab-gap", id))
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(gap)
            .cursor_pointer();
        div()
            .relative()
            .group(group)
            .pb(gap)
            .mb(-gap)
            .child(tab)
            .child(self.tab_presses(ix, space))
            .into_any_element()
    }

    /// One tab, in the sidebar's list or on the strip on top (tabs on top: the strip's style,
    /// wider, joined to the paper at the bottom). `strip_close` says the strip shows its close
    /// button (it is the active tab, or under the pointer).
    #[expect(
        clippy::too_many_lines,
        reason = "one tab's look, drag and menu together"
    )]
    pub(in crate::workspace) fn render_tab(
        &self,
        ix: usize,
        strip_close: bool,
        in_strip: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tabs = &self.props.tabs;
        let Some(tab) = tabs.rows.get(ix) else {
            return div().into_any_element();
        };
        let active = ix == tabs.active;
        // A selected colored tab sits on a dark fill: everything on it (name, count, lock,
        // close) takes the white foreground, not the usual subtle ink.
        let on_color = active && tab.color.is_some();
        let group = SharedString::from(format!("tab-{ix}"));
        let title = tab.title.clone();
        let count = super::super::grid::pane_count(tab.panes);
        let close_button = self.tab_close_button(ix, on_color);
        // The strip (horizontal layout, or the bar shown while the sidebar is collapsed) and the
        // vertical column share this row. `in_strip` is the strip's look.
        let horizontal = in_strip;
        // Tabs on top: the close button sits over the end of the tab, and its room is always
        // reserved in the tab's content width, shown (the active tab, the one under the
        // pointer) or not, so neither the tab nor its title moves under the pointer.
        let floating_close = horizontal && !tab.pinned;
        let close_shown = floating_close && strip_close;
        // Sidebar tabs follow the density like the other sidebar rows (#438); the top strip's
        // tabs fill its bar and keep their height.
        let row_h = if horizontal {
            theme::h_row()
        } else {
            theme::h_row_side()
        };
        // Keyed by the tab's identity rather than its place: GPUI keeps the hover and tooltip
        // state per id, so a place-based id left a moved tab with the tooltip of the tab that
        // used to sit there.
        let row = div()
            .id(gpui::ElementId::from(("tab", tab.id)))
            .debug_selector(|| format!("tab-{ix}"))
            // In the sidebar the space under the tab is of the group too (`Self::with_gap`).
            .when(horizontal, |d| d.group(group.clone()))
            .h(row_h)
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .pl(theme::s_8())
            .pr(if floating_close {
                theme::s_6() + super::super::tabstrip::close_room()
            } else {
                theme::s_6()
            })
            .rounded(theme::r_8())
            .cursor_pointer()
            // Slides from the old position after a reorder (the offset is relative).
            .relative()
            .when_some(tab.color.filter(|_| !active), |d, color| {
                d.bg(theme::tab_row_tint(color))
            })
            // A colored tab, when it is the current one, keeps a darker fill and white text.
            // The paper highlight would wash that color out.
            .when(active && tab.color.is_some(), |d| {
                d.bg(theme::tab_row_selected(tab.color.unwrap_or_default()))
                    .text_color(theme::tab_on_color())
            })
            // The active tab shares the paper surface with the list; no colored bar on its left.
            .when(active && tab.color.is_none(), |d| {
                // Drawn by the tab once its highlight has travelled here (#605).
                let glide = &self.tabs_glide;
                d.when(!glide.moving(), |d| d.child(here_layer()))
                    .child(glide.mark(here_look()))
                    .text_color(theme::text())
            })
            // Asked for again in the background (middle click): fades out from the accent color.
            .when_some(tab.flash, |d, serial| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(theme::r_8())
                        .with_animation(
                            ("tab-flash", serial as usize),
                            gpui::Animation::new(crate::motion::FLASH),
                            |el, t| el.bg(theme::blend(theme::signal_wash(), theme::clear(), t)),
                        ),
                )
            })
            .when(!active, |d| {
                let lit = |s: gpui::StyleRefinement| s.bg(theme::wash()).text_color(theme::text());
                d.text_color(theme::text_muted()).map(|d| {
                    if horizontal {
                        d.hover(lit)
                    } else {
                        d.group_hover(group.clone(), lit)
                    }
                })
            })
            // Dragging another tab over this one reorders live (workspace/tabdrag.rs); dropping on the right half
            // of the content area opens it side by side. Files dropped on a tab go into its current folder (#32).
            .map(|d| {
                let place = self.tab_drop_place(ix);
                d.children(place.spring_bar(cx)).drop_target(place)
            })
            // A tab let go over the tabs: its slot takes it (`Self::tab_drag_shell`).
            .map(|d| self.tab_presses(ix, d));
        // Title on the drag preview; both sides for dual pane.
        let drag_title = tab.full_title();
        let workspace = self.workspace.clone();
        let row = row
            .a11y(gpui::Role::Tab, drag_title.clone())
            .aria_selected(active)
            // A tab's title is only the folder's name (cut off in a narrow tab): the full path is
            // on hover, in the sidebar and on the strip alike. A pinned tab, drawn narrow, shows
            // its full title there too (#873) and tells a screen reader that it is pinned.
            .when_some(
                tab.description(),
                gpui::StatefulInteractiveElement::aria_description,
            )
            .when_some(tab.hover_text(), |d, tip| {
                d.tooltip(crate::workspace::tooltip(tip))
            });
        let row = row.on_drag(
            DraggedTab {
                ix,
                title: drag_title,
                page: tab.page,
                root: tab.root,
            },
            move |dragged, grab, _, cx| {
                let _ = workspace.update(cx, |ws, cx| {
                    ws.note_tabs_origin();
                    ws.tab_drag.tab = Some(dragged.ix);
                    if let Some(tab) = ws.tabs.get(dragged.ix) {
                        ws.tab_drag.tabs.lift(tab.id, grab);
                    }
                    cx.notify();
                });
                cx.new(|_| dragged.clone())
            },
        );
        let icon = self.tab_icon_el(tab, on_color, cx);
        // A pinned tab being renamed: the title is the box it is typed in. A tab of several
        // panes keeps the count beside the name.
        let title = match self.tab_rename_input(tab.id) {
            Some(input) => crate::place_names::rename_box(input),
            None => div()
                .debug_selector(move || format!("tab-title-{ix}"))
                .min_w_0()
                .truncate()
                .child(title)
                .into_any_element(),
        };
        let label = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(theme::s_4())
            .child(title)
            .when_some(count, |row, n| row.child(pane_count_chip(n, on_color)));
        let row = row.gap(theme::s_8()).child(icon).child(label);
        let row = if tab.pinned {
            // Pinned: a pin instead of the close button, always shown; clicking it unpins.
            row.child(self.tab_pin_button(ix, on_color))
        } else if floating_close {
            row.child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(theme::s_6())
                    .flex()
                    .items_center()
                    // Shown at once where hover styles see the pointer, in its reserved room.
                    .when(!close_shown, |d| {
                        d.invisible().group_hover(group, gpui::Styled::visible)
                    })
                    .child(close_button),
            )
        } else {
            row.child(
                // Close button only on the active tab or on hover.
                div()
                    .flex_none()
                    .when(!active, |d| {
                        d.invisible().group_hover(group, gpui::Styled::visible)
                    })
                    .child(close_button),
            )
        };
        let last = ix + 1 >= tabs.rows.len();
        let last_pinned = tab.pinned && tabs.rows.get(ix + 1).is_none_or(|t| !t.pinned);
        let shell = self.tab_drag_shell(ix, row);
        let shell = if horizontal {
            shell
        } else {
            self.with_gap(ix, tab.id, last, shell)
        };
        if last_pinned && !horizontal && !last {
            // A hairline under the pinned group sets it apart from the other tabs.
            div()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .child(shell)
                .child(
                    div()
                        .h(px(1.))
                        .mx(theme::s_8())
                        .my(theme::s_2())
                        .bg(theme::line()),
                )
                .into_any_element()
        } else {
            shell
        }
    }
}

/// The folder icon a tab's row shows: its page's icon, or the folder kind's.
fn tab_icon(tab: &TabRow, on_color: bool) -> AnyElement {
    match tab.page {
        Some(icon) => svg()
            .path(icon.path())
            .size(theme::icon())
            .flex_none()
            .text_color(if on_color {
                theme::tab_on_color()
            } else {
                theme::text_muted()
            })
            .into_any_element(),
        None if tab
            .archives
            .get(tab.active_pane)
            .copied()
            .flatten()
            .is_some() =>
        {
            tab.folder_icon(tab.active_pane)
        }
        None => super::folder_or_root(tab.root),
    }
}

impl TabRow {
    /// What hovering a tab of the narrowed column shows: its name, then the paths the expanded
    /// row's tooltip shows. A pinned row's own hover text already starts with its name.
    fn icon_hover_text(&self) -> String {
        if self.pinned {
            return self
                .hover_text()
                .unwrap_or_else(|| self.full_title().to_string());
        }
        let title = self.full_title();
        match &self.tip {
            Some(tip) if tip.as_str() != title.as_ref() => format!("{title}\n{tip}"),
            _ => title.to_string(),
        }
    }
}

/// The pane count beside a tab's name: the favorites bar's group chip, a quiet gray rounded
/// rectangle with the digit in the normal text color (2, 3 or 4).
/// Ink for a tab's pin and close buttons: white on a selected colored tab's dark fill, the
/// usual subtle ink otherwise.
fn tab_button_ink(on_color: bool) -> gpui::Rgba {
    if on_color {
        theme::tab_on_color()
    } else {
        theme::text_subtle()
    }
}

fn pane_count_chip(n: u8, on_color: bool) -> Div {
    div()
        .debug_selector(move || format!("tab-count-{n}"))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(theme::s_16())
        .min_w(theme::s_16())
        .px(theme::s_4())
        .rounded(theme::r_8())
        .bg(if on_color {
            theme::blend(theme::tab_on_color(), theme::clear(), 0.75)
        } else {
            theme::wash()
        })
        .text_size(theme::fs_12())
        .text_color(if on_color {
            theme::tab_on_color()
        } else {
            theme::text()
        })
        .child(n.to_string())
}

#[cfg(test)]
mod tests {
    use super::tab_button_ink;
    use crate::theme;

    /// On a selected colored tab the pin and close buttons take the white foreground the tab
    /// name uses; anywhere else they keep the subtle ink.
    #[test]
    fn tab_buttons_on_a_selected_colored_tab_are_white() {
        assert_eq!(tab_button_ink(true), theme::tab_on_color());
        assert_eq!(tab_button_ink(false), theme::text_subtle());
    }
}

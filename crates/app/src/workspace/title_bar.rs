//! The window's title row: one row across the whole window, above every column.
//!
//! `Workspace::render_body` assembles it from segments as wide as the columns under them: the
//! bookmarks tree when it is on the left (an empty drag area over it), the sidebar / vertical tab
//! column (its brand row, rail toggle or tabs heading), the folder tree (empty drag area), the
//! content's own title segment (the pane toolbar and search, or a page's name and search), and
//! the bookmarks tree when it is on the right (the Settings gear and window buttons over it).
//! The columns themselves start under this row, so the first vertical tab lines up with the top
//! of the body beside it and no column reaches into the title row.
//!
//! With the tab strip placed in the title bar (tabs on top, `Settings::tab_strip_place`), the
//! content segment reads, left to right: the Workspaces button, the tabs, "All tabs" once they
//! don't fit, "+" right after them, the empty drag area (what the tabs at their own widths
//! leave, never narrower than [`tabstrip::drag_min`]), the button that moves the tabs to the
//! sidebar and the operations button. The tab strip's own row goes away, and the search moves
//! into each pane's path box (`explorer/top_bar.rs`). The command palette (Ctrl+Shift+P) is in
//! a tab's menu instead of on the row.
//!
//! - Too narrow for the tabs: they shrink to their icon ([`tabstrip::TITLE_TAB_MIN_W`]), then
//!   the "All tabs" button lists them all. Narrower still, the Workspaces button and then "+"
//!   go into that list too ([`tabstrip::title_fold`]), so the drag area keeps its room.
//! - Every empty part of the row drags the window, and a double click there maximizes it (the
//!   system's title bar, through the drag areas); right click opens the window menu.

use gpui::{AnyElement, App, ClickEvent, Context, Window, div, prelude::*};
use rust_i18n::t;

use super::settings_panel::SettingsPanel;
use super::sidebar::SidebarAction;
use super::{OpenPalette, Workspace, drag_area, tabstrip};
use crate::assets::Icon;
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

/// What the active tab shows, split at the title row: `title` is the content's segment of the
/// window title row, `body` everything under it. `caption` is the Settings gear and window
/// buttons when they belong over the right-hand bookmarks tree instead of at the end of
/// `title`; the title row assembly puts them there.
pub(super) struct ContentLayout {
    pub(super) title: AnyElement,
    pub(super) caption: Option<AnyElement>,
    pub(super) body: AnyElement,
}

impl ContentLayout {
    pub(super) fn new(title: AnyElement, caption: Option<AnyElement>, body: AnyElement) -> Self {
        Self {
            title,
            caption,
            body,
        }
    }
}

impl Workspace {
    /// The tab strip is in the title bar (tabs on top, placed there).
    pub(super) fn tabs_in_title(cx: &App) -> bool {
        crate::explorer::tabs_in_title_bar(cx)
    }

    /// The tabs are on top in a row of their own, under the title row: the default with tabs on
    /// top.
    pub(super) fn strip_own_row(cx: &App) -> bool {
        if Self::horizontal_tabs(cx) {
            return !Self::tabs_in_title(cx);
        }
        // Vertical tabs live in the column beside the favorites. Collapsing the sidebar hides
        // that column; this bar keeps the tabs reachable until the sidebar opens again.
        theme::sidebar_collapsed()
    }

    /// The command menu under the title tabs. A page that covers the panes greys every button.
    pub(super) fn render_command_row(
        &self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let folder = self.page_focus(cx).is_none();
        let view = self.active_view().clone();
        view.update(cx, |explorer, cx| {
            explorer.render_command_row(folder, window, cx)
        })
    }

    /// How tall the rows above the panes (or the page) are: the title row, and the tab strip's
    /// own row under it.
    pub(super) fn top_rows_height(cx: &App) -> gpui::Pixels {
        let mut rows = 1.;
        if Self::strip_own_row(cx) {
            rows += 1.;
        }
        // Tabs in the title bar: the command menu is a row under the tabs.
        if Self::tabs_in_title(cx) {
            rows += 1.;
        }
        let mut height = theme::h_bar() * rows;
        if Self::bookmarks_bar_shown(cx) {
            height += theme::h_row();
        }
        height
    }

    /// The operations button while there are jobs, as a folder tab's title row has it (#2821),
    /// for a page's title segment too.
    pub(super) fn title_ops(&self, window: &Window, cx: &mut App) -> Option<AnyElement> {
        self.active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx))
    }

    /// The operations button, the gear and the window buttons at the end of a page's title
    /// segment. None with the tabs in the title bar, whose segment has them, and none while the
    /// bookmarks tree is on the right: then they are the title row's last segment, over the tree
    /// ([`Self::separate_caption`]).
    pub(super) fn page_caption(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        (!Self::tabs_in_title(cx) && !Self::bookmarks_tree_right(cx)).then(|| {
            Self::caption_element(self.title_ops(window, cx), self.settings_gear(cx), window)
        })
    }

    /// The operations button, gear and window buttons as their own title-row segment, over the
    /// right-hand bookmarks tree. `None` while the tree is elsewhere: then they end the
    /// content's title segment instead.
    /// `ops` is whether the operations button goes in it: a page's title segment has none of
    /// its own, while a folder's title row (and the tabs segment) already draws it.
    pub(super) fn separate_caption(
        &self,
        ops: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        Self::bookmarks_tree_right(cx).then(|| {
            let ops = ops.then(|| self.title_ops(window, cx)).flatten();
            Self::caption_element(ops, self.settings_gear(cx), window)
        })
    }

    /// The operations button, the Settings gear and the window buttons, as one piece of the
    /// title row.
    pub(super) fn caption_element(
        ops: Option<AnyElement>,
        gear: AnyElement,
        window: &Window,
    ) -> AnyElement {
        div()
            .flex()
            .flex_none()
            .items_center()
            .children(ops)
            .child(gear)
            .child(crate::explorer::caption_buttons(window))
            .into_any_element()
    }

    /// The Settings gear: one icon, the same size as the title bar's menu buttons, with no
    /// label. A click opens a short menu (theme, a few switches, then Settings…). Ctrl and a
    /// middle click open Settings in a tab. An update that is ready to restart sits just to its
    /// left.
    pub(super) fn settings_gear(&self, cx: &mut Context<Self>) -> AnyElement {
        let panel = self
            .pages
            .settings
            .as_ref()
            .filter(|p| self.shows(&p.owner))
            .map(|p| p.panel.downgrade());
        Self::settings_gear_of(cx.entity().downgrade(), panel, cx)
    }

    /// [`Self::settings_gear`] for a view of the window other than the workspace (Settings).
    /// `panel` is the Settings page while it is the one showing: the gear is then one of its
    /// controls and carries its keys.
    pub(super) fn settings_gear_of(
        ws: gpui::WeakEntity<Self>,
        panel: Option<gpui::WeakEntity<SettingsPanel>>,
        cx: &App,
    ) -> AnyElement {
        let open = panel.is_some();
        let click = ws.clone();
        let middle = ws;
        let mut gear =
            crate::components::IconButton::new("open-settings", Icon::Settings, t!("gear.menu"))
                .size(crate::components::IconButtonSize::Large)
                .selected(open);
        // While Settings is open the gear is one of that page's controls, so Tab reaches it.
        if open {
            gear = gear.key_stop();
        }
        let gear = gear
            .on_click(move |e: &ClickEvent, window, cx| {
                let _ = click.update(cx, |this, cx| {
                    if this.ctrl_clicked_page(
                        super::pages::PageKind::Settings,
                        e.modifiers(),
                        window,
                        cx,
                    ) {
                        return;
                    }
                    this.open_settings_menu(e.position(), cx);
                });
            })
            .into_div()
            .when_some(
                crate::commands::key_now("open_settings", cx),
                gpui::StatefulInteractiveElement::aria_keyshortcuts,
            )
            .tooltip_below(t!("gear.menu").into_owned())
            .on_mouse_down(
                gpui::MouseButton::Middle,
                move |e: &gpui::MouseDownEvent, window, cx| {
                    let _ = middle.update(cx, |this, cx| {
                        this.open_page_in_background(
                            super::pages::PageKind::Settings,
                            e.modifiers.control,
                            window,
                            cx,
                        );
                    });
                },
            );
        // The gear sits in the title row, outside the Settings page's own element, so while
        // that page shows it carries the page's keys itself, as its search box does: Tab
        // reaches the gear as one of the page's controls and must move on from it, not stop.
        div()
            .when_some(panel, SettingsPanel::page_keys)
            .flex()
            .flex_none()
            .items_center()
            // Over the right-hand bookmarks tree the badge would widen this segment past the
            // tree's column and push the window buttons; there it sits left of the search box
            // instead (TET-27).
            .children(
                (!Self::bookmarks_tree_right(cx))
                    .then(|| super::update_page::sidebar_badge(cx))
                    .flatten(),
            )
            .child(gear)
            .into_any_element()
    }

    /// The start of a page's title segment (tabs on top in a row of their own): an empty drag
    /// area while the sidebar's column isn't drawn ([`Self::window_lead`]), unless the bookmarks
    /// tree is on the left and that segment already starts the title row.
    pub(super) fn page_lead(cx: &mut Context<Self>) -> Option<AnyElement> {
        (theme::sidebar_gone() && !Self::bookmarks_tree_left(cx)).then(|| Self::window_lead(cx))
    }

    /// The middle of a page's own title row (the tabs not in the title bar): the page's `name`
    /// with its `icon`, then its `search` box where a folder tab's search box is (as far into the
    /// row and as wide, `explorer::title_search_place`), the room around them the window's drag
    /// area (`drag`: the ids of the two parts). Switching between a folder tab and the page
    /// leaves the box in place. Before a folder's title row was drawn, the box takes its share of
    /// the row in the middle of what is left.
    pub(super) fn page_title_middle(
        name: String,
        icon: Icon,
        search: Option<AnyElement>,
        drag: [&'static str; 2],
        ws: &gpui::WeakEntity<Self>,
        window: &Window,
        cx: &App,
    ) -> Vec<AnyElement> {
        let place = crate::explorer::title_search_place(window, cx);
        // The name's room: its padding, the icon, the gap and the text.
        let name_w =
            theme::s_8() * 3. + theme::icon() + crate::explorer::title_name_width(&name, window);
        let label = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_8())
            .px(theme::s_8())
            .child(
                gpui::svg()
                    .path(icon.path())
                    .size(theme::icon())
                    .text_color(theme::text_muted()),
            )
            .child(div().font_weight(theme::FW_STRONG).child(name))
            .into_any_element();
        let lead = super::drag_area_of(drag[0], ws.clone()).h_full();
        let trail = super::drag_area_of(drag[1], ws.clone()).flex_1().h_full();
        let Some(search) = search else {
            return vec![label, lead.flex_1().into_any_element()];
        };
        let badge = Self::bookmarks_tree_right(cx)
            .then(|| super::update_page::sidebar_badge(cx))
            .flatten();
        // The badge's width comes out of the lead, so it sits left of the search box
        // without pushing it right, past the row's end where its end would be cut off.
        // Wrapped, so its auto left margin (for the gear's row) takes no room here.
        let badge_w = if badge.is_some() {
            super::update_page::sidebar_badge_width(window, cx)
        } else {
            gpui::px(0.)
        };
        let badge = badge.map(|badge| div().flex_none().child(badge).into_any_element());
        // The flex gaps before the search box (label, lead, badge, search), and after the
        // window lead when the sidebar's column isn't drawn.
        let gaps = if theme::sidebar_gone() && !Self::bookmarks_tree_left(cx) {
            4.
        } else {
            3.
        };
        match place {
            Some((inset, width)) => vec![
                label,
                // Less the row's gaps before it, the badge, and after the window lead
                // ([`Self::page_lead`]), which a folder's title row has outside its own.
                lead.flex_none()
                    .w((inset - name_w - badge_w - theme::s_2() * gaps).max(theme::s_2()))
                    .into_any_element(),
                badge.unwrap_or_else(|| div().into_any_element()),
                div()
                    .flex_none()
                    .w(width)
                    .min_w(theme::h_ctl() * 3.)
                    .child(search)
                    .into_any_element(),
                trail.into_any_element(),
            ],
            None => vec![
                label,
                lead.flex_1().into_any_element(),
                badge.unwrap_or_else(|| div().into_any_element()),
                crate::page_filter::title_slot(search),
                trail.into_any_element(),
            ],
        }
    }

    /// Which of the title row's buttons stay on it, from where the row was laid out last.
    fn title_fold(&self) -> tabstrip::TitleFold {
        let cells = &self.strip.title;
        tabstrip::title_fold(
            cells.row.get(),
            cells.tail.get() + tabstrip::title_chrome(),
            theme::h_ctl(),
            theme::h_ctl(),
            tabstrip::drag_min(),
        )
    }

    /// How wide the tab strip is drawn in the title bar: the tabs at their own widths and no
    /// more, or what the row leaves them once its other parts and the drag area's minimum have
    /// theirs, whichever is less. So the tabs take their normal width first and shrink only when
    /// the row is full, and the drag area is what is left over. `None` before the row was laid
    /// out (the strip then takes its content's width).
    pub(super) fn title_strip_width(
        &self,
        window: &gpui::Window,
        cx: &gpui::App,
    ) -> Option<gpui::Pixels> {
        let cells = &self.strip.title;
        let row = cells.row.get();
        if row <= gpui::Pixels::ZERO {
            return None;
        }
        let fold = self.title_fold();
        let gap = theme::s_4();
        // The row's other parts, as `title_fold` counts them: the list button is always counted.
        let mut other =
            cells.tail.get() + tabstrip::title_chrome() + theme::h_ctl() + tabstrip::drag_min();
        if fold.new_tab {
            other += theme::h_ctl();
        }
        // The tab-search button at the front, the tabs and the gaps between them, with a gap
        // of slack for the strip's own first child.
        let natural = (0..self.tabs.len())
            .map(|ix| self.tab_width(ix, window, cx))
            .fold(gap + theme::h_ctl() + gap, |sum, w| sum + w + gap);
        Some(natural.min((row - other).max(gpui::Pixels::ZERO)))
    }

    /// The content's title segment with the tab strip in it (see the module docs), and the
    /// gear and window buttons apart from it while they sit over the right-hand bookmarks
    /// tree.
    pub(super) fn render_title_tabs(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Option<AnyElement>) {
        let cells = self.strip.title.clone();
        let fold = self.title_fold();
        let edges = tabstrip::StripEdges::of(&self.strip.scroll);
        // The list shows the tabs that don't fit, and what the row had no room for.
        let list = edges.overflow || !fold.new_tab;
        let ops = self
            .active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx));
        let caption = self.separate_caption(false, window, cx);
        // The Settings gear, the window buttons and the space after them, which the bands
        // above and below the controls leave alone (maximized, the buttons reach the screen
        // edge). Over the right-hand bookmarks tree they are not in this segment, and the
        // bands run its whole width.
        let caption_w = if caption.is_some() {
            gpui::Pixels::ZERO
        } else {
            theme::h_ctl()
                + theme::s_8()
                + theme::h_ctl() * 3.
                + theme::s_2() * 2.
                + theme::s_8() * 2.
        };
        let title = div()
            .id("title-tabs")
            .debug_selector(|| "title-tabs".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h_full()
            .w_full()
            .child(tabstrip::measure_width(&cells.row))
            .children(Self::title_bands(caption_w, cx))
            // Dropping a tab on the row past the tabs moves it to the end, as on the strip.
            .on_drop(cx.listener(Self::drop_tab_at_end))
            // Without the sidebar's column, an empty drag at the start, unless the bookmarks
            // tree on the left already starts the title row.
            .when(
                theme::sidebar_gone() && !Self::bookmarks_tree_left(cx),
                |d| d.child(Self::window_lead(cx)),
            )
            .child(drag_area("title-start", cx).flex_none().w(theme::s_8()).h_full())
            .child(self.render_tab_strip(true, window, cx))
            .when(list, |d| d.child(Self::all_tabs_list(fold, cx)))
            .when(fold.new_tab, |d| d.child(Self::title_new_tab(cx)))
            // The empty title bar: the window's drag area, never narrower than its minimum.
            .child(
                drag_area("title-drag", cx)
                    .debug_selector(|| "title-drag".to_owned())
                    .flex_1()
                    .min_w(tabstrip::drag_min())
                    .h_full(),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h_full()
                    .child(tabstrip::measure_width(&cells.tail))
                    // Back to the sidebar, as at the end of the strip's own row.
                    .child(super::sidebar::tab_layout_button(true))
                    .children(ops)
                    .when(caption.is_none(), |d| {
                        d.child(
                            div()
                                .ml(theme::s_8())
                                .flex_none()
                                .child(self.settings_gear(cx)),
                        )
                        .child(crate::explorer::caption_buttons(window))
                        .child(
                            drag_area("title-end", cx)
                                .debug_selector(|| "title-end".to_owned())
                                .w(theme::s_8())
                                .h_full(),
                        )
                    }),
            )
            .into_any_element();
        (title, caption)
    }

    /// Empty title bar above and below the controls (they're shorter than the row), as drag
    /// areas, stopping `right` short of the row's end where the window buttons sit. First in the
    /// row, so the controls are on top of them.
    fn title_bands(right: gpui::Pixels, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let band = (theme::h_bar() - theme::h_ctl()) / 2.;
        [
            drag_area("title-band-top", cx)
                .absolute()
                .top_0()
                .left_0()
                .right(right)
                .h(band)
                .into_any_element(),
            drag_area("title-band-bottom", cx)
                .absolute()
                .bottom_0()
                .left_0()
                .right(right)
                .h(band)
                .into_any_element(),
        ]
    }

    /// The start of the title row while the sidebar's column isn't drawn (`theme::sidebar_gone`,
    /// every section hidden with the tabs on top): an empty drag area, where the sidebar's top
    /// row used to start.
    pub(super) fn window_lead(cx: &mut Context<Self>) -> AnyElement {
        Self::window_lead_of(cx.entity().downgrade())
    }

    /// [`Self::window_lead`] for a view of the window other than the workspace (Settings).
    pub(super) fn window_lead_of(ws: gpui::WeakEntity<Self>) -> AnyElement {
        // The Tetra brand after the window's gap before the paper. Dragging it moves the
        // window; a right click opens nothing (not a system caption).
        super::drag_area_quiet("window-lead", ws)
            .debug_selector(|| "window-lead".to_owned())
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .pl(theme::s_8())
            .pr(theme::s_8())
            .child(crate::brand::title_brand())
            .into_any_element()
    }

    /// "+" right after the last tab: a new tab, as Ctrl+T.
    fn title_new_tab(cx: &mut Context<Self>) -> AnyElement {
        let (name, command) = super::palette_overlay::new_tab_button_hint(cx);
        let tip = crate::commands::with_key(&name, command, cx);
        crate::components::IconButton::new("strip-new-tab", Icon::Plus, name)
            .into_div()
            .when_some(
                crate::commands::key_now(command, cx),
                gpui::StatefulInteractiveElement::aria_keyshortcuts,
            )
            .tooltip_below(tip)
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.open_palette(&OpenPalette, window, cx);
            }))
            .into_any_element()
    }

    /// "All tabs": lists every tab to switch to, with what the row had no room for (`fold`).
    pub(super) fn all_tabs_list(fold: tabstrip::TitleFold, cx: &mut Context<Self>) -> AnyElement {
        crate::components::IconButton::new("all-tabs", Icon::ChevronRight, t!("tabs.all"))
            .turn(std::f32::consts::FRAC_PI_2)
            .into_div()
            .tooltip_below(t!("tabs.all").into_owned())
            .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                let items = this.all_tabs_menu(fold, cx);
                this.open_sidebar_menu(e.position(), items, cx);
            }))
            .into_any_element()
    }

    /// The rows of the "All tabs" list: each tab by its title, then a new tab and the workspaces
    /// when the row had no room for their buttons.
    pub(super) fn all_tabs_menu(
        &self,
        fold: tabstrip::TitleFold,
        cx: &App,
    ) -> Vec<(gpui::SharedString, SidebarAction)> {
        let rows = &self.sidebar.read(cx).props.tabs.rows;
        let mut items: Vec<(gpui::SharedString, SidebarAction)> = rows
            .iter()
            .enumerate()
            .map(|(ix, row)| (row.full_title(), SidebarAction::SwitchToTab(ix)))
            .collect();
        if !fold.new_tab {
            let name = super::palette_overlay::new_tab_button_hint(cx).0;
            items.push((name, SidebarAction::NewTab));
        }
        items
    }
}

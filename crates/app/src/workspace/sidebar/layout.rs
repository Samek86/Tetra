//! The favorites column: Home, favorites, This PC and Network, in the order the user arranged
//! (`layout.rs`). The tab list is the column beside this one. A saved `tabs` key in that order
//! is kept and does not split this column. `sidebar_split` is still stored and is not read.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, ScrollHandle, SharedString,
    Stateful, div, prelude::*, px,
};

use super::Sidebar;
use super::sections::{section_id, section_rule};
use crate::a11y::A11yExt as _;
use crate::explorer::drop_policy::Target as DropTarget;
use crate::layout::Item;
use crate::settings::{SettingsStore, SidebarSection};
use crate::theme;
use crate::workspace::Workspace;
use crate::workspace::sidebar_keys::NavRow;
use crate::workspace::tabdrag::PlaceRow;

/// How much more readily the tab list shrinks than the places above it when the sidebar runs out
/// of room (flex shrink factors): it gives way to its minimum before the places shrink.
pub(in crate::workspace) const TABS_GIVE_WAY: f32 = 1000.;

/// `items` in `list`, scrolling on its own inside `frame` (which sets its size). A row cut off by the
/// bottom edge is dimmed, the more of it is hidden the more, so it reads as going on below rather
/// than broken. (A gradient over it can't match the Mica background.)
pub(in crate::workspace) fn scrolling(
    list: Stateful<Div>,
    items: Vec<AnyElement>,
    scroll: &ScrollHandle,
    frame: Div,
) -> Div {
    scrolling_over(None, list, items, scroll, frame)
}

/// [`scrolling`], with `under` drawn before the list, under its rows (the highlight travelling
/// to the current row, [`crate::motion::Glide::layer`]).
pub(super) fn scrolling_over(
    under: Option<AnyElement>,
    list: Stateful<Div>,
    items: Vec<AnyElement>,
    scroll: &ScrollHandle,
    frame: Div,
) -> Div {
    let dimmed = cut_rows(scroll, items.len());
    let items = items
        .into_iter()
        .zip(dimmed.clone())
        .map(|(item, cut)| match cut {
            Some(opacity) => div()
                .debug_selector(|| "cut-row".to_owned())
                .flex()
                .flex_col()
                .opacity(opacity)
                .child(item)
                .into_any_element(),
            None => item,
        });
    // Dimmed by where the rows were last frame: with the window another height, or more or fewer
    // rows, others are cut off now, so they are drawn once more. After the list, which it asks.
    let check = {
        let scroll = scroll.clone();
        gpui::canvas(
            move |_, window, _| {
                if cut_rows(&scroll, dimmed.len()) != dimmed {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    };
    frame
        .flex()
        .flex_col()
        .children(under)
        .child(
            list.flex_initial()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .children(items),
        )
        .child(check)
}

/// How each of the `count` rows of a scrolling list is dimmed, where it was laid out last
/// ([`cut_opacity`]).
fn cut_rows(scroll: &ScrollHandle, count: usize) -> Vec<Option<f32>> {
    // Row positions are laid out unscrolled; the edges in those terms follow the current scroll. A
    // row cut off at either edge fades by how much of it is hidden, so the top reads like the
    // bottom instead of a hard cut.
    // The wheel may have pushed the offset past the ends; it is only brought back as the list is
    // laid out (#1055).
    let offset = scroll.offset().y.clamp(-scroll.max_offset().y, px(0.));
    let view = (
        scroll.bounds().top() - offset,
        scroll.bounds().bottom() - offset,
    );
    // Only rows: the tiles are one item, which would fade whole with a sliver of it cut off.
    let tallest = theme::h_row_side() * 1.6;
    (0..count)
        .map(|ix| {
            scroll
                .bounds_for_item(ix)
                .filter(|b| b.size.height <= tallest)
                .and_then(|b| cut_opacity((b.top(), b.size.height), view))
        })
        .collect()
}

/// The opacity of a row (its top and height) that an edge of the view (top and bottom) cuts off;
/// `None` where it is all in view.
pub(super) fn cut_opacity(
    row: (gpui::Pixels, gpui::Pixels),
    view: (gpui::Pixels, gpui::Pixels),
) -> Option<f32> {
    let ((top, height), (above, below)) = (row, view);
    let bottom = top + height;
    let hidden = if top < below && bottom > below + px(0.5) {
        (bottom - below) / height
    } else if bottom > above && top < above - px(0.5) {
        (above - top) / height
    } else {
        return None;
    };
    Some(CUT_ROW_OPACITY.0 + CUT_ROW_OPACITY.1 * (1. - hidden.clamp(0., 1.)))
}

/// Opacity of a row cut off at the bottom of a scrolling list: base plus this much times the
/// visible fraction.
const CUT_ROW_OPACITY: (f32, f32) = (0.2, 0.5);

/// Under the sticky Home row while the places are scrolled down: a hairline with a soft shadow
/// below it, so the tiles and rows read as going on under it rather than starting cut off (on a
/// dark theme the shadow alone hardly shows). It takes no clicks.
fn scroll_shadow() -> AnyElement {
    let shade: gpui::Hsla = theme::scrim().into();
    div()
        .debug_selector(|| "sidebar-scroll-shadow".to_owned())
        .absolute()
        .top_0()
        // The sidebar's whole width, past its padding.
        .left(-theme::s_12())
        .right(-theme::s_8())
        .h(theme::s_8())
        .border_t_1()
        .border_color(theme::line())
        .bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(shade, 0.),
            gpui::linear_color_stop(gpui::Hsla { a: 0., ..shade }, 1.),
        ))
        .into_any_element()
}

/// Where the sidebar's sections go, in the order arranged (R-10): the tabs (in the sidebar) part
/// them into the places above the tabs and the ones below, each list scrolling on its own. The
/// Home row stays above the places, still while they scroll, while it is the first section shown.
pub(in crate::workspace) struct SectionRuns {
    /// The Home row is drawn above the places' list, not in it.
    pub(in crate::workspace) sticky_home: bool,
    /// The sections drawn above the tabs (or all of them, with the tabs on top), hidden ones too:
    /// each knows to draw nothing then.
    pub(in crate::workspace) above: Vec<Item>,
    /// The sections drawn below the tabs.
    pub(in crate::workspace) below: Vec<Item>,
    /// The list above the tabs is drawn: something there is shown, or nothing below them is
    /// either while the layout editor is open (the list keeps its place for a section dragged
    /// back). Otherwise, with nothing in it, it isn't: no empty room above the tabs.
    pub(in crate::workspace) above_drawn: bool,
}

impl SectionRuns {
    /// The runs as arranged now, with the tabs on top (`horizontal`) or in the sidebar.
    pub(in crate::workspace) fn of(horizontal: bool, cx: &App) -> Self {
        Self::showing(horizontal, false, cx)
    }

    /// [`Self::of`], drawing Favorites, This PC and Network even while they live on the
    /// bookmarks bar. The rename peek opens the full sidebar over the rail, and the rename box
    /// is a row of that column.
    fn showing(horizontal: bool, show_places: bool, cx: &App) -> Self {
        let Some(store) = SettingsStore::try_global(cx) else {
            return Self {
                sticky_home: true,
                above: crate::layout::Region::Sidebar
                    .items()
                    .iter()
                    .copied()
                    .filter(|item| show_places || !on_the_bookmarks_bar(*item, cx))
                    .collect(),
                below: Vec::new(),
                above_drawn: true,
            };
        };
        let s = &store.read(cx).settings;
        let order = crate::layout::order(crate::layout::Region::Sidebar, s)
            .into_iter()
            .filter(|item| show_places || !on_the_bookmarks_bar(*item, cx))
            .collect::<Vec<_>>();
        let shown = |item: &Item| !crate::layout::is_hidden(*item, s);
        let tabs_at = if horizontal {
            None
        } else {
            order.iter().position(|i| *i == Item::Tabs)
        };
        let (mut above, below): (Vec<Item>, Vec<Item>) = match tabs_at {
            Some(ix) => (order[..ix].to_vec(), order[ix + 1..].to_vec()),
            None => (
                order.iter().copied().filter(|i| *i != Item::Tabs).collect(),
                Vec::new(),
            ),
        };
        let first = order
            .iter()
            .find(|i| shown(i) && (**i != Item::Tabs || !horizontal))
            .copied();
        // While the layout editor is open Home is a row of the list like the other sections, so
        // dragging it doesn't change what the sidebar is made of under the drag.
        let editing = crate::layout::marks::on();
        let sticky_home = !editing && first == Some(Item::Home);
        if sticky_home {
            above.retain(|i| *i != Item::Home);
        }
        // With every section hidden the lists aren't drawn (no empty room above the tabs); while
        // the layout editor is open the hidden sections are drawn too, faded, where they are.
        let above_drawn = above.iter().any(shown) || (editing && !above.is_empty());
        Self {
            sticky_home,
            above,
            below,
            above_drawn,
        }
    }
}

/// Favorites, This PC and Network stay on the bookmarks bar, and on the places column when the
/// tabs are on top and that column is open. The vertical tab list and the collapsed rail do not
/// draw them.
fn on_the_bookmarks_bar(item: Item, cx: &App) -> bool {
    let (horizontal, collapsed) = SettingsStore::try_global(cx).map_or((false, false), |store| {
        let settings = &store.read(cx).settings;
        (
            settings.tab_layout == crate::settings::TabLayout::Horizontal,
            settings.sidebar_collapsed,
        )
    });
    // Tabs on top, sidebar open: the places column draws all three. The collapsed rail leaves
    // them on the bookmarks bar (a second copy of a favorite there repeats an accessibility node).
    if horizontal && !collapsed {
        return false;
    }
    matches!(item, Item::Favorites | Item::ThisPc | Item::Network)
}

/// A hidden section's place while the layout editor is open: its icon and name, faded, where
/// the editor puts its handle (`layout/marks.rs`), which shows it again.
fn hidden_section_row(item: Item) -> AnyElement {
    use crate::layout::marks::{Mark, mark};
    let key = item.key();
    mark(div(), Mark::Item(item))
        .debug_selector(move || format!("hidden-section-{key}"))
        .flex_none()
        .h(theme::h_row_side())
        .mx(theme::s_8())
        .px(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .opacity(0.4)
        .child(
            gpui::svg()
                .path(crate::layout::item_icon(item).path())
                .flex_none()
                .size(theme::icon())
                .text_color(theme::text_muted()),
        )
        .child(
            div()
                .text_size(theme::fs_13())
                .text_color(theme::text_muted())
                .child(item.name()),
        )
        .into_any_element()
}

impl Sidebar {
    /// Whether the Home row is drawn above the places, still while they scroll (see
    /// [`SectionRuns`]).
    pub(in crate::workspace) fn home_sticky(cx: &App) -> bool {
        // Tabs are not a section of this column, so Home sticks the way it does with tabs on top.
        SectionRuns::of(true, cx).sticky_home
    }

    /// The rows of `sections`, in their order, for one of the places' lists. A heading has a
    /// rule above it when something is drawn above it: a row of this list, the tabs above the
    /// list (`below_tabs`), or, for Favorites, the Home row standing above the list
    /// (`home_above`), as before sections could move.
    #[expect(
        clippy::too_many_lines,
        reason = "each section in turn, with its rules, its rows and its faded place when hidden"
    )]
    fn place_rows(
        &self,
        sections: &[Item],
        (below_tabs, home_above): (bool, bool),
        current: Option<&std::path::Path>,
        places: &[crate::shell::Place],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let settings = &SettingsStore::global(cx).read(cx).settings;
        let this_pc_collapsed = settings.is_collapsed(SidebarSection::ThisPc);
        let this_pc_hidden = settings.is_hidden(SidebarSection::ThisPc);
        let network_collapsed = settings.is_collapsed(SidebarSection::Network);
        let network_hidden = settings.is_hidden(SidebarSection::Network);
        let shelf_hidden = settings.is_hidden(SidebarSection::Shelf);
        let recycle_hidden = settings.is_hidden(SidebarSection::RecycleBin);
        let favorites_hidden = settings.is_hidden(SidebarSection::Favorites);
        // Whether the favorites draw a list of folder rows (not just tiles, or a heading folded).
        let favorites_listed = !favorites_hidden
            && !settings.is_collapsed(SidebarSection::Favorites)
            && !settings.pinned.is_empty();
        // While the layout editor is open, a hidden section keeps its place, faded.
        let editing = crate::layout::marks::on();
        let mut items: Vec<AnyElement> = Vec::new();
        let mut pins_end = None;
        // Where each section's rows start, for the layout editor's slides.
        let mut starts: Vec<(Item, usize)> = Vec::new();
        // The section drawn last: the Recycle Bin and the Shelf right under the favorites read as
        // theirs, without a rule between, as before they were sections of their own (#1026).
        let mut last: Option<Item> = None;
        for section in sections {
            starts.push((*section, items.len()));
            let drawn_before = items.len();
            let rule = !items.is_empty() || below_tabs;
            let under_favorites =
                matches!(last, Some(Item::Favorites | Item::RecycleBin | Item::Shelf));
            // Their icon lines up with the favorites' rows (after a tree chevron's room) only
            // under a list of them; as a section of their own, with Home's and the headings'
            // (#1028).
            let indented = under_favorites && favorites_listed;
            match section {
                Item::Home => {
                    if let Some(row) = self.render_home_button(true, cx) {
                        if rule {
                            items.push(section_rule("open-home"));
                        }
                        items.push(row.into_any_element());
                    } else if editing {
                        items.push(hidden_section_row(Item::Home));
                    }
                }
                Item::Favorites => {
                    if favorites_hidden && editing {
                        items.push(hidden_section_row(Item::Favorites));
                    }
                    let offset = items.len();
                    let (pins, start) = self.render_pins(current, rule || home_above, offset, cx);
                    items.extend(pins);
                    if let Some(start) = start {
                        self.drop_in(SidebarSection::Favorites, &mut items, offset + start);
                    }
                    pins_end = Some(items.len());
                }
                Item::RecycleBin => {
                    if recycle_hidden {
                        if editing {
                            items.push(hidden_section_row(Item::RecycleBin));
                        }
                    } else {
                        if rule && !under_favorites {
                            items.push(section_rule("open-recycle"));
                        }
                        items.push(self.render_recycle_section(indented, cx));
                    }
                }
                // The Shelf's rows (#323, #1028).
                Item::Shelf => {
                    if shelf_hidden {
                        if editing {
                            items.push(hidden_section_row(Item::Shelf));
                        }
                    } else {
                        if rule && !under_favorites {
                            items.push(section_rule("shelf-row"));
                        }
                        items.extend(self.render_shelf(indented, cx));
                    }
                }
                Item::ThisPc => {
                    // Hidden (#323): no row of the current folder to scroll to.
                    if this_pc_hidden {
                        if editing {
                            items.push(hidden_section_row(Item::ThisPc));
                        }
                        continue;
                    }
                    if rule {
                        items.push(section_rule(section_id(SidebarSection::ThisPc).0));
                    }
                    items.push(
                        self.section_header(
                            SidebarSection::ThisPc,
                            this_pc_collapsed,
                            Vec::new(),
                            cx,
                        )
                        .into_any_element(),
                    );
                    if !this_pc_collapsed {
                        let start = items.len();
                        self.render_this_pc(places, current, network_hidden, &mut items, cx);
                        self.drop_in(SidebarSection::ThisPc, &mut items, start);
                    }
                }
                Item::Network => {
                    // Hidden (#387): no heading, rows or add button.
                    if !network_hidden {
                        self.render_network(
                            places,
                            current,
                            network_collapsed,
                            rule,
                            &mut items,
                            cx,
                        );
                    } else if editing {
                        items.push(hidden_section_row(Item::Network));
                    }
                }
                _ => {}
            }
            if items.len() > drawn_before {
                last = Some(*section);
            }
        }
        // Under the favorites, rows move with them: a row more or less in the list moves them all.
        if let Some(end) = pins_end
            && self.favorite_drag.rows.wanted()
        {
            let after: Vec<AnyElement> = items.drain(end..).collect();
            items.extend(
                after
                    .into_iter()
                    .enumerate()
                    .map(|(ix, row)| self.favorite_drag.rows.item(PlaceRow::After(ix), row)),
            );
        }
        // While the layout editor moves the sections, each row slides with its section.
        if self.sections_flip.wanted() {
            let section_of = |ix: usize| {
                starts
                    .iter()
                    .rev()
                    .find(|(_, start)| *start <= ix)
                    .map_or((Item::Home, ix), |(section, start)| (*section, ix - start))
            };
            items = items
                .into_iter()
                .enumerate()
                .map(|(ix, row)| self.sections_flip.row(section_of(ix), row))
                .collect();
        }
        items
    }

    /// The tabs' heading, as the tab column's segment of the window title row: the Tetra
    /// brand in a drag area (unless it already starts the title row over the left-hand
    /// bookmarks tree). A
    /// section of its own, which Shift+Alt with Up and Down and its menu move among the others
    /// (R-10). The tab list under the title row starts at the body's top, in line with the
    /// content beside it.
    pub(in crate::workspace) fn tabs_heading(&self, cx: &App) -> AnyElement {
        let logo = !Workspace::bookmarks_tree_left(cx);
        let layout = &self.props.tabs.layout;
        let header = div()
            .id("tabs-header")
            .debug_selector(|| "tabs-header".to_owned())
            .a11y(gpui::Role::Heading, t!("sidebar.tabs"))
            // Where the layout editor finds the tabs' section (`layout/marks.rs`).
            .map(|d| {
                use crate::layout::marks::{Mark, mark};
                mark(d, Mark::Item(Item::Tabs))
            })
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w(theme::tab_column_width())
            .h_full()
            .child(super::super::tabmove::area_recorder(
                layout,
                super::super::tabmove::AreaPart::ListHead,
            ))
            .on_mouse_down(
                MouseButton::Right,
                self.on_window(|this, e: &MouseDownEvent, _, cx| {
                    let items = Workspace::tabs_heading_menu(cx);
                    this.open_sidebar_menu(e.position, items, cx);
                }),
            )
            .map(|d| {
                let Some(zone) = self.pin_drop_zone() else {
                    // Empty title-row drag area: dragging it moves the window. A right click
                    // on it opens nothing (not a system caption, so Windows shows no menu).
                    // The side padding is drag area too, at the same width.
                    return d
                        .child(
                            super::super::drag_area_quiet(
                                "tabs-header-lead",
                                self.workspace.clone(),
                            )
                            .flex_none()
                            .w(theme::s_8())
                            .h_full(),
                        )
                        .child(
                            super::super::drag_area_quiet(
                                "tabs-header-drag",
                                self.workspace.clone(),
                            )
                            .debug_selector(|| "tabs-header-drag".to_owned())
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .items_center()
                            .when(logo, |d| {
                                d.pl(theme::s_4()).child(crate::brand::title_brand())
                            }),
                        )
                        .child(super::tabs::tab_search_button(self.workspace.clone()))
                        .child(
                            super::super::drag_area_quiet(
                                "tabs-header-end",
                                self.workspace.clone(),
                            )
                            .flex_none()
                            .w(theme::s_8())
                            .h_full(),
                        );
                };
                // Dragging an unpinned tab: the heading turns into the pin zone, between
                // the same side padding.
                d.child(div().flex_none().w(theme::s_8()).h_full())
                    .child(zone.flex_1().min_w_0())
                    .child(div().flex_none().w(theme::s_8()).h_full())
            });
        Self::nav_row(
            &self.keys,
            header,
            SharedString::from("section-tabs-header"),
            false,
            || NavRow {
                depth: 0,
                expanded: None,
                // Nothing to open: the tabs are the rows under it, reached with the mouse or
                // Ctrl+Tab.
                open: Rc::new(|_, _, _| {}),
                expand: None,
                menu: Some(Rc::new(|_, cx| Workspace::tabs_heading_menu(cx))),
                pin: None,
                section: Some(Item::Tabs),
            },
            self.workspace.clone(),
        )
        .into_any_element()
    }

    /// The places, then the tabs with their heading (with tabs in the sidebar), in the order the
    /// sections were arranged ([`SectionRuns`]).
    #[expect(
        clippy::too_many_lines,
        reason = "the places, then the tabs with their heading, read top to bottom"
    )]
    pub(in crate::workspace) fn render_places_and_tabs(
        &self,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(view) = self.props.view.clone() else {
            return div().id("sidebar");
        };
        self.snap_tile_rows();
        if let Some((row, below)) = self.keys.start_frame() {
            self.reveal_row(row, below);
        }
        let current = self.here(cx);
        let places = Arc::clone(&view.read(cx).places);
        // Places (pins, This PC, Network) and the vertical tab list each scroll on their own. When
        // they don't both fit, the tab list gives way first, down to three tabs, so opening many
        // tabs doesn't squeeze the places; only then do the places shrink too. The tabs never
        // fall below the fold, where nothing showed they were there. With room to spare, nothing
        // changes: the places take their height and the tabs follow right under them.
        // The tab list is its own column. A saved `tabs` key in the section order is kept and
        // does not split this column (`SectionRuns::of(true)`).
        let horizontal = true;
        // The peek is the full places column over the rail, including the favorite being renamed.
        let runs = SectionRuns::showing(horizontal, self.peek.is_open(), cx);
        // The favorites, their list and the Shelf.
        self.favorite_drag
            .tiles
            .frame(self.favorite_drag.pin_dragging);
        self.favorite_drag
            .rows
            .frame(self.favorite_drag.pin_dragging);
        // The current folder's highlight travels to its row (or tile) when it changes (#605).
        self.places_glide.target(current.as_ref());
        self.tiles_below.set(runs.below.contains(&Item::Favorites));
        // This PC or Network sets it again where it is drawn.
        self.here_row.set(None);
        let items = self.place_rows(
            &runs.above,
            (false, runs.sticky_home),
            current.as_deref(),
            &places,
            cx,
        );
        self.keys.below.set(false);
        self.reveal_here();
        // After the favorites are drawn: whether the current folder is one of them is known.
        let this_pc_open = {
            let settings = &SettingsStore::global(cx).read(cx).settings;
            !settings.is_collapsed(SidebarSection::ThisPc)
                && !settings.is_hidden(SidebarSection::ThisPc)
        };
        if this_pc_open {
            self.schedule_follow(current.as_ref(), &places, cx);
        }
        // The tiles and rows went under the Home row: a shadow there says so.
        let scrolled = self.places_scroll.offset().y < px(-0.5);
        let places_list = div()
            .id("sidebar-places")
            .flex()
            .flex_col()
            .gap(theme::s_2());
        let places_area = scrolling_over(
            Some(self.places_glide.layer(self.places_scroll.clone())),
            places_list,
            items,
            &self.places_scroll,
            div()
                .debug_selector(|| "sidebar-places-frame".to_owned())
                // The layout editor's sidebar region reaches to its rows (`layout/marks.rs`).
                .map(|d| {
                    use crate::layout::marks::{Mark, mark};
                    mark(d, Mark::SidebarPlaces)
                })
                // The tab list is its own column, so the places fill this one.
                .flex_1()
                // At least two rows stay visible, so it's clear this part scrolls too.
                .min_h(theme::h_row_side() * 2.),
        )
        .relative()
        .when(scrolled, |d| d.child(scroll_shadow()))
        // A drag resting near the top or bottom scrolls the places.
        .children(crate::explorer::edge_scroller(
            self.places_scroll.clone(),
            crate::explorer::ScrollAxis::Vertical,
            cx,
        ))
        // The same scrollbar as the tab list's (#427), in the gutter beside the rows and only
        // while the places don't fit.
        .child(
            crate::scrollbar::scrollbar(self.places_scroll.clone(), Rc::clone(&self.places_bar))
                .right(px(2.) - theme::s_8()),
        );
        let keys_here = self.keys.focused.get();
        let sidebar = div().id("sidebar");
        // Where nothing under the pointer takes a drop in the sidebar, the drop policy says so.
        crate::explorer::report_nothing(sidebar, DropTarget::SidebarSpace)
            .a11y(gpui::Role::Tree, t!("a11y.sidebar"))
            .key_context("Sidebar")
            // Only while the keyboard is here (F6): a click in the sidebar leaves it in the list.
            .when(keys_here, |d| d.track_focus(&self.focus))
            .on_action(self.on_window(Workspace::sidebar_up))
            .on_action(self.on_window(Workspace::sidebar_down))
            .on_action(self.on_window(Workspace::sidebar_first))
            .on_action(self.on_window(Workspace::sidebar_last))
            .on_action(self.on_window(Workspace::sidebar_in))
            .on_action(self.on_window(Workspace::sidebar_out))
            .on_action(crate::press_guard::once(
                self.on_window(Workspace::sidebar_open),
            ))
            .on_action(self.on_window(Workspace::sidebar_leave))
            .on_action(self.on_window(Workspace::sidebar_menu))
            .on_action(self.on_window(Workspace::sidebar_rename))
            // Shift+Alt with the arrows moves a favorite (#836) or a section (R-2), and screen
            // readers are told where it went.
            .on_action(self.on_window(Workspace::sidebar_move_earlier))
            .on_action(self.on_window(Workspace::sidebar_move_later))
            .on_action(self.on_window(Workspace::sidebar_move_first))
            .on_action(self.on_window(Workspace::sidebar_move_last))
            .a11y_announce(|| self.keys.said())
            .relative()
            .children(self.pin_out_watch(cx))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .pl(theme::s_12())
            .pr(theme::s_8())
            .pb(theme::s_8())
            .gap(theme::s_2())
            // A right click that no row, tab or heading takes (the space below the tabs, between
            // rows): brings hidden sections back and resets them (#323, R-12), and opens the
            // layout editor, which can't be hidden away from here.
            .on_mouse_down(
                MouseButton::Right,
                self.on_window(|this, e: &MouseDownEvent, _, cx| {
                    let items = this.tab_space_menu(cx);
                    if items.is_empty() {
                        return;
                    }
                    this.open_sidebar_menu(e.position, items, cx);
                }),
            )
            .when(runs.above_drawn, |d| d.child(places_area))
    }
}

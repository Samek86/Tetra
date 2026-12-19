//! The vertical tab column. With vertical tabs it is the whole left side.
//!
//! Shown when tabs are vertical and the sidebar is expanded. A collapsed sidebar (the 52px rail)
//! hides this column; the window draws the horizontal tab bar instead so the tabs stay reachable,
//! and the layout toggle on that bar still switches to a permanent horizontal strip. Expanding
//! the sidebar brings this column back when the setting is still vertical. The heading is the
//! title row's segment over this column (`Sidebar::tabs_heading`), an empty drag area. The
//! list itself starts at the body's top, under the title row.
//!
//! Spacing in this column is 4, 8 and 16 only.

use std::rc::Rc;

use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, div, prelude::*};
use rust_i18n::t;

use super::Sidebar;
use super::layout::{TABS_GIVE_WAY, scrolling_over};
use crate::a11y::A11yExt as _;
use crate::explorer::drop_policy::Target as DropTarget;
use crate::theme;
use crate::workspace::Workspace;

impl Sidebar {
    /// The tab column under the title row: one row per tab, "+" under the last tab, then empty
    /// space. The heading is in the title row over it.
    #[expect(
        clippy::too_many_lines,
        reason = "the tab column's rows, its end and its scroll, in one place"
    )]
    pub(super) fn render_tab_column(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let tabs = &self.props.tabs;
        let active = tabs.rows.get(tabs.active).map(|t| t.id);
        self.tabs_glide.target(active.as_ref());
        let collapsed = theme::tab_column_collapsed();
        let mut rows: Vec<AnyElement> = (0..tabs.rows.len())
            .map(|ix| {
                if collapsed {
                    self.render_tab_icon(ix, cx)
                } else {
                    self.render_tab(ix, false, false, cx)
                }
            })
            .collect();
        rows.push(self.new_tab_button(cx));
        let tab_count = rows.len();
        self.reveal_tab(tabs.active);
        // The keyboard lands here on Tab and F6, the same stop the places sidebar is. The handle
        // is tracked only while it is focused, so a click in the column leaves the list focused.
        let keys_here = self.keys.focused.get();
        let column = crate::explorer::report_nothing(div().id("tab-column"), DropTarget::SidebarSpace)
                .debug_selector(|| "tab-column".to_owned())
                .when(keys_here, |d| d.track_focus(&self.focus))
                // Tab and Shift+Tab are bound on the places sidebar's context. This column is
                // that stop when the tabs are vertical, so the same keys leave it. The actions
                // are handled here too: a key binding only reaches an element that listens.
                .key_context("Sidebar")
                .on_action(self.on_window(Workspace::sidebar_up))
                .on_action(self.on_window(Workspace::sidebar_down))
                .on_action(self.on_window(Workspace::sidebar_first))
                .on_action(self.on_window(Workspace::sidebar_last))
                .on_action(self.on_window(Workspace::sidebar_in))
                .on_action(self.on_window(Workspace::sidebar_out))
                .on_action(self.on_window(Workspace::sidebar_open))
                .on_action(self.on_window(Workspace::sidebar_leave))
                .on_action(self.on_window(Workspace::sidebar_menu))
                .on_action(self.on_window(Workspace::sidebar_rename))
                .a11y(
                    gpui::Role::TabList,
                    t!("sidebar.tabs").into_owned(),
                )
                .size_full()
                .flex()
                .flex_col()
                .flex_none()
                .min_h_0()
                // No top padding: the heading is the title row's segment over this column, so
                // the first tab starts at the body's top, in line with the content beside it.
                .pl(theme::s_8())
                .pr(theme::s_8())
                .pb(theme::s_8())
                .gap(theme::s_4());
        let column = column.child(
            scrolling_over(
                Some(self.tabs_glide.layer(self.tabs_scroll.clone())),
                div()
                    .id("tab-list")
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .on_drop(self.on_window(Workspace::drop_tab_at_end)),
                rows,
                &self.tabs_scroll,
                div()
                    .debug_selector(|| "sidebar-tabs-frame".to_owned())
                    .flex_initial()
                    .flex_shrink(TABS_GIVE_WAY)
                    .min_h(Workspace::tab_list_min_height(tab_count)),
            )
            .relative()
            .children(crate::explorer::edge_scroller(
                self.tabs_scroll.clone(),
                crate::explorer::ScrollAxis::Vertical,
                cx,
            ))
            .child(
                crate::scrollbar::scrollbar(self.tabs_scroll.clone(), Rc::clone(&self.tabs_bar))
                    .right(theme::s_4() - theme::s_8()),
            ),
        );
        // The space under the last tab keeps a strip to drop a tab on while there is room to
        // spare, and none once the tabs scroll, where it only cut the last tab short (#1631):
        // a tab let go over the last one lands last, and the gaps between rows take drops too.
        // Decided from the rows' own height against the room the list and the strip had last
        // frame together, which is the same with the strip or without, so it doesn't change
        // its own answer.
        let room = self
            .props
            .tabs
            .layout
            .borrow()
            .part(super::super::tabmove::AreaPart::ListEnd)
            .map(|end| self.tabs_scroll.bounds().size.height + end.size.height + theme::s_4());
        let pitch = theme::h_row_side() + theme::s_4();
        let end_least = match room {
            Some(room) if pitch * tab_count as f32 > room - theme::s_16() => gpui::px(0.),
            _ => theme::s_16(),
        };
        let column = column.child(
            div()
                .id("tab-list-end")
                .debug_selector(|| "tab-list-end".to_owned())
                .relative()
                .child(super::super::tabmove::area_recorder(
                    &self.props.tabs.layout,
                    super::super::tabmove::AreaPart::ListEnd,
                ))
                .flex_1()
                .min_h(end_least)
                .on_drop(self.on_window(Workspace::drop_tab_at_end))
                .on_mouse_down(
                    MouseButton::Right,
                    self.on_window(|this, e: &MouseDownEvent, _, cx| {
                        let items = this.tab_space_menu(cx);
                        if items.is_empty() {
                            return;
                        }
                        this.open_sidebar_menu(e.position, items, cx);
                    }),
                ),
        );
        // The layout editor's sidebar outline reaches the tab rows.
        crate::layout::marks::mark(column, crate::layout::marks::Mark::SidebarPlaces)
    }
}

//! The vertical tab column, to the right of the favorites column.
//!
//! Shown when tabs are vertical and the sidebar is expanded. A collapsed sidebar (the 52px rail)
//! hides this column; the window draws the horizontal tab bar instead so the tabs stay reachable,
//! and the layout toggle on that bar still switches to a permanent horizontal strip. Expanding
//! the sidebar brings this column back when the setting is still vertical.
//!
//! Spacing in this column is 4, 8 and 16 only.

use std::rc::Rc;

use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, div, prelude::*};

use super::Sidebar;
use super::layout::{TABS_GIVE_WAY, scrolling_over};
use crate::a11y::A11yExt as _;
use crate::explorer::drop_policy::Target as DropTarget;
use crate::theme;
use crate::workspace::Workspace;

impl Sidebar {
    /// The tab column: heading, one row per tab, "+" under the last tab, then empty space.
    pub(super) fn render_tab_column(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let tabs = &self.props.tabs;
        let active = tabs.rows.get(tabs.active).map(|t| t.id);
        self.tabs_glide.target(active.as_ref());
        let rows: Vec<AnyElement> = (0..tabs.rows.len())
            .map(|ix| self.render_tab(ix, false, false, cx))
            .collect();
        let tab_count = rows.len();
        self.reveal_tab(tabs.active);
        let column =
            crate::explorer::report_nothing(div().id("tab-column"), DropTarget::SidebarSpace)
                .debug_selector(|| "tab-column".to_owned())
                .a11y(
                    gpui::Role::TabList,
                    super::super::saved::tabs_label_of(self.props.workspace_name.clone()),
                )
                .size_full()
                .flex()
                .flex_col()
                .flex_none()
                .min_h_0()
                .pt(theme::s_8())
                .pl(theme::s_8())
                .pr(theme::s_8())
                .pb(theme::s_8())
                .gap(theme::s_4())
                .border_l_1()
                .border_color(theme::line())
                .child(self.tabs_heading());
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
        // "+" sits under the last tab (under the scrolling list, so it stays put when the list
        // scrolls). It opens the same go-to box as Ctrl+T.
        let column = column.child(
            div()
                .flex_none()
                .h(theme::h_row_side())
                .flex()
                .items_center()
                .pl(theme::s_4())
                .child(self.new_tab_button()),
        );
        column.child(
            div()
                .id("tab-list-end")
                .debug_selector(|| "tab-list-end".to_owned())
                .relative()
                .child(super::super::tabmove::area_recorder(
                    &self.props.tabs.layout,
                    super::super::tabmove::AreaPart::ListEnd,
                ))
                .flex_1()
                .min_h(theme::s_16())
                .on_drop(self.on_window(Workspace::drop_tab_at_end))
                .on_mouse_down(
                    MouseButton::Right,
                    self.on_window(|this, e: &MouseDownEvent, _, cx| {
                        let mut items = Workspace::sidebar_space_menu(cx);
                        items.push(crate::workspace::arrange::edit_row());
                        this.open_sidebar_menu(e.position, items, cx);
                    }),
                ),
        )
    }
}

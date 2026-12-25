//! The bookmarks bar as a tree column: the sidebar placements of `bookmarks_bar_place`.
//!
//! The roots are the bar's slots: Quick access, This PC, Network, then the user's groups and
//! links. User groups expand and collapse through `Bookmark::open`, so the tree, the bar's
//! menus and the bookmark manager all share one persisted state. The fixed roots have no
//! bookmark node, so their expansion is kept in `bookmarks_tree_fixed_open` instead.

use gpui::{
    AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, SharedString, Window, div, svg,
};

use crate::bookmarks::{self, Bookmark};
use crate::theme;

use super::*;

impl Workspace {
    /// The vertical tree column (`render_body`), under the title row; it scrolls itself.
    pub(crate) fn render_bookmarks_tree(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tree = tree_of(cx);
        let icons = self.own_file_icons(&tree, window.scale_factor(), cx);
        let fixed = [
            (
                t!("bookmarks.quick_access").into_owned(),
                Icon::Pin,
                quick_links(cx),
                true,
            ),
            (
                t!("sidebar.this_pc").into_owned(),
                Icon::Drive,
                self.pc_entries(cx),
                false,
            ),
            (
                t!("sidebar.network").into_owned(),
                Icon::NetDrive,
                self.network_entries(cx),
                false,
            ),
        ];
        let fixed_open = SettingsStore::try_global(cx).map_or([false; 3], |store| {
            store.read(cx).settings.bookmarks_tree_fixed_open
        });
        let mut rows = Vec::new();
        for (index, (label, icon, links, unpin)) in fixed.iter().enumerate() {
            rows.push(Self::fixed_tree_row(
                index,
                label,
                *icon,
                links,
                fixed_open[index],
                cx,
            ));
            if fixed_open[index] {
                rows.extend(
                    links
                        .iter()
                        .enumerate()
                        .map(|(child, link)| fixed_link_row(index, child, link, *unpin, cx)),
                );
            }
        }
        for (index, node) in tree.iter().enumerate() {
            Self::user_tree_rows(
                &mut rows,
                &[index],
                0,
                node,
                &icons,
                window.mouse_position(),
                cx,
            );
        }
        // On the left, a light hairline marks the edge toward the panes. On the right, the
        // edge keeps the column's own background at rest, so no line shows; the resize
        // handle over it (`render_bookmarks_bar_edge`) lights up under the pointer and
        // while dragged, which is when the edge needs to read.
        let place = Self::bookmarks_bar_place(cx);
        let scroll = self.bookmarks.tree_scroll.clone();
        let bar = std::rc::Rc::clone(&self.bookmarks.tree_bar);
        div()
            .relative()
            .size_full()
            .child(
                div()
            .id("bookmarks-tree")
            .debug_selector(|| "bookmarks-tree".to_owned())
            .a11y(
                gpui::Role::Tree,
                t!("bookmarks.manager_root").into_owned(),
            )
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .bg(theme::frame())
            .when(place == BookmarksBarPlace::Left, |tree| {
                tree.border_r_1().border_color(theme::line())
            })
            .when(place == BookmarksBarPlace::Right, |tree| {
                tree.border_l_1().border_color(theme::frame())
            })
            .pt(theme::s_4())
            .px(theme::s_4())
            .child(tree_header(cx))
            .children(rows)
            // Empty space keeps the bar's own menu.
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(PanelKind::Context(Target::Empty), event.position, cx);
                }),
            ),
            )
            // The same scrollbar as the sidebar's, only while the tree doesn't fit.
            .child(crate::scrollbar::scrollbar(scroll, bar).right(px(2.)))
            .into_any_element()
    }

    fn fixed_tree_row(
        index: usize,
        label: &str,
        icon: Icon,
        links: &[LinkItem],
        expanded: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = SharedString::from(format!("bookmark-tree-fixed-{index}"));
        let mut row = div()
            .id(key.clone())
            .debug_selector({
                let key = key.clone();
                move || key.to_string()
            })
            .a11y(gpui::Role::TreeItem, label.to_owned())
            .aria_level(0)
            .when(!links.is_empty(), |row| row.aria_expanded(expanded))
            .a11y_tree_row(Some(&key), None)
            .relative()
            .h(theme::h_row_side())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .pl(theme::s_4())
            .pr(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .hover(|style| style.bg(theme::wash()))
            .child(if links.is_empty() {
                tree_spacer()
            } else {
                tree_chevron(expanded)
            })
            .child(one_color(icon))
            .child(tree_label(label.to_owned()))
            .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| {
                            settings.bookmarks_tree_fixed_open[index] =
                                !settings.bookmarks_tree_fixed_open[index];
                        },
                        cx,
                    );
                });
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(PanelKind::Context(fixed_target(index)), event.position, cx);
                }),
            );
        if index == 0 {
            // Quick access takes a dropped favorite, as the bar's Quick access chip does.
            row = row
                .drop_target(bookmark_drop(
                    DropAt::Quick,
                    "bookmark-tree-quick-drop",
                    cx.weak_entity(),
                ))
                .on_drop(cx.listener(|this, drag: &NodeDrag, _, cx| {
                    this.pin_bookmark(&drag.id, cx);
                }));
        }
        row.into_any_element()
    }

    fn user_tree_rows(
        out: &mut Vec<AnyElement>,
        id: &[usize],
        depth: usize,
        node: &Bookmark,
        icons: &std::collections::HashMap<String, std::sync::Arc<gpui::RenderImage>>,
        mouse: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let group = node.is_group();
        let expanded = group && node.open;
        out.push(Self::user_tree_row(
            id, depth, node, group, expanded, icons, mouse, cx,
        ));
        if !expanded {
            return;
        }
        for (index, child) in node.children.iter().enumerate() {
            let mut child_id = id.to_vec();
            child_id.push(index);
            Self::user_tree_rows(out, &child_id, depth + 1, child, icons, mouse, cx);
        }
    }

    fn user_tree_row(
        id: &[usize],
        depth: usize,
        node: &Bookmark,
        group: bool,
        expanded: bool,
        icons: &std::collections::HashMap<String, std::sync::Arc<gpui::RenderImage>>,
        mouse: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = node_label(node);
        let key = SharedString::from(format!("bookmark-tree-node-{}", id_key(id)));
        let parent = id.split_last().map(|(_, parent)| {
            SharedString::from(format!("bookmark-tree-node-{}", id_key(parent)))
        });
        let indent = theme::scaled_px(16.) * depth as f32;
        let click_id = id.to_vec();
        let menu_id = id.to_vec();
        let middle_id = id.to_vec();
        let drag_id = id.to_vec();
        let drop_id = id.to_vec();
        let zone_id = id.to_vec();
        let mut row = div()
            .id(key.clone())
            .debug_selector({
                let key = key.clone();
                move || key.to_string()
            })
            .a11y(gpui::Role::TreeItem, label.clone())
            .aria_level(depth)
            .when(group, |row| row.aria_expanded(expanded))
            .a11y_tree_row(Some(&key), parent.as_ref())
            .relative()
            .h(theme::h_row_side())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .pl(indent + theme::s_4())
            .pr(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .hover(|style| style.bg(theme::wash()))
            .child(if group {
                tree_chevron(expanded)
            } else {
                tree_spacer()
            })
            .child(bookmark_icons::node_icon(node, icon_of(icons, node)))
            .child(tree_label(label))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if group {
                    toggle_user_group(this, &click_id, cx);
                } else {
                    this.open_id(&click_id, event.modifiers().control, true, window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    if !group {
                        this.open_id(&middle_id, true, true, window, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(
                        PanelKind::Context(Target::User(menu_id.clone())),
                        event.position,
                        cx,
                    );
                }),
            );
        // The same drag and drop targets as the bar's chips and menu rows: a folder or
        // zip row takes files into it, its top and bottom edges add beside it.
        let drop_key = format!("bookmark-tree-drop-{}", id_key(id));
        row = row
            .children(bookmark_insert_mark(&drop_key, mouse, false, cx))
            .drop_target(bookmark_node_drop(
                node,
                id,
                Edges::TopBottom,
                drop_key,
                cx.weak_entity(),
            ))
            .on_drag(NodeDrag { id: drag_id }, |_, _, _, cx| cx.new(|_| DragChip))
            .on_drag_move(
                cx.listener(move |this, event: &gpui::DragMoveEvent<NodeDrag>, _, _| {
                    this.note_drop_zone(&zone_id, group, false, event);
                }),
            )
            .on_drop(cx.listener(move |this, drag: &NodeDrag, _, cx| {
                let onto = drop_id.clone();
                let zone = this.take_drop_zone(&onto, if group { 1 } else { 2 });
                this.move_bookmark(&drag.id, &onto, zone, cx);
            }));
        row.into_any_element()
    }
}

/// The star at the top, as on the horizontal bar, with the tree's name beside it.
fn tree_header(cx: &mut Context<Workspace>) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(theme::s_4())
        .h(theme::h_row_side())
        .px(theme::s_4())
        .child(Workspace::manage_star(cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(theme::fs_14())
                .text_color(theme::text_muted())
                .child(t!("bookmarks.manager_root").into_owned()),
        )
        .into_any_element()
}

fn fixed_link_row(
    parent: usize,
    index: usize,
    link: &LinkItem,
    unpin: bool,
    cx: &mut Context<Workspace>,
) -> AnyElement {
    let key = SharedString::from(format!("bookmark-tree-link-{parent}-{index}"));
    let parent_key = SharedString::from(format!("bookmark-tree-fixed-{parent}"));
    let path = link.path.clone();
    let menu_path = link.path.clone();
    let hideable = link.hideable;
    let label = link.label.clone();
    // As on the bar: read out with the words for a drive that isn't connected, shown by
    // its name and the cross alone.
    let state = crate::drive_looks::state_text(&link.path);
    let spoken = crate::a11y::item_label(&label, state.as_slice());
    div()
        .id(key.clone())
        .debug_selector({
            let key = key.clone();
            move || key.to_string()
        })
        .a11y(gpui::Role::TreeItem, spoken)
        .aria_level(1)
        .a11y_tree_row(Some(&key), Some(&parent_key))
        .h(theme::h_row_side())
        .flex()
        .flex_none()
        .items_center()
        .gap(theme::s_4())
        .pl(theme::scaled_px(16.) + theme::s_4())
        .pr(theme::s_8())
        .rounded(theme::r_8())
        .cursor_pointer()
        .hover(|style| style.bg(theme::wash()))
        .child(tree_spacer())
        // A drive wears its lock or unconnected cross here too (`place_visual`).
        .child(crate::assets::place_visual(
            &link.path,
            link.icon,
            theme::icon(),
            theme::text_muted(),
        ))
        .child(tree_label(label))
        .when(parent == 0, |row| {
            // A folder dropped on a Quick access row pins it there.
            row.drop_target(bookmark_drop(
                DropAt::Quick,
                format!("bookmark-tree-qa-drop-{index}"),
                cx.weak_entity(),
            ))
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.open_path(path.clone(), event.modifiers().control, true, window, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_menu(
                    PanelKind::Context(Target::Path {
                        path: menu_path.clone(),
                        unpin,
                        hideable,
                    }),
                    event.position,
                    cx,
                );
            }),
        )
        .into_any_element()
}

fn fixed_target(index: usize) -> Target {
    match index {
        0 => Target::Quick,
        1 => Target::Pc,
        _ => Target::Network,
    }
}

fn toggle_user_group(ws: &mut Workspace, id: &[usize], cx: &mut Context<Workspace>) {
    let open = bookmarks::node_ref(&bookmarks::load(cx), id).is_some_and(|node| !node.open);
    ws.with_bookmarks(cx, |tree| {
        bookmarks::set_open(tree, id, open);
    });
    cx.notify();
}

fn tree_chevron(expanded: bool) -> AnyElement {
    svg()
        .path(Icon::ChevronRight.path())
        .size(theme::icon_sm())
        .flex_none()
        .text_color(theme::text_subtle())
        .with_transformation(gpui::Transformation::rotate(gpui::percentage(
            if expanded { 0.25 } else { 0. },
        )))
        .into_any_element()
}

fn tree_spacer() -> AnyElement {
    div().w(theme::icon_sm()).flex_none().into_any_element()
}

fn tree_label(label: String) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .pl(theme::s_4())
        .text_size(theme::fs_14())
        .text_color(theme::text())
        .child(label)
        .into_any_element()
}

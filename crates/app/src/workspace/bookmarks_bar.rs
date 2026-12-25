//! The bookmarks bar under the title-bar command row: Quick access, This PC, Network, then
//! the user's groups and links. The left column is only the vertical tabs.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Focusable as _, FontWeight, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, Render, SharedString, Window, anchored, canvas,
    deferred, div, prelude::*, px, svg,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::bookmark_icons::{self, Mark};
use crate::bookmarks::{self, Bookmark};
use crate::components::{IconButton, IconButtonSize, MenuRow};
use crate::explorer::drop_policy::{Highlight, Insert, Role, Target as DropTarget};
use crate::explorer::enter::into_zip;
use crate::explorer::{Added, DropPlace, Edges, TakesDrops as _};
use crate::place_names::{self, Names};
use crate::settings::{BookmarksBarPlace, SettingsStore};
use crate::shell::{KnownFolder, PlaceKind};
use crate::text_input::TextInput;
use crate::theme;
use crate::workspace::Workspace;

use super::TooltipBelowExt;
use super::bookmark_manager::ManagerRequest;

mod tree;
#[derive(Clone)]
enum Slot {
    Quick,
    Pc,
    Network,
    User(usize),
}

#[derive(Clone)]
enum Source {
    Quick,
    Pc,
    Network,
    User(Vec<usize>),
}

enum Target {
    Empty,
    Quick,
    Pc,
    Network,
    Path {
        path: PathBuf,
        unpin: bool,
        hideable: Option<KnownFolder>,
    },
    User(Vec<usize>),
}

enum PanelKind {
    Drop(Source),
    Context(Target),
    Move(Vec<usize>),
    Overflow,
}

/// Recycle Bin shell path, the same namespace Maguro puts in 내 PC.
const RECYCLE: &str = "::{645FF040-5081-101B-9F08-00AA002F954E}";

#[derive(Clone)]
struct NodeDrag {
    id: Vec<usize>,
}

struct DragChip;

impl Render for DragChip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .h(theme::h_ctl_xs())
            .px(theme::s_8())
            .rounded(theme::r_8())
            .bg(theme::wash_strong())
    }
}

pub(super) enum DropAt {
    /// A user group or the gap after a link. `parent` empty is the root.
    User {
        parent: Vec<usize>,
        at: usize,
    },
    Quick,
}

#[derive(Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each command in the menu is either allowed or shown disabled"
)]
struct Commands {
    open: bool,
    new_tab: bool,
    new_pane: bool,
    copy: bool,
    edit: bool,
    rename: bool,
    delete: bool,
    new_group: bool,
    move_to: bool,
    empty_bin: bool,
    hide: bool,
}

impl Commands {
    fn none() -> Self {
        Self {
            open: false,
            new_tab: false,
            new_pane: false,
            copy: false,
            edit: false,
            rename: false,
            delete: false,
            new_group: false,
            move_to: false,
            empty_bin: false,
            hide: false,
        }
    }
}

#[derive(Clone)]
enum ActOn {
    Path {
        path: PathBuf,
        unpin: bool,
        hideable: Option<KnownFolder>,
    },
    /// A tree node, with what it was when the menu row was drawn: deleting resolves the
    /// id against the identity, so an edit in another window cannot shift the delete
    /// onto a neighbour.
    Node {
        id: Vec<usize>,
        identity: bookmarks::Identity,
    },
}

struct Panel {
    kind: PanelKind,
    at: Point<Pixels>,
}

pub(super) struct BookmarksUi {
    menu: Option<Vec<Panel>>,
    edit: Option<EditBox>,
    row_width: Rc<Cell<Pixels>>,
    /// How many leading chips the last frame kept on the bar.
    shown: Cell<usize>,
    /// The old favorites were considered once. A fresh file with none is left alone.
    seeded: Cell<bool>,
    /// Where each chip and menu row was drawn, so a menu can sit under its button.
    anchors: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    /// The tree column's scroll and its scrollbar (left/right placements).
    tree_scroll: gpui::ScrollHandle,
    tree_bar: crate::scrollbar::ScrollbarDrag,
    /// Where a dragged bookmark would land on the chip or row under the pointer:
    /// that node's id and the pointer's zone in it (0 before, 1 into, 2 after).
    drop_zone: Option<(Vec<usize>, u8)>,
}

struct EditBox {
    id: Vec<usize>,
    identity: bookmarks::Identity,
    name: gpui::Entity<TextInput>,
    path: gpui::Entity<TextInput>,
}

impl Default for BookmarksUi {
    fn default() -> Self {
        Self {
            menu: None,
            edit: None,
            row_width: Rc::new(Cell::new(px(0.))),
            shown: Cell::new(0),
            seeded: Cell::new(false),
            anchors: Rc::new(RefCell::new(HashMap::new())),
            tree_scroll: gpui::ScrollHandle::new(),
            tree_bar: crate::scrollbar::ScrollbarDrag::default(),
            drop_zone: None,
        }
    }
}

pub(crate) struct LinkItem {
    pub(crate) path: PathBuf,
    pub(crate) label: String,
    pub(crate) icon: Icon,
    /// A This PC known folder the user may hide from the favorites (Desktop, Downloads,
    /// Documents, Pictures, Music, Videos). The user folder and the drives stay.
    pub(crate) hideable: Option<KnownFolder>,
    /// Hidden from the bar and the tree; the bookmark manager still lists it, faint.
    pub(crate) hidden: bool,
}

/// The settings key of a hideable This PC folder. The folder itself can move; the kind
/// is what the user hid.
pub(crate) fn known_folder_key(kind: KnownFolder) -> Option<&'static str> {
    match kind {
        KnownFolder::Profile => None,
        KnownFolder::Desktop => Some("desktop"),
        KnownFolder::Downloads => Some("downloads"),
        KnownFolder::Documents => Some("documents"),
        KnownFolder::Pictures => Some("pictures"),
        KnownFolder::Music => Some("music"),
        KnownFolder::Videos => Some("videos"),
    }
}

/// Hides or shows a This PC known folder in the favorites, saved in the settings.
pub(crate) fn set_pc_folder_hidden(cx: &mut App, kind: KnownFolder, hidden: bool) {
    let Some(key) = known_folder_key(kind) else {
        return;
    };
    SettingsStore::global(cx).update(cx, |store, cx| {
        store.update(
            |settings| {
                settings.hidden_pc_folders.retain(|saved| saved != key);
                if hidden {
                    settings.hidden_pc_folders.push(key.to_owned());
                }
            },
            cx,
        );
    });
}

impl Workspace {
    pub(super) fn close_bookmark_menu(&mut self) {
        self.bookmarks.menu = None;
    }

    pub(super) fn bookmarks_bar_place(cx: &App) -> BookmarksBarPlace {
        SettingsStore::try_global(cx).map_or(BookmarksBarPlace::Top, |store| {
            store.read(cx).settings.bookmarks_bar_place
        })
    }

    /// The Ctrl+Shift+B switch, whatever the placement.
    fn bookmarks_enabled(cx: &App) -> bool {
        SettingsStore::try_global(cx).is_none_or(|store| store.read(cx).settings.show_bookmarks_bar)
    }

    /// The horizontal bar: only in the Top placement.
    pub(super) fn bookmarks_bar_shown(cx: &App) -> bool {
        Self::bookmarks_enabled(cx) && Self::bookmarks_bar_place(cx) == BookmarksBarPlace::Top
    }

    /// The tree column: in either sidebar placement, and hidden by Ctrl+Shift+B like the bar.
    pub(super) fn bookmarks_tree_shown(cx: &App) -> bool {
        Self::bookmarks_enabled(cx) && Self::bookmarks_bar_place(cx) != BookmarksBarPlace::Top
    }

    /// The tree column is drawn on the left, so the window title row starts over it.
    pub(super) fn bookmarks_tree_left(cx: &App) -> bool {
        Self::bookmarks_tree_shown(cx) && Self::bookmarks_bar_place(cx) == BookmarksBarPlace::Left
    }

    /// The tree column is drawn on the right, so the window title row ends over it.
    pub(super) fn bookmarks_tree_right(cx: &App) -> bool {
        Self::bookmarks_tree_shown(cx) && Self::bookmarks_bar_place(cx) == BookmarksBarPlace::Right
    }

    /// Fills the tree once from the old favorites, after the settings file has loaded.
    pub(super) fn seed_bookmarks(&self, cx: &mut Context<Self>) {
        if self.bookmarks.seeded.get() || SettingsStore::try_global(cx).is_none() {
            return;
        }
        let places = Arc::clone(&self.active_view().read(cx).places);
        if places.is_empty() {
            return;
        }
        // Only a favorites list or pinned folders the user stored move onto the bar. The known
        // folders the sidebar derives are not a choice, and writing them would change a fresh
        // settings file the moment the window opens.
        let migrate = {
            let stored = SettingsStore::global(cx).read(cx);
            let settings = &stored.settings;
            settings.bookmarks.is_none()
                && (settings.favorites.is_some() || !settings.pinned.is_empty())
        };
        self.bookmarks.seeded.set(true);
        if migrate {
            bookmarks::ensure(cx, places.as_ref());
        }
    }

    #[expect(
        clippy::unused_self,
        reason = "action handlers are methods even when they only write settings"
    )]
    pub(super) fn toggle_bookmarks_bar(
        &mut self,
        _: &super::ToggleBookmarksBar,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| settings.show_bookmarks_bar = !settings.show_bookmarks_bar,
                cx,
            );
        });
    }

    /// Programs, shortcuts and icon files in `tree`, asked of the media cache at `scale`.
    fn own_file_icons(
        &self,
        tree: &[Bookmark],
        scale: f32,
        cx: &mut Context<Self>,
    ) -> std::collections::HashMap<String, Arc<gpui::RenderImage>> {
        let paths = bookmark_icons::own_icon_paths(tree);
        let px = crate::media::icon_source_px(f32::from(theme::icon()), scale);
        let media = self.active_view().read(cx).media.clone();
        bookmark_icons::load_own_icons(&media, cx.entity_id(), &paths, px, cx)
    }

    pub(super) fn render_bookmarks_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tree = tree_of(cx);
        let slots = bar_slots(tree.len());
        let labels: Vec<String> = slots.iter().map(|slot| slot_label(slot, &tree)).collect();
        let widths: Vec<Pixels> = labels
            .iter()
            .zip(&slots)
            .map(|(label, slot)| chip_width(label, slot_is_group(slot, &tree), window))
            .collect();
        let known = self.bookmarks.row_width.get() > px(0.);
        // The star button at the front and the gap after it take room from the chips.
        let budget =
            (self.bookmarks.row_width.get() - theme::s_8() * 2. - theme::h_ctl_xs() - theme::s_8())
                .max(px(0.));
        let count = if known {
            fit_count(&widths, budget, theme::s_8(), overflow_width())
        } else {
            slots.len()
        };
        let overflow = known && count < slots.len();
        self.bookmarks.shown.set(count);
        let icons = self.own_file_icons(&tree, window.scale_factor(), cx);
        let ws = cx.weak_entity();
        let mut row = div()
            .id("bookmarks-bar")
            .debug_selector(|| "bookmarks-bar".to_owned())
            .relative()
            .flex_none()
            .w_full()
            .h(theme::h_row())
            .px(theme::s_8())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .bg(theme::frame())
            .child(measure_width(Rc::clone(&self.bookmarks.row_width)))
            .drop_target(bookmark_drop(
                DropAt::User {
                    parent: Vec::new(),
                    at: usize::MAX,
                },
                "bookmark-bar",
                ws.clone(),
            ))
            .on_drop(cx.listener(|this, drag: &NodeDrag, _, cx| {
                let tree = tree_of(cx);
                let Some(last) = tree.len().checked_sub(1) else {
                    return;
                };
                this.move_bookmark(&drag.id, &[last], 2, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(PanelKind::Context(Target::Empty), event.position, cx);
                }),
            );
        row = row.child(Self::manage_star(cx));
        for (index, slot) in slots.iter().take(count).enumerate() {
            row = row.child(self.bar_chip(
                slot,
                &labels[index],
                &tree,
                &icons,
                window.mouse_position(),
                ws.clone(),
                cx,
            ));
        }
        if overflow {
            row = row.child(Self::overflow_chip(cx));
        }
        row.into_any_element()
    }

    pub(super) fn render_bookmarks_overlay(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let panels = self.bookmarks.menu.as_ref()?;
        let tree = tree_of(cx);
        let mut layer = div().absolute().inset_0().child(Self::menu_veil(cx));
        for (index, panel) in panels.iter().enumerate() {
            let at = clamp_menu(panel.at, window);
            let rows = self.panel_rows(
                index,
                panel,
                &tree,
                window.scale_factor(),
                window.mouse_position(),
                cx,
            );
            let menu_id = format!("bookmark-menu-{index}");
            // Anchored and snapped to the window, as the manager's menu is: a menu
            // opened near the bottom (or right) edge shifts up (or left) so the
            // whole menu stays visible instead of running off the window.
            layer = layer.child(
                deferred(
                    anchored()
                        .position(at)
                        .snap_to_window_with_margin(theme::s_8())
                        .child(
                            div()
                                .id(SharedString::from(menu_id.clone()))
                                .debug_selector(move || menu_id)
                                .min_w(theme::scaled_px(160.))
                                .max_w(theme::scaled_px(280.))
                                .max_h(theme::scaled_px(640.))
                                .overflow_y_scroll()
                                .py(theme::s_4())
                                .rounded(theme::r_8())
                                .bg(theme::overlay())
                                .shadow(theme::elev_menu())
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                                .children(rows),
                        ),
                )
                .with_priority(2),
            );
        }
        Some(layer.into_any_element())
    }

    fn menu_veil(cx: &mut Context<Self>) -> AnyElement {
        div()
            .absolute()
            .inset_0()
            .bg(gpui::transparent_black())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.bookmarks.menu = None;
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.bookmarks.menu = None;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.follow_pointer(event.position, cx);
            }))
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one chip: its look, tooltip, drag, drop and clicks"
    )]
    fn bar_chip(
        &self,
        slot: &Slot,
        label: &str,
        tree: &[Bookmark],
        icons: &std::collections::HashMap<String, Arc<gpui::RenderImage>>,
        mouse: Point<Pixels>,
        ws: gpui::WeakEntity<Self>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = slot_id(slot);
        let group = slot_is_group(slot, tree);
        let open = self.slot_open(slot);
        let click = slot.clone();
        let middle = slot.clone();
        let right = slot.clone();
        // A folder or file link says where it points, below the chip.
        let tip = match slot {
            Slot::User(index) => tree
                .get(*index)
                .filter(|node| !node.is_group())
                .and_then(|node| path_tip(Path::new(&node.path))),
            _ => None,
        };
        let mut chip = div()
            .id(id.clone())
            .debug_selector({
                let id = id.clone();
                move || id
            })
            .flex_none()
            .h(theme::h_ctl_xs())
            .px(theme::s_8())
            .flex()
            .items_center()
            .gap(theme::s_4())
            .rounded(theme::r_8())
            .bg(if open {
                theme::wash_strong()
            } else {
                theme::wash()
            })
            .hover(|style| style.bg(theme::wash_strong()))
            .cursor_pointer()
            .a11y(gpui::Role::Button, SharedString::from(label.to_owned()))
            .relative()
            .child(chip_icon(slot, tree, icons))
            .child(remember_anchor(
                id.clone(),
                Rc::clone(&self.bookmarks.anchors),
            ))
            .child(
                div()
                    .text_size(theme::fs_14())
                    .text_color(theme::text())
                    .whitespace_nowrap()
                    .child(label.to_owned()),
            )
            .when(group, |chip| {
                chip.child(
                    svg()
                        .path(Icon::ChevronRight.path())
                        .size(theme::icon())
                        .text_color(theme::text_subtle()),
                )
            });
        chip = chip.when_some(tip, TooltipBelowExt::tooltip_below);
        // A folder or zip chip takes files into it, as a favorite in the sidebar does;
        // only its left and right edges add the dragged folders beside it. A group chip
        // still takes them into the group, and Quick access still pins them.
        let drop_key = format!("bookmark-drop-{id}");
        chip = chip.children(bookmark_insert_mark(&drop_key, mouse, true, cx));
        match slot {
            Slot::Quick => {
                chip = chip.drop_target(bookmark_drop(DropAt::Quick, drop_key, ws));
            }
            Slot::Pc | Slot::Network => {}
            Slot::User(index) => {
                if let Some(node) = tree.get(*index) {
                    chip = chip.drop_target(bookmark_node_drop(
                        node,
                        &[*index],
                        Edges::LeftRight,
                        drop_key,
                        ws,
                    ));
                }
            }
        }
        if let Slot::User(index) = slot {
            let dragged = vec![*index];
            let onto = dragged.clone();
            let into = tree.get(*index).is_some_and(Bookmark::is_group);
            let zone_id = onto.clone();
            chip = chip
                .on_drag(NodeDrag { id: dragged }, |_, _, _, cx| cx.new(|_| DragChip))
                .on_drag_move(cx.listener(
                    move |this, event: &gpui::DragMoveEvent<NodeDrag>, _, _| {
                        this.note_drop_zone(&zone_id, into, true, event);
                    },
                ))
                .on_drop(cx.listener(move |this, drag: &NodeDrag, _, cx| {
                    let zone = this.take_drop_zone(&onto, if into { 1 } else { 2 });
                    this.move_bookmark(&drag.id, &onto, zone, cx);
                }));
        }
        if matches!(slot, Slot::Quick) {
            chip = chip.on_drop(cx.listener(|this, drag: &NodeDrag, _, cx| {
                this.pin_bookmark(&drag.id, cx);
            }));
        }
        if group {
            let hover = click.clone();
            chip = chip.on_hover(cx.listener(move |this, over: &bool, _, cx| {
                if *over {
                    this.follow_group(&hover, cx);
                }
            }));
        }
        chip.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            cx.stop_propagation();
            this.activate_slot(
                &click,
                event.modifiers().control,
                event.position(),
                window,
                cx,
            );
        }))
        .on_mouse_down(
            MouseButton::Middle,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                this.activate_slot(&middle, true, event.position, window, cx);
            }),
        )
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.context_for_slot(&right, event.position, cx);
            }),
        )
        .into_any_element()
    }

    /// The star at the front of the bar: opens the favorites manager tab.
    fn manage_star(cx: &mut Context<Self>) -> AnyElement {
        let ws = cx.weak_entity();
        let label = t!("bookmarks.manage").into_owned();
        IconButton::new("bookmark-manage-star", Icon::Star, label.clone())
            .size(IconButtonSize::Compact)
            .icon_color(theme::text_subtle())
            .bg(theme::wash())
            .rounded(theme::r_8())
            .tooltip(super::tooltip(label))
            .on_click(move |_, window, cx| {
                let _ = ws.update(cx, |this, cx| {
                    this.open_bookmark_manager(&super::OpenBookmarkManager, window, cx);
                });
            })
            .into_any_element()
    }

    fn overflow_chip(cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("bookmark-overflow")
            .debug_selector(|| "bookmark-overflow".to_owned())
            .flex_none()
            .h(theme::h_ctl_xs())
            .px(theme::s_8())
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::r_8())
            .bg(theme::wash())
            .hover(|style| style.bg(theme::wash_strong()))
            .cursor_pointer()
            .a11y(gpui::Role::Button, t!("bookmarks.overflow").into_owned())
            .child(
                div()
                    .text_size(theme::fs_14())
                    .text_color(theme::text())
                    .child("»"),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.open_menu(PanelKind::Overflow, event.position(), cx);
            }))
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .into_any_element()
    }

    fn panel_rows(
        &self,
        index: usize,
        panel: &Panel,
        tree: &[Bookmark],
        scale: f32,
        mouse: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match &panel.kind {
            PanelKind::Drop(source) => self.drop_rows(index, source, tree, scale, mouse, cx),
            PanelKind::Context(target) => self.context_rows(target, tree, cx),
            PanelKind::Move(id) => Self::move_rows(id, tree, cx),
            PanelKind::Overflow => self.overflow_rows(tree, scale, cx),
        }
    }

    fn drop_rows(
        &self,
        panel_index: usize,
        source: &Source,
        tree: &[Bookmark],
        scale: f32,
        mouse: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match source {
            Source::Quick => link_rows(
                "qa",
                &quick_links(cx),
                true,
                panel_index,
                cx.weak_entity(),
                |this, path, new_tab, window, cx| this.open_path(path, new_tab, true, window, cx),
            ),
            Source::Pc => link_rows(
                "pc",
                &self.pc_entries(cx),
                false,
                panel_index,
                cx.weak_entity(),
                |this, path, new_tab, window, cx| this.open_path(path, new_tab, true, window, cx),
            ),
            Source::Network => link_rows(
                "net",
                &self.network_entries(cx),
                false,
                panel_index,
                cx.weak_entity(),
                |this, path, new_tab, window, cx| this.open_path(path, new_tab, true, window, cx),
            ),
            Source::User(parent) => self.user_rows(panel_index, parent, tree, scale, mouse, cx),
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "each child is a group, a launcher, or a link, with its own hover"
    )]
    fn user_rows(
        &self,
        panel_index: usize,
        parent: &[usize],
        tree: &[Bookmark],
        scale: f32,
        mouse: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(children) = bookmarks::group_children(tree, parent) else {
            return vec![empty_row("missing")];
        };
        if children.is_empty() {
            return vec![empty_row("empty")];
        }
        let icons = self.own_file_icons(tree, scale, cx);
        let ws = cx.weak_entity();
        children
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let mut id = parent.to_vec();
                id.push(index);
                let label = node_label(node);
                let mark = bookmark_icons::node_mark_with(node, icon_of(&icons, node));
                let row_id = format!("bookmark-node-{}", id_key(&id));
                if node.is_group() {
                    let child = id.clone();
                    let anchors = Rc::clone(&self.bookmarks.anchors);
                    let row_key = row_id.clone();
                    let hover_ws = ws.clone();
                    let hover_id = id.clone();
                    let hover_key = row_id.clone();
                    let hover_anchors = Rc::clone(&anchors);
                    user_link_row(
                        row_id,
                        label,
                        None,
                        mark,
                        true,
                        id.clone(),
                        node.clone(),
                        mouse,
                        cx,
                        ws.clone(),
                        anchors,
                        panel_index,
                        move |this, event, _, cx| {
                            let at = this
                                .menu_beside(&row_key)
                                .unwrap_or_else(|| event.position());
                            this.open_child_drop(panel_index, Source::User(child.clone()), at, cx);
                        },
                        move |over, _, cx| {
                            if !*over {
                                return;
                            }
                            let Some(at) =
                                hover_anchors.borrow().get(&hover_key).map(|bounds| Point {
                                    x: bounds.right(),
                                    y: bounds.top(),
                                })
                            else {
                                return;
                            };
                            let _ = hover_ws.update(cx, |this, cx| {
                                this.open_child_drop(
                                    panel_index,
                                    Source::User(hover_id.clone()),
                                    at,
                                    cx,
                                );
                            });
                        },
                    )
                } else if node.launches() {
                    bookmark_icons::row_with_mark(
                        MenuRow::new(SharedString::from(row_id), SharedString::from(label)),
                        mark,
                    )
                    .disabled(true)
                    .into_any_element()
                } else {
                    let child = id.clone();
                    let hover_ws = ws.clone();
                    user_link_row(
                        row_id,
                        label,
                        path_tip(Path::new(&node.path)),
                        mark,
                        false,
                        id,
                        node.clone(),
                        mouse,
                        cx,
                        ws.clone(),
                        Rc::clone(&self.bookmarks.anchors),
                        panel_index,
                        move |this, event, window, cx| {
                            this.open_id(&child, event.modifiers().control, true, window, cx);
                        },
                        move |over, _, cx| {
                            if *over {
                                let _ = hover_ws.update(cx, |this, cx| {
                                    this.close_menus_after(panel_index, cx);
                                });
                            }
                        },
                    )
                }
            })
            .collect()
    }

    fn context_rows(
        &self,
        target: &Target,
        tree: &[Bookmark],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match target {
            Target::Empty => self.command_rows(
                Commands {
                    new_group: true,
                    ..Commands::none()
                },
                None,
                None,
                tree,
                cx,
            ),
            Target::Quick | Target::Pc | Target::Network => {
                let source = match target {
                    Target::Quick => Source::Quick,
                    Target::Network => Source::Network,
                    _ => Source::Pc,
                };
                self.command_rows(
                    Commands {
                        open: true,
                        ..Commands::none()
                    },
                    None,
                    Some(source),
                    tree,
                    cx,
                )
            }
            Target::Path {
                path,
                unpin,
                hideable,
            } => self.command_rows(
                Commands {
                    open: true,
                    new_tab: true,
                    new_pane: true,
                    copy: true,
                    delete: *unpin,
                    empty_bin: path_is_recycle(path),
                    hide: hideable.is_some(),
                    ..Commands::none()
                },
                Some(ActOn::Path {
                    path: path.clone(),
                    unpin: *unpin,
                    hideable: *hideable,
                }),
                None,
                tree,
                cx,
            ),
            Target::User(id) => {
                let Some(node) = bookmarks::node_ref(tree, id) else {
                    return Vec::new();
                };
                let group = node.is_group();
                let file = node.is_file();
                let commands = if group {
                    Commands {
                        open: true,
                        rename: true,
                        delete: true,
                        new_group: true,
                        move_to: true,
                        ..Commands::none()
                    }
                } else {
                    Commands {
                        open: true,
                        new_tab: !file,
                        new_pane: !file,
                        copy: true,
                        edit: true,
                        rename: true,
                        delete: true,
                        new_group: true,
                        move_to: true,
                        empty_bin: path_is_recycle(&node.path_buf()),
                        hide: false,
                    }
                };
                self.command_rows(
                    commands,
                    Some(ActOn::Node {
                        id: id.clone(),
                        identity: bookmarks::identity_of(node),
                    }),
                    None,
                    tree,
                    cx,
                )
            }
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one row for each command the menu always shows"
    )]
    fn command_rows(
        &self,
        commands: Commands,
        act: Option<ActOn>,
        group: Option<Source>,
        tree: &[Bookmark],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let ws = cx.weak_entity();
        let mut rows = Vec::new();
        if act.is_none() && group.is_none() {
            rows.push(link_row(
                "bookmark-add-current",
                t!("bookmarks.add_current").into_owned(),
                Icon::FolderPlus,
                false,
                ws.clone(),
                |this, _, _, cx| this.add_current_folder(cx),
            ));
        }
        if let Some(ActOn::Node { id, .. }) = &act
            && let Some(edit) = &self.bookmarks.edit
            && edit.id == *id
        {
            rows.push(
                div()
                    .px(theme::s_8())
                    .py(theme::s_4())
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .child(edit.name.clone())
                    .child(edit.path.clone())
                    .into_any_element(),
            );
            let save = id.clone();
            rows.push(link_row(
                "bookmark-save-edit",
                t!("bookmarks.save").into_owned(),
                Icon::Check,
                false,
                ws.clone(),
                move |this, _, _, cx| this.commit_edit(&save, cx),
            ));
        }
        // This PC and Network are filled from the computer. Their menus can open a place.
        // They cannot rename, remove, or regroup it, and they do not offer Manage favorites.
        let system = matches!(group.as_ref(), Some(Source::Pc | Source::Network))
            || matches!(&act, Some(ActOn::Path { unpin: false, .. }));
        if commands.open {
            let act_open = act.clone();
            let group_open = group;
            rows.push(cmd_row(
                "bookmark-open",
                t!("menu.open").into_owned(),
                Icon::Open,
                commands.open,
                ws.clone(),
                move |this, event, window, cx| {
                    this.run_open(
                        act_open.clone(),
                        group_open.clone(),
                        false,
                        true,
                        event,
                        window,
                        cx,
                    );
                },
            ));
        }
        if commands.new_tab {
            let act_tab = act.clone();
            rows.push(cmd_row(
                "bookmark-open-tab",
                t!("sidebar.open_in_new_tab").into_owned(),
                Icon::TabNew,
                commands.new_tab,
                ws.clone(),
                move |this, event, window, cx| {
                    this.run_open(
                        act_tab.clone(),
                        None,
                        true,
                        crate::explorer::MENU_NEW_TAB_IN_FRONT,
                        event,
                        window,
                        cx,
                    );
                },
            ));
        }
        if commands.new_pane {
            let act_pane = act.clone();
            rows.push(cmd_row(
                "bookmark-open-pane",
                t!("bookmarks.open_in_new_pane").into_owned(),
                Icon::Split,
                commands.new_pane,
                ws.clone(),
                move |this, _, window, cx| this.run_pane(act_pane.clone(), window, cx),
            ));
        }
        if commands.copy {
            let act_copy = act.clone();
            rows.push(cmd_row(
                "bookmark-copy-path",
                t!("menu.copy_path").into_owned(),
                Icon::CopyPath,
                commands.copy,
                ws.clone(),
                move |this, _, _, cx| this.copy_acted(act_copy.as_ref(), cx),
            ));
        }
        if commands.empty_bin {
            rows.push(cmd_row(
                "bookmark-empty-bin",
                t!("recycle.empty_bin").into_owned(),
                Icon::Trash,
                commands.empty_bin,
                ws.clone(),
                move |this, _, window, cx| {
                    this.bookmarks.menu = None;
                    // Asked first, exactly as the Recycle Bin page and the sidebar row do.
                    this.ask_recycle_whole(crate::recycle_bin::Job::Purge, window, cx);
                },
            ));
        }
        if commands.edit {
            let act_edit = act.clone();
            rows.push(cmd_row(
                "bookmark-edit",
                t!("bookmarks.edit").into_owned(),
                Icon::Rename,
                commands.edit,
                ws.clone(),
                move |this, _, window, cx| this.begin_acted_edit(act_edit.as_ref(), window, cx),
            ));
        }
        if commands.rename {
            let act_rename = act.clone();
            rows.push(cmd_row(
                "bookmark-rename",
                t!("menu.rename").into_owned(),
                Icon::Rename,
                commands.rename,
                ws.clone(),
                move |this, _, window, cx| this.begin_acted_rename(act_rename.as_ref(), window, cx),
            ));
        }
        let unpin = matches!(&act, Some(ActOn::Path { unpin: true, .. }));
        if commands.delete {
            let act_delete = act.clone();
            rows.push(cmd_row(
                "bookmark-delete",
                if unpin {
                    t!("bookmarks.unpin").into_owned()
                } else {
                    t!("menu.delete").into_owned()
                },
                Icon::Trash,
                commands.delete,
                ws.clone(),
                move |this, _, _, cx| this.delete_acted(act_delete.as_ref(), cx),
            ));
        }
        if commands.hide {
            let act_hide = act.clone();
            rows.push(cmd_row(
                "bookmark-hide",
                t!("sidebar.hide_section").into_owned(),
                Icon::EyeOff,
                commands.hide,
                ws.clone(),
                move |this, _, _, cx| this.hide_acted(act_hide.as_ref(), cx),
            ));
        }
        if commands.new_group {
            let act_group = act.clone();
            rows.push(cmd_row(
                "bookmark-new-group-here",
                t!("bookmarks.new_group_here").into_owned(),
                Icon::FolderPlus,
                commands.new_group,
                ws.clone(),
                move |this, _, window, cx| this.group_acted(act_group.as_ref(), window, cx),
            ));
        }
        let can_move = commands.move_to && acted_can_move(act.as_ref(), tree);
        if can_move {
            let act_move = act;
            rows.push(cmd_row(
                "bookmark-move",
                t!("bookmarks.move_to").into_owned(),
                Icon::Folder,
                can_move,
                ws.clone(),
                move |this, event, _, cx| this.open_move(act_move.as_ref(), event.position(), cx),
            ));
        }
        if !system {
            rows.push(manage_row(ws, cx));
        }
        rows
    }

    fn move_rows(id: &[usize], tree: &[Bookmark], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let ws = cx.weak_entity();
        let targets = bookmarks::group_targets(tree, id);
        if targets.is_empty() {
            return vec![empty_row("move")];
        }
        targets
            .into_iter()
            .enumerate()
            .map(|(index, (target, label))| {
                let from = id.to_vec();
                link_row(
                    format!("bookmark-move-{index}"),
                    label,
                    Icon::Folder,
                    false,
                    ws.clone(),
                    move |this, _, _, cx| this.move_bookmark(&from, &target, 1, cx),
                )
            })
            .collect()
    }

    fn overflow_rows(
        &self,
        tree: &[Bookmark],
        scale: f32,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let slots = bar_slots(tree.len());
        let count = self.bookmarks.shown.get();
        let icons = self.own_file_icons(tree, scale, cx);
        let ws = cx.weak_entity();
        slots
            .iter()
            .skip(count)
            .map(|slot| {
                let label = slot_label(slot, tree);
                let mark = match slot {
                    Slot::Quick => Mark::Icon(Icon::Pin),
                    Slot::Pc => Mark::Icon(Icon::Drive),
                    Slot::Network => Mark::Icon(Icon::NetDrive),
                    Slot::User(index) => tree
                        .get(*index)
                        .map_or_else(bookmark_icons::folder_mark, |node| {
                            bookmark_icons::node_mark_with(node, icon_of(&icons, node))
                        }),
                };
                let id = slot_id(slot);
                let tip = match slot {
                    Slot::User(index) => tree
                        .get(*index)
                        .filter(|node| !node.is_group())
                        .and_then(|node| path_tip(Path::new(&node.path))),
                    _ => None,
                };
                let slot = slot.clone();
                visual_row(
                    format!("overflow-{id}"),
                    label,
                    tip,
                    mark,
                    slot_is_group(&slot, tree),
                    ws.clone(),
                    move |this, event, window, cx| {
                        this.activate_slot(
                            &slot,
                            event.modifiers().control,
                            event.position(),
                            window,
                            cx,
                        );
                    },
                )
            })
            .collect()
    }

    fn activate_slot(
        &mut self,
        slot: &Slot,
        new_tab: bool,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match slot {
            Slot::Quick => self.toggle_drop(Source::Quick, self.slot_menu_at(slot, at), cx),
            Slot::Pc => self.toggle_drop(Source::Pc, self.slot_menu_at(slot, at), cx),
            Slot::Network => self.toggle_drop(Source::Network, self.slot_menu_at(slot, at), cx),
            Slot::User(index) => {
                let tree = tree_of(cx);
                let Some(node) = tree.get(*index) else {
                    return;
                };
                if node.is_group() {
                    self.toggle_drop(Source::User(vec![*index]), self.slot_menu_at(slot, at), cx);
                } else if node.launches() {
                    self.bookmarks.menu = None;
                } else {
                    let path = node.path_buf();
                    let file = node.is_file();
                    self.open_saved(path, file, new_tab, true, window, cx);
                }
            }
        }
    }

    /// A group menu sits under its chip, not where the pointer was.
    fn menu_beside(&self, id: &str) -> Option<Point<Pixels>> {
        self.bookmarks.anchors.borrow().get(id).map(|bounds| Point {
            x: bounds.right(),
            y: bounds.top(),
        })
    }

    fn slot_menu_at(&self, slot: &Slot, fallback: Point<Pixels>) -> Point<Pixels> {
        self.bookmarks
            .anchors
            .borrow()
            .get(slot_id(slot).as_str())
            .map_or(fallback, gpui::Bounds::bottom_left)
    }

    /// The veil covers the chips, so the pointer is followed from there.
    fn follow_pointer(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(slot) = self.group_slot_at(at, cx) else {
            return;
        };
        self.follow_group(&slot, cx);
    }

    fn group_slot_at(&self, at: Point<Pixels>, cx: &App) -> Option<Slot> {
        let tree = tree_of(cx);
        let anchors = self.bookmarks.anchors.borrow();
        let mut hit = None;
        for (key, bounds) in anchors.iter() {
            if !bounds.contains(&at) {
                continue;
            }
            let Some(slot) = slot_of_chip(key) else {
                continue;
            };
            if slot_is_group(&slot, &tree) {
                hit = Some(slot);
            }
        }
        hit
    }

    /// While a group menu is open, moving onto another group opens that one.
    fn follow_group(&mut self, slot: &Slot, cx: &mut Context<Self>) {
        let source = group_source(slot);
        let Some(panels) = self.bookmarks.menu.as_ref() else {
            return;
        };
        let Some(root) = panels.first() else {
            return;
        };
        if !matches!(root.kind, PanelKind::Drop(_)) || drop_is(&root.kind, &source) {
            return;
        }
        let Some(at) = self
            .bookmarks
            .anchors
            .borrow()
            .get(slot_id(slot).as_str())
            .map(gpui::Bounds::bottom_left)
        else {
            return;
        };
        self.open_menu(PanelKind::Drop(source), at, cx);
    }

    fn toggle_drop(&mut self, source: Source, at: Point<Pixels>, cx: &mut Context<Self>) {
        let open = self
            .bookmarks
            .menu
            .as_ref()
            .is_some_and(|panels| panels.len() == 1 && drop_is(&panels[0].kind, &source));
        if open {
            self.bookmarks.menu = None;
        } else {
            self.open_menu(PanelKind::Drop(source), at, cx);
            return;
        }
        cx.notify();
    }

    fn open_child_drop(
        &mut self,
        panel_index: usize,
        source: Source,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let same = self.bookmarks.menu.as_ref().is_some_and(|panels| {
            panels
                .get(panel_index + 1)
                .is_some_and(|panel| drop_is(&panel.kind, &source))
        });
        if same {
            return;
        }
        let mut panels = self.bookmarks.menu.take().unwrap_or_default();
        panels.truncate(panel_index + 1);
        panels.push(Panel {
            kind: PanelKind::Drop(source),
            // Overlap the parent row so the pointer can move across without falling in a gap.
            at: Point {
                x: at.x - theme::s_4(),
                y: at.y,
            },
        });
        self.bookmarks.menu = Some(panels);
        cx.notify();
    }

    /// Moving onto a file or folder closes a submenu that was open beside it.
    fn close_menus_after(&mut self, panel_index: usize, cx: &mut Context<Self>) {
        let Some(panels) = self.bookmarks.menu.as_mut() else {
            return;
        };
        let keep = panel_index + 1;
        if panels.len() <= keep {
            return;
        }
        // A right-click menu opened from this panel stays while the pointer rests on its row.
        if panels.len() == keep + 1
            && matches!(
                panels.last().map(|panel| &panel.kind),
                Some(PanelKind::Context(_))
            )
        {
            return;
        }
        panels.truncate(keep);
        cx.notify();
    }

    /// A right click inside menu `panel_index` opens beside it. The menus that led there stay.
    fn open_row_menu(
        &mut self,
        panel_index: usize,
        kind: PanelKind,
        at: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let mut panels = self.bookmarks.menu.take().unwrap_or_default();
        let keep = panel_index + 1;
        if panels.len() > keep {
            panels.truncate(keep);
        }
        panels.push(Panel { kind, at });
        self.bookmarks.menu = Some(panels);
        cx.notify();
    }

    fn context_for_slot(&mut self, slot: &Slot, at: Point<Pixels>, cx: &mut Context<Self>) {
        let target = match slot {
            Slot::Quick => Target::Quick,
            Slot::Pc => Target::Pc,
            Slot::Network => Target::Network,
            Slot::User(index) => Target::User(vec![*index]),
        };
        self.open_menu(PanelKind::Context(target), at, cx);
    }

    fn open_menu(&mut self, kind: PanelKind, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.bookmarks.menu = Some(vec![Panel { kind, at }]);
        cx.notify();
    }

    fn open_id(
        &mut self,
        id: &[usize],
        new_tab: bool,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tree = tree_of(cx);
        let Some(node) = bookmarks::node_ref(&tree, id) else {
            return;
        };
        if node.launches() || node.is_group() {
            return;
        }
        let path = node.path_buf();
        let file = node.is_file();
        self.open_saved(path, file, new_tab, front, window, cx);
    }

    fn open_path(
        &mut self,
        path: PathBuf,
        new_tab: bool,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_saved(path, false, new_tab, front, window, cx);
    }

    /// Opens a saved place here or in a new tab; a new tab comes to the front only when
    /// `front` (a click does; the menu's "Open in new tab" stays behind, #2092).
    pub(super) fn open_saved(
        &mut self,
        path: PathBuf,
        file: bool,
        new_tab: bool,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.bookmarks.menu = None;
        if path_is_recycle(&path) {
            self.open_recycle(new_tab, window, cx);
            return;
        }
        if file {
            self.active_view()
                .update(cx, |explorer, cx| explorer.open_with_default_app(path, cx));
            return;
        }
        if new_tab {
            let at = self.active + 1;
            self.open_folder_tab(path, at, front, window, cx);
        } else {
            self.navigate_active(path, window, cx);
        }
    }

    fn add_current_folder(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self
            .active_view()
            .read(cx)
            .current_path()
            .map(Path::to_path_buf)
        else {
            return;
        };
        self.bookmarks.menu = None;
        self.with_bookmarks(cx, |tree| {
            bookmarks::add_named(tree, &path.to_string_lossy(), "", false);
        });
    }

    fn run_open(
        &mut self,
        act: Option<ActOn>,
        group: Option<Source>,
        new_tab: bool,
        front: bool,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(source) = group {
            self.open_menu(PanelKind::Drop(source), event.position(), cx);
            return;
        }
        match act {
            Some(ActOn::Path { path, .. }) => self.open_path(path, new_tab, front, window, cx),
            Some(ActOn::Node { id, .. }) => self.open_id(&id, new_tab, front, window, cx),
            None => {}
        }
    }

    fn run_pane(&mut self, act: Option<ActOn>, window: &mut Window, cx: &mut Context<Self>) {
        let path = match act {
            Some(ActOn::Path { path, .. }) => path,
            Some(ActOn::Node { id, .. }) => {
                let tree = tree_of(cx);
                let Some(node) = bookmarks::node_ref(&tree, &id) else {
                    return;
                };
                if node.is_group() || node.is_file() {
                    return;
                }
                node.path_buf()
            }
            None => return,
        };
        self.bookmarks.menu = None;
        if path_is_recycle(&path) {
            self.open_recycle(false, window, cx);
            return;
        }
        let pane = self.active_pane();
        self.split_from(self.active, pane, path, false, window, cx);
    }

    fn copy_acted(&mut self, act: Option<&ActOn>, cx: &mut Context<Self>) {
        let path = acted_path(act, cx);
        let Some(path) = path else {
            return;
        };
        self.bookmarks.menu = None;
        let text = format!("\"{}\"", path.to_string_lossy());
        let shell = Arc::clone(&self.services.shell);
        crate::explorer::spawn_thread("bookmark-copy", move || {
            let _ = shell.set_clipboard_text(&text);
        });
        cx.notify();
    }

    fn begin_acted_edit(
        &mut self,
        act: Option<&ActOn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ActOn::Node { id, .. }) = act else {
            return;
        };
        let tree = tree_of(cx);
        let Some(node) = bookmarks::node_ref(&tree, id) else {
            return;
        };
        if node.is_group() {
            return;
        }
        let name = node_label(node);
        let path = node.path.clone();
        let name_input = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_text(name, cx);
            input
        });
        let path_input = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_text(path, cx);
            input
        });
        let focus = name_input.read(cx).focus_handle(cx);
        self.bookmarks.edit = Some(EditBox {
            id: id.clone(),
            identity: bookmarks::identity_of(node),
            name: name_input,
            path: path_input,
        });
        window.focus(&focus, cx);
        cx.notify();
    }

    fn commit_edit(&mut self, id: &[usize], cx: &mut Context<Self>) {
        let Some(edit) = self.bookmarks.edit.take() else {
            return;
        };
        if edit.id.as_slice() != id {
            self.bookmarks.edit = Some(edit);
            return;
        }
        let name = edit.name.read(cx).committed_text();
        let path = edit.path.read(cx).committed_text();
        self.bookmarks.menu = None;
        self.with_bookmarks(cx, |tree| {
            if let Some(id) = bookmarks::resolve_id(tree, &edit.id, &edit.identity) {
                bookmarks::edit_at(tree, &id, &name, &path);
            }
        });
    }

    fn begin_acted_rename(
        &mut self,
        act: Option<&ActOn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ActOn::Node { id, .. }) = act else {
            return;
        };
        self.open_manager_with(ManagerRequest::Rename { id: id.clone() }, window, cx);
    }

    fn delete_bookmark(
        &mut self,
        id: Vec<usize>,
        identity: &bookmarks::Identity,
        cx: &mut Context<Self>,
    ) {
        self.bookmarks.menu = None;
        self.with_bookmarks(cx, |tree| {
            if let Some(id) = bookmarks::resolve_id(tree, &id, identity) {
                bookmarks::delete_at(tree, &id);
            }
        });
    }

    fn delete_acted(&mut self, act: Option<&ActOn>, cx: &mut Context<Self>) {
        match act {
            Some(ActOn::Path {
                path, unpin: true, ..
            }) => {
                self.bookmarks.menu = None;
                let places = self.active_view().read(cx).places.to_vec();
                let shell = Arc::clone(&self.services.shell);
                crate::quick_access::unpin_path(&shell, path.clone(), places, cx);
            }
            Some(ActOn::Node { id, identity }) => self.delete_bookmark(id.clone(), identity, cx),
            _ => {}
        }
    }

    fn hide_acted(&mut self, act: Option<&ActOn>, cx: &mut Context<Self>) {
        let Some(ActOn::Path {
            hideable: Some(kind),
            ..
        }) = act
        else {
            return;
        };
        self.bookmarks.menu = None;
        set_pc_folder_hidden(cx, *kind, true);
        cx.notify();
    }

    fn group_acted(&mut self, act: Option<&ActOn>, window: &mut Window, cx: &mut Context<Self>) {
        let parent = match act {
            Some(ActOn::Node { id, .. }) => {
                let tree = tree_of(cx);
                match bookmarks::node_ref(&tree, id) {
                    Some(node) if node.is_group() => id.clone(),
                    Some(_) => id[..id.len().saturating_sub(1)].to_vec(),
                    None => return,
                }
            }
            _ => Vec::new(),
        };
        self.open_manager_with(ManagerRequest::NewGroup { parent }, window, cx);
    }

    fn open_move(&mut self, act: Option<&ActOn>, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(ActOn::Node { id, .. }) = act else {
            return;
        };
        self.open_menu(PanelKind::Move(id.clone()), at, cx);
    }

    /// Records the pointer's zone in the chip or row it is over, while a bookmark is
    /// dragged. Drag-move fires on every chip and row, so only the one actually
    /// under the pointer may claim the drop; `horizontal` for the top bar's chips,
    /// whose before/after is left/right.
    fn note_drop_zone(
        &mut self,
        onto: &[usize],
        group: bool,
        horizontal: bool,
        event: &gpui::DragMoveEvent<NodeDrag>,
    ) {
        if !event.bounds.contains(&event.event.position) {
            return;
        }
        let (at, len) = if horizontal {
            (
                event.event.position.x - event.bounds.origin.x,
                event.bounds.size.width,
            )
        } else {
            (
                event.event.position.y - event.bounds.origin.y,
                event.bounds.size.height,
            )
        };
        let zone = bookmarks::drop_zone(
            group,
            at.as_f32().round() as i32,
            len.as_f32().round() as i32,
        );
        self.bookmarks.drop_zone = Some((onto.to_vec(), zone));
    }

    /// The zone noted for `onto`, or `default` when the pointer never rested on it.
    fn take_drop_zone(&mut self, onto: &[usize], default: u8) -> u8 {
        match self.bookmarks.drop_zone.take() {
            Some((id, zone)) if id == onto => zone,
            _ => default,
        }
    }

    fn move_bookmark(&mut self, from: &[usize], onto: &[usize], zone: u8, cx: &mut Context<Self>) {
        self.bookmarks.menu = None;
        self.with_bookmarks(cx, |tree| {
            bookmarks::apply_drop(tree, from, onto, zone);
        });
    }

    fn pin_bookmark(&mut self, id: &[usize], cx: &mut Context<Self>) {
        let tree = tree_of(cx);
        let Some(node) = bookmarks::node_ref(&tree, id) else {
            return;
        };
        if node.is_group() || node.is_file() || node.path.is_empty() {
            return;
        }
        let path = node.path_buf();
        let places = self.active_view().read(cx).places.to_vec();
        let shell = Arc::clone(&self.services.shell);
        crate::quick_access::pin_paths(&shell, vec![path], places, cx);
        cx.notify();
    }

    #[expect(
        clippy::unused_self,
        reason = "bookmark edits are workspace methods even when they only write settings"
    )]
    pub(super) fn with_bookmarks(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Vec<Bookmark>),
    ) {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    // Quick access already lists those folders. A first group starts empty
                    // instead of copying them into a "previous favorites" group.
                    if settings.bookmarks.is_none() {
                        settings.bookmarks = Some(Vec::new());
                    }
                    if let Some(tree) = settings.bookmarks.as_mut() {
                        edit(tree);
                    }
                },
                cx,
            );
        });
    }

    fn slot_open(&self, slot: &Slot) -> bool {
        let Some(panel) = self
            .bookmarks
            .menu
            .as_ref()
            .and_then(|panels| panels.first())
        else {
            return false;
        };
        match (&panel.kind, slot) {
            (PanelKind::Drop(Source::Quick) | PanelKind::Context(Target::Quick), Slot::Quick)
            | (PanelKind::Drop(Source::Pc) | PanelKind::Context(Target::Pc), Slot::Pc)
            | (
                PanelKind::Drop(Source::Network) | PanelKind::Context(Target::Network),
                Slot::Network,
            ) => true,
            (
                PanelKind::Drop(Source::User(id)) | PanelKind::Context(Target::User(id)),
                Slot::User(index),
            ) => id.as_slice() == [*index],
            _ => false,
        }
    }
}

fn tree_of(cx: &App) -> Vec<Bookmark> {
    SettingsStore::try_global(cx)
        .and_then(|store| store.read(cx).settings.bookmarks.clone())
        .unwrap_or_default()
}

fn bar_slots(roots: usize) -> Vec<Slot> {
    let mut slots = vec![Slot::Quick, Slot::Pc, Slot::Network];
    slots.extend((0..roots).map(Slot::User));
    slots
}

fn slot_label(slot: &Slot, tree: &[Bookmark]) -> String {
    match slot {
        Slot::Quick => t!("bookmarks.quick_access").into_owned(),
        Slot::Pc => t!("sidebar.this_pc").into_owned(),
        Slot::Network => t!("sidebar.network").into_owned(),
        Slot::User(index) => tree.get(*index).map_or_else(String::new, node_label),
    }
}

fn node_label(node: &Bookmark) -> String {
    let label = bookmarks::label_of(node);
    if label.is_empty() {
        t!("bookmarks.group_name").into_owned()
    } else {
        label
    }
}

fn slot_is_group(slot: &Slot, tree: &[Bookmark]) -> bool {
    match slot {
        Slot::Quick | Slot::Pc | Slot::Network => true,
        Slot::User(index) => tree.get(*index).is_some_and(Bookmark::is_group),
    }
}

fn after_of(id: &[usize]) -> (Vec<usize>, usize) {
    let mut parent = id.to_vec();
    let at = parent.pop().map_or(0, |index| index + 1);
    (parent, at)
}

fn path_is_recycle(path: &Path) -> bool {
    path.as_os_str()
        .to_string_lossy()
        .eq_ignore_ascii_case(RECYCLE)
}

fn acted_path(act: Option<&ActOn>, cx: &App) -> Option<PathBuf> {
    match act {
        Some(ActOn::Path { path, .. }) => Some(path.clone()),
        Some(ActOn::Node { id, .. }) => {
            let tree = tree_of(cx);
            let node = bookmarks::node_ref(&tree, id)?;
            (!node.is_group() && !node.path.is_empty()).then(|| node.path_buf())
        }
        None => None,
    }
}

fn acted_can_move(act: Option<&ActOn>, tree: &[Bookmark]) -> bool {
    let Some(ActOn::Node { id, .. }) = act else {
        return false;
    };
    !bookmarks::group_targets(tree, id).is_empty()
}

fn slot_of_chip(key: &str) -> Option<Slot> {
    match key {
        "bookmark-qa" => Some(Slot::Quick),
        "bookmark-pc" => Some(Slot::Pc),
        "bookmark-network" => Some(Slot::Network),
        _ => key.strip_prefix("bookmark-")?.parse().ok().map(Slot::User),
    }
}

fn slot_id(slot: &Slot) -> String {
    match slot {
        Slot::Quick => "bookmark-qa".to_owned(),
        Slot::Pc => "bookmark-pc".to_owned(),
        Slot::Network => "bookmark-network".to_owned(),
        Slot::User(index) => format!("bookmark-{index}"),
    }
}

/// The icon of a bar slot: the fixed groups' line icons, a user node's mark, and a missing
/// index's fallback folder, as before.
fn chip_icon(
    slot: &Slot,
    tree: &[Bookmark],
    icons: &std::collections::HashMap<String, Arc<gpui::RenderImage>>,
) -> AnyElement {
    match slot {
        Slot::Quick => one_color(Icon::Pin),
        Slot::Pc => one_color(Icon::Drive),
        Slot::Network => one_color(Icon::NetDrive),
        Slot::User(index) => tree.get(*index).map_or_else(folder_fallback, |node| {
            bookmark_icons::node_icon(node, icon_of(icons, node))
        }),
    }
}

fn icon_of<'a>(
    icons: &'a std::collections::HashMap<String, Arc<gpui::RenderImage>>,
    node: &Bookmark,
) -> Option<&'a Arc<gpui::RenderImage>> {
    icons.get(&arke_core::path::key(&node.path_buf()))
}

/// A missing index's fallback: the file list's folder.
fn folder_fallback() -> AnyElement {
    div()
        .debug_selector(|| "bookmark-icon-folder".to_owned())
        .flex_none()
        .child(bookmark_icons::folder_mark_element())
        .into_any_element()
}

/// A fixed group's icon, as before: a quiet one-color glyph.
fn one_color(icon: Icon) -> AnyElement {
    svg()
        .path(icon.path())
        .size(theme::icon())
        .flex_none()
        .text_color(theme::text_subtle())
        .into_any_element()
}

fn chip_width(label: &str, group: bool, window: &Window) -> Pixels {
    let mut width = theme::s_8() * 2. + theme::icon() + theme::s_4() + text_width(label, window);
    if group {
        width += theme::s_4() + theme::icon();
    }
    width
}

fn overflow_width() -> Pixels {
    theme::s_8() * 2. + theme::icon()
}

/// How many leading chips fit before the rest belong in the overflow menu.
fn fit_count(widths: &[Pixels], budget: Pixels, gap: Pixels, overflow: Pixels) -> usize {
    if budget <= px(0.) {
        return widths.len();
    }
    let mut all = px(0.);
    for (index, width) in widths.iter().enumerate() {
        if index > 0 {
            all += gap;
        }
        all += *width;
    }
    if all <= budget {
        return widths.len();
    }
    let mut used = overflow;
    let mut count = 0;
    for width in widths {
        let extra = *width + gap;
        if used + extra > budget {
            break;
        }
        used += extra;
        count += 1;
    }
    count
}

fn text_width(text: &str, window: &Window) -> Pixels {
    let run = gpui::TextRun {
        len: text.len(),
        font: theme::ui_font_at(FontWeight::NORMAL),
        color: gpui::Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(
            SharedString::from(text.to_owned()),
            theme::fs_14(),
            &[run],
            None,
        )
        .width
}

fn measure_width(cell: Rc<Cell<Pixels>>) -> AnyElement {
    canvas(
        move |bounds, window, _| {
            let width = bounds.size.width;
            if cell.replace(width) != width {
                window.refresh();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

fn clamp_menu(at: Point<Pixels>, window: &Window) -> Point<Pixels> {
    let size = window.viewport_size();
    let width = theme::scaled_px(220.);
    let x = if at.x + width > size.width {
        (at.x - width).max(px(0.))
    } else {
        at.x
    };
    Point { x, y: at.y }
}

pub(super) fn bookmark_drop(
    at: DropAt,
    key: impl Into<SharedString>,
    ws: gpui::WeakEntity<Workspace>,
) -> DropPlace {
    let actor = ws.clone();
    DropPlace::new(
        DropTarget::FavoritesGap,
        crate::spring::Target::Workspace(actor),
    )
    .key(key.into())
    .on_add(move |added, _, cx| {
        let Added::Favorites { items, .. } = added else {
            return;
        };
        let folders: Vec<PathBuf> = items.into_iter().map(|(path, _)| path).collect();
        let at = match &at {
            DropAt::User { parent, at } => (parent.clone(), *at),
            DropAt::Quick => {
                let _ = ws.update(cx, |this, cx| {
                    let places = this.active_view().read(cx).places.to_vec();
                    let shell = Arc::clone(&this.services.shell);
                    crate::quick_access::pin_paths(&shell, folders.clone(), places, cx);
                    cx.notify();
                });
                return;
            }
        };
        let _ = ws.update(cx, |this, cx| {
            this.with_bookmarks(cx, |tree| {
                bookmarks::add_links(tree, &at.0, at.1, &folders);
            });
        });
    })
}

/// A user node as a place that takes file drags, wherever the favorites show it (a chip
/// on the top bar, a row of the side tree, a row of a group menu): the sidebar's policy.
/// A folder or zip link takes files into it, and only the thin bands at its `edges`
/// add the dragged folders to the favorites beside it, before or after it. A group
/// takes them into the group, and a file that is no zip only adds them after it, as
/// before: it has no inside to drop into.
fn bookmark_node_drop(
    node: &Bookmark,
    id: &[usize],
    edges: Edges,
    key: impl Into<SharedString>,
    ws: gpui::WeakEntity<Workspace>,
) -> DropPlace {
    if node.is_group() {
        return bookmark_drop(
            DropAt::User {
                parent: id.to_vec(),
                at: usize::MAX,
            },
            key,
            ws,
        );
    }
    let path = node.path_buf();
    let into = if node.is_file() {
        into_zip(&path).map(|zip| (zip, Role::FavoriteZip))
    } else if node.launches() || node.path.is_empty() {
        None
    } else {
        Some((path, Role::Favorite))
    };
    let Some((dest, role)) = into else {
        let (parent, at) = after_of(id);
        return bookmark_drop(DropAt::User { parent, at }, key, ws);
    };
    let (parent, index) = match id.split_last() {
        Some((index, parent)) => (parent.to_vec(), *index),
        None => (Vec::new(), 0),
    };
    DropPlace::folder(dest.as_path(), role, Workspace::tab_target(&ws))
        .edges(edges)
        .key(key.into())
        .on_add(move |added, _, cx| {
            let Added::Favorites { items, at } = added else {
                return;
            };
            let folders: Vec<PathBuf> = items.into_iter().map(|(path, _)| path).collect();
            let at = match at {
                Insert::Before => index,
                Insert::After | Insert::Here => index + 1,
            };
            let parent = parent.clone();
            let _ = ws.update(cx, |this, cx| {
                this.with_bookmarks(cx, |tree| {
                    bookmarks::add_links(tree, &parent, at, &folders);
                });
            });
        })
}

/// The insertion mark on the chip or row named `key` while a drag rests on one of its
/// edges, where the dragged folders would join the favorites: the sidebar's mark.
/// `vertical` for a chip, whose edges are its left and right.
fn bookmark_insert_mark(
    key: &str,
    mouse: Point<Pixels>,
    vertical: bool,
    cx: &App,
) -> Option<AnyElement> {
    let place = crate::explorer::hovered_at(mouse, cx).filter(|place| place.key == key)?;
    match place.decision.highlight {
        Highlight::Insert(Insert::Before) => Some(super::pindrop::insertion_mark(vertical, true)),
        Highlight::Insert(Insert::After) => Some(super::pindrop::insertion_mark(vertical, false)),
        _ => None,
    }
}

fn drop_is(kind: &PanelKind, source: &Source) -> bool {
    match (kind, source) {
        (PanelKind::Drop(Source::Quick), Source::Quick)
        | (PanelKind::Drop(Source::Pc), Source::Pc)
        | (PanelKind::Drop(Source::Network), Source::Network) => true,
        (PanelKind::Drop(Source::User(open)), Source::User(wanted)) => open == wanted,
        _ => false,
    }
}

pub(super) fn quick_links(cx: &App) -> Vec<LinkItem> {
    let pins = crate::quick_access::cached_pins(cx);
    let names = SettingsStore::try_global(cx).map_or_else(Names::default, |store| {
        store.read(cx).settings.place_names.clone()
    });
    pins.into_iter()
        .map(|path| LinkItem {
            label: path_label(&path, &names),
            icon: Icon::Folder,
            path,
            hideable: None,
            hidden: false,
        })
        .collect()
}

impl Workspace {
    /// This PC on the bookmarks bar: the user folder, Desktop, Downloads, Documents,
    /// Pictures, Music, Videos, cloud roots, local drives, WSL, phones, and the Recycle
    /// Bin. Mapped drives stay in the Network group.
    pub(crate) fn pc_entries(&self, cx: &App) -> Vec<LinkItem> {
        self.pc_entries_all(cx)
            .into_iter()
            .filter(|link| !link.hidden)
            .collect()
    }

    /// This PC with the hidden known folders too, marked `hidden`: the bookmark
    /// manager's list, where they show faint and can be shown again.
    pub(crate) fn pc_entries_all(&self, cx: &App) -> Vec<LinkItem> {
        let mut links = self.device_links(cx, false);
        links.push(LinkItem {
            path: PathBuf::from(RECYCLE),
            label: t!("bookmarks.recycle").into_owned(),
            icon: Icon::Trash,
            hideable: None,
            hidden: false,
        });
        links
    }

    /// Network on the bookmarks bar: mapped drives, visited shares, and saved remote locations.
    pub(crate) fn network_entries(&self, cx: &App) -> Vec<LinkItem> {
        self.device_links(cx, true)
    }

    fn device_links(&self, cx: &App, network: bool) -> Vec<LinkItem> {
        let places = Arc::clone(&self.active_view().read(cx).places);
        let (names, shares, remotes, hidden_pc) = {
            let Some(store) = SettingsStore::try_global(cx) else {
                return Vec::new();
            };
            let store = store.read(cx);
            let settings = &store.settings;
            (
                settings.place_names.clone(),
                // The shares opened lately are the session's (`session_state.rs`).
                store.state.get().net_places.clone(),
                settings.remote_places.clone(),
                settings.hidden_pc_folders.clone(),
            )
        };
        let mut seen = HashSet::new();
        let mut links = Vec::new();
        for place in places.iter().filter(|place| {
            let remote = matches!(place.kind, PlaceKind::Drive { remote: true, .. });
            let on_pc = matches!(
                place.kind,
                PlaceKind::Folder(_)
                    | PlaceKind::Cloud
                    | PlaceKind::Drive { remote: false, .. }
                    | PlaceKind::Wsl
                    | PlaceKind::Phone
            );
            if network { remote } else { on_pc }
        }) {
            if !seen.insert(arke_core::path::key(&place.path)) {
                continue;
            }
            let label = if place.label.is_empty() {
                path_label(&place.path, &names)
            } else {
                place.label.clone()
            };
            let hideable = match place.kind {
                PlaceKind::Folder(kind) if known_folder_key(kind).is_some() => Some(kind),
                _ => None,
            };
            let hidden = hideable
                .and_then(known_folder_key)
                .is_some_and(|key| hidden_pc.iter().any(|saved| saved == key));
            links.push(LinkItem {
                path: place.path.clone(),
                label,
                icon: place_icon(place.kind),
                hideable,
                hidden,
            });
        }
        if !network {
            return links;
        }
        for share in &shares {
            if place_names::listed_among(places.as_ref(), share)
                || !seen.insert(arke_core::path::key(share))
            {
                continue;
            }
            links.push(LinkItem {
                path: share.clone(),
                label: place_names::shown_name(&names, share)
                    .unwrap_or_else(|| place_names::share_label(share)),
                icon: Icon::NetDrive,
                hideable: None,
                hidden: false,
            });
        }
        for remote in &remotes {
            if !seen.insert(arke_core::path::key(&remote.url)) {
                continue;
            }
            links.push(LinkItem {
                path: remote.url.clone(),
                label: place_names::shown_name(&names, &remote.url)
                    .unwrap_or_else(|| remote.url.to_string_lossy().into_owned()),
                icon: Icon::NetDrive,
                hideable: None,
                hidden: false,
            });
        }
        links
    }
}

fn place_icon(kind: PlaceKind) -> Icon {
    match kind {
        PlaceKind::Drive { remote: false, .. } => Icon::Drive,
        PlaceKind::Drive { remote: true, .. } => Icon::NetDrive,
        PlaceKind::Folder(kf) => super::sidebar::known_icon(kf),
        PlaceKind::Wsl => Icon::Terminal,
        PlaceKind::Cloud => Icon::Cloud,
        PlaceKind::Phone => Icon::Phone,
    }
}

fn path_label(path: &Path, names: &Names) -> String {
    place_names::shown_name(names, path).unwrap_or_else(|| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| path.display().to_string())
    })
}

fn link_rows(
    prefix: &str,
    links: &[LinkItem],
    unpin: bool,
    panel_index: usize,
    ws: gpui::WeakEntity<Workspace>,
    open: impl Fn(&mut Workspace, PathBuf, bool, &mut Window, &mut Context<Workspace>) + Clone + 'static,
) -> Vec<AnyElement> {
    if links.is_empty() {
        let empty = empty_row_div(prefix);
        // An empty Quick access still takes a dropped folder.
        return vec![
            empty
                .when(unpin, |row| {
                    row.drop_target(bookmark_drop(DropAt::Quick, "bookmark-qa-empty-drop", ws))
                })
                .into_any_element(),
        ];
    }
    links
        .iter()
        .enumerate()
        .map(|(index, link)| {
            let path = link.path.clone();
            let menu_path = path.clone();
            let hideable = link.hideable;
            let open = open.clone();
            let row_ws = ws.clone();
            let menu_ws = ws.clone();
            // A drive that isn't connected says so to a screen reader too, as in the
            // sidebar and on Home; the row still shows its name alone, with the cross.
            let state = crate::drive_looks::state_text(&link.path);
            let spoken = crate::a11y::item_label(&link.label, state.as_slice());
            let row = MenuRow::new(
                SharedString::from(format!("bookmark-{prefix}-{index}")),
                SharedString::from(spoken),
            );
            let row = if state.is_some() {
                row.label_element(SharedString::from(link.label.clone()))
            } else {
                row
            };
            // A drive wears its lock or unconnected cross here too (`place_visual`).
            let row = if matches!(link.icon, Icon::Drive | Icon::NetDrive) {
                row.icon_element(crate::assets::place_visual(
                    &link.path,
                    link.icon,
                    theme::icon(),
                    theme::text_muted(),
                ))
            } else {
                row.icon(link.icon)
            };
            let row = row.on_click(move |event, window, cx| {
                let path = path.clone();
                let open = open.clone();
                let _ = row_ws.update(cx, |this, cx| {
                    open(this, path, event.modifiers().control, window, cx);
                });
            });
            let drop_ws = ws.clone();
            row.into_div()
                // Dropping a folder on a Quick access row pins it there, as on the chip:
                // hovering the chip opens this menu, so the drop usually lands here.
                .when(unpin, |row| {
                    row.drop_target(bookmark_drop(
                        DropAt::Quick,
                        format!("bookmark-qa-drop-{index}"),
                        drop_ws,
                    ))
                })
                .when_some(path_tip(&menu_path), |row, tip| {
                    row.tooltip(super::tooltip(tip))
                })
                .on_mouse_down(MouseButton::Right, move |event, _, cx| {
                    cx.stop_propagation();
                    let path = menu_path.clone();
                    let _ = menu_ws.update(cx, |this, cx| {
                        this.open_row_menu(
                            panel_index,
                            PanelKind::Context(Target::Path {
                                path,
                                unpin,
                                hideable,
                            }),
                            event.position,
                            cx,
                        );
                    });
                })
                .into_any_element()
        })
        .collect()
}

fn empty_row(id: &str) -> AnyElement {
    empty_row_div(id).into_any_element()
}

fn empty_row_div(id: &str) -> gpui::Stateful<gpui::Div> {
    MenuRow::new(
        SharedString::from(format!("bookmark-empty-{id}")),
        t!("bookmarks.empty").into_owned(),
    )
    .disabled(true)
    .into_div()
}

#[expect(
    clippy::too_many_arguments,
    reason = "the row's click, hover, drag and anchor are one place"
)]
fn user_link_row(
    id: impl Into<SharedString>,
    label: String,
    tip: Option<SharedString>,
    mark: Mark,
    submenu: bool,
    node: Vec<usize>,
    bookmark: Bookmark,
    mouse: Point<Pixels>,
    cx: &App,
    ws: gpui::WeakEntity<Workspace>,
    anchors: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    panel_index: usize,
    go: impl Fn(&mut Workspace, &ClickEvent, &mut Window, &mut Context<Workspace>) + 'static,
    hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let menu_ws = ws.clone();
    let drag_ws = ws.clone();
    let drop_ws = ws.clone();
    let drop_ws2 = ws.clone();
    let id = id.into();
    let anchor_id = id.to_string();
    let mut row = bookmark_icons::row_with_mark(MenuRow::new(id, SharedString::from(label)), mark)
        .on_hover(hover);
    if submenu {
        row = row.submenu(false);
    }
    let dragged = node.clone();
    let onto = node.clone();
    let zone = if submenu { 1 } else { 2 };
    let drop_key = format!("bookmark-row-{}", id_key(&node));
    let insert_mark = bookmark_insert_mark(&drop_key, mouse, false, cx);
    row.on_click(move |event, window, cx| {
        let _ = ws.update(cx, |this, cx| go(this, event, window, cx));
    })
    .into_div()
    .when_some(tip, |row, tip| row.tooltip(super::tooltip(tip)))
    .drop_target(bookmark_node_drop(
        &bookmark,
        &node,
        Edges::TopBottom,
        drop_key,
        drop_ws,
    ))
    .on_drag(NodeDrag { id: dragged }, |_, _, _, cx| cx.new(|_| DragChip))
    .on_drag_move({
        let onto = onto.clone();
        move |event: &gpui::DragMoveEvent<NodeDrag>, _, cx| {
            let onto = onto.clone();
            let _ = drag_ws.update(cx, |this, _| {
                this.note_drop_zone(&onto, submenu, false, event);
            });
        }
    })
    .on_drop(move |drag: &NodeDrag, _, cx| {
        let onto = onto.clone();
        let from = drag.id.clone();
        let _ = drop_ws2.update(cx, |this, cx| {
            let zone = this.take_drop_zone(&onto, zone);
            this.move_bookmark(&from, &onto, zone, cx);
        });
    })
    .on_mouse_down(MouseButton::Right, move |event, _, cx| {
        cx.stop_propagation();
        let node = node.clone();
        let _ = menu_ws.update(cx, |this, cx| {
            this.open_row_menu(
                panel_index,
                PanelKind::Context(Target::User(node)),
                event.position,
                cx,
            );
        });
    })
    .relative()
    .children(insert_mark)
    .child(remember_anchor(anchor_id, anchors))
    .into_any_element()
}

fn remember_anchor(
    id: String,
    anchors: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
) -> AnyElement {
    canvas(
        move |bounds, _, _| {
            anchors.borrow_mut().insert(id.clone(), bounds);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn group_source(slot: &Slot) -> Source {
    match slot {
        Slot::Quick => Source::Quick,
        Slot::Pc => Source::Pc,
        Slot::Network => Source::Network,
        Slot::User(index) => Source::User(vec![*index]),
    }
}

fn manage_row(ws: gpui::WeakEntity<Workspace>, cx: &App) -> AnyElement {
    let shortcut = crate::commands::find("open_bookmark_manager").and_then(|command| {
        let store = SettingsStore::try_global(cx);
        let overrides = store.as_ref().map_or_else(Default::default, |store| {
            store.read(cx).settings.shortcuts.clone()
        });
        crate::commands::shown_key(command, &overrides, cx).map(SharedString::from)
    });
    let mut row =
        MenuRow::new("bookmark-manage", t!("bookmarks.manage").into_owned()).icon(Icon::Pin);
    if let Some(shortcut) = shortcut {
        row = row.shortcut(shortcut);
    }
    row.on_click(move |_, window, cx| {
        let _ = ws.update(cx, |this, cx| {
            this.open_bookmark_manager(&super::OpenBookmarkManager, window, cx);
        });
    })
    .into_any_element()
}

fn cmd_row(
    id: impl Into<SharedString>,
    label: String,
    icon: Icon,
    enabled: bool,
    ws: gpui::WeakEntity<Workspace>,
    go: impl Fn(&mut Workspace, &ClickEvent, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let mut row = MenuRow::new(id.into(), SharedString::from(label))
        .icon(icon)
        .disabled(!enabled);
    if enabled {
        row = row.on_click(move |event, window, cx| {
            let _ = ws.update(cx, |this, cx| go(this, event, window, cx));
        });
    }
    row.into_any_element()
}

fn link_row(
    id: impl Into<SharedString>,
    label: String,
    icon: Icon,
    submenu: bool,
    ws: gpui::WeakEntity<Workspace>,
    go: impl Fn(&mut Workspace, &ClickEvent, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let mut row = MenuRow::new(id.into(), SharedString::from(label)).icon(icon);
    if submenu {
        row = row.submenu(false);
    }
    row.on_click(move |event, window, cx| {
        let _ = ws.update(cx, |this, cx| go(this, event, window, cx));
    })
    .into_any_element()
}

/// A row whose mark is a favorite's icon (the bar's overflow menu).
fn visual_row(
    id: impl Into<SharedString>,
    label: String,
    tip: Option<SharedString>,
    mark: Mark,
    submenu: bool,
    ws: gpui::WeakEntity<Workspace>,
    go: impl Fn(&mut Workspace, &ClickEvent, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let mut row =
        bookmark_icons::row_with_mark(MenuRow::new(id.into(), SharedString::from(label)), mark);
    if submenu {
        row = row.submenu(false);
    }
    row.on_click(move |event, window, cx| {
        let _ = ws.update(cx, |this, cx| go(this, event, window, cx));
    })
    .into_div()
    .when_some(tip, |row, tip| row.tooltip(super::tooltip(tip)))
    .into_any_element()
}

/// The absolute path a favorite points at, for its tooltip. A shell namespace path
/// (the Recycle Bin's `::{…}`) is not a place a person can read, so it gets none.
fn path_tip(path: &Path) -> Option<SharedString> {
    let text = path.to_string_lossy();
    (!text.is_empty() && !text.starts_with("::{")).then(|| SharedString::from(text.into_owned()))
}

fn id_key(id: &[usize]) -> String {
    id.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_row_keeps_the_prefix_and_leaves_room_for_overflow() {
        let widths = [px(40.), px(40.), px(40.)];
        assert_eq!(fit_count(&widths, px(0.), px(8.), px(32.)), 3);
        assert_eq!(fit_count(&widths, px(200.), px(8.), px(32.)), 3);
        assert_eq!(fit_count(&widths, px(100.), px(8.), px(32.)), 1);
        assert_eq!(fit_count(&widths, px(30.), px(8.), px(32.)), 0);
    }

    #[test]
    fn a_favorites_tooltip_is_its_absolute_path() {
        assert_eq!(
            path_tip(Path::new(r"F:\UTILS")).as_deref(),
            Some(r"F:\UTILS")
        );
        assert_eq!(path_tip(Path::new("")), None);
        assert_eq!(path_tip(Path::new(RECYCLE)), None);
    }

    #[test]
    fn only_the_recycle_bin_offers_emptying() {
        // The This PC menu's Recycle Bin row, whatever case the shell path arrives in.
        assert!(path_is_recycle(Path::new(RECYCLE)));
        assert!(path_is_recycle(Path::new(
            "::{645ff040-5081-101b-9f08-00aa002f954e}"
        )));
        assert!(!path_is_recycle(Path::new(r"C:\")));
        assert!(!path_is_recycle(Path::new(
            "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"
        )));
    }
}

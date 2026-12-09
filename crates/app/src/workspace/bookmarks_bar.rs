//! The bookmarks bar under the title-bar command row: Quick access, 내 PC, then the user's
//! groups and links. The left column is only the vertical tabs.

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Context, Focusable as _, FontWeight, MouseButton, MouseDownEvent,
    Pixels, Point, SharedString, Subscription, Window, canvas, div, prelude::*, px, svg,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::bookmarks::{self, Bookmark};
use crate::components::MenuRow;
use crate::explorer::drop_policy::Target as DropTarget;
use crate::explorer::{Added, DropPlace, TakesDrops as _};
use crate::place_names::{self, Names};
use crate::settings::SettingsStore;
use crate::shell::PlaceKind;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;
use crate::workspace::Workspace;

#[derive(Clone)]
enum Slot {
    Quick,
    Pc,
    User(usize),
}

enum Source {
    Quick,
    Pc,
    User(Vec<usize>),
}

enum Target {
    Empty,
    Quick,
    Pc,
    Path(PathBuf),
    User(Vec<usize>),
}

enum PanelKind {
    Drop(Source),
    Context(Target),
    Overflow,
}

struct Panel {
    kind: PanelKind,
    at: Point<Pixels>,
}

struct RenameBox {
    id: Vec<usize>,
    input: gpui::Entity<TextInput>,
    _subs: [Subscription; 2],
}

pub(super) struct BookmarksUi {
    menu: Option<Vec<Panel>>,
    rename: Option<RenameBox>,
    row_width: Rc<Cell<Pixels>>,
    /// How many leading chips the last frame kept on the bar.
    shown: Cell<usize>,
}

impl Default for BookmarksUi {
    fn default() -> Self {
        Self {
            menu: None,
            rename: None,
            row_width: Rc::new(Cell::new(px(0.))),
            shown: Cell::new(0),
        }
    }
}

struct LinkItem {
    path: PathBuf,
    label: String,
    icon: Icon,
}

impl Workspace {
    pub(super) fn bookmarks_bar_shown(cx: &App) -> bool {
        SettingsStore::try_global(cx).is_none_or(|store| store.read(cx).settings.show_bookmarks_bar)
    }

    /// Fills the tree once from the old favorites, after the settings file has loaded.
    pub(super) fn seed_bookmarks(&self, cx: &mut Context<Self>) {
        if SettingsStore::try_global(cx).is_none() {
            return;
        }
        let places = Arc::clone(&self.active_view().read(cx).places);
        bookmarks::ensure(cx, places.as_ref());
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
        let budget = (self.bookmarks.row_width.get() - theme::s_8() * 2.).max(px(0.));
        let count = if known {
            fit_count(&widths, budget, theme::s_8(), overflow_width())
        } else {
            slots.len()
        };
        let overflow = known && count < slots.len();
        self.bookmarks.shown.set(count);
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
            .border_b_1()
            .border_color(theme::line())
            .child(measure_width(Rc::clone(&self.bookmarks.row_width)))
            .drop_target(bookmark_drop(Vec::new(), "bookmark-bar", ws.clone()))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(PanelKind::Context(Target::Empty), event.position, cx);
                }),
            );
        for (index, slot) in slots.iter().take(count).enumerate() {
            row = row.child(self.bar_chip(slot, &labels[index], &tree, ws.clone(), cx));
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
            let rows = self.panel_rows(index, panel, &tree, cx);
            layer = layer.child(
                div()
                    .id(SharedString::from(format!("bookmark-menu-{index}")))
                    .absolute()
                    .left(at.x)
                    .top(at.y)
                    .min_w(theme::scaled_px(160.))
                    .max_w(theme::scaled_px(280.))
                    .max_h(theme::scaled_px(320.))
                    .overflow_y_scroll()
                    .py(theme::s_4())
                    .rounded(theme::r_8())
                    .bg(theme::overlay())
                    .shadow(theme::elev_menu())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                    .children(rows),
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
            .into_any_element()
    }

    fn bar_chip(
        &self,
        slot: &Slot,
        label: &str,
        tree: &[Bookmark],
        ws: gpui::WeakEntity<Self>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = slot_id(slot);
        let group = slot_is_group(slot, tree);
        let open = self.slot_open(slot);
        let click = slot.clone();
        let middle = slot.clone();
        let right = slot.clone();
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
            .child(chip_icon(slot, tree));
        if let Some(input) = self.rename_input(slot) {
            chip = chip.child(input);
        } else {
            chip = chip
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
        }
        if let Some(parent) = slot_drop_parent(slot, tree) {
            chip = chip.drop_target(bookmark_drop(parent, format!("bookmark-drop-{id}"), ws));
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
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match &panel.kind {
            PanelKind::Drop(source) => self.drop_rows(index, source, tree, cx),
            PanelKind::Context(target) => Self::context_rows(target, tree, cx),
            PanelKind::Overflow => self.overflow_rows(tree, cx),
        }
    }

    fn drop_rows(
        &self,
        panel_index: usize,
        source: &Source,
        tree: &[Bookmark],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match source {
            Source::Quick => link_rows("qa", &quick_links(cx), cx.weak_entity(), Self::open_path),
            Source::Pc => link_rows(
                "pc",
                &self.pc_entries(cx),
                cx.weak_entity(),
                Self::open_path,
            ),
            Source::User(parent) => self.user_rows(panel_index, parent, tree, cx),
        }
    }

    fn user_rows(
        &self,
        panel_index: usize,
        parent: &[usize],
        tree: &[Bookmark],
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(children) = bookmarks::group_children(tree, parent) else {
            return vec![empty_row("missing")];
        };
        if children.is_empty() {
            return vec![empty_row("empty")];
        }
        let ws = cx.weak_entity();
        children
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let mut id = parent.to_vec();
                id.push(index);
                if self.rename_matches(&id) {
                    return self.rename_row();
                }
                let label = node_label(node);
                let icon = node_icon(node);
                let row_id = format!("bookmark-node-{}", id_key(&id));
                if node.is_group() {
                    let child = id.clone();
                    user_link_row(
                        row_id,
                        label,
                        icon,
                        true,
                        id,
                        ws.clone(),
                        move |this, event, _, cx| {
                            this.open_child_drop(
                                panel_index,
                                Source::User(child.clone()),
                                event.position(),
                                cx,
                            );
                        },
                    )
                } else if node.launches() {
                    MenuRow::new(SharedString::from(row_id), SharedString::from(label))
                        .icon(icon)
                        .disabled(true)
                        .into_any_element()
                } else {
                    let child = id.clone();
                    user_link_row(
                        row_id,
                        label,
                        icon,
                        false,
                        id,
                        ws.clone(),
                        move |this, event, window, cx| {
                            this.open_id(&child, event.modifiers().control, window, cx);
                        },
                    )
                }
            })
            .collect()
    }

    fn context_rows(target: &Target, tree: &[Bookmark], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let ws = cx.weak_entity();
        match target {
            Target::Empty => vec![
                link_row(
                    "bookmark-add-current",
                    t!("bookmarks.add_current").into_owned(),
                    Icon::FolderPlus,
                    false,
                    ws.clone(),
                    |this, _, _, cx| this.add_current_folder(cx),
                ),
                link_row(
                    "bookmark-new-group",
                    t!("bookmarks.new_group").into_owned(),
                    Icon::FolderPlus,
                    false,
                    ws,
                    |this, _, window, cx| this.add_group_at(Vec::new(), usize::MAX, window, cx),
                ),
            ],
            Target::Quick => vec![link_row(
                "bookmark-open-qa",
                t!("menu.open").into_owned(),
                Icon::Open,
                false,
                ws,
                |this, event, _, cx| {
                    this.open_menu(PanelKind::Drop(Source::Quick), event.position(), cx);
                },
            )],
            Target::Pc => vec![link_row(
                "bookmark-open-pc",
                t!("menu.open").into_owned(),
                Icon::Open,
                false,
                ws,
                |this, event, _, cx| {
                    this.open_menu(PanelKind::Drop(Source::Pc), event.position(), cx);
                },
            )],
            Target::Path(path) => {
                let open_path = path.clone();
                let tab_path = path.clone();
                vec![
                    link_row(
                        "bookmark-open-path",
                        t!("menu.open").into_owned(),
                        Icon::Open,
                        false,
                        ws.clone(),
                        move |this, _, window, cx| {
                            this.open_path(open_path.clone(), false, window, cx);
                        },
                    ),
                    link_row(
                        "bookmark-open-path-tab",
                        t!("sidebar.open_in_new_tab").into_owned(),
                        Icon::TabNew,
                        false,
                        ws,
                        move |this, _, window, cx| {
                            this.open_path(tab_path.clone(), true, window, cx);
                        },
                    ),
                ]
            }
            Target::User(id) => Self::user_context(id, tree, ws),
        }
    }

    fn user_context(
        id: &[usize],
        tree: &[Bookmark],
        ws: gpui::WeakEntity<Self>,
    ) -> Vec<AnyElement> {
        let Some(node) = bookmarks::node_ref(tree, id) else {
            return Vec::new();
        };
        let group = node.is_group();
        let file = node.is_file();
        let mut rows = Vec::new();
        let open_id = id.to_vec();
        rows.push(link_row(
            "bookmark-open",
            t!("menu.open").into_owned(),
            Icon::Open,
            false,
            ws.clone(),
            move |this, event, window, cx| {
                if group {
                    this.open_menu(
                        PanelKind::Drop(Source::User(open_id.clone())),
                        event.position(),
                        cx,
                    );
                } else {
                    this.open_id(&open_id, false, window, cx);
                }
            },
        ));
        if !group && !file {
            let tab_id = id.to_vec();
            rows.push(link_row(
                "bookmark-open-tab",
                t!("sidebar.open_in_new_tab").into_owned(),
                Icon::TabNew,
                false,
                ws.clone(),
                move |this, _, window, cx| this.open_id(&tab_id, true, window, cx),
            ));
        }
        let rename_id = id.to_vec();
        rows.push(link_row(
            "bookmark-rename",
            t!("menu.rename").into_owned(),
            Icon::Rename,
            false,
            ws.clone(),
            move |this, _, window, cx| this.begin_rename(rename_id.clone(), window, cx),
        ));
        let delete_id = id.to_vec();
        rows.push(link_row(
            "bookmark-delete",
            t!("menu.delete").into_owned(),
            Icon::Trash,
            false,
            ws.clone(),
            move |this, _, _, cx| this.delete_bookmark(delete_id.clone(), cx),
        ));
        let group_id = id.to_vec();
        rows.push(link_row(
            "bookmark-new-group-here",
            t!("bookmarks.new_group_here").into_owned(),
            Icon::FolderPlus,
            false,
            ws,
            move |this, _, window, cx| this.new_group_near(&group_id, window, cx),
        ));
        rows
    }

    fn overflow_rows(&self, tree: &[Bookmark], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let slots = bar_slots(tree.len());
        let count = self.bookmarks.shown.get();
        let ws = cx.weak_entity();
        slots
            .iter()
            .skip(count)
            .map(|slot| {
                let label = slot_label(slot, tree);
                let icon = chip_icon_kind(slot, tree);
                let id = slot_id(slot);
                let slot = slot.clone();
                link_row(
                    format!("overflow-{id}"),
                    label,
                    icon,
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
            Slot::Quick => self.toggle_drop(Source::Quick, at, cx),
            Slot::Pc => self.toggle_drop(Source::Pc, at, cx),
            Slot::User(index) => {
                let tree = tree_of(cx);
                let Some(node) = tree.get(*index) else {
                    return;
                };
                if node.is_group() {
                    self.toggle_drop(Source::User(vec![*index]), at, cx);
                } else if node.launches() {
                    self.bookmarks.menu = None;
                } else {
                    let path = node.path_buf();
                    let file = node.is_file();
                    self.open_saved(path, file, new_tab, window, cx);
                }
            }
        }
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
        let mut panels = self.bookmarks.menu.take().unwrap_or_default();
        panels.truncate(panel_index + 1);
        panels.push(Panel {
            kind: PanelKind::Drop(source),
            at: Point {
                x: at.x + theme::s_16(),
                y: at.y,
            },
        });
        self.bookmarks.menu = Some(panels);
        cx.notify();
    }

    fn context_for_slot(&mut self, slot: &Slot, at: Point<Pixels>, cx: &mut Context<Self>) {
        let target = match slot {
            Slot::Quick => Target::Quick,
            Slot::Pc => Target::Pc,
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
        self.open_saved(path, file, new_tab, window, cx);
    }

    fn open_path(
        &mut self,
        path: PathBuf,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_saved(path, false, new_tab, window, cx);
    }

    fn open_saved(
        &mut self,
        path: PathBuf,
        file: bool,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.bookmarks.menu = None;
        if file {
            self.active_view()
                .update(cx, |explorer, cx| explorer.open_with_default_app(path, cx));
            return;
        }
        if new_tab {
            let at = self.active + 1;
            self.open_folder_tab(path, at, true, window, cx);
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

    fn add_group_at(
        &mut self,
        parent: Vec<usize>,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = t!("bookmarks.group_name").into_owned();
        let mut created = None;
        self.with_bookmarks(cx, |tree| {
            created = bookmarks::insert_group(tree, &parent, index, &name);
        });
        if let Some(id) = created {
            self.begin_rename(id, window, cx);
        }
    }

    fn new_group_near(&mut self, id: &[usize], window: &mut Window, cx: &mut Context<Self>) {
        let tree = tree_of(cx);
        let Some(node) = bookmarks::node_ref(&tree, id) else {
            return;
        };
        let (parent, index) = if node.is_group() {
            (id.to_vec(), usize::MAX)
        } else {
            let index = id.last().copied().unwrap_or(0) + 1;
            (id[..id.len().saturating_sub(1)].to_vec(), index)
        };
        self.add_group_at(parent, index, window, cx);
    }

    fn delete_bookmark(&mut self, id: Vec<usize>, cx: &mut Context<Self>) {
        self.bookmarks.menu = None;
        if self
            .bookmarks
            .rename
            .as_ref()
            .is_some_and(|rename| rename.id.starts_with(&id))
        {
            self.bookmarks.rename = None;
        }
        self.with_bookmarks(cx, |tree| {
            bookmarks::delete_at(tree, &id);
        });
    }

    fn begin_rename(&mut self, id: Vec<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let text = {
            let tree = tree_of(cx);
            let Some(node) = bookmarks::node_ref(&tree, &id) else {
                return;
            };
            node_label(node)
        };
        let input = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_text(text, cx);
            input.select_all_text(cx);
            input
        });
        let focus = input.read(cx).focus_handle(cx);
        let subscriptions =
            [
                cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
                    match event {
                        InputEvent::Confirm => this.commit_bookmark_rename(window, cx),
                        InputEvent::Cancel => this.cancel_bookmark_rename(window, cx),
                        InputEvent::Changed => {}
                    }
                }),
                cx.on_blur(&focus, window, |this, window, cx| {
                    this.commit_bookmark_rename(window, cx);
                }),
            ];
        if id.len() == 1 {
            self.bookmarks.menu = None;
        }
        self.bookmarks.rename = Some(RenameBox {
            id,
            input,
            _subs: subscriptions,
        });
        window.focus(&focus, cx);
        cx.notify();
    }

    fn commit_bookmark_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rename) = self.bookmarks.rename.take() else {
            return;
        };
        let typed = rename.input.read(cx).committed_text();
        self.with_bookmarks(cx, |tree| {
            bookmarks::rename_at(tree, &rename.id, &typed);
        });
        self.focus_active(window, cx);
    }

    fn cancel_bookmark_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.bookmarks.rename.take().is_some() {
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    fn with_bookmarks(&mut self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Vec<Bookmark>)) {
        let places = Arc::clone(&self.active_view().read(cx).places);
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    if settings.bookmarks.is_none() {
                        let tiles = settings.tiles(places.as_ref());
                        settings.bookmarks = Some(bookmarks::from_legacy(
                            &tiles,
                            &settings.pinned,
                            &settings.favorite_names,
                        ));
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
            | (PanelKind::Drop(Source::Pc) | PanelKind::Context(Target::Pc), Slot::Pc) => true,
            (
                PanelKind::Drop(Source::User(id)) | PanelKind::Context(Target::User(id)),
                Slot::User(index),
            ) => id.as_slice() == [*index],
            _ => false,
        }
    }

    fn rename_input(&self, slot: &Slot) -> Option<gpui::Entity<TextInput>> {
        let Slot::User(index) = slot else {
            return None;
        };
        let rename = self.bookmarks.rename.as_ref()?;
        (rename.id.as_slice() == [*index]).then(|| rename.input.clone())
    }

    fn rename_matches(&self, id: &[usize]) -> bool {
        self.bookmarks
            .rename
            .as_ref()
            .is_some_and(|rename| rename.id == id)
    }

    fn rename_row(&self) -> AnyElement {
        let Some(rename) = &self.bookmarks.rename else {
            return div().into_any_element();
        };
        div()
            .px(theme::s_8())
            .py(theme::s_4())
            .child(rename.input.clone())
            .into_any_element()
    }
}

fn tree_of(cx: &App) -> Vec<Bookmark> {
    SettingsStore::try_global(cx)
        .and_then(|store| store.read(cx).settings.bookmarks.clone())
        .unwrap_or_default()
}

fn bar_slots(roots: usize) -> Vec<Slot> {
    let mut slots = vec![Slot::Quick, Slot::Pc];
    slots.extend((0..roots).map(Slot::User));
    slots
}

fn slot_label(slot: &Slot, tree: &[Bookmark]) -> String {
    match slot {
        Slot::Quick => t!("bookmarks.quick_access").into_owned(),
        Slot::Pc => t!("sidebar.this_pc").into_owned(),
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
        Slot::Quick | Slot::Pc => true,
        Slot::User(index) => tree.get(*index).is_some_and(Bookmark::is_group),
    }
}

fn slot_drop_parent(slot: &Slot, tree: &[Bookmark]) -> Option<Vec<usize>> {
    match slot {
        Slot::Quick | Slot::Pc => None,
        Slot::User(index) => Some(if slot_is_group(slot, tree) {
            vec![*index]
        } else {
            Vec::new()
        }),
    }
}

fn slot_id(slot: &Slot) -> String {
    match slot {
        Slot::Quick => "bookmark-qa".to_owned(),
        Slot::Pc => "bookmark-pc".to_owned(),
        Slot::User(index) => format!("bookmark-{index}"),
    }
}

fn chip_icon(slot: &Slot, tree: &[Bookmark]) -> AnyElement {
    svg()
        .path(chip_icon_kind(slot, tree).path())
        .size(theme::icon())
        .text_color(theme::text_subtle())
        .into_any_element()
}

fn chip_icon_kind(slot: &Slot, tree: &[Bookmark]) -> Icon {
    match slot {
        Slot::Quick => Icon::Pin,
        Slot::Pc => Icon::Drive,
        Slot::User(index) => tree.get(*index).map_or(Icon::Folder, node_icon),
    }
}

fn node_icon(node: &Bookmark) -> Icon {
    if node.is_file() {
        Icon::FileExt
    } else {
        Icon::Folder
    }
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

fn bookmark_drop(
    parent: Vec<usize>,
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
        let Added::Favorites { folders, .. } = added else {
            return;
        };
        let parent = parent.clone();
        let _ = ws.update(cx, |this, cx| {
            this.with_bookmarks(cx, |tree| bookmarks::add_links(tree, &parent, &folders));
        });
    })
}

fn drop_is(kind: &PanelKind, source: &Source) -> bool {
    match (kind, source) {
        (PanelKind::Drop(Source::Quick), Source::Quick)
        | (PanelKind::Drop(Source::Pc), Source::Pc) => true,
        (PanelKind::Drop(Source::User(open)), Source::User(wanted)) => open == wanted,
        _ => false,
    }
}

fn quick_links(cx: &App) -> Vec<LinkItem> {
    let pins = crate::quick_access::cached_pins(cx);
    let names = SettingsStore::try_global(cx).map_or_else(Names::default, |store| {
        store.read(cx).settings.place_names.clone()
    });
    pins.into_iter()
        .map(|path| LinkItem {
            label: path_label(&path, &names),
            icon: Icon::Folder,
            path,
        })
        .collect()
}

impl Workspace {
    fn pc_entries(&self, cx: &App) -> Vec<LinkItem> {
        let places = Arc::clone(&self.active_view().read(cx).places);
        let (names, shares, remotes) = {
            let Some(store) = SettingsStore::try_global(cx) else {
                return Vec::new();
            };
            let settings = &store.read(cx).settings;
            (
                settings.place_names.clone(),
                settings.net_places.clone(),
                settings.remote_places.clone(),
            )
        };
        let mut seen = HashSet::new();
        let mut links = Vec::new();
        for place in places
            .iter()
            .filter(|place| matches!(place.kind, PlaceKind::Drive { .. }))
        {
            if !seen.insert(arke_core::path::key(&place.path)) {
                continue;
            }
            let remote = matches!(place.kind, PlaceKind::Drive { remote: true, .. });
            let label = if place.label.is_empty() {
                path_label(&place.path, &names)
            } else {
                place.label.clone()
            };
            links.push(LinkItem {
                path: place.path.clone(),
                label,
                icon: if remote { Icon::NetDrive } else { Icon::Drive },
            });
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
            });
        }
        links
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
    ws: gpui::WeakEntity<Workspace>,
    open: impl Fn(&mut Workspace, PathBuf, bool, &mut Window, &mut Context<Workspace>) + Clone + 'static,
) -> Vec<AnyElement> {
    if links.is_empty() {
        return vec![empty_row(prefix)];
    }
    links
        .iter()
        .enumerate()
        .map(|(index, link)| {
            let path = link.path.clone();
            let menu_path = path.clone();
            let open = open.clone();
            let row_ws = ws.clone();
            let menu_ws = ws.clone();
            let row = MenuRow::new(
                SharedString::from(format!("bookmark-{prefix}-{index}")),
                SharedString::from(link.label.clone()),
            )
            .icon(link.icon)
            .on_click(move |event, window, cx| {
                let path = path.clone();
                let open = open.clone();
                let _ = row_ws.update(cx, |this, cx| {
                    open(this, path, event.modifiers().control, window, cx);
                });
            });
            row.into_div()
                .on_mouse_down(MouseButton::Right, move |event, _, cx| {
                    cx.stop_propagation();
                    let path = menu_path.clone();
                    let _ = menu_ws.update(cx, |this, cx| {
                        this.open_menu(PanelKind::Context(Target::Path(path)), event.position, cx);
                    });
                })
                .into_any_element()
        })
        .collect()
}

fn empty_row(id: &str) -> AnyElement {
    MenuRow::new(
        SharedString::from(format!("bookmark-empty-{id}")),
        t!("bookmarks.empty").into_owned(),
    )
    .disabled(true)
    .into_any_element()
}

fn user_link_row(
    id: impl Into<SharedString>,
    label: String,
    icon: Icon,
    submenu: bool,
    node: Vec<usize>,
    ws: gpui::WeakEntity<Workspace>,
    go: impl Fn(&mut Workspace, &ClickEvent, &mut Window, &mut Context<Workspace>) + 'static,
) -> AnyElement {
    let menu_ws = ws.clone();
    let mut row = MenuRow::new(id.into(), SharedString::from(label)).icon(icon);
    if submenu {
        row = row.submenu(false);
    }
    row.on_click(move |event, window, cx| {
        let _ = ws.update(cx, |this, cx| go(this, event, window, cx));
    })
    .into_div()
    .on_mouse_down(MouseButton::Right, move |event, _, cx| {
        cx.stop_propagation();
        let node = node.clone();
        let _ = menu_ws.update(cx, |this, cx| {
            this.open_menu(PanelKind::Context(Target::User(node)), event.position, cx);
        });
    })
    .into_any_element()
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
}

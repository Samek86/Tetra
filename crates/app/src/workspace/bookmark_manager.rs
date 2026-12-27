//! Bookmark manager, opened as a tab (the way a browser opens its bookmark manager).
//!
//! One tree, the one the bookmarks bar already edits (`bookmarks`). Quick access and 내 PC stay
//! the fixed groups the bar shows: Quick access cannot be renamed, moved or deleted, and removing
//! one of its items unpins it in Explorer; 내 PC is read-only. A search box filters the list by
//! name and path. Dragging writes the same store, so the bar updates with the manager.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Context, DragMoveEvent, Entity, FocusHandle, Focusable,
    KeyBinding, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Point, Render,
    SharedString, Stateful, Subscription, WeakEntity, Window, actions, anchored, deferred, div,
    point, prelude::*, px, svg,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::bookmark_icons::{self, Mark};
use crate::bookmarks::{self, Bookmark};
use crate::components::{Button, IconButton, IconButtonSize, MenuRow};
use crate::explorer::TakesDrops as _;
use crate::quick_access::{self, Pins};
use crate::settings::SettingsStore;
use crate::shell::KnownFolder;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;
use crate::workspace::bookmarks_bar::{LinkItem, set_pc_folder_hidden};

use super::{OpenBookmarkManager, Workspace};

actions!(bookmark_manager, [BookmarkRowMenu]);

/// Whether `ARKE_DEBUG_OPEN` asks for the manager on its This PC list at startup, so
/// screenshots can reach it without GUI input. Debug builds only, like the toolbar
/// editor's path: the call site is compiled out of release builds.
#[cfg(any(debug_assertions, test))]
pub(super) fn debug_open_pc_requested(value: Option<&str>) -> bool {
    value == Some("bookmark-manager-pc")
}

/// Shift+F10 and the Menu key open the selected row's menu and move the keyboard into it.
pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some("BookmarkManager");
    cx.bind_keys([
        KeyBinding::new("shift-f10", BookmarkRowMenu, ctx),
        KeyBinding::new("menu", BookmarkRowMenu, ctx),
        KeyBinding::new("shift-menu", BookmarkRowMenu, ctx),
    ]);
}

/// Which fixed list a row belongs to. User rows are the stored tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    Quick,
    Pc,
    User,
}

/// What a row's menu is allowed to do. Disabled actions stay visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each command in the row menu is either allowed or shown disabled"
)]
pub(crate) struct ItemActions {
    pub(crate) open: bool,
    pub(crate) new_tab: bool,
    pub(crate) copy: bool,
    pub(crate) edit: bool,
    pub(crate) rename: bool,
    pub(crate) move_to: bool,
    pub(crate) delete: bool,
}

/// Commands for one row. Quick access items unpin instead of leaving the tree. 내 PC is
/// read-only: every command is visible and none of them run. A user group has no path to copy
/// or edit.
pub(crate) fn item_actions(place: Place, group: bool, file: bool) -> ItemActions {
    match place {
        Place::Pc => ItemActions {
            open: false,
            new_tab: false,
            copy: false,
            edit: false,
            rename: false,
            move_to: false,
            delete: false,
        },
        Place::Quick => ItemActions {
            open: true,
            new_tab: true,
            copy: true,
            edit: false,
            rename: false,
            move_to: false,
            delete: true,
        },
        Place::User if group => ItemActions {
            open: true,
            new_tab: false,
            copy: false,
            edit: false,
            rename: true,
            move_to: true,
            delete: true,
        },
        Place::User => ItemActions {
            open: true,
            new_tab: !file,
            copy: true,
            edit: true,
            rename: true,
            move_to: true,
            delete: true,
        },
    }
}

/// Quick access and 내 PC are fixed groups: they cannot be renamed, moved or deleted, and they
/// cannot gain a nested group.
pub(crate) const fn group_can_change(place: Place) -> bool {
    matches!(place, Place::User)
}

/// `query` matches a row's name or path. Blank shows every row. Comparison ignores case.
pub(crate) fn hits(name: &str, path: &str, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let query = query.to_lowercase();
    name.to_lowercase().contains(&query) || path.to_lowercase().contains(&query)
}

/// What the bookmarks bar asks the manager to do when it opens it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ManagerRequest {
    /// A new group under `parent` (empty is the root), ready to be named.
    NewGroup { parent: Vec<usize> },
    /// The node's name, ready to be changed.
    Rename { id: Vec<usize> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum GroupSel {
    Quick,
    Pc,
    Root,
    Node(Vec<usize>),
}

impl GroupSel {
    fn place(&self) -> Place {
        match self {
            Self::Quick => Place::Quick,
            Self::Pc => Place::Pc,
            Self::Root | Self::Node(_) => Place::User,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DropOn {
    Quick,
    Root,
    /// A group in the tree. A link dropped here moves inside; a group uses the pointer third.
    Tree(Vec<usize>),
    /// A row of the list. Dropping here reorders (before or after), it does not nest.
    List(Vec<usize>),
}

#[derive(Clone)]
struct DragId {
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

#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one row's flags, read together"
)]
struct Shown {
    icon: Icon,
    name: String,
    path: String,
    kind: String,
    place: Place,
    group: bool,
    file: bool,
    launches: bool,
    id: Option<Vec<usize>>,
    path_buf: PathBuf,
    /// A This PC known folder that can be hidden from the favorites.
    hideable: Option<KnownFolder>,
    /// Hidden from the favorites bar and tree; listed here faint, to show again.
    hidden: bool,
}

impl Shown {
    fn actions(&self) -> ItemActions {
        let mut actions = item_actions(self.place, self.group, self.file);
        if self.launches {
            actions.open = false;
            actions.new_tab = false;
        }
        actions
    }
}

#[derive(Clone)]
struct Menu {
    at: Point<gpui::Pixels>,
    row: Shown,
    moving: bool,
}

struct RenameBox {
    id: Vec<usize>,
    /// The node as it was when the box opened: the commit resolves the id against it,
    /// so an edit in another window meanwhile cannot shift the rename onto a neighbour.
    identity: bookmarks::Identity,
    input: Entity<TextInput>,
    _subs: [Subscription; 2],
}

struct EditBox {
    id: Vec<usize>,
    identity: bookmarks::Identity,
    name: Entity<TextInput>,
    path: Entity<TextInput>,
    _subs: [Subscription; 2],
}

pub(super) struct BookmarkManager {
    ws: WeakEntity<Workspace>,
    focus: FocusHandle,
    search: Entity<TextInput>,
    query: String,
    group: GroupSel,
    /// The user root is not a stored node, so its disclosure lives here.
    root_open: bool,
    selected: usize,
    rename: Option<RenameBox>,
    edit: Option<EditBox>,
    menu: Option<Menu>,
    /// Where the keyboard sits while the row menu is open (the size-zero menu, as in the file list).
    menu_focus: FocusHandle,
    /// Set once that menu has taken the keyboard, so a later frame does not pull it back.
    menu_keys: bool,
    /// The row under the pointer while a bookmark is dragged, and which third of it.
    drop_at: Option<(DropOn, u8)>,
    _search: Subscription,
    _watch: [Subscription; 2],
}

impl Focusable for BookmarkManager {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl BookmarkManager {
    fn new(ws: WeakEntity<Workspace>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let menu_focus = cx.focus_handle();
        let search = cx.new(|cx| TextInput::new(t!("bookmarks.search").into_owned(), cx));
        let search_sub = cx.subscribe_in(
            &search,
            window,
            |this, input, event: &InputEvent, window, cx| match event {
                InputEvent::Changed => {
                    this.query = input.read(cx).text().to_owned();
                    this.selected = 0;
                    cx.notify();
                }
                InputEvent::Cancel => this.clear_search(window, cx),
                InputEvent::Confirm => {
                    let rows = this.rows(cx);
                    if let Some(row) = rows.get(this.selected).cloned() {
                        this.activate(&row, false, window, cx);
                    }
                }
            },
        );
        let settings_store = SettingsStore::global(cx);
        let settings = cx.observe(&settings_store, |_, _, cx| cx.notify());
        let pins = cx.observe_global::<Pins>(|_, cx| cx.notify());
        Self {
            ws,
            focus,
            search,
            query: String::new(),
            group: GroupSel::Root,
            root_open: true,
            selected: 0,
            rename: None,
            edit: None,
            menu: None,
            menu_focus,
            menu_keys: false,
            drop_at: None,
            _search: search_sub,
            _watch: [settings, pins],
        }
    }

    pub(super) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let handle = self.search.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.clear();
        self.search.update(cx, |input, cx| input.set_text("", cx));
        self.selected = 0;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn edit_tree(&self, cx: &mut Context<Self>, edit: impl FnOnce(&mut Vec<Bookmark>)) {
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        ws.update(cx, |this, cx| this.with_bookmarks(cx, edit));
    }

    fn rows(&mut self, cx: &App) -> Vec<Shown> {
        if let GroupSel::Node(id) = &self.group {
            let gone = bookmarks::node_ref(&bookmarks::load(cx), id).is_none_or(|n| !n.is_group());
            if gone {
                self.group = GroupSel::Root;
            }
        }
        let query = self.query.clone();
        match &self.group {
            GroupSel::Quick => quick_rows(cx, &query),
            GroupSel::Pc => self.pc_rows(cx, &query),
            GroupSel::Root => user_rows(&bookmarks::load(cx), &[], &query),
            GroupSel::Node(id) => {
                let tree = bookmarks::load(cx);
                let id = id.clone();
                let Some(node) = bookmarks::node_ref(&tree, &id) else {
                    return Vec::new();
                };
                user_rows(&node.children, &id, &query)
            }
        }
    }

    fn pc_rows(&self, cx: &App, query: &str) -> Vec<Shown> {
        let Some(ws) = self.ws.upgrade() else {
            return Vec::new();
        };
        ws.read(cx)
            .pc_entries_all(cx)
            .into_iter()
            .filter(|link| hits(&link.label, &link.path.to_string_lossy(), query))
            .map(shown_link(Place::Pc))
            .collect()
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.focus.is_focused(window) {
            return;
        }
        if self.menu.is_some() && event.keystroke.key == "escape" {
            self.menu = None;
            cx.notify();
            cx.stop_propagation();
            return;
        }
        let rows = self.rows(cx);
        match event.keystroke.key.as_str() {
            "up" | "left" => self.step(-1, rows.len(), cx),
            "down" | "right" => self.step(1, rows.len(), cx),
            "enter" => {
                if let Some(row) = rows.get(self.selected).cloned() {
                    self.activate(&row, false, window, cx);
                }
            }
            "f2" => {
                if let Some(row) = rows.get(self.selected).cloned() {
                    self.rename_row(&row, window, cx);
                }
            }
            "delete" => {
                if let Some(row) = rows.get(self.selected).cloned() {
                    self.delete_row(&row, cx);
                }
            }
            "escape" => self.clear_search(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn step(&mut self, delta: isize, len: usize, cx: &mut Context<Self>) {
        if len == 0 {
            return;
        }
        let current = isize::try_from(self.selected).unwrap_or(0);
        let last = isize::try_from(len.saturating_sub(1)).unwrap_or(0);
        let next = current.saturating_add(delta).clamp(0, last);
        self.selected = usize::try_from(next).unwrap_or(0);
        self.menu = None;
        cx.notify();
    }

    fn select_group(&mut self, group: GroupSel, cx: &mut Context<Self>) {
        self.group = group;
        self.selected = 0;
        self.menu = None;
        cx.notify();
    }

    fn toggle_open(&mut self, id: &[usize], cx: &mut Context<Self>) {
        let open = bookmarks::node_ref(&bookmarks::load(cx), id).is_some_and(|node| !node.open);
        let id = id.to_vec();
        self.edit_tree(cx, |tree| {
            bookmarks::set_open(tree, &id, open);
        });
        cx.notify();
    }

    fn activate(
        &mut self,
        row: &Shown,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        let actions = row.actions();
        if new_tab {
            if actions.new_tab {
                self.open_path(row, true, window, cx);
            }
            cx.notify();
            return;
        }
        if row.group {
            if let Some(id) = row.id.clone() {
                self.edit_tree(cx, |tree| {
                    bookmarks::set_open(tree, &id, true);
                });
                self.group = GroupSel::Node(id);
                self.selected = 0;
                self.menu = None;
                cx.notify();
            }
            return;
        }
        if actions.open {
            self.open_path(row, false, window, cx);
        }
        cx.notify();
    }

    fn open_path(&self, row: &Shown, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        if row.path_buf.as_os_str().is_empty() {
            return;
        }
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        let path = row.path_buf.clone();
        let file = row.file;
        ws.update(cx, |this, cx| {
            this.open_saved(path, file, new_tab, true, window, cx);
        });
    }

    fn copy_path(&mut self, row: &Shown, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
        if row.path.is_empty() {
            return;
        }
        let text = format!("\"{}\"", row.path);
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        ws.update(cx, |this, _| {
            let shell = Arc::clone(&this.services.shell);
            crate::explorer::spawn_thread("bookmark-manager-copy", move || {
                let _ = shell.set_clipboard_text(&text);
            });
        });
    }

    fn rename_row(&mut self, row: &Shown, window: &mut Window, cx: &mut Context<Self>) {
        if !row.actions().rename {
            return;
        }
        let Some(id) = row.id.clone() else {
            return;
        };
        self.begin_rename(id, window, cx);
    }

    fn begin_rename(&mut self, id: Vec<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.is_some() {
            self.commit_rename(window, cx);
        }
        let (text, identity) = {
            let tree = bookmarks::load(cx);
            let Some(node) = bookmarks::node_ref(&tree, &id) else {
                return;
            };
            (label_of(node), bookmarks::identity_of(node))
        };
        let input = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_text(text, cx);
            input.select_all_text(cx);
            input
        });
        let focus = input.read(cx).focus_handle(cx);
        let subs =
            [
                cx.subscribe_in(&input, window, |this, _, event: &InputEvent, window, cx| {
                    match event {
                        InputEvent::Confirm => this.commit_rename(window, cx),
                        InputEvent::Cancel => this.cancel_rename(window, cx),
                        InputEvent::Changed => {}
                    }
                }),
                cx.on_blur(&focus, window, |this, window, cx| {
                    this.commit_rename(window, cx);
                }),
            ];
        self.rename = Some(RenameBox {
            id,
            identity,
            input,
            _subs: subs,
        });
        self.menu = None;
        window.focus(&focus, cx);
        cx.notify();
    }

    fn commit_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rename) = self.rename.take() else {
            return;
        };
        let typed = rename.input.read(cx).committed_text();
        self.edit_tree(cx, |tree| {
            if let Some(id) = bookmarks::resolve_id(tree, &rename.id, &rename.identity) {
                bookmarks::rename_at(tree, &id, &typed);
            }
        });
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn begin_edit(&mut self, row: &Shown, window: &mut Window, cx: &mut Context<Self>) {
        if !row.actions().edit {
            return;
        }
        let Some(id) = row.id.clone() else {
            return;
        };
        let name_text = row.name.clone();
        let path_text = row.path.clone();
        let name = cx.new(|cx| {
            let mut input = TextInput::new(t!("bookmarks.col_name").into_owned(), cx);
            input.set_text(name_text, cx);
            input
        });
        let path = cx.new(|cx| {
            let mut input = TextInput::new(t!("bookmarks.col_path").into_owned(), cx);
            input.set_text(path_text, cx);
            input
        });
        let focus = name.read(cx).focus_handle(cx);
        let subs = [
            cx.subscribe_in(&name, window, |this, _, event: &InputEvent, window, cx| {
                this.edit_key(event, window, cx);
            }),
            cx.subscribe_in(&path, window, |this, _, event: &InputEvent, window, cx| {
                this.edit_key(event, window, cx);
            }),
        ];
        self.edit = Some(EditBox {
            id,
            identity: bookmarks::Identity::new(
                row.name.clone(),
                row.path.clone(),
                row.group,
                row.file,
            ),
            name,
            path,
            _subs: subs,
        });
        self.menu = None;
        window.focus(&focus, cx);
        cx.notify();
    }

    fn edit_key(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            InputEvent::Confirm => self.commit_edit(window, cx),
            InputEvent::Cancel => self.cancel_edit(window, cx),
            InputEvent::Changed => {}
        }
    }

    fn commit_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(edit) = self.edit.as_ref() else {
            return;
        };
        let id = edit.id.clone();
        let identity = edit.identity.clone();
        let name = edit.name.read(cx).committed_text();
        let path = edit.path.read(cx).committed_text();
        let mut ok = false;
        self.edit_tree(cx, |tree| {
            // Gone or indistinguishable after another window's edit: drop this edit
            // rather than apply it to whichever node took the id. Closing the box is
            // the outcome either way, so it counts as done.
            ok = match bookmarks::resolve_id(tree, &id, &identity) {
                Some(id) => bookmarks::edit_at(tree, &id, &name, &path),
                None => true,
            };
        });
        if ok {
            self.edit = None;
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    fn delete_row(&mut self, row: &Shown, cx: &mut Context<Self>) {
        if !row.actions().delete {
            return;
        }
        self.menu = None;
        self.rename = None;
        match row.place {
            Place::Quick => self.unpin(&row.path_buf, cx),
            Place::Pc => {}
            Place::User => {
                let Some(id) = row.id.clone() else {
                    return;
                };
                let identity = bookmarks::Identity::new(
                    row.name.clone(),
                    row.path.clone(),
                    row.group,
                    row.file,
                );
                self.edit_tree(cx, |tree| {
                    if let Some(id) = bookmarks::resolve_id(tree, &id, &identity) {
                        bookmarks::delete_at(tree, &id);
                    }
                });
                if let GroupSel::Node(current) = &self.group
                    && current.starts_with(&id)
                {
                    self.group = GroupSel::Root;
                }
            }
        }
        cx.notify();
    }

    fn toggle_pc_hidden(&mut self, row: &Shown, cx: &mut Context<Self>) {
        let Some(kind) = row.hideable else {
            return;
        };
        self.menu = None;
        set_pc_folder_hidden(cx, kind, !row.hidden);
        cx.notify();
    }

    fn unpin(&self, path: &Path, cx: &mut Context<Self>) {
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        let path = path.to_path_buf();
        ws.update(cx, |this, cx| {
            let places = this.active_view().read(cx).places.to_vec();
            let shell = Arc::clone(&this.services.shell);
            quick_access::unpin_path(&shell, path, places, cx);
        });
    }

    fn pin_id(&self, id: &[usize], cx: &mut Context<Self>) {
        let tree = bookmarks::load(cx);
        let Some(node) = bookmarks::node_ref(&tree, id) else {
            return;
        };
        if node.is_group() || node.is_file() || node.launches() || node.path.is_empty() {
            return;
        }
        let path = node.path_buf();
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        ws.update(cx, |this, cx| {
            let places = this.active_view().read(cx).places.to_vec();
            let shell = Arc::clone(&this.services.shell);
            quick_access::pin_paths(&shell, vec![path], places, cx);
        });
    }

    pub(super) fn start_new_group(
        &mut self,
        parent: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.group = group_sel(&valid_group(&parent, cx).unwrap_or_default());
        self.selected = 0;
        self.menu = None;
        self.root_open = true;
        self.new_group(window, cx);
        self.select_row_of_rename(cx);
    }

    /// The bar's Rename: the node's parent selected in the tree, the node chosen in the list,
    /// and its name ready to type.
    pub(super) fn start_rename(
        &mut self,
        id: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tree = bookmarks::load(cx);
        if bookmarks::node_ref(&tree, &id).is_none() {
            return;
        }
        let parent = id[..id.len().saturating_sub(1)].to_vec();
        self.group = group_sel(&parent);
        self.menu = None;
        self.root_open = true;
        self.edit_tree(cx, |tree| reveal_groups(tree, &parent));
        self.selected = self
            .rows(cx)
            .iter()
            .position(|row| row.id.as_deref() == Some(id.as_slice()))
            .unwrap_or(0);
        self.begin_rename(id, window, cx);
    }

    fn select_row_of_rename(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.rename.as_ref().map(|rename| rename.id.clone()) else {
            return;
        };
        self.selected = self
            .rows(cx)
            .iter()
            .position(|row| row.id.as_deref() == Some(id.as_slice()))
            .unwrap_or(0);
        cx.notify();
    }

    fn new_group(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !group_can_change(self.group.place()) {
            return;
        }
        let parent = match &self.group {
            GroupSel::Node(id) => id.clone(),
            _ => Vec::new(),
        };
        let name = t!("bookmarks.group_name").into_owned();
        let mut created = None;
        self.edit_tree(cx, |tree| {
            reveal_groups(tree, &parent);
            created = bookmarks::insert_group(tree, &parent, usize::MAX, &name);
        });
        if let Some(id) = created {
            self.begin_rename(id, window, cx);
        }
    }

    fn add_current(&mut self, cx: &mut Context<Self>) {
        if self.group.place() == Place::Pc {
            return;
        }
        let Some(ws) = self.ws.upgrade() else {
            return;
        };
        let path = ws
            .read(cx)
            .active_view()
            .read(cx)
            .current_path()
            .map(Path::to_path_buf);
        let Some(path) = path else {
            return;
        };
        if path.as_os_str().is_empty() {
            return;
        }
        match &self.group {
            GroupSel::Quick => {
                ws.update(cx, |this, cx| {
                    let places = this.active_view().read(cx).places.to_vec();
                    let shell = Arc::clone(&this.services.shell);
                    quick_access::pin_paths(&shell, vec![path], places, cx);
                });
            }
            GroupSel::Pc => {}
            GroupSel::Root => {
                self.edit_tree(cx, |tree| {
                    bookmarks::add_named(tree, &path.to_string_lossy(), "", false);
                });
            }
            GroupSel::Node(id) => {
                let id = id.clone();
                self.edit_tree(cx, |tree| {
                    bookmarks::add_links(tree, &id, usize::MAX, &[path]);
                });
            }
        }
        cx.notify();
    }

    fn delete_selected(&mut self, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        if let Some(row) = rows.get(self.selected).cloned() {
            self.delete_row(&row, cx);
        }
    }

    fn move_row(&mut self, row: &Shown, parent: &[usize], cx: &mut Context<Self>) {
        let Some(id) = row.id.clone() else {
            return;
        };
        let mut moved = None;
        self.edit_tree(cx, |tree| {
            reveal_groups(tree, parent);
            moved = bookmarks::move_into(tree, &id, parent);
        });
        if let Some(id) = moved {
            self.after_move(id, cx);
        }
    }

    fn drop_user(
        &mut self,
        from: &[usize],
        onto: DropOn,
        pointer_zone: u8,
        cx: &mut Context<Self>,
    ) {
        match onto {
            DropOn::Quick => self.pin_id(from, cx),
            DropOn::Root => self.move_dropped(from, &[], cx),
            DropOn::Tree(target) => {
                let from_group =
                    bookmarks::node_ref(&bookmarks::load(cx), from).is_some_and(Bookmark::is_group);
                let zone = if from_group { pointer_zone } else { 1 };
                if zone == 1 {
                    self.move_dropped(from, &target, cx);
                } else {
                    self.reorder(from, &target, zone, cx);
                }
            }
            DropOn::List(target) => {
                let zone = if pointer_zone == 0 { 0 } else { 2 };
                self.reorder(from, &target, zone, cx);
            }
        }
    }

    fn move_dropped(&mut self, from: &[usize], parent: &[usize], cx: &mut Context<Self>) {
        let mut moved = None;
        let from = from.to_vec();
        let parent = parent.to_vec();
        self.edit_tree(cx, |tree| {
            reveal_groups(tree, &parent);
            moved = bookmarks::move_into(tree, &from, &parent);
        });
        if let Some(id) = moved {
            self.after_move(id, cx);
        }
    }

    fn reorder(&mut self, from: &[usize], onto: &[usize], zone: u8, cx: &mut Context<Self>) {
        let mut moved = None;
        let from = from.to_vec();
        let onto = onto.to_vec();
        self.edit_tree(cx, |tree| {
            moved = bookmarks::apply_drop(tree, &from, &onto, zone);
        });
        if let Some(id) = moved {
            self.after_move(id, cx);
        }
    }

    fn after_move(&mut self, id: Vec<usize>, cx: &mut Context<Self>) {
        let parent = id[..id.len().saturating_sub(1)].to_vec();
        self.group = if parent.is_empty() {
            GroupSel::Root
        } else {
            GroupSel::Node(parent)
        };
        let rows = self.rows(cx);
        self.selected = rows
            .iter()
            .position(|row| row.id.as_deref() == Some(id.as_slice()))
            .unwrap_or(0);
        self.menu = None;
        self.drop_at = None;
        cx.notify();
    }

    fn take_zone(&mut self, onto: &DropOn, default_zone: u8) -> u8 {
        match self.drop_at.take() {
            Some((target, zone)) if &target == onto => zone,
            _ => default_zone,
        }
    }

    fn open_menu(&mut self, row: Shown, at: Point<gpui::Pixels>, cx: &mut Context<Self>) {
        if let Some(index) = self.rows(cx).iter().position(|item| same_row(item, &row)) {
            self.selected = index;
        }
        self.menu = Some(Menu {
            at,
            row,
            moving: false,
        });
        cx.notify();
    }

    /// The menu key and Shift+F10: the selected row's menu, with the keyboard inside it.
    fn menu_from_keys(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.rows(cx).get(self.selected).cloned() else {
            return;
        };
        self.menu_keys = false;
        self.open_menu(row, point(px(200.), px(160.)), cx);
    }

    /// Puts the keyboard in the row menu when it opens, and back on the page when it closes.
    fn sync_menu_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.is_some() {
            if !self.menu_keys {
                self.menu_keys = true;
                window.focus(&self.menu_focus, cx);
            }
        } else if std::mem::take(&mut self.menu_keys) && self.menu_focus.is_focused(window) {
            window.focus(&self.focus, cx);
        }
    }
}

impl Render for BookmarkManager {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        self.sync_menu_keys(window, cx);
        let rows = self.rows(cx);
        if !rows.is_empty() {
            self.selected = self.selected.min(rows.len() - 1);
        }
        let place = self.group.place();
        let selected = self.selected;
        let can_group = group_can_change(place);
        let can_add = place != Place::Pc;
        let can_delete = rows.get(selected).is_some_and(|row| row.actions().delete);
        let menu = self.menu.clone();
        let search = self.search.clone();
        let tree = self.tree(cx);
        let icons = Self::own_file_icons(&rows, window.scale_factor(), cx);
        let list = self.list(&rows, &icons, cx);
        let edit = self.edit_bar(cx);
        let viewport = window.viewport_size();
        let flyout = menu.map(|menu| Self::menu_layer(&menu, viewport, cx));
        let menu_keys = self.menu_keys_layer(cx);
        div()
            .id("bookmark-manager")
            .debug_selector(|| "bookmark-manager".to_owned())
            .key_context("BookmarkManager")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &BookmarkRowMenu, _, cx| {
                this.menu_from_keys(cx);
            }))
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_move(cx.listener(|this, _: &MouseMoveEvent, _, cx| {
                if !cx.has_active_drag() && this.drop_at.is_some() {
                    this.drop_at = None;
                    cx.notify();
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(theme::paper())
            .a11y(gpui::Role::Group, t!("bookmarks.manage").into_owned())
            .children(menu_keys)
            .child(search_row(search))
            .child(
                div().flex().flex_1().min_h_0().child(tree).child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .child(toolbar(can_group, can_add, can_delete, cx))
                        .children(edit)
                        .child(list),
                ),
            )
            .children(flyout)
    }
}

fn search_row(search: Entity<TextInput>) -> AnyElement {
    div()
        .id("bm-search")
        .debug_selector(|| "bm-search".to_owned())
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_8())
        .py(theme::s_8())
        .border_b_1()
        .border_color(theme::line())
        .child(
            svg()
                .path(Icon::Search.path())
                .size(theme::icon())
                .text_color(theme::text_subtle()),
        )
        .child(div().flex_1().min_w_0().child(search))
        .into_any_element()
}

fn toolbar(
    can_group: bool,
    can_add: bool,
    can_delete: bool,
    cx: &mut Context<BookmarkManager>,
) -> AnyElement {
    let fresh = cx.entity().downgrade();
    let add = cx.entity().downgrade();
    let remove = cx.entity().downgrade();
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_8())
        .py(theme::s_8())
        .border_b_1()
        .border_color(theme::line())
        .child(
            Button::new("bm-new-group", t!("bookmarks.new_group").into_owned())
                .icon(Icon::FolderPlus)
                .disabled(!can_group)
                .on_click(move |_, window, cx| {
                    let _ = fresh.update(cx, |this, cx| this.new_group(window, cx));
                }),
        )
        .child(
            Button::new("bm-add-current", t!("bookmarks.add_current").into_owned())
                .icon(Icon::FolderPlus)
                .disabled(!can_add)
                .on_click(move |_, _, cx| {
                    let _ = add.update(cx, BookmarkManager::add_current);
                }),
        )
        .child(
            Button::new("bm-delete", t!("menu.delete").into_owned())
                .icon(Icon::Trash)
                .disabled(!can_delete)
                .on_click(move |_, _, cx| {
                    let _ = remove.update(cx, BookmarkManager::delete_selected);
                }),
        )
        .into_any_element()
}

impl BookmarkManager {
    fn edit_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let edit = self.edit.as_ref()?;
        let save = cx.entity().downgrade();
        Some(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .px(theme::s_8())
                .py(theme::s_8())
                .border_b_1()
                .border_color(theme::line())
                .child(edit.name.clone())
                .child(edit.path.clone())
                .child(
                    Button::new("bm-save", t!("bookmarks.save").into_owned())
                        .icon(Icon::Check)
                        .on_click(move |_, window, cx| {
                            let _ = save.update(cx, |this, cx| this.commit_edit(window, cx));
                        }),
                )
                .into_any_element(),
        )
    }

    fn tree(&self, cx: &mut Context<Self>) -> AnyElement {
        let tree = bookmarks::load(cx);
        let mut rows = vec![
            self.fixed_row(
                "bm-quick",
                t!("bookmarks.quick_access").into_owned(),
                Icon::Pin,
                GroupSel::Quick,
                DropOn::Quick,
                false,
                cx,
            ),
            self.fixed_row(
                "bm-pc",
                t!("sidebar.this_pc").into_owned(),
                Icon::Drive,
                GroupSel::Pc,
                DropOn::Root,
                true,
                cx,
            ),
        ];
        rows.push(self.root_row(&tree, cx));
        if self.root_open {
            rows.extend(self.group_rows(&tree, &[], 1, cx));
        }
        div()
            .id("bm-tree")
            .debug_selector(|| "bm-tree".to_owned())
            .flex_none()
            .w(theme::s_16() * 14.)
            .h_full()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(theme::line())
            .py(theme::s_8())
            .a11y(gpui::Role::Tree, t!("bookmarks.tree").into_owned())
            .children(rows)
            .into_any_element()
    }

    fn fixed_row(
        &self,
        id: &'static str,
        label: String,
        icon: Icon,
        group: GroupSel,
        drop: DropOn,
        read_only: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.group == group;
        let pick = group;
        let mut row = tree_label(id, label, Mark::Icon(icon), 0, selected, cx);
        row = row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            this.select_group(pick.clone(), cx);
        }));
        if matches!(drop, DropOn::Quick) {
            // A folder dragged from a file list pins to Quick access here too.
            row = row.drop_target(super::bookmarks_bar::bookmark_drop(
                super::bookmarks_bar::DropAt::Quick,
                "bm-quick-drop",
                self.ws.clone(),
            ));
        }
        if !read_only {
            let onto = drop;
            row = row.on_drop(cx.listener(move |this, drag: &DragId, _, cx| {
                let onto = onto.clone();
                let zone = this.take_zone(&onto, 1);
                this.drop_user(&drag.id, onto, zone, cx);
            }));
        }
        row.into_any_element()
    }

    fn root_row(&self, tree: &[Bookmark], cx: &mut Context<Self>) -> AnyElement {
        let selected = self.group == GroupSel::Root;
        let can_fold = tree.iter().any(Bookmark::is_group);
        let open = self.root_open;
        let toggle = cx.entity().downgrade();
        let label = t!("bookmarks.manager_root").into_owned();
        div()
            .id("bm-root")
            .debug_selector(|| "bm-root".to_owned())
            .flex()
            .items_center()
            .gap(theme::s_4())
            .pr(theme::s_8())
            .pl(theme::s_8())
            .h(theme::h_row())
            .rounded(theme::r_8())
            .mx(theme::s_4())
            .when(selected, |row| row.bg(theme::wash_strong()))
            .hover(|style| style.bg(theme::wash()))
            .cursor_pointer()
            .a11y(gpui::Role::TreeItem, SharedString::from(label.clone()))
            .aria_selected(selected)
            .child(disclosure(
                "bm-fold-root",
                open,
                can_fold,
                move |_, _, cx| {
                    cx.stop_propagation();
                    let _ = toggle.update(cx, |this, cx| {
                        this.root_open = !this.root_open;
                        cx.notify();
                    });
                },
            ))
            .child(group_mark())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(theme::fs_14())
                    .child(label),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                this.select_group(GroupSel::Root, cx);
            }))
            .on_drop(cx.listener(|this, drag: &DragId, _, cx| {
                this.drop_user(&drag.id, DropOn::Root, 1, cx);
            }))
            .into_any_element()
    }

    fn group_rows(
        &self,
        nodes: &[Bookmark],
        prefix: &[usize],
        depth: usize,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut rows = Vec::new();
        for (index, node) in nodes.iter().enumerate() {
            if !node.is_group() {
                continue;
            }
            let mut id = prefix.to_vec();
            id.push(index);
            let key = id_key(&id);
            let selector = format!("bm-group-{key}");
            let selected = self.group == GroupSel::Node(id.clone());
            let can_fold = node.children.iter().any(Bookmark::is_group);
            let open = node.open;
            let label = label_of(node);
            let pick = GroupSel::Node(id.clone());
            let hot = self
                .drop_at
                .as_ref()
                .is_some_and(|(target, _)| target == &DropOn::Tree(id.clone()));
            let drag = id.clone();
            let drop_id = id.clone();
            let move_id = id.clone();
            let fold_id = id.clone();
            let spoken = label.clone();
            let built = div()
                .id(SharedString::from(selector.as_str()))
                .debug_selector(move || selector)
                .flex()
                .items_center()
                .gap(theme::s_4())
                .pr(theme::s_8())
                .pl(theme::s_16() * depth_scale(depth) + theme::s_8())
                .h(theme::h_row())
                .rounded(theme::r_8())
                .mx(theme::s_4())
                .when(selected || hot, |row| row.bg(theme::wash_strong()))
                .hover(|style| style.bg(theme::wash()))
                .cursor_pointer()
                .a11y(gpui::Role::TreeItem, SharedString::from(spoken))
                .aria_selected(selected)
                .child({
                    let view = cx.entity().downgrade();
                    let mark = format!("bm-fold-{key}");
                    disclosure(&mark, open, can_fold, move |_, _, cx| {
                        cx.stop_propagation();
                        let _ = view.update(cx, |this, cx| this.toggle_open(&fold_id, cx));
                    })
                })
                .child(group_mark())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(theme::fs_14())
                        .child(label),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    this.select_group(pick.clone(), cx);
                }))
                .on_drag(DragId { id: drag }, |_, _, _, cx| cx.new(|_| DragChip))
                .on_drag_move(
                    cx.listener(move |this, event: &DragMoveEvent<DragId>, _, cx| {
                        // Drag-move fires on every row, not just the one under the pointer:
                        // only the row actually under it may claim the drop.
                        if !event.bounds.contains(&event.event.position) {
                            return;
                        }
                        let y = zone_px((event.event.position.y - event.bounds.origin.y).as_f32());
                        let h = zone_px(event.bounds.size.height.as_f32());
                        this.drop_at = Some((
                            DropOn::Tree(move_id.clone()),
                            bookmarks::drop_zone(true, y, h),
                        ));
                        cx.notify();
                    }),
                )
                .on_drop(cx.listener(move |this, drag: &DragId, _, cx| {
                    let onto = DropOn::Tree(drop_id.clone());
                    let zone = this.take_zone(&onto, 1);
                    this.drop_user(&drag.id, onto, zone, cx);
                }));
            rows.push(built.into_any_element());
            if open {
                rows.extend(self.group_rows(&node.children, &id, depth + 1, cx));
            }
        }
        rows
    }

    fn own_file_icons(
        rows: &[Shown],
        scale: f32,
        cx: &mut Context<Self>,
    ) -> std::collections::HashMap<String, Arc<gpui::RenderImage>> {
        let paths: Vec<PathBuf> = rows
            .iter()
            .filter(|row| row.file && bookmark_icons::wants_own_icon(&row.path_buf))
            .map(|row| row.path_buf.clone())
            .collect();
        let Some(media) = crate::media::MediaStore::existing(cx) else {
            return std::collections::HashMap::new();
        };
        let px = crate::media::icon_source_px(f32::from(theme::icon()), scale);
        bookmark_icons::load_own_icons(&media, cx.entity_id(), &paths, px, cx)
    }

    fn list(
        &self,
        rows: &[Shown],
        icons: &std::collections::HashMap<String, Arc<gpui::RenderImage>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut body = Vec::new();
        if rows.is_empty() {
            body.push(
                div()
                    .id("bm-empty")
                    .debug_selector(|| "bm-empty".to_owned())
                    .px(theme::s_8())
                    .py(theme::s_8())
                    .text_size(theme::fs_14())
                    .text_color(theme::text_muted())
                    .a11y(gpui::Role::Label, t!("bookmarks.empty").into_owned())
                    .child(t!("bookmarks.empty").into_owned())
                    .into_any_element(),
            );
        }
        for (index, row) in rows.iter().enumerate() {
            body.push(self.list_row(index, row, icons, cx));
        }
        div()
            .id("bm-list")
            .debug_selector(|| "bm-list".to_owned())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .a11y(gpui::Role::ListBox, t!("bookmarks.list").into_owned())
            .child(list_header())
            .child(
                div()
                    .id("bm-list-scroll")
                    .debug_selector(|| "bm-list-scroll".to_owned())
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .py(theme::s_4())
                    .children(body),
            )
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one row: name, path, drop and menu state"
    )]
    fn list_row(
        &self,
        index: usize,
        row: &Shown,
        icons: &std::collections::HashMap<String, Arc<gpui::RenderImage>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selector = format!("bm-row-{index}");
        let selected = index == self.selected;
        let hot = row.id.as_ref().is_some_and(|id| {
            self.drop_at
                .as_ref()
                .is_some_and(|(target, _)| target == &DropOn::List(id.clone()))
        });
        let mut spoken = if row.path.is_empty() {
            format!("{}, {}", row.name, row.kind)
        } else {
            format!("{}, {}, {}", row.name, row.path, row.kind)
        };
        if row.hidden {
            spoken = format!("{spoken}, {}", t!("bookmarks.hidden"));
        }
        let pick = row.clone();
        let open = row.clone();
        let menu_row = row.clone();
        let right_row = row.clone();
        // A folder or file says where it points, below the pointer.
        let tip = (!row.group && !row.path.is_empty() && !row.path.starts_with("::{"))
            .then(|| SharedString::from(row.path.clone()));
        let renaming = self
            .rename
            .as_ref()
            .is_some_and(|rename| row.id.as_ref() == Some(&rename.id));
        let name = if let Some(rename) = self.rename.as_ref().filter(|_| renaming) {
            div()
                .flex_1()
                .min_w_0()
                .child(rename.input.clone())
                .into_any_element()
        } else {
            name_cell(&row.name)
        };
        let mut built = div()
            .id(SharedString::from(selector.as_str()))
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap(theme::s_8())
            .px(theme::s_8())
            .h(theme::h_row())
            .mx(theme::s_4())
            .rounded(theme::r_8())
            .when(selected || hot, |row| row.bg(theme::wash_strong()))
            .when(row.hidden, |row| row.opacity(0.45))
            .hover(|style| style.bg(theme::wash()))
            .cursor_pointer()
            .a11y(gpui::Role::ListBoxOption, SharedString::from(spoken))
            .aria_selected(selected)
            .when_some(tip, |row, tip| row.tooltip(super::tooltip(tip)))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    // The same menu the row's … button opens.
                    cx.stop_propagation();
                    this.open_menu(right_row.clone(), event.position, cx);
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if let Some(index) = this.rows(cx).iter().position(|item| same_row(item, &pick)) {
                    this.selected = index;
                }
                if event.click_count() > 1 {
                    this.activate(&open, false, window, cx);
                } else {
                    this.menu = None;
                    cx.notify();
                }
            }))
            .child(row_mark(row, icons))
            .child(name)
            .child(path_cell(&row.path))
            .child(kind_cell(&row.kind))
            .child(more_button(index, &menu_row, cx));
        if let Some(id) = row.id.clone() {
            let drag = id.clone();
            let move_id = id.clone();
            let drop_id = id;
            built = built
                .on_drag(DragId { id: drag }, |_, _, _, cx| cx.new(|_| DragChip))
                .on_drag_move(
                    cx.listener(move |this, event: &DragMoveEvent<DragId>, _, cx| {
                        // Drag-move fires on every row, not just the one under the pointer:
                        // only the row actually under it may claim the drop.
                        if !event.bounds.contains(&event.event.position) {
                            return;
                        }
                        let y = zone_px((event.event.position.y - event.bounds.origin.y).as_f32());
                        let h = zone_px(event.bounds.size.height.as_f32());
                        this.drop_at = Some((
                            DropOn::List(move_id.clone()),
                            bookmarks::drop_zone(false, y, h),
                        ));
                        cx.notify();
                    }),
                )
                .on_drop(cx.listener(move |this, drag: &DragId, _, cx| {
                    let onto = DropOn::List(drop_id.clone());
                    let zone = this.take_zone(&onto, 2);
                    this.drop_user(&drag.id, onto, zone, cx);
                }));
        }
        built.into_any_element()
    }
}

fn more_button(index: usize, row: &Shown, cx: &mut Context<BookmarkManager>) -> AnyElement {
    let selector = format!("bm-more-{index}");
    let row = row.clone();
    let view = cx.entity().downgrade();
    IconButton::new(
        SharedString::from(selector),
        Icon::More,
        t!("bookmarks.row_menu").into_owned(),
    )
    .size(IconButtonSize::Compact)
    .quiet()
    .on_click(move |event: &ClickEvent, _, cx| {
        cx.stop_propagation();
        let row = row.clone();
        let _ = view.update(cx, |this, cx| this.open_menu(row, event.position(), cx));
    })
    .into_any_element()
}

/// The same commands the anchored panel shows, as names a screen reader reads.
fn menu_key_items(menu: &Menu, cx: &App) -> Vec<(String, bool)> {
    if menu.moving {
        let Some(id) = menu.row.id.as_ref() else {
            return vec![(t!("bookmarks.empty").into_owned(), false)];
        };
        let targets = move_targets(id, cx);
        if targets.is_empty() {
            return vec![(t!("bookmarks.empty").into_owned(), false)];
        }
        return targets
            .into_iter()
            .map(|(_, label)| (label, true))
            .collect();
    }
    let actions = menu.row.actions();
    let can_move = menu
        .row
        .id
        .as_ref()
        .is_some_and(|id| !move_targets(id, cx).is_empty())
        && actions.move_to;
    let delete = if menu.row.place == Place::Quick {
        t!("bookmarks.unpin").into_owned()
    } else {
        t!("menu.delete").into_owned()
    };
    let mut items = vec![
        (t!("menu.open").into_owned(), actions.open),
        (t!("sidebar.open_in_new_tab").into_owned(), actions.new_tab),
        (t!("menu.copy_path").into_owned(), actions.copy),
        (t!("bookmarks.edit_place").into_owned(), actions.edit),
        (t!("menu.rename").into_owned(), actions.rename),
        (t!("bookmarks.move_pick").into_owned(), can_move),
    ];
    if menu.row.hideable.is_some() {
        let label = if menu.row.hidden {
            t!("bookmarks.show_again").into_owned()
        } else {
            t!("sidebar.hide_section").into_owned()
        };
        items.push((label, true));
    }
    items.push((delete, actions.delete));
    items
}

impl BookmarkManager {
    /// The row menu as the screen reader and the keyboard see it: in this window, not the
    /// anchored panel, so focus lands inside a menu the moment the menu key opens it.
    fn menu_keys_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.as_ref()?;
        let active = crate::a11y::active();
        let told: Vec<AnyElement> = if active {
            menu_key_items(menu, cx)
                .into_iter()
                .enumerate()
                .map(|(index, (label, enabled))| {
                    div()
                        .id(("bm-menu-key", index))
                        .a11y_menu_item(label, enabled, false, index == 0)
                        .into_any_element()
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(
            div()
                .id("bm-menu-keys")
                .a11y(gpui::Role::Menu, t!("bookmarks.row_menu").into_owned())
                .children(told)
                .absolute()
                .size_0()
                .key_context("ContextMenu")
                .track_focus(&self.menu_focus)
                .on_action(
                    cx.listener(|this, _: &crate::explorer::MenuDismiss, _, cx| {
                        this.menu = None;
                        cx.notify();
                    }),
                )
                .into_any_element(),
        )
    }

    fn menu_layer(
        menu: &Menu,
        viewport: gpui::Size<gpui::Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = if menu.moving {
            Self::move_rows(menu, cx)
        } else {
            Self::command_rows(menu, cx)
        };
        let panel = div()
            .id("bm-menu")
            .debug_selector(|| "bm-menu".to_owned())
            .min_w(theme::s_16() * 10.)
            .max_w(theme::s_16() * 16.)
            .max_h(theme::s_16() * 20.)
            .overflow_y_scroll()
            .py(theme::s_4())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .shadow(theme::elev_menu())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .children(rows);
        div()
            .child(
                deferred(
                    anchored().position(point(px(0.), px(0.))).child(
                        div()
                            .id("bm-scrim")
                            .debug_selector(|| "bm-scrim".to_owned())
                            // The anchored layer has no size of its own, so the scrim
                            // takes the viewport's, as the other menus' scrims do:
                            // a click on empty space then lands on it and closes.
                            .w(viewport.width)
                            .h(viewport.height)
                            .occlude()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.menu = None;
                                    cx.notify();
                                }),
                            )
                            .on_mouse_down(
                                MouseButton::Right,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    cx.stop_propagation();
                                    this.menu = None;
                                    cx.notify();
                                }),
                            ),
                    ),
                )
                .with_priority(1),
            )
            .child(
                deferred(
                    anchored()
                        .position(menu.at)
                        .snap_to_window_with_margin(theme::s_8())
                        .child(panel),
                )
                .with_priority(2),
            )
            .into_any_element()
    }

    fn command_rows(menu: &Menu, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let actions = menu.row.actions();
        let row = menu.row.clone();
        let mut rows = vec![
            command(
                "bm-open",
                t!("menu.open").into_owned(),
                Icon::Open,
                actions.open,
                {
                    let row = row.clone();
                    move |this, window, cx| this.activate(&row, false, window, cx)
                },
            ),
            command(
                "bm-open-tab",
                t!("sidebar.open_in_new_tab").into_owned(),
                Icon::TabNew,
                actions.new_tab,
                {
                    let row = row.clone();
                    move |this, window, cx| this.activate(&row, true, window, cx)
                },
            ),
            command(
                "bm-copy",
                t!("menu.copy_path").into_owned(),
                Icon::CopyPath,
                actions.copy,
                {
                    let row = row.clone();
                    move |this, _, cx| this.copy_path(&row, cx)
                },
            ),
            command(
                "bm-edit",
                t!("bookmarks.edit_place").into_owned(),
                Icon::Rename,
                actions.edit,
                {
                    let row = row.clone();
                    move |this, window, cx| this.begin_edit(&row, window, cx)
                },
            ),
            command(
                "bm-rename",
                t!("menu.rename").into_owned(),
                Icon::Rename,
                actions.rename,
                {
                    let row = row.clone();
                    move |this, window, cx| this.rename_row(&row, window, cx)
                },
            ),
        ];
        let can_move = row
            .id
            .as_ref()
            .is_some_and(|id| !move_targets(id, cx).is_empty())
            && actions.move_to;
        rows.push(command(
            "bm-move",
            t!("bookmarks.move_pick").into_owned(),
            Icon::Folder,
            can_move,
            |this, _, cx| {
                if let Some(menu) = this.menu.as_mut() {
                    menu.moving = true;
                }
                cx.notify();
            },
        ));
        if row.hideable.is_some() {
            let (id, label) = if row.hidden {
                ("bm-show-again", t!("bookmarks.show_again").into_owned())
            } else {
                ("bm-hide", t!("sidebar.hide_section").into_owned())
            };
            let toggle_row = row.clone();
            rows.push(command(
                id,
                label,
                Icon::EyeOff,
                true,
                move |this, _, cx| this.toggle_pc_hidden(&toggle_row, cx),
            ));
        }
        let delete_label = if row.place == Place::Quick {
            t!("bookmarks.unpin").into_owned()
        } else {
            t!("menu.delete").into_owned()
        };
        rows.push(command(
            "bm-delete",
            delete_label,
            Icon::Trash,
            actions.delete,
            move |this, _, cx| this.delete_row(&row, cx),
        ));
        rows.into_iter().map(|build| build(cx)).collect()
    }

    fn move_rows(menu: &Menu, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(id) = menu.row.id.clone() else {
            return vec![empty_target()];
        };
        let targets = move_targets(&id, cx);
        if targets.is_empty() {
            return vec![empty_target()];
        }
        targets
            .into_iter()
            .enumerate()
            .map(|(index, (parent, label))| {
                let row = menu.row.clone();
                let id = format!("bm-target-{index}");
                let view = cx.entity().downgrade();
                MenuRow::new(SharedString::from(id), SharedString::from(label))
                    .icon(Icon::Folder)
                    .on_click(move |_, _, cx| {
                        let row = row.clone();
                        let parent = parent.clone();
                        let _ = view.update(cx, |this, cx| {
                            this.menu = None;
                            this.move_row(&row, &parent, cx);
                        });
                    })
                    .into_any_element()
            })
            .collect()
    }
}

type CommandBuild = Box<dyn FnOnce(&mut Context<BookmarkManager>) -> AnyElement>;

fn command(
    id: &'static str,
    label: String,
    icon: Icon,
    enabled: bool,
    go: impl Fn(&mut BookmarkManager, &mut Window, &mut Context<BookmarkManager>) + 'static,
) -> CommandBuild {
    Box::new(move |cx| {
        let view = cx.entity().downgrade();
        let mut row = MenuRow::new(id, SharedString::from(label.clone()))
            .icon(icon)
            .disabled(!enabled);
        if enabled {
            row = row.on_click(move |_, window, cx| {
                let _ = view.update(cx, |this, cx| go(this, window, cx));
            });
        }
        row.into_any_element()
    })
}

fn empty_target() -> AnyElement {
    MenuRow::new("bm-target-empty", t!("bookmarks.empty").into_owned())
        .disabled(true)
        .into_any_element()
}

fn list_header() -> AnyElement {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_8())
        .h(theme::h_row())
        .text_size(theme::fs_14())
        .text_color(theme::text_subtle())
        .border_b_1()
        .border_color(theme::line())
        .child(div().flex_none().w(theme::icon()))
        .child(header_cell(
            "bm-col-name",
            t!("bookmarks.col_name").into_owned(),
            true,
        ))
        .child(header_cell(
            "bm-col-path",
            t!("bookmarks.col_path").into_owned(),
            true,
        ))
        .child(header_cell(
            "bm-col-kind",
            t!("bookmarks.col_kind").into_owned(),
            false,
        ))
        .child(div().flex_none().w(theme::h_ctl_xs()))
        .into_any_element()
}

fn header_cell(id: &'static str, label: String, grow: bool) -> AnyElement {
    let spoken = label.clone();
    let mut cell = div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .overflow_hidden()
        .whitespace_nowrap()
        .a11y(gpui::Role::Label, SharedString::from(spoken))
        .child(label);
    cell = if grow {
        cell.flex_1().min_w_0()
    } else {
        cell.flex_none().w(theme::s_16() * 6.)
    };
    cell.into_any_element()
}

fn name_cell(name: &str) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::fs_14())
        .text_color(theme::text())
        .child(name.to_owned())
        .into_any_element()
}

fn path_cell(path: &str) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::fs_14())
        .text_color(theme::text_muted())
        .child(path.to_owned())
        .into_any_element()
}

fn kind_cell(kind: &str) -> AnyElement {
    div()
        .flex_none()
        .w(theme::s_16() * 6.)
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(theme::fs_14())
        .text_color(theme::text_muted())
        .child(kind.to_owned())
        .into_any_element()
}

fn tree_label(
    id: &str,
    label: String,
    mark: Mark,
    depth: usize,
    selected: bool,
    _: &mut Context<BookmarkManager>,
) -> Stateful<gpui::Div> {
    let selector = id.to_owned();
    div()
        .id(SharedString::from(selector.as_str()))
        .debug_selector(move || selector)
        .flex()
        .items_center()
        .gap(theme::s_4())
        .pr(theme::s_8())
        .pl(theme::s_16() * depth_scale(depth) + theme::s_8())
        .h(theme::h_row())
        .rounded(theme::r_8())
        .mx(theme::s_4())
        .when(selected, |row| row.bg(theme::wash_strong()))
        .hover(|style| style.bg(theme::wash()))
        .cursor_pointer()
        .a11y(gpui::Role::TreeItem, SharedString::from(label.clone()))
        .aria_selected(selected)
        .child(mark_element(mark))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_size(theme::fs_14())
                .child(label),
        )
}

/// A group's mark in the manager's tree: the stacked cards.
fn group_mark() -> AnyElement {
    mark_element(Mark::Icon(Icon::Stack))
}

/// A mark as an element: a line icon in the muted ink of a fixed row, or the file list's own
/// art.
fn mark_element(mark: Mark) -> AnyElement {
    match mark {
        Mark::Icon(icon) => svg()
            .path(icon.path())
            .size(theme::icon())
            .flex_none()
            .text_color(theme::text_subtle())
            .into_any_element(),
        Mark::Element(element) => element,
    }
}

/// The mark of a list row: the same favorite icons as the bar; fixed rows keep their line
/// icon.
fn row_mark(
    row: &Shown,
    icons: &std::collections::HashMap<String, Arc<gpui::RenderImage>>,
) -> AnyElement {
    if row.place != Place::User {
        return mark_element(Mark::Icon(row.icon));
    }
    let node = Bookmark {
        name: String::new(),
        path: row.path.clone(),
        file: row.file,
        kind: None,
        open: false,
        children: Vec::new(),
        extra: serde_json::Map::new(),
    };
    let image = icons.get(&arke_core::path::key(&row.path_buf));
    mark_element(bookmark_icons::node_mark_with(&node, image))
}

fn depth_scale(depth: usize) -> f32 {
    f32::from(u8::try_from(depth).unwrap_or(u8::MAX))
}

fn zone_px(value: f32) -> i32 {
    // A million pixels is past any row, and it is exact in both f32 and i32.
    const LIMIT: f32 = 1_000_000.;
    if !value.is_finite() {
        return 0;
    }
    let rounded = value.clamp(-LIMIT, LIMIT).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounded is finite and inside a range i32 holds exactly"
    )]
    {
        rounded as i32
    }
}

/// A fixed slot for the open/close mark, whether or not this group has groups inside it.
/// The mark no longer pushes the icon and the name, so nested groups share one column.
fn disclosure(
    id: &str,
    open: bool,
    foldable: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let slot = div()
        .flex_none()
        .size(theme::icon())
        .flex()
        .items_center()
        .justify_center();
    if !foldable {
        return slot.into_any_element();
    }
    let selector = id.to_owned();
    slot.id(SharedString::from(id))
        .debug_selector(move || selector)
        .child(chevron(open))
        .on_click(on_click)
        .into_any_element()
}

fn chevron(open: bool) -> AnyElement {
    svg()
        .path(Icon::ChevronRight.path())
        .size(theme::icon())
        .text_color(theme::text_subtle())
        .when(open, |icon| {
            icon.with_transformation(gpui::Transformation::rotate(gpui::radians(
                std::f32::consts::FRAC_PI_2,
            )))
        })
        .into_any_element()
}

fn user_rows(nodes: &[Bookmark], prefix: &[usize], query: &str) -> Vec<Shown> {
    let mut out = Vec::new();
    walk_user(nodes, prefix, query, !query.trim().is_empty(), &mut out);
    out
}

fn walk_user(nodes: &[Bookmark], prefix: &[usize], query: &str, deep: bool, out: &mut Vec<Shown>) {
    for (index, node) in nodes.iter().enumerate() {
        let mut id = prefix.to_vec();
        id.push(index);
        let name = label_of(node);
        if hits(&name, &node.path, query) {
            out.push(shown_node(node, name, id.clone()));
        }
        if deep && node.is_group() {
            walk_user(&node.children, &id, query, true, out);
        }
    }
}

fn shown_node(node: &Bookmark, name: String, id: Vec<usize>) -> Shown {
    Shown {
        icon: if node.is_group() {
            Icon::Folder
        } else if node.is_file() {
            Icon::FileExt
        } else {
            Icon::Folder
        },
        path: node.path.clone(),
        kind: kind_of(node),
        place: Place::User,
        group: node.is_group(),
        file: node.is_file(),
        launches: node.launches(),
        path_buf: node.path_buf(),
        name,
        id: Some(id),
        hideable: None,
        hidden: false,
    }
}

fn shown_link(place: Place) -> impl Fn(LinkItem) -> Shown {
    move |link| Shown {
        icon: link.icon,
        name: link.label.clone(),
        path: link.path.display().to_string(),
        kind: t!("bookmarks.kind_folder").into_owned(),
        place,
        group: false,
        file: false,
        launches: false,
        id: None,
        path_buf: link.path,
        hideable: link.hideable,
        hidden: link.hidden,
    }
}

fn quick_rows(cx: &App, query: &str) -> Vec<Shown> {
    super::bookmarks_bar::quick_links(cx)
        .into_iter()
        .filter(|link| hits(&link.label, &link.path.to_string_lossy(), query))
        .map(shown_link(Place::Quick))
        .collect()
}

fn kind_of(node: &Bookmark) -> String {
    if node.is_group() {
        t!("bookmarks.kind_group").into_owned()
    } else if node.launches() {
        t!("bookmarks.kind_link").into_owned()
    } else if node.is_file() {
        t!("bookmarks.kind_file").into_owned()
    } else {
        t!("bookmarks.kind_folder").into_owned()
    }
}

fn label_of(node: &Bookmark) -> String {
    let label = bookmarks::label_of(node);
    if label.is_empty() {
        t!("bookmarks.group_name").into_owned()
    } else {
        label
    }
}

fn move_targets(id: &[usize], cx: &App) -> Vec<(Vec<usize>, String)> {
    let tree = bookmarks::load(cx);
    let mut out = Vec::new();
    if id.len() > 1 {
        out.push((Vec::new(), t!("bookmarks.manager_root").into_owned()));
    }
    let parent = &id[..id.len().saturating_sub(1)];
    for (target, label) in bookmarks::group_targets(&tree, id) {
        if target.as_slice() == parent {
            continue;
        }
        out.push((target, label));
    }
    out
}

fn same_row(left: &Shown, right: &Shown) -> bool {
    left.place == right.place
        && left.id == right.id
        && left.path == right.path
        && left.name == right.name
}

fn id_key(id: &[usize]) -> String {
    id.iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join("-")
}

/// `id` when it names a group, so a bar request cannot create inside a link or a missing node.
fn valid_group(id: &[usize], cx: &App) -> Option<Vec<usize>> {
    let tree = bookmarks::load(cx);
    bookmarks::node_ref(&tree, id)
        .is_some_and(Bookmark::is_group)
        .then(|| id.to_vec())
}

/// The tree selection for `parent`: the root when there is none.
fn group_sel(parent: &[usize]) -> GroupSel {
    if parent.is_empty() {
        GroupSel::Root
    } else {
        GroupSel::Node(parent.to_vec())
    }
}

fn reveal_groups(tree: &mut [Bookmark], parent: &[usize]) {
    let mut prefix = Vec::new();
    for index in parent {
        prefix.push(*index);
        bookmarks::set_open(tree, &prefix, true);
    }
}

/// The manager open in one tab. A second request focuses that tab.
pub(super) struct ManagerPage {
    pub(super) view: Entity<BookmarkManager>,
    pub(super) owner: super::pages::Owner,
}

impl Workspace {
    /// Debug builds: the manager open on This PC (`ARKE_DEBUG_OPEN=bookmark-manager-pc`).
    #[cfg(debug_assertions)]
    pub(super) fn debug_open_manager_pc(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_bookmark_manager(&OpenBookmarkManager, window, cx);
        if let Some(page) = self.pages.manager.as_ref() {
            page.view
                .update(cx, |manager, cx| manager.select_group(GroupSel::Pc, cx));
        }
    }

    pub(super) fn manager_open(&self) -> bool {
        self.pages
            .manager
            .as_ref()
            .is_some_and(|page| self.shows(&page.owner))
    }

    pub(super) fn open_bookmark_manager(
        &mut self,
        _: &OpenBookmarkManager,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_bookmark_menu();
        let existing = self.pages.manager.as_ref().map(|page| page.owner.clone());
        if self.go_to_page(existing.as_ref(), window, cx) {
            if let Some(handle) = self.manager_focus(cx) {
                window.focus(&handle, cx);
            }
            cx.notify();
            return;
        }
        self.open_page_tab(window, cx);
        self.show_manager(window, cx);
    }

    fn show_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ws = cx.entity().downgrade();
        let view = cx.new(|cx| BookmarkManager::new(ws, window, cx));
        let focus = view.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
        self.pages.manager = Some(ManagerPage {
            view,
            owner: self.owner_here(true, cx),
        });
        cx.notify();
    }

    /// Opens or focuses the manager tab, then does what the bar asked: a new group ready to
    /// name, or a node's name ready to change.
    #[expect(
        clippy::unused_self,
        reason = "a request to the workspace, deferred while its menu is borrowed"
    )]
    pub(super) fn open_manager_with(
        &mut self,
        request: ManagerRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Menu rows run while the workspace is borrowed, and opening the manager reads and
        // writes it; do it once the current update has ended.
        cx.defer_in(window, move |this, window, cx| {
            this.open_manager_now(request, window, cx);
        });
    }

    fn open_manager_now(
        &mut self,
        request: ManagerRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_bookmark_manager(&OpenBookmarkManager, window, cx);
        let Some(view) = self.pages.manager.as_ref().map(|page| page.view.clone()) else {
            return;
        };
        // Starting the edit writes the tree through the workspace, so it must run once this
        // workspace update has ended.
        window.defer(cx, move |window, cx| {
            view.update(cx, |manager, cx| match request {
                ManagerRequest::NewGroup { parent } => {
                    manager.start_new_group(parent, window, cx);
                }
                ManagerRequest::Rename { id } => manager.start_rename(id, window, cx),
            });
        });
    }

    pub(super) fn manager_focus(&self, cx: &App) -> Option<FocusHandle> {
        self.pages
            .manager
            .as_ref()
            .map(|page| page.view.read(cx).focus_handle(cx))
    }

    /// Called before paint: closes the manager once its tab is gone or has navigated elsewhere.
    pub(super) fn manager_follow_navigation(&mut self, cx: &App) {
        let Some(page) = &self.pages.manager else {
            return;
        };
        if !self.owner_alive(&page.owner, cx) {
            self.pages.manager = None;
        }
    }

    pub(super) fn focus_manager_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(page) = &self.pages.manager else {
            return false;
        };
        if !self.shows(&page.owner) {
            return false;
        }
        page.view
            .update(cx, |manager, cx| manager.focus_search(window, cx));
        true
    }

    pub(super) fn render_manager_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<super::title_bar::ContentLayout> {
        let page = self
            .pages
            .manager
            .as_ref()
            .filter(|page| self.shows(&page.owner))?;
        let in_title = Self::tabs_in_title(cx);
        let (title, caption) = if in_title {
            self.render_title_tabs(window, cx)
        } else {
            let middle = Self::page_title_middle(
                t!("bookmarks.manage").into_owned(),
                Icon::Pin,
                None,
                ["bm-drag", "bm-drag-end"],
                &cx.entity().downgrade(),
                window,
                cx,
            );
            let title = div()
                .h_full()
                .w_full()
                .flex_none()
                .flex()
                .items_center()
                .gap(theme::s_8())
                .when(!Self::bookmarks_tree_right(cx), |d| d.pr(theme::s_8()))
                .children(Self::page_lead(cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .gap(theme::s_8())
                        .children(middle),
                )
                .children(self.page_caption(window, cx))
                .into_any_element();
            (title, self.separate_caption(true, window, cx))
        };
        let body = div()
            .id("bookmark-manager-page")
            .debug_selector(|| "bookmark-manager-page".to_owned())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .when(in_title, |page| {
                page.child(self.render_command_row(window, cx))
            })
            .children(self.tab_strip_under_bar(window, cx))
            .when(Self::bookmarks_bar_shown(cx), |page| {
                page.child(self.render_bookmarks_bar(window, cx))
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .mr(theme::paper_gap())
                    .mb(theme::paper_gap())
                    .rounded(theme::r_paper())
                    .bg(theme::paper())
                    .shadow(theme::elev_2())
                    .overflow_hidden()
                    .child(page.view.clone()),
            )
            .into_any_element();
        Some(super::title_bar::ContentLayout::new(title, caption, body))
    }
}

#[cfg(test)]
mod tests {
    use super::{Place, group_can_change, hits, item_actions};

    #[test]
    fn search_matches_name_or_path_ignoring_case() {
        assert!(hits("Notes", r"C:\Work", ""));
        assert!(hits("Notes", r"C:\Work", "  "));
        assert!(hits("Notes", r"C:\Work", "note"));
        assert!(hits("Notes", r"C:\Work", r"c:\work"));
        assert!(!hits("Notes", r"C:\Work", "desk"));
    }

    #[test]
    fn fixed_groups_keep_their_rules() {
        let pc = item_actions(Place::Pc, false, false);
        assert!(!pc.open && !pc.new_tab && !pc.copy && !pc.edit);
        assert!(!pc.rename && !pc.move_to && !pc.delete);

        let quick = item_actions(Place::Quick, false, false);
        assert!(quick.open && quick.new_tab && quick.copy && quick.delete);
        assert!(!quick.edit && !quick.rename && !quick.move_to);

        let group = item_actions(Place::User, true, false);
        assert!(group.open && group.rename && group.move_to && group.delete);
        assert!(!group.new_tab && !group.copy && !group.edit);

        let folder = item_actions(Place::User, false, false);
        assert!(folder.open && folder.new_tab && folder.copy && folder.edit);
        assert!(folder.rename && folder.move_to && folder.delete);

        let file = item_actions(Place::User, false, true);
        assert!(!file.new_tab);
        assert!(file.edit && file.delete);

        assert!(!group_can_change(Place::Quick));
        assert!(!group_can_change(Place::Pc));
        assert!(group_can_change(Place::User));
    }
}

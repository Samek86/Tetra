//! The small popup Ctrl+Alt+D opens, as Chrome's bookmark star does: the name the favorite
//! will show, the group it goes in (or the top level), a new group if wanted, and — when the
//! folder or file is already a favorite — its current group, to move it or remove it.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding,
    Subscription, Window, actions, div, prelude::*, px,
};
use rust_i18n::t;

use crate::bookmarks::{self, Bookmark};
use crate::net_dialog::{field, label};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

actions!(favorite_dialog, [FavoriteDialogCancel]);

const CONTEXT: &str = "FavoriteDialog";

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        FavoriteDialogCancel,
        Some(CONTEXT),
    )]);
}

/// What the popup settled on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FavoriteChoice {
    /// The name to show; blank keeps the folder's own name.
    pub(crate) name: String,
    /// The group to put it in; empty is the top level.
    pub(crate) group: Vec<usize>,
    /// A group to create first, under `group`, and put the favorite in that.
    pub(crate) new_group: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FavoriteDialogEvent {
    Submit(FavoriteChoice),
    /// Take it out of the favorites.
    Remove,
    Closed,
}

pub(crate) struct FavoriteDialog {
    path: PathBuf,
    /// Already a favorite: the title and buttons say so, and Remove shows.
    existing: bool,
    groups: Vec<(Vec<usize>, String, usize)>,
    /// The chosen group; empty is the top level.
    group: Vec<usize>,
    /// The new-group row is open and its name is being typed.
    making_group: bool,
    leaving: bool,
    focus: FocusHandle,
    name: Entity<TextInput>,
    group_name: Entity<TextInput>,
    _inputs: [Subscription; 2],
}

impl EventEmitter<FavoriteDialogEvent> for FavoriteDialog {}

impl Focusable for FavoriteDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl FavoriteDialog {
    pub(crate) fn new(
        path: PathBuf,
        tree: &[Bookmark],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let existing_id = bookmarks::find_id(tree, &path.to_string_lossy());
        let (existing, group, shown) = match &existing_id {
            Some(id) => {
                let node = bookmarks::node_ref(tree, id);
                (
                    true,
                    id[..id.len().saturating_sub(1)].to_vec(),
                    node.map_or_default(bookmarks::label_of),
                )
            }
            None => (
                false,
                Vec::new(),
                path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                ),
            ),
        };
        let name = cx.new(|cx| {
            let mut input = TextInput::new("", cx).key_stop();
            input.set_text(shown, cx);
            input.select_all_text(cx);
            input
        });
        let group_name =
            cx.new(|cx| TextInput::new(t!("favorite.new_group_name").into_owned(), cx).key_stop());
        let inputs = [
            cx.subscribe_in(&name, window, Self::on_input),
            cx.subscribe_in(&group_name, window, Self::on_input),
        ];
        window.focus(&name.focus_handle(cx), cx);
        Self {
            path,
            existing,
            groups: bookmarks::group_list(tree),
            group,
            making_group: false,
            leaving: false,
            focus: cx.focus_handle(),
            name,
            group_name,
            _inputs: inputs,
        }
    }

    fn on_input(
        &mut self,
        _: &Entity<TextInput>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Confirm => self.submit(cx),
            InputEvent::Cancel => self.cancel(cx),
            InputEvent::Changed => {}
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let new_group = self
            .making_group
            .then(|| self.group_name.read(cx).text().trim().to_owned())
            .filter(|name| !name.is_empty());
        cx.emit(FavoriteDialogEvent::Submit(FavoriteChoice {
            name: self.name.read(cx).text().trim().to_owned(),
            group: self.group.clone(),
            new_group,
        }));
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.leaving {
            return;
        }
        self.leaving = true;
        cx.emit(FavoriteDialogEvent::Closed);
    }

    fn group_row(
        &self,
        id: Vec<usize>,
        text: String,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = !self.making_group && self.group == id;
        let selector = if id.is_empty() {
            "favorite-group-root".to_owned()
        } else {
            format!(
                "favorite-group-{}",
                id.iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join("-")
            )
        };
        div()
            .id(selector.clone())
            .debug_selector(move || selector)
            .flex()
            .items_center()
            .gap(theme::s_8())
            .h(theme::h_ctl())
            .pl(px(8. + depth as f32 * 16.))
            .pr(theme::s_8())
            .rounded(theme::r_8())
            .cursor_pointer()
            .when(selected, |row| row.bg(theme::wash_strong()))
            .hover(|style| style.bg(theme::wash()))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.group.clone_from(&id);
                this.making_group = false;
                cx.notify();
            }))
            .child(
                div()
                    .w(px(16.))
                    .text_color(theme::text())
                    .child(if selected { "✓" } else { "" }),
            )
            .child(div().flex_1().overflow_hidden().child(text))
    }
}

impl Render for FavoriteDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::components::{Button, Dialog, DialogButtons};
        let title = if self.existing {
            t!("favorite.edit_title")
        } else {
            t!("favorite.title")
        };
        let mut rows = vec![
            self.group_row(Vec::new(), t!("favorite.top_level").into_owned(), 0, cx)
                .into_any_element(),
        ];
        for (id, text, depth) in self.groups.clone() {
            rows.push(self.group_row(id, text, depth, cx).into_any_element());
        }
        let making = self.making_group;
        let mut buttons = DialogButtons::new(
            Button::new("favorite-cancel", t!("confirm.cancel").into_owned())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx))),
            Button::new(
                "favorite-ok",
                if self.existing {
                    t!("favorite.done").into_owned()
                } else {
                    t!("favorite.add").into_owned()
                },
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.submit(cx))),
        );
        if self.existing {
            buttons = buttons.child(
                Button::new(
                    "favorite-remove",
                    t!("sidebar.remove_favorite").into_owned(),
                )
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    cx.emit(FavoriteDialogEvent::Remove);
                })),
            );
        }
        Dialog::new("favorite-dialog", title.into_owned())
            .leaving(self.leaving.then(|| "favorite-dialog-leave".into()))
            .key_context(CONTEXT)
            .focus_scope(&self.focus)
            .on_action(cx.listener(|this, _: &FavoriteDialogCancel, _, cx| this.cancel(cx)))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| this.cancel(cx)))
            .child(
                div()
                    .text_color(theme::text_muted())
                    .overflow_hidden()
                    .child(self.path.display().to_string()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .child(label(t!("bookmarks.col_name").into_owned()))
                    .child(field(&self.name, window, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .child(label(t!("favorite.group").into_owned()))
                    .child(
                        div()
                            .id("favorite-groups")
                            .flex()
                            .flex_col()
                            .max_h(px(220.))
                            .overflow_y_scroll()
                            .children(rows)
                            .child(
                                div()
                                    .id("favorite-new-group")
                                    .debug_selector(|| "favorite-new-group".into())
                                    .flex()
                                    .items_center()
                                    .gap(theme::s_8())
                                    .h(theme::h_ctl())
                                    .pl(theme::s_8())
                                    .pr(theme::s_8())
                                    .rounded(theme::r_8())
                                    .cursor_pointer()
                                    .text_color(theme::text())
                                    .when(making, |row| row.bg(theme::wash_strong()))
                                    .hover(|style| style.bg(theme::wash()))
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.making_group = true;
                                        window.focus(&this.group_name.focus_handle(cx), cx);
                                        cx.notify();
                                    }))
                                    .child(div().w(px(16.)).child("+"))
                                    .child(t!("bookmarks.new_group").into_owned()),
                            ),
                    )
                    .when(making, |col| col.child(field(&self.group_name, window, cx))),
            )
            .buttons(buttons)
    }
}

//! "New tag…": a name and one of the eight preset colors, then the tag is put on the selection.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, Focusable, KeyBinding, KeyDownEvent,
    Subscription, Window, actions, anchored, deferred, div, point, prelude::*, px,
};
use rust_i18n::t;

use super::Explorer;
use crate::a11y::A11yExt as _;
use crate::components::{Button, Dialog, DialogButtons, error_line};
use crate::keynav::KeyStop as _;
use crate::net_dialog::{field, label};
use crate::tags::COLOR_NAMES;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

actions!(tag_dialog, [TagDialogCancel]);

const CONTEXT: &str = "TagDialog";

const COLOR_IDS: [&str; 8] = [
    "tag-color-red",
    "tag-color-orange",
    "tag-color-yellow",
    "tag-color-green",
    "tag-color-teal",
    "tag-color-blue",
    "tag-color-purple",
    "tag-color-pink",
];

fn color_label(index: usize) -> String {
    match index {
        0 => t!("sidebar.tab_color_red").into_owned(),
        1 => t!("sidebar.tab_color_orange").into_owned(),
        2 => t!("sidebar.tab_color_yellow").into_owned(),
        3 => t!("sidebar.tab_color_green").into_owned(),
        4 => t!("sidebar.tab_color_teal").into_owned(),
        5 => t!("sidebar.tab_color_blue").into_owned(),
        6 => t!("sidebar.tab_color_purple").into_owned(),
        _ => t!("sidebar.tab_color_pink").into_owned(),
    }
}

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", TagDialogCancel, Some(CONTEXT))]);
}

pub(crate) struct NewTag {
    name: Entity<TextInput>,
    /// Index into [`COLOR_NAMES`]. The selected swatch is not a button: pressing it again would
    /// change nothing, and a button has to do something.
    color: usize,
    /// One handle per swatch, kept on the dialog so Tab still has it after the row is redrawn.
    colors: [FocusHandle; 8],
    error: bool,
    targets: Vec<PathBuf>,
    scope: FocusHandle,
    _input: Subscription,
}

impl Explorer {
    pub(super) fn open_new_tag(
        &mut self,
        targets: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = cx.new(|cx| TextInput::new("", cx).key_stop());
        let input = cx.subscribe_in(&name, window, Self::on_tag_name);
        let colors = std::array::from_fn(|_| cx.focus_handle().tab_stop(true));
        window.focus(&name.focus_handle(cx), cx);
        self.tag_dialog = Some(NewTag {
            name,
            color: 5,
            colors,
            error: false,
            targets,
            scope: cx.focus_handle(),
            _input: input,
        });
        cx.notify();
    }

    fn on_tag_name(
        &mut self,
        _: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Confirm => self.confirm_new_tag(window, cx),
            InputEvent::Cancel => self.close_new_tag(window, cx),
            InputEvent::Changed => {
                if let Some(dialog) = self.tag_dialog.as_mut()
                    && std::mem::take(&mut dialog.error)
                {
                    cx.notify();
                }
            }
        }
    }

    fn confirm_new_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.tag_dialog.as_ref() else {
            return;
        };
        let name = dialog.name.read(cx).text().to_owned();
        if name.trim().is_empty() {
            if let Some(dialog) = self.tag_dialog.as_mut() {
                dialog.error = true;
            }
            cx.notify();
            return;
        }
        let color = COLOR_NAMES[dialog.color];
        let targets = dialog.targets.clone();
        self.tag_dialog = None;
        window.focus(&self.list_focus, cx);
        crate::tags::create_and_assign(&name, color, &targets, cx);
        cx.notify();
    }

    fn close_new_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tag_dialog.take().is_some() {
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn pick_tag_color(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = {
            let Some(dialog) = self.tag_dialog.as_ref() else {
                return;
            };
            if dialog.color == index {
                return;
            }
            dialog.name.focus_handle(cx)
        };
        // The pressed swatch stops being a button. The name field stays, so the keyboard does too.
        window.focus(&name, cx);
        if let Some(dialog) = self.tag_dialog.as_mut() {
            dialog.color = index;
        }
        cx.notify();
    }

    pub(super) fn render_tag_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let dialog = self.tag_dialog.as_ref()?;
        let color = dialog.color;
        let error = dialog.error;
        let name = dialog.name.clone();
        let typed = name.read(cx).text().trim().to_owned();
        let scope = dialog.scope.clone();
        let colors = dialog.colors.clone();
        let preview_name = if typed.is_empty() {
            color_label(color)
        } else {
            typed
        };
        let swatches = div()
            .id("tag-colors")
            .flex()
            .flex_wrap()
            .gap(theme::s_4())
            .children((0..8).map(|i| {
                let focus = colors[i].clone();
                let selected = i == color;
                let focused = focus.is_focused(window);
                div()
                    .id(COLOR_IDS[i])
                    .key_stop()
                    .track_focus(&focus)
                    .w(theme::s_20())
                    .h(theme::s_20())
                    .flex_none()
                    .rounded(theme::r_4())
                    .bg(theme::tab_swatch(crate::tags::tint_of(COLOR_NAMES[i])))
                    .border_2()
                    .border_color(if selected || focused {
                        theme::text()
                    } else {
                        theme::line()
                    })
                    .cursor_pointer()
                    .a11y(gpui::Role::RadioButton, color_label(i))
                    .aria_toggled(crate::a11y::toggled(selected))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.pick_tag_color(i, window, cx);
                    }))
                    .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "enter" || key == "space" {
                            this.pick_tag_color(i, window, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .into_any_element()
            }));
        let panel = Dialog::new("tag-new", t!("tags.title").into_owned())
            .p(theme::s_16())
            .gap(theme::s_8())
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &TagDialogCancel, window, cx| {
                this.close_new_tag(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_new_tag(window, cx);
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .child(label(t!("tags.name").into_owned()))
                    .child(field(&name, window, cx))
                    .when(crate::a11y::active(), |d| {
                        d.child(crate::a11y::end_label_scope())
                    }),
            )
            .child(tag_preview(&preview_name, COLOR_NAMES[color]))
            .child(swatches)
            .when(error, |d| {
                let text = t!("tags.empty").into_owned();
                d.child(
                    error_line(text.clone())
                        .id("tag-name-empty")
                        .a11y_live(gpui::Role::Alert, text),
                )
            })
            .buttons(DialogButtons::new(
                Button::new("tag-cancel", t!("confirm.cancel").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close_new_tag(window, cx)),
                ),
                Button::new("tag-create", t!("tags.create").into_owned()).on_click(cx.listener(
                    |this, _: &ClickEvent, window, cx| {
                        this.confirm_new_tag(window, cx);
                    },
                )),
            ));
        Some(
            deferred(anchored().position(point(px(0.), px(0.))).child(panel))
                .with_priority(2)
                .into_any_element(),
        )
    }
}

/// The chip the Tags column will draw for this name and color.
fn tag_preview(name: &str, color_name: &str) -> gpui::AnyElement {
    let color = crate::tags::tint_of(color_name);
    div()
        .id("tag-preview")
        .debug_selector(|| "tag-preview".to_owned())
        .flex_none()
        .self_start()
        .h(theme::s_16())
        .px(theme::s_4())
        .flex()
        .items_center()
        .gap(theme::s_4())
        .rounded(theme::r_4())
        .bg(theme::tab_row_tint(color))
        .text_size(theme::fs_12())
        .child(
            div()
                .size(theme::s_8())
                .flex_none()
                .rounded(theme::r_4())
                .bg(theme::tab_swatch(color)),
        )
        .child(name.to_owned())
        .into_any_element()
}

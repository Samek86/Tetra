//! Shift+click on Convert: quality and scale, then the same conversion as a plain click.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, Focusable, KeyBinding, Subscription, Window,
    actions, anchored, deferred, div, point, prelude::*, px,
};
use rust_i18n::t;

use super::Explorer;
use super::convert::{self, Options, OutFormat};
use crate::a11y::A11yExt as _;
use crate::components::{Button, Dialog, DialogButtons, error_line};
use crate::net_dialog::{field, label};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

actions!(convert_dialog, [ConvertDialogCancel]);

const CONTEXT: &str = "ConvertDialog";

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        ConvertDialogCancel,
        Some(CONTEXT),
    )]);
}

/// Quality and scale for one Convert.
pub(crate) struct ConvertDialog {
    quality: Entity<TextInput>,
    scale: Entity<TextInput>,
    error: bool,
    format: OutFormat,
    targets: Vec<PathBuf>,
    scope: FocusHandle,
    _quality: Subscription,
    _scale: Subscription,
}

impl Explorer {
    pub(super) fn open_convert(
        &mut self,
        targets: Vec<PathBuf>,
        format: OutFormat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let quality = cx.new(|cx| TextInput::new("90", cx).key_stop());
        quality.update(cx, |input, cx| input.set_text("90", cx));
        let scale = cx.new(|cx| TextInput::new("100", cx).key_stop());
        scale.update(cx, |input, cx| input.set_text("100", cx));
        let quality_sub = cx.subscribe_in(&quality, window, Self::on_convert_field);
        let scale_sub = cx.subscribe_in(&scale, window, Self::on_convert_field);
        window.focus(&quality.focus_handle(cx), cx);
        self.convert_dialog = Some(ConvertDialog {
            quality,
            scale,
            error: false,
            format,
            targets,
            scope: cx.focus_handle(),
            _quality: quality_sub,
            _scale: scale_sub,
        });
        cx.notify();
    }

    fn on_convert_field(
        &mut self,
        _: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Confirm => self.confirm_convert(window, cx),
            InputEvent::Cancel => self.close_convert(window, cx),
            InputEvent::Changed => {
                if let Some(dialog) = self.convert_dialog.as_mut()
                    && std::mem::take(&mut dialog.error)
                {
                    cx.notify();
                }
            }
        }
    }

    fn confirm_convert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.convert_dialog.as_ref() else {
            return;
        };
        let quality = dialog.quality.read(cx).text().to_owned();
        let scale = dialog.scale.read(cx).text().to_owned();
        let (Ok(quality), Ok(scale_percent)) = (
            convert::parse_quality(&quality),
            convert::parse_scale(&scale),
        ) else {
            if let Some(dialog) = self.convert_dialog.as_mut() {
                dialog.error = true;
            }
            cx.notify();
            return;
        };
        let Some(dialog) = self.convert_dialog.take() else {
            return;
        };
        window.focus(&self.list_focus, cx);
        self.start_convert(
            dialog.targets,
            dialog.format,
            Options {
                quality,
                scale_percent,
            },
        );
        cx.notify();
    }

    fn close_convert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.convert_dialog.take().is_some() {
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    pub(super) fn render_convert_dialog(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let dialog = self.convert_dialog.as_ref()?;
        let error = dialog.error;
        let quality = dialog.quality.clone();
        let scale = dialog.scale.clone();
        let scope = dialog.scope.clone();
        let panel = Dialog::new("convert-opts", t!("menu.convert").into_owned())
            .p(theme::s_16())
            .gap(theme::s_8())
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &ConvertDialogCancel, window, cx| {
                this.close_convert(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_convert(window, cx);
            }))
            .child(labeled_field(
                "convert-quality",
                t!("convert.quality").into_owned(),
                &quality,
                window,
                cx,
            ))
            .child(labeled_field(
                "convert-scale",
                t!("convert.scale").into_owned(),
                &scale,
                window,
                cx,
            ))
            .when(error, |dialog| {
                let text = t!("convert.bad_number").into_owned();
                dialog.child(
                    error_line(text.clone())
                        .id("convert-bad-number")
                        .a11y_live(gpui::Role::Alert, text),
                )
            })
            .buttons(DialogButtons::new(
                Button::new("convert-cancel", t!("confirm.cancel").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close_convert(window, cx)),
                ),
                Button::new("convert-ok", t!("menu.convert").into_owned()).on_click(cx.listener(
                    |this, _: &ClickEvent, window, cx| {
                        this.confirm_convert(window, cx);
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

fn labeled_field(
    id: &'static str,
    text: String,
    input: &Entity<TextInput>,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(text))
        .child(field(input, window, cx))
        .when(crate::a11y::active(), |row| {
            row.child(crate::a11y::end_label_scope())
        })
}

//! General › Settings data › "Tags": back to the five starter tags, asked first because it
//! deletes every other tag and takes it off its files (`tags::reset_to_starters`). A file
//! carrying a starter tag keeps it.

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyBinding, MouseDownEvent, Window, actions,
    prelude::*,
};
use rust_i18n::t;

use super::rows::card;
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::components::{Button, ButtonVariant, Dialog, DialogButtons, DialogWidth};
use crate::motion::Leaving;

actions!(workspace, [CancelTagsReset]);

/// The confirmation's key context: Esc cancels it.
const CONTEXT: &str = "SettingsTagsResetDialog";

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", CancelTagsReset, Some(CONTEXT))]);
}

/// The open confirmation.
pub(super) struct TagsResetAsk {
    focus: FocusHandle,
}

/// The row: what resetting does, and the button that asks first.
pub(super) fn tags_reset_row(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Pin,
        t!("settings.tags_reset"),
        Some(t!("settings.tags_reset_desc")),
        Button::new(
            "settings-tags-reset",
            t!("settings.tags_reset_button").into_owned(),
        )
        .variant(ButtonVariant::DangerOutline)
        .in_row()
        .key_stop()
        .track_focus(&p.panel.tags_reset_focus)
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.ask_tags_reset(window, cx);
        }))
        .into_any_element(),
    )
}

impl SettingsPanel {
    fn ask_tags_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dropdown(cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.tags_reset_ask = Some(TagsResetAsk { focus });
        cx.notify();
    }

    /// Esc, Cancel or a press outside: the confirmation fades out, the keyboard goes back.
    fn cancel_tags_reset(
        &mut self,
        _: &CancelTagsReset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ask) = self.tags_reset_ask.take() {
            window.focus(&self.tags_reset_focus, cx);
            Leaving::start(self, ask, |this| &mut this.tags_reset_closing, cx);
            cx.notify();
        }
    }

    /// "Reset tags": the catalog goes back to the five starters.
    fn confirm_tags_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ask) = self.tags_reset_ask.take() else {
            return;
        };
        crate::tags::reset_to_starters(cx);
        window.focus(&self.tags_reset_focus, cx);
        Leaving::start(self, ask, |this| &mut this.tags_reset_closing, cx);
        cx.notify();
    }

    /// The confirmation over the page (or one cancelled, fading out), or `None` when closed.
    pub(super) fn tags_reset_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (ask, leaving) = match (&self.tags_reset_ask, &self.tags_reset_closing) {
            (Some(ask), _) => (ask, None),
            (None, Some(ghost)) => (&ghost.value, Some(ghost.id("settings-tags-reset-leave"))),
            (None, None) => return None,
        };
        let dialog = Dialog::new(
            "settings-tags-reset-dialog",
            t!("settings.tags_reset_title").into_owned(),
        )
        .width(DialogWidth::Message)
        .alert(true)
        .message(t!("settings.tags_reset_message").into_owned())
        .leaving(leaving)
        .key_context(CONTEXT)
        .focus_scope(&ask.focus)
        .on_action(cx.listener(Self::cancel_tags_reset))
        .on_dismiss(cx.listener(|this, _: &MouseDownEvent, window, cx| {
            this.cancel_tags_reset(&CancelTagsReset, window, cx);
        }))
        .buttons(
            DialogButtons::new(
                Button::new(
                    "settings-tags-reset-cancel",
                    t!("confirm.cancel").into_owned(),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.cancel_tags_reset(&CancelTagsReset, window, cx);
                })),
                Button::new(
                    "settings-tags-reset-confirm",
                    t!("settings.tags_reset_confirm").into_owned(),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.confirm_tags_reset(window, cx);
                })),
            )
            .danger(true),
        );
        Some(dialog.into_any_element())
    }
}

//! Settings › Appearance: the way to the title-bar menu editor. The window's regions are not
//! arranged from here.

use gpui::{AnyElement, ClickEvent, Context, prelude::*};
use rust_i18n::t;

use super::rows::sub_row_with;
use super::{Page, SettingsEvent, SettingsPanel};
use crate::components::Button;

/// The row: "Customize toolbar…" opens the title-bar menu editor.
pub(super) fn layout_row(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let edit = Button::new("settings-layout-edit", t!("toolbar.edit").into_owned())
        .in_row()
        .key_stop()
        .track_focus(&p.panel.layout_edit_focus)
        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(SettingsEvent::EditLayout)));
    sub_row_with(t!("toolbar.section"), None, edit.into_any_element())
}

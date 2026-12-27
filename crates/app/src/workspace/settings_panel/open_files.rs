//! Settings › Open files: per extension, what a double-click in Tetra opens it with —
//! Tetra's viewer, the Windows default app, or a named program (`open_choices.rs`).
//! Tetra-internal only; Windows default programs are not changed.

use std::borrow::Cow;

use gpui::{AnyElement, ClickEvent, Context, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, choice_with, group_with, set, text_button, two_controls};
use super::{Browse, Page, SettingsEvent, SettingsPanel};
use crate::assets::Icon;
use crate::open_choices::{GROUPS, OpenChoice, OpenPick, store};
use crate::theme;

fn options() -> [(OpenPick, Cow<'static, str>); 3] {
    [
        (OpenPick::Windows, t!("settings.open_choice_windows")),
        (OpenPick::Tetra, t!("settings.open_choice_tetra")),
        (OpenPick::Program, t!("settings.open_choice_program")),
    ]
}

fn group_title(name: &str) -> Cow<'static, str> {
    match name {
        "documents" => t!("settings.open_files_documents"),
        "raw" => t!("settings.open_files_raw"),
        _ => t!("settings.open_files_images"),
    }
}

fn group_icon(name: &str) -> Icon {
    match name {
        "documents" => Icon::Preview,
        "raw" => Icon::Camera,
        _ => Icon::Image,
    }
}

/// The whole page: a note, then one group per kind with a row per extension.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let mut sections = vec![
        div()
            .px(theme::s_4())
            .pt(theme::s_8())
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(t!("settings.open_files_note").into_owned())
            .into_any_element(),
    ];
    for (name, exts) in GROUPS {
        let rows = exts
            .iter()
            .map(|(ext, id)| extension_row(p, cx, name, ext, id))
            .collect();
        sections.push(group_with(Some(group_title(name)), None, rows));
    }
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .children(sections)
        .into_any_element()
}

fn extension_row(
    p: &Page<'_>,
    cx: &mut Context<SettingsPanel>,
    group: &'static str,
    ext: &'static str,
    id: &'static str,
) -> AnyElement {
    let current = p.s.open_choices.get(ext).cloned().unwrap_or_default();
    let program = match &current {
        OpenChoice::Program(path) => Some(path.clone()),
        _ => None,
    };
    let view = p.ui.view.clone();
    let existing = program.clone();
    let dropdown = choice_with(
        id,
        &options(),
        current.pick(),
        move |pick, cx| match pick {
            OpenPick::Windows => set(cx, |st| {
                store(&mut st.open_choices, ext, OpenChoice::Windows);
            }),
            OpenPick::Tetra => set(cx, |st| {
                store(&mut st.open_choices, ext, OpenChoice::Tetra);
            }),
            OpenPick::Program => match &existing {
                Some(path) => {
                    let path = path.clone();
                    set(cx, |st| {
                        store(&mut st.open_choices, ext, OpenChoice::Program(path));
                    });
                }
                // No program named yet: picking one is the choice.
                None => {
                    let _ = view.update(cx, |_, cx| {
                        cx.emit(SettingsEvent::Browse(Browse::OpenProgram(ext)));
                    });
                }
            },
        },
        None,
        p.ui,
    );
    let control = match &program {
        Some(_) => two_controls(
            dropdown,
            theme::s_8(),
            text_button(
                // The dropdown's id with a suffix would not be 'static; the browse buttons
                // share one id per group, which is enough for the key stops.
                match group {
                    "documents" => "open-choice-browse-documents",
                    "raw" => "open-choice-browse-raw",
                    _ => "open-choice-browse-images",
                },
                t!("settings.open_choice_browse"),
                cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.emit(SettingsEvent::Browse(Browse::OpenProgram(ext)));
                }),
            ),
        ),
        None => dropdown,
    };
    card(
        group_icon(group),
        format!(".{ext}"),
        program.map(|path| Cow::Owned(path.display().to_string())),
        control,
    )
}

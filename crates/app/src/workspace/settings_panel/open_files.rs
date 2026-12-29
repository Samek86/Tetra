//! Settings › Open files: by kind — PDF, Markdown, images, Office — what a double-click in Tetra
//! opens it with: Tetra's viewer, the Windows default app, or a named program
//! (`open_choices.rs`). One registry row per kind, so a changed kind's accent bar and
//! reset sit on its own row. Tetra-internal only; Windows default programs are not
//! changed.

use std::borrow::Cow;

use gpui::{AnyElement, ClickEvent, Context};
use rust_i18n::t;

use super::rows::{card, choice_with, set, text_button, two_controls};
use super::{Browse, Page, SettingsEvent, SettingsPanel};
use crate::assets::Icon;
use crate::open_choices::{OpenChoice, OpenKind, OpenPick};

fn options() -> [(OpenPick, Cow<'static, str>); 3] {
    [
        (OpenPick::Windows, t!("settings.open_choice_windows")),
        (OpenPick::Tetra, t!("settings.open_choice_tetra")),
        (OpenPick::Program, t!("settings.open_choice_program")),
    ]
}

/// A choice in words, for the row's reset menu.
pub(super) fn label(choice: &OpenChoice) -> Cow<'static, str> {
    match choice {
        OpenChoice::Windows => t!("settings.open_choice_windows"),
        OpenChoice::Tetra => t!("settings.open_choice_tetra"),
        OpenChoice::Program(path) => Cow::Owned(path.display().to_string()),
    }
}

pub(super) fn pdf(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    kind_row(p, cx, OpenKind::Pdf)
}

pub(super) fn markdown(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    kind_row(p, cx, OpenKind::Markdown)
}

pub(super) fn image(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    kind_row(p, cx, OpenKind::Image)
}

pub(super) fn office(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    kind_row(p, cx, OpenKind::Office)
}

fn kind_row(p: &Page<'_>, cx: &mut Context<SettingsPanel>, kind: OpenKind) -> AnyElement {
    let (icon, title, desc, id, browse_id) = match kind {
        OpenKind::Pdf => (
            Icon::Preview,
            t!("settings.open_files_pdf"),
            Cow::Borrowed(".pdf"),
            "open-choice-pdf",
            "open-choice-browse-pdf",
        ),
        OpenKind::Markdown => (
            Icon::Preview,
            t!("settings.open_files_markdown"),
            Cow::Borrowed(".md, .markdown"),
            "open-choice-markdown",
            "open-choice-browse-markdown",
        ),
        OpenKind::Image => (
            Icon::Image,
            t!("settings.open_files_images"),
            t!("settings.open_files_image_formats"),
            "open-choice-image",
            "open-choice-browse-image",
        ),
        OpenKind::Office => (
            Icon::Preview,
            t!("settings.open_files_office"),
            t!("settings.open_files_office_formats"),
            "open-choice-office",
            "open-choice-browse-office",
        ),
    };
    let current = match kind {
        OpenKind::Pdf => &p.s.open_pdf,
        OpenKind::Markdown => &p.s.open_markdown,
        OpenKind::Image => &p.s.open_image,
        OpenKind::Office => &p.s.open_office,
    }
    .clone();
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
            OpenPick::Windows => set(cx, |st| st.set_open_choice(kind, OpenChoice::Windows)),
            OpenPick::Tetra => set(cx, |st| st.set_open_choice(kind, OpenChoice::Tetra)),
            OpenPick::Program => match &existing {
                Some(path) => {
                    let path = path.clone();
                    set(cx, |st| {
                        st.set_open_choice(kind, OpenChoice::Program(path));
                    });
                }
                // No program named yet: picking one is the choice.
                None => {
                    let _ = view.update(cx, |_, cx| {
                        cx.emit(SettingsEvent::Browse(Browse::OpenProgram(kind)));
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
            crate::theme::s_8(),
            text_button(
                browse_id,
                t!("settings.open_choice_browse"),
                cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.emit(SettingsEvent::Browse(Browse::OpenProgram(kind)));
                }),
            ),
        ),
        None => dropdown,
    };
    // The named program under the formats, so the row says both what it covers and
    // what opens it.
    let desc = match &program {
        Some(path) => Cow::Owned(format!("{desc} · {}", path.display())),
        None => desc,
    };
    card(icon, title, Some(desc), control)
}

//! The tidy dialog, and starting a read-only open or a tidy off the UI thread.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! The dialog is GPUI. The four checkboxes start as Maguro's (tidy on, backup off) and stay
//! as last confirmed until the process exits.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, FocusHandle, KeyBinding, Window, actions, anchored, deferred, div,
    point, prelude::*, px,
};
use rust_i18n::t;

use super::{AppEvent, Explorer, spawn_thread};
use crate::components::{Button, Checkbox, Dialog, DialogButtons};
use crate::excel::{self, TidyChoices};
use crate::platform::excel::OpenReadonly;
use crate::theme;

actions!(excel_tidy, [ExcelTidyCancel]);

const CONTEXT: &str = "ExcelTidy";

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", ExcelTidyCancel, Some(CONTEXT))]);
}

/// The open tidy dialog: the files it will change, and the boxes as they stand now.
pub(crate) struct ExcelTidy {
    /// Boxes the user is editing. Remembered only when they confirm.
    pub(crate) choices: TidyChoices,
    paths: Vec<PathBuf>,
    scope: FocusHandle,
    ok: FocusHandle,
    cancel: FocusHandle,
}

impl Explorer {
    /// Open every selected Excel file with `excel.exe /r`, off the UI thread.
    pub(super) fn open_excel_readonly(
        &mut self,
        targets: Vec<(PathBuf, bool)>,
        cx: &mut Context<Self>,
    ) {
        let Some(paths) = excel::readonly_targets(&targets) else {
            return;
        };
        let tx = self.events_tx.clone();
        spawn_thread("excel-readonly", move || {
            let event = match crate::platform::excel::open_readonly(&paths) {
                OpenReadonly::Started => return,
                OpenReadonly::Missing => {
                    AppEvent::Notice(Err(t!("excel.not_installed").into_owned()))
                }
                OpenReadonly::Failed => {
                    AppEvent::Notice(Err(t!("excel.did_not_start").into_owned()))
                }
            };
            let _ = tx.send(event);
        });
        cx.notify();
    }

    /// Ask how to tidy the selected `.xlsx` and `.xlsm` files.
    pub(super) fn begin_excel_tidy(
        &mut self,
        targets: Vec<(PathBuf, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(paths) = excel::tidy_targets(&targets) else {
            return;
        };
        let ok = cx.focus_handle();
        self.excel_tidy = Some(ExcelTidy {
            choices: excel::choices(),
            paths,
            scope: cx.focus_handle(),
            ok: ok.clone(),
            cancel: cx.focus_handle(),
        });
        window.focus(&ok, cx);
        cx.notify();
    }

    /// Remember the boxes and, when any of them changes a file, tidy on a background thread.
    pub(crate) fn confirm_excel_tidy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.excel_tidy.take() else {
            return;
        };
        excel::remember(dialog.choices);
        window.focus(&self.list_focus, cx);
        if !dialog.choices.changes_files() {
            cx.notify();
            return;
        }
        let tx = self.events_tx.clone();
        let choices = dialog.choices;
        let paths = dialog.paths;
        spawn_thread("excel-tidy", move || {
            let report = excel::tidy_paths(&paths, choices);
            let _ = tx.send(AppEvent::ExcelTidyDone(report));
        });
        cx.notify();
    }

    pub(crate) fn cancel_excel_tidy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.excel_tidy.take().is_none() {
            return;
        }
        window.focus(&self.list_focus, cx);
        cx.notify();
    }

    /// A finished tidy: read the folder again when a file changed, and say what happened.
    pub(super) fn finish_excel_tidy(&mut self, report: excel::TidyReport, cx: &mut Context<Self>) {
        if report.changed {
            self.folder_sizes.invalidate();
            self.revisit_cloud_folder();
            self.reload(cx);
            self.await_refresh_flash();
            self.parent_relist();
            if self.search.mode {
                self.search.root = None;
                self.update_search(cx);
            }
        }
        let text = excel::summary(&report);
        if !report.skipped.is_empty() {
            self.error = Some(text);
        } else if report.done > 0 {
            self.notice.text = Some(text);
        }
        cx.notify();
    }

    pub(super) fn render_excel_tidy(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        let dialog = self.excel_tidy.as_ref()?;
        let choices = dialog.choices;
        let this = cx.entity();
        let a1 = this.clone();
        let zoom = this.clone();
        let first = this.clone();
        let backup = this;
        let boxes = div()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .child(tidy_box(
                "excel-tidy-a1",
                t!("excel.tidy_a1"),
                choices.a1,
                a1,
                |d, on| {
                    d.choices.a1 = on;
                },
            ))
            .child(tidy_box(
                "excel-tidy-zoom",
                t!("excel.tidy_zoom"),
                choices.zoom,
                zoom,
                |d, on| d.choices.zoom = on,
            ))
            .child(tidy_box(
                "excel-tidy-first",
                t!("excel.tidy_first"),
                choices.first,
                first,
                |d, on| d.choices.first = on,
            ))
            .child(tidy_box(
                "excel-tidy-backup",
                t!("excel.tidy_backup"),
                choices.backup,
                backup,
                |d, on| d.choices.backup = on,
            ));
        let panel = Dialog::new("excel-tidy", t!("excel.tidy_title").into_owned())
            .p(theme::s_16())
            .gap(theme::s_8())
            .viewport(window.viewport_size())
            .focus_scope(&dialog.scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &ExcelTidyCancel, window, cx| {
                this.cancel_excel_tidy(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.cancel_excel_tidy(window, cx);
            }))
            .child(boxes)
            .buttons(DialogButtons::new(
                Button::new("excel-tidy-cancel", t!("confirm.cancel").into_owned())
                    .track_focus(&dialog.cancel)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.cancel_excel_tidy(window, cx);
                    })),
                Button::new("excel-tidy-ok", t!("excel.ok").into_owned())
                    .track_focus(&dialog.ok)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.confirm_excel_tidy(window, cx);
                    })),
            ));
        Some(
            deferred(anchored().position(point(px(0.), px(0.))).child(panel))
                .with_priority(2)
                .into_any_element(),
        )
    }
}

fn tidy_box(
    id: &'static str,
    label: impl Into<gpui::SharedString>,
    on: bool,
    view: gpui::Entity<Explorer>,
    set: impl Fn(&mut ExcelTidy, bool) + 'static,
) -> Checkbox {
    Checkbox::new(id, label, on)
        .key_stop()
        .on_toggle(move |want, _, cx| {
            view.update(cx, |this, cx| {
                if let Some(dialog) = this.excel_tidy.as_mut() {
                    set(dialog, want);
                }
                cx.notify();
            });
        })
}

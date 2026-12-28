//! Lock check: which programs have a file or folder open, and how to release it.
//!
//! The dialog is the mockup's: a target card, the holders, an administrator search, an
//! advanced force-close, and End and delete. A delete or rename that failed because the
//! item is in use opens a warning first; after the holders are gone the original operation
//! runs again.

use std::path::{Path, PathBuf};

use arke_platform::lock_check;
use arke_platform::types::{LockActionError, LockHolder, LockReport};
use gpui::{
    App, ClickEvent, Context, FocusHandle, KeyBinding, Window, actions, anchored, deferred, div,
    point, prelude::*, px, svg,
};
use rust_i18n::t;

use super::{AppEvent, Explorer, spawn_thread};
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, Dialog, DialogButtons, DialogWidth};
use crate::shell::FileOp;
use crate::theme;

actions!(lock_dialog, [LockDialogCancel]);

const CONTEXT: &str = "LockDialog";

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", LockDialogCancel, Some(CONTEXT))]);
}

/// What to run again once nothing holds the path.
#[derive(Clone, Debug)]
pub(super) enum LockRetry {
    /// Delete the paths that could not be deleted (`recycle`: to the Recycle Bin).
    Delete { paths: Vec<PathBuf>, recycle: bool },
    /// Rename with the name the user already typed.
    Rename { path: PathBuf, new_name: String },
    /// Rename several items with the names already chosen.
    RenameMany { items: Vec<(PathBuf, String)> },
}

/// The warning that a delete or rename stopped because something has the item open.
#[derive(Clone, Debug)]
struct Blocked {
    title_key: &'static str,
    body: String,
    holders: Vec<LockHolder>,
}

#[derive(Clone, Debug)]
enum Stage {
    /// The lock-check dialog itself.
    Main,
    /// Confirm ending one program.
    Terminate { holder: LockHolder, force: bool },
    /// Confirm ending every holder and recycling the target.
    EndAndDelete,
}

/// Open until Close or until the original operation is retried.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent dialog flags: target kind, searching, advanced open, take focus"
)]
pub(crate) struct LockDialog {
    path: PathBuf,
    is_dir: bool,
    report: Option<LockReport>,
    searching: bool,
    advanced: bool,
    scope: FocusHandle,
    stage: Stage,
    retry: Option<LockRetry>,
    blocked: Option<Blocked>,
    status: Option<String>,
    /// Focus the dialog on the next draw: some openers have no window.
    take_focus: bool,
    /// The latest background job; results from older jobs are dropped.
    generation: u64,
}

fn next_generation() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Explorer {
    /// Context menu: check the first selected file or folder.
    pub(super) fn open_lock_check(
        &mut self,
        path: PathBuf,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin_lock(path, None, None, cx);
    }

    /// A delete or rename failed because something has the item open.
    pub(super) fn offer_lock_failure(
        &mut self,
        path: PathBuf,
        title_key: &'static str,
        body: String,
        holders: Vec<LockHolder>,
        retry: LockRetry,
        cx: &mut Context<Self>,
    ) {
        let blocked = Blocked {
            title_key,
            body,
            holders,
        };
        self.begin_lock(path, Some(retry), Some(blocked), cx);
    }

    fn begin_lock(
        &mut self,
        path: PathBuf,
        retry: Option<LockRetry>,
        blocked: Option<Blocked>,
        cx: &mut Context<Self>,
    ) {
        let scope = cx.focus_handle();
        let searching = blocked.is_none();
        self.lock_dialog = Some(LockDialog {
            path: path.clone(),
            is_dir: path.is_dir(),
            report: None,
            searching,
            advanced: false,
            scope,
            stage: Stage::Main,
            retry,
            blocked,
            status: None,
            take_focus: true,
            generation: next_generation(),
        });
        if searching {
            self.request_lock_scan(path, cx);
        }
        cx.notify();
    }

    fn bump_generation(&mut self) -> u64 {
        let generation = next_generation();
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.generation = generation;
        }
        generation
    }

    fn request_lock_scan(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let generation = self.bump_generation();
        let tx = self.events_tx.clone();
        spawn_thread("lock-check", move || {
            let report = lock_check::check(&path);
            let _ = tx.send(AppEvent::LockReport(generation, Box::new(report)));
        });
        let _ = cx;
    }

    pub(super) fn lock_report_arrived(
        &mut self,
        generation: u64,
        report: LockReport,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog) = self.lock_dialog.as_mut() else {
            return;
        };
        if dialog.generation != generation || dialog.path != report.path || !dialog.searching {
            return;
        }
        dialog.searching = false;
        // An incomplete search finding nobody does not prove the path is free, so the
        // original delete or rename is not retried on it.
        let released = report.supported && !report.incomplete && report.holders.is_empty();
        let retry = released && dialog.retry.is_some();
        dialog.report = Some(report);
        if retry {
            self.retry_after_lock(cx);
            return;
        }
        cx.notify();
    }

    fn close_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.lock_dialog.take().is_some() {
            window.focus(&self.list_focus, cx);
            cx.notify();
        }
    }

    fn refresh_lock(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_mut().filter(|d| !d.searching) else {
            return;
        };
        dialog.searching = true;
        dialog.take_focus = true;
        dialog.status = None;
        let path = dialog.path.clone();
        self.request_lock_scan(path, cx);
        cx.notify();
    }

    fn admin_lock_search(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_mut().filter(|d| !d.searching) else {
            return;
        };
        if dialog.report.as_ref().is_some_and(|r| !r.admin_available) {
            dialog.status = Some(t!("lock.admin_unavailable").into_owned());
            cx.notify();
            return;
        }
        dialog.searching = true;
        dialog.take_focus = true;
        let path = dialog.path.clone();
        let generation = self.bump_generation();
        let tx = self.events_tx.clone();
        spawn_thread("lock-check-admin", move || {
            let report = admin_search(&path);
            let _ = tx.send(AppEvent::LockReport(generation, Box::new(report)));
        });
        cx.notify();
    }

    fn ask_end_holder(&mut self, pid: u32, cx: &mut Context<Self>) {
        let Some(holder) = self.holder(pid) else {
            return;
        };
        if holder.is_self {
            self.close_own_preview(cx);
            self.refresh_lock(cx);
            return;
        }
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.stage = Stage::Terminate {
                holder,
                force: false,
            };
            dialog.take_focus = true;
        }
        cx.notify();
    }

    fn holder(&self, pid: u32) -> Option<LockHolder> {
        self.lock_dialog
            .as_ref()
            .and_then(|d| d.report.as_ref())
            .and_then(|r| r.holders.iter().find(|h| h.pid == pid).cloned())
            .or_else(|| {
                self.lock_dialog
                    .as_ref()
                    .and_then(|d| d.blocked.as_ref())
                    .and_then(|b| b.holders.iter().find(|h| h.pid == pid).cloned())
            })
    }

    fn close_own_preview(&mut self, cx: &mut Context<Self>) {
        self.close_quick_look(cx);
        self.preview.update(cx, |pane, cx| {
            pane.clear(cx);
        });
    }

    fn confirm_end_holder(&mut self, force: bool, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_ref() else {
            return;
        };
        let Stage::Terminate { holder, .. } = &dialog.stage else {
            return;
        };
        let holder = holder.clone();
        let path = dialog.path.clone();
        let tx = self.events_tx.clone();
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.stage = Stage::Main;
            dialog.searching = true;
            dialog.take_focus = true;
        }
        let generation = self.bump_generation();
        spawn_thread("lock-end", move || {
            match lock_check::terminate(&holder, force) {
                Err(LockActionError::StillRunning) if !force => {
                    let _ = tx.send(AppEvent::LockNeedsForce(generation, Box::new(holder)));
                }
                Err(err) => {
                    let _ = tx.send(AppEvent::LockNote(generation, lock_error_text(&err)));
                    let _ = tx.send(AppEvent::LockReport(
                        generation,
                        Box::new(lock_check::check(&path)),
                    ));
                }
                Ok(()) => {
                    let _ = tx.send(AppEvent::LockReport(
                        generation,
                        Box::new(lock_check::check(&path)),
                    ));
                }
            }
        });
        cx.notify();
    }

    pub(super) fn lock_needs_force(
        &mut self,
        generation: u64,
        holder: LockHolder,
        cx: &mut Context<Self>,
    ) {
        if let Some(dialog) = self
            .lock_dialog
            .as_mut()
            .filter(|dialog| dialog.generation == generation)
        {
            dialog.searching = false;
            dialog.status = Some(t!("lock.force_needed").into_owned());
            dialog.stage = Stage::Terminate {
                holder,
                force: true,
            };
            dialog.take_focus = true;
        }
        cx.notify();
    }

    /// A delete or rename that failed because something has the item open: the warning
    /// dialog, not the toast. Returns whether it was shown.
    pub(super) fn offer_lock_if_in_use(
        &mut self,
        error: &crate::shell::ShellError,
        op: Option<&FileOp>,
        cx: &mut Context<Self>,
    ) -> bool {
        use arke_core::failure::FailReason;
        let crate::shell::ShellError::Items { failed } = error else {
            return false;
        };
        if self.lock_dialog.is_some() {
            return false;
        }
        let in_use: Vec<_> = failed
            .iter()
            .filter(|f| f.reason == FailReason::InUse && !f.holders.is_empty())
            .collect();
        // Mixed failures go to the toast, which reports every item; this dialog would
        // hide the ones that failed for another reason.
        if in_use.is_empty() || in_use.len() != failed.len() {
            return false;
        }
        let first = in_use[0];
        let holders = lock_holders(&first.path, &first.holders);
        let name = first.path.file_name().map_or_else(
            || first.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let is_dir = first.path.is_dir();
        let kind = if is_dir {
            t!("lock.kind_folder")
        } else {
            t!("lock.kind_file")
        };
        match op {
            Some(FileOp::Delete { paths, recycle }) => {
                // Part of the delete went through: the toast reports it and keeps its undo
                // and retry; this dialog would hide both.
                if paths.len() > in_use.len() {
                    return false;
                }
                let body = t!("lock.delete_blocked", name = name, kind = kind).into_owned();
                // Only the items that failed: the rest were already deleted, and a new
                // file at one of those paths must not be deleted by the retry.
                let mut paths: Vec<PathBuf> = Vec::new();
                for failure in &in_use {
                    if !paths.contains(&failure.path) {
                        paths.push(failure.path.clone());
                    }
                }
                self.offer_lock_failure(
                    first.path.clone(),
                    "lock.delete_blocked_title",
                    body,
                    holders,
                    LockRetry::Delete {
                        paths,
                        recycle: *recycle,
                    },
                    cx,
                );
                true
            }
            Some(FileOp::Rename { path, new_name }) => {
                let body = t!("lock.rename_blocked", name = name, kind = kind).into_owned();
                self.offer_lock_failure(
                    path.clone(),
                    "lock.rename_blocked_title",
                    body,
                    holders,
                    LockRetry::Rename {
                        path: path.clone(),
                        new_name: new_name.clone(),
                    },
                    cx,
                );
                true
            }
            Some(FileOp::RenameMany { items }) => {
                if items.len() > in_use.len() {
                    return false;
                }
                let body = t!("lock.rename_blocked", name = name, kind = kind).into_owned();
                // Only the items that failed, for the same reason as Delete above.
                let items: Vec<(PathBuf, String)> = items
                    .iter()
                    .filter(|(path, _)| in_use.iter().any(|failure| &failure.path == path))
                    .cloned()
                    .collect();
                if items.is_empty() {
                    return false;
                }
                self.offer_lock_failure(
                    first.path.clone(),
                    "lock.rename_blocked_title",
                    body,
                    holders,
                    LockRetry::RenameMany { items },
                    cx,
                );
                true
            }
            _ => false,
        }
    }

    pub(super) fn lock_note(&mut self, generation: u64, text: String, cx: &mut Context<Self>) {
        if let Some(dialog) = self
            .lock_dialog
            .as_mut()
            .filter(|dialog| dialog.generation == generation)
        {
            dialog.status = Some(text);
        }
        cx.notify();
    }

    fn force_close_handles(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_ref().filter(|d| !d.searching) else {
            return;
        };
        let holders: Vec<LockHolder> = dialog.report.as_ref().map_or_else(Vec::new, |r| {
            r.holders
                .iter()
                .filter(|h| !h.is_self && !h.is_system)
                .cloned()
                .collect()
        });
        let path = dialog.path.clone();
        let tx = self.events_tx.clone();
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.searching = true;
            dialog.take_focus = true;
        }
        let generation = self.bump_generation();
        spawn_thread("lock-handles", move || {
            let mut closed = 0usize;
            for holder in &holders {
                if let Ok(count) = lock_check::close_handles(holder) {
                    closed += count;
                }
            }
            if closed == 0 {
                let _ = tx.send(AppEvent::LockNote(
                    generation,
                    t!("lock.handles_none").into_owned(),
                ));
            }
            let _ = tx.send(AppEvent::LockReport(
                generation,
                Box::new(lock_check::check(&path)),
            ));
        });
        cx.notify();
    }

    fn ask_end_and_delete(&mut self, cx: &mut Context<Self>) {
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.stage = Stage::EndAndDelete;
            dialog.take_focus = true;
        }
        cx.notify();
    }

    fn confirm_end_and_delete(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_ref().filter(|d| !d.searching) else {
            return;
        };
        let holders: Vec<LockHolder> = dialog.report.as_ref().map_or_else(Vec::new, |r| {
            r.holders
                .iter()
                .filter(|h| !h.is_self && !h.is_system)
                .cloned()
                .collect()
        });
        let path = dialog.path.clone();
        let tx = self.events_tx.clone();
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.stage = Stage::Main;
            dialog.searching = true;
            dialog.take_focus = true;
            dialog.retry = Some(LockRetry::Delete {
                paths: vec![path.clone()],
                recycle: true,
            });
        }
        let generation = self.bump_generation();
        spawn_thread("lock-end-delete", move || {
            // Graceful only: a program that does not close (an unsaved document, a save
            // prompt) is never force-ended from here. It stays in the list, where ending
            // it asks again with the force warning.
            let mut still = false;
            for holder in &holders {
                if lock_check::terminate(holder, false).is_err() {
                    still = true;
                }
            }
            if still {
                let _ = tx.send(AppEvent::LockNote(
                    generation,
                    t!("lock.force_needed").into_owned(),
                ));
            }
            let _ = tx.send(AppEvent::LockReport(
                generation,
                Box::new(lock_check::check(&path)),
            ));
        });
        cx.notify();
    }

    fn retry_after_lock(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.take() else {
            return;
        };
        self.lock_focus_list = true;
        let Some(retry) = dialog.retry else {
            cx.notify();
            return;
        };
        match retry {
            LockRetry::Delete { paths, recycle } => {
                let follow = if recycle {
                    super::ops::OpFollowUp::default().recycled(paths.len())
                } else {
                    super::ops::OpFollowUp::default()
                };
                self.run_op(FileOp::Delete { paths, recycle }, follow, cx);
            }
            LockRetry::Rename { path, new_name } => {
                self.send_rename(path, new_name, super::ops::OpFollowUp::default(), cx);
            }
            LockRetry::RenameMany { items } => {
                self.run_op(
                    FileOp::RenameMany { items },
                    super::ops::OpFollowUp::default(),
                    cx,
                );
            }
        }
        cx.notify();
    }

    fn open_lock_from_blocked(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.lock_dialog.as_mut() else {
            return;
        };
        dialog.blocked = None;
        dialog.searching = true;
        dialog.take_focus = true;
        let path = dialog.path.clone();
        self.request_lock_scan(path, cx);
        cx.notify();
    }

    pub(super) fn render_lock_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::AnyElement> {
        if self.lock_dialog.is_none() && self.lock_focus_list {
            self.lock_focus_list = false;
            window.focus(&self.list_focus, cx);
            return None;
        }
        let dialog = self.lock_dialog.as_mut()?;
        if dialog.take_focus {
            window.focus(&dialog.scope, cx);
            dialog.take_focus = false;
        }
        let dialog = self.lock_dialog.as_ref()?;
        if dialog.blocked.is_some() {
            return Some(self.render_blocked(window, cx));
        }
        match &dialog.stage {
            Stage::Terminate { holder, force } => {
                Some(self.render_terminate(window, cx, holder, *force))
            }
            Stage::EndAndDelete => Some(self.render_end_delete(window, cx)),
            Stage::Main => Some(self.render_lock_main(window, cx)),
        }
    }

    fn render_lock_main(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(dialog) = self.lock_dialog.as_ref() else {
            return div().into_any_element();
        };
        let scope = dialog.scope.clone();
        let name = dialog.path.file_name().map_or_else(
            || dialog.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let path_text = dialog.path.display().to_string();
        let is_dir = dialog.is_dir;
        let searching = dialog.searching;
        let advanced = dialog.advanced;
        let report = dialog.report.clone();
        let status = dialog.status.clone();
        let mut panel = Dialog::new("lock-check", t!("lock.title").into_owned())
            .width(DialogWidth::Form)
            .message(t!("lock.message").into_owned())
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &LockDialogCancel, window, cx| {
                this.close_lock(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_lock(window, cx);
            }))
            .child(target_card(name, path_text, is_dir, searching, cx))
            .child(Self::holder_section(searching, report.as_ref(), cx));
        if let Some(status) = status {
            panel = panel.child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(status),
            );
        }
        if report.as_ref().is_some_and(|r| r.incomplete) {
            panel = panel.child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(t!("lock.incomplete").into_owned()),
            );
        }
        if report.as_ref().is_some_and(|r| r.supported && !r.elevated) {
            panel = panel.child(Self::admin_row(report.as_ref(), searching, cx));
        }
        if report
            .as_ref()
            .is_some_and(|r| r.supported && r.holders.iter().any(|h| !h.is_self && !h.is_system))
        {
            panel = panel.child(Self::advanced_row(advanced, searching, cx));
        }
        let can_delete = !searching
            && report
                .as_ref()
                .is_some_and(|r| r.holders.iter().any(|h| !h.is_self && !h.is_system));
        let close = Button::new("lock-close", t!("lock.close").into_owned())
            .key_stop()
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.close_lock(window, cx)));
        let panel = if can_delete {
            panel.buttons(
                DialogButtons::new(
                    close,
                    Button::new("lock-end-delete", t!("lock.end_and_delete").into_owned())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ask_end_and_delete(cx);
                        })),
                )
                .danger(true),
            )
        } else {
            panel.buttons(close)
        };
        deferred(anchored().position(point(px(0.), px(0.))).child(panel))
            .with_priority(2)
            .into_any_element()
    }

    fn holder_section(
        searching: bool,
        report: Option<&LockReport>,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        if searching && report.is_none() {
            return div()
                .text_color(theme::text_muted())
                .child(t!("lock.searching").into_owned())
                .into_any_element();
        }
        let Some(report) = report else {
            return div().into_any_element();
        };
        if !report.supported {
            return div()
                .text_color(theme::text_muted())
                .child(t!("lock.unsupported").into_owned())
                .into_any_element();
        }
        if report.holders.is_empty() {
            return div()
                .p(theme::s_12())
                .rounded(theme::r_8())
                .border_1()
                .border_color(theme::line())
                .text_color(theme::text_muted())
                .child(t!("lock.empty").into_owned())
                .into_any_element();
        }
        let count = report.holders.len();
        div()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(t!("lock.holders", count = count).into_owned()),
            )
            .children(
                report
                    .holders
                    .iter()
                    .take(12)
                    .map(|h| holder_row(h, searching, cx)),
            )
            .when(count > 12, |section| {
                section.child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(t!("lock.more_holders", count = count - 12).into_owned()),
                )
            })
            .into_any_element()
    }

    fn admin_row(
        report: Option<&LockReport>,
        searching: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let available = report.is_some_and(|r| r.admin_available);
        div()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .text_size(theme::fs_12())
            .text_color(theme::text_muted())
            .child(
                svg()
                    .path(Icon::Info.path())
                    .size(theme::icon())
                    .text_color(theme::text_subtle()),
            )
            .child(t!("lock.admin_hint").into_owned())
            .child(
                Button::new("lock-admin", t!("lock.admin_search").into_owned())
                    .variant(ButtonVariant::Subtle)
                    .disabled(!available || searching)
                    .key_stop()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| this.admin_lock_search(cx)),
                    ),
            )
            .into_any_element()
    }

    fn advanced_row(open: bool, searching: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .child(
                Button::new("lock-advanced", t!("lock.advanced").into_owned())
                    .variant(ButtonVariant::Subtle)
                    .icon(if open {
                        Icon::ArrowDown
                    } else {
                        Icon::ChevronRight
                    })
                    .key_stop()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(dialog) = this.lock_dialog.as_mut() {
                            dialog.advanced = !dialog.advanced;
                        }
                        cx.notify();
                    })),
            )
            .when(open, |row| {
                row.child(
                    div()
                        .p(theme::s_12())
                        .rounded(theme::r_8())
                        .bg(theme::danger_surface())
                        .flex()
                        .flex_col()
                        .gap(theme::s_8())
                        .child(
                            div()
                                .text_color(theme::danger())
                                .child(t!("lock.force_title").into_owned()),
                        )
                        .child(
                            div()
                                .text_size(theme::fs_12())
                                .text_color(theme::text_muted())
                                .child(t!("lock.force_body").into_owned()),
                        )
                        .child(
                            Button::new("lock-force", t!("lock.force_close").into_owned())
                                .variant(ButtonVariant::Danger)
                                .size(ButtonSize::Regular)
                                .disabled(searching)
                                .key_stop()
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.force_close_handles(cx);
                                })),
                        ),
                )
            })
            .into_any_element()
    }

    fn render_blocked(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(dialog) = self.lock_dialog.as_ref() else {
            return div().into_any_element();
        };
        let Some(blocked) = dialog.blocked.as_ref() else {
            return div().into_any_element();
        };
        let scope = dialog.scope.clone();
        let title = t!(blocked.title_key).into_owned();
        let body = blocked.body.clone();
        let holders = blocked.holders.clone();
        let panel = Dialog::new("lock-blocked", title)
            .width(DialogWidth::Form)
            .alert(true)
            .message(body)
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &LockDialogCancel, window, cx| {
                this.close_lock(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_lock(window, cx);
            }))
            .child(
                div()
                    .text_color(theme::text())
                    .child(t!("lock.blocked_lead").into_owned()),
            )
            .children(holders.iter().map(holder_row_static))
            .buttons(DialogButtons::new(
                Button::new("lock-blocked-cancel", t!("confirm.cancel").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.close_lock(window, cx)),
                ),
                Button::new("lock-blocked-open", t!("lock.open_check").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.open_lock_from_blocked(cx)),
                ),
            ));
        deferred(anchored().position(point(px(0.), px(0.))).child(panel))
            .with_priority(2)
            .into_any_element()
    }

    fn render_terminate(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
        holder: &LockHolder,
        force: bool,
    ) -> gpui::AnyElement {
        let Some(dialog) = self.lock_dialog.as_ref() else {
            return div().into_any_element();
        };
        let scope = dialog.scope.clone();
        let app = holder.app.clone();
        let body = if force {
            t!("lock.force_needed").into_owned()
        } else {
            t!("lock.unsaved_body", app = app).into_owned()
        };
        let ok = t!("lock.unsaved_ok");
        let panel = Dialog::new("lock-end", t!("lock.unsaved_title").into_owned())
            .alert(true)
            .message(body)
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &LockDialogCancel, _, cx| {
                if let Some(dialog) = this.lock_dialog.as_mut() {
                    dialog.stage = Stage::Main;
                    dialog.take_focus = true;
                }
                cx.notify();
            }))
            .child(
                div()
                    .text_color(theme::danger())
                    .child(t!("lock.unsaved_red").into_owned()),
            )
            .child(holder_row_static(holder))
            .buttons(
                DialogButtons::new(
                    Button::new("lock-end-cancel", t!("confirm.cancel").into_owned()).on_click(
                        cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(dialog) = this.lock_dialog.as_mut() {
                                dialog.stage = Stage::Main;
                                dialog.take_focus = true;
                            }
                            cx.notify();
                        }),
                    ),
                    Button::new("lock-end-ok", ok.into_owned()).on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| this.confirm_end_holder(force, cx),
                    )),
                )
                .danger(true),
            );
        deferred(anchored().position(point(px(0.), px(0.))).child(panel))
            .with_priority(2)
            .into_any_element()
    }

    fn render_end_delete(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(dialog) = self.lock_dialog.as_ref() else {
            return div().into_any_element();
        };
        let scope = dialog.scope.clone();
        let holders = dialog
            .report
            .as_ref()
            .map_or_else(Vec::new, |r| r.holders.clone());
        let name = dialog
            .path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let panel = Dialog::new(
            "lock-end-delete",
            t!("lock.delete_confirm_title").into_owned(),
        )
        .alert(true)
        .message(t!("lock.delete_confirm").into_owned())
        .viewport(window.viewport_size())
        .focus_scope(&scope)
        .key_context(CONTEXT)
        .on_action(cx.listener(|this, _: &LockDialogCancel, _, cx| {
            if let Some(dialog) = this.lock_dialog.as_mut() {
                dialog.stage = Stage::Main;
                dialog.take_focus = true;
            }
            cx.notify();
        }))
        .child(
            div()
                .text_color(theme::danger())
                .child(t!("lock.unsaved_red").into_owned()),
        )
        .child(div().child(name))
        .children(holders.iter().map(holder_row_static))
        .buttons(
            DialogButtons::new(
                Button::new("lock-del-cancel", t!("confirm.cancel").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(dialog) = this.lock_dialog.as_mut() {
                            dialog.stage = Stage::Main;
                            dialog.take_focus = true;
                        }
                        cx.notify();
                    }),
                ),
                Button::new("lock-del-ok", t!("lock.end_and_delete").into_owned()).on_click(
                    cx.listener(|this, _: &ClickEvent, _, cx| this.confirm_end_and_delete(cx)),
                ),
            )
            .danger(true),
        );
        deferred(anchored().position(point(px(0.), px(0.))).child(panel))
            .with_priority(2)
            .into_any_element()
    }
}

/// The failure's holders as the dialog lists them, before a full scan fills the rest in.
fn lock_holders(path: &Path, holders: &[crate::platform::types::Holder]) -> Vec<LockHolder> {
    holders
        .iter()
        .map(|h| LockHolder {
            app: h.app.clone(),
            exe: String::new(),
            pid: h.pid,
            created: 0,
            user: String::new(),
            locked_path: path.to_path_buf(),
            is_self: h.pid == std::process::id(),
            is_system: false,
            handles: Vec::new(),
        })
        .collect()
}

fn target_card(
    name: String,
    path: String,
    is_dir: bool,
    searching: bool,
    cx: &mut Context<Explorer>,
) -> gpui::Div {
    let icon = if is_dir { Icon::Folder } else { Icon::FileExt };
    div()
        .p(theme::s_12())
        .rounded(theme::r_8())
        .border_1()
        .border_color(theme::line())
        .flex()
        .items_center()
        .gap(theme::s_12())
        .child(
            svg()
                .path(icon.path())
                .size(theme::icon())
                .text_color(theme::text_muted()),
        )
        .child(
            div().flex_1().min_w_0().child(div().child(name)).child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .text_ellipsis()
                    .child(path),
            ),
        )
        .child(
            Button::new("lock-refresh", t!("lock.refresh").into_owned())
                .icon(Icon::Refresh)
                .variant(ButtonVariant::Standard)
                .size(ButtonSize::Regular)
                .disabled(searching)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.refresh_lock(cx))),
        )
}

fn holder_row(holder: &LockHolder, searching: bool, cx: &mut Context<Explorer>) -> gpui::Div {
    let pid = holder.pid;
    let self_row = holder.is_self;
    let system = holder.is_system && !holder.is_self;
    let label = if self_row {
        t!("lock.close_preview")
    } else {
        t!("lock.end_task")
    };
    holder_card(holder).child(
        Button::new(("lock-row", pid), label.into_owned())
            .variant(if system {
                ButtonVariant::Standard
            } else {
                ButtonVariant::Primary
            })
            .size(ButtonSize::Regular)
            .disabled(system || searching)
            .key_stop()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.ask_end_holder(pid, cx);
            })),
    )
}

fn holder_row_static(holder: &LockHolder) -> gpui::Div {
    holder_card(holder)
}

fn holder_card(holder: &LockHolder) -> gpui::Div {
    let letter = holder
        .app
        .chars()
        .next()
        .map_or_else(|| "?".into(), |c| c.to_uppercase().to_string());
    let user = if holder.user.is_empty() {
        t!("lock.user_unknown").into_owned()
    } else {
        holder.user.clone()
    };
    let locked = holder
        .locked_path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    div()
        .p(theme::s_12())
        .rounded(theme::r_8())
        .border_1()
        .border_color(theme::line())
        .flex()
        .items_center()
        .gap(theme::s_12())
        .child(
            div()
                .size(theme::s_32())
                .rounded(theme::r_8())
                .bg(theme::signal_wash())
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::signal())
                .child(letter),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().child(holder.app.clone()))
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(
                            t!("lock.meta", exe = holder.exe, pid = holder.pid, user = user)
                                .into_owned(),
                        ),
                )
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_subtle())
                        .text_ellipsis()
                        .child(locked),
                ),
        )
}

fn lock_error_text(err: &LockActionError) -> String {
    match err {
        LockActionError::Unsupported => t!("lock.unsupported").into_owned(),
        LockActionError::Protected => t!("lock.protected").into_owned(),
        LockActionError::Stale => t!("lock.stale").into_owned(),
        LockActionError::StillRunning => t!("lock.force_needed").into_owned(),
        LockActionError::Failed(_) => t!("lock.failed").into_owned(),
    }
}

/// One command-line argument, quoted so a trailing backslash (a drive root) cannot
/// escape the closing quote and change what the elevated helper receives.
#[cfg(windows)]
fn quote_arg(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    let mut backslashes = 0usize;
    for ch in text.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                quoted.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                quoted.extend(std::iter::repeat_n('\\', backslashes));
                backslashes = 0;
                quoted.push(ch);
            }
        }
    }
    quoted.extend(std::iter::repeat_n('\\', backslashes * 2));
    quoted.push('"');
    quoted
}

/// Elevated re-search through the existing UAC helper. Unavailable when the exe cannot be
/// started elevated.
fn admin_search(path: &Path) -> LockReport {
    #[cfg(windows)]
    {
        let Ok(exe) = std::env::current_exe() else {
            let mut report = lock_check::check(path);
            report.admin_available = false;
            return report;
        };
        let dir = std::env::temp_dir();
        // Unpredictable name: the elevated helper creates the file with create_new, so a
        // planted link at a guessed path cannot redirect an elevated write.
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let out = dir.join(format!("tetra-lock-{}-{stamp}.json", std::process::id()));
        let args = format!(
            "{} {} {}",
            lock_check::ELEVATED_ARG,
            quote_arg(&out.to_string_lossy()),
            quote_arg(&path.to_string_lossy())
        );
        if matches!(crate::platform::sys::run_elevated(&exe, &args), Ok(0)) {
            let report = lock_check::read_report(&out);
            let _ = std::fs::remove_file(&out);
            match report {
                Ok(mut report) if report.path == path => {
                    // The helper marked itself, not this process, as Tetra; and a
                    // report file in the temp folder is not trusted beyond shape.
                    report.holders.truncate(256);
                    for holder in &mut report.holders {
                        holder.handles.truncate(1024);
                        holder.is_self = holder.pid == std::process::id();
                        holder.is_system =
                            lock_check::is_protected(holder.pid, &holder.exe, holder.is_self);
                    }
                    report
                }
                _ => {
                    let mut report = lock_check::check(path);
                    report.admin_available = false;
                    report
                }
            }
        } else {
            let mut report = lock_check::check(path);
            report.admin_available = false;
            report
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        let mut report = LockReport::unsupported(path.to_path_buf());
        report.admin_available = false;
        report
    }
}

#[cfg(test)]
impl Explorer {
    /// Opens the lock-check dialog with a prepared report, for keyboard-reach tests.
    pub(crate) fn seed_lock_check_for_test(
        &mut self,
        path: PathBuf,
        holders: Vec<LockHolder>,
        cx: &mut Context<Self>,
    ) {
        self.begin_lock(path.clone(), None, None, cx);
        if let Some(dialog) = self.lock_dialog.as_mut() {
            dialog.searching = false;
            dialog.report = Some(LockReport {
                path,
                holders,
                elevated: false,
                admin_available: true,
                supported: true,
                incomplete: false,
            });
        }
    }

    /// Opens the in-use warning, for keyboard-reach tests.
    pub(crate) fn seed_lock_blocked_for_test(
        &mut self,
        path: PathBuf,
        holders: Vec<LockHolder>,
        cx: &mut Context<Self>,
    ) {
        self.offer_lock_failure(
            path.clone(),
            "lock.delete_blocked_title",
            t!(
                "lock.delete_blocked",
                name = "a.txt",
                kind = t!("lock.kind_file")
            )
            .into_owned(),
            holders,
            LockRetry::Delete {
                paths: vec![path],
                recycle: true,
            },
            cx,
        );
    }

    /// Opens the end-task confirm, for keyboard-reach tests.
    pub(crate) fn seed_lock_terminate_for_test(&mut self, cx: &mut Context<Self>) {
        if let Some(holder) = self
            .lock_dialog
            .as_ref()
            .and_then(|d| d.report.as_ref())
            .and_then(|r| r.holders.first().cloned())
        {
            if let Some(dialog) = self.lock_dialog.as_mut() {
                dialog.stage = Stage::Terminate {
                    holder,
                    force: false,
                };
                dialog.take_focus = true;
            }
            cx.notify();
        }
    }

    /// Opens the end-and-delete confirm, for keyboard-reach tests.
    pub(crate) fn seed_lock_end_delete_for_test(&mut self, cx: &mut Context<Self>) {
        self.ask_end_and_delete(cx);
    }
}

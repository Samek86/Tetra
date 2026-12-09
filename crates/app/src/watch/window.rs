//! The folder watch window: the note, the three add buttons, the table and the footer.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use gpui::{
    AnyElement, App, Context, FocusHandle, Focusable, IntoElement, Render, Window,
    WindowControlArea, div, prelude::*, svg,
};
use rust_i18n::t;

use super::model::{ChangeKind, Row, Status, status_color};
use super::store::{Banner, WatchStore};
use super::{CONTEXT, CloseWatch, NextStop, PrevStop};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, Checkbox};
use crate::explorer::caption_buttons;
use crate::theme::{self, UiFont as _};

pub(crate) struct WatchWindow {
    focus: FocusHandle,
    store: gpui::Entity<WatchStore>,
}

impl WatchWindow {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let store = WatchStore::global(cx);
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        Self { focus, store }
    }

    fn close(&mut self, _: &CloseWatch, window: &mut Window, cx: &mut Context<Self>) {
        self.store.update(cx, |store, _| store.clear_window());
        window.remove_window();
    }
}

impl Focusable for WatchWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for WatchWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // This window's own frame: a screen reader names it from here, not from the window
        // drawn before it. The name is stored only while a client is attached.
        crate::a11y::sync(window);
        let rows = self.store.read(cx).rows();
        let banner = self.store.read(cx).banner();
        let watching = self.store.read(cx).watching();
        let count = rows.len();
        div()
            .id("folder-watch")
            .a11y_lazy(gpui::Role::Dialog, || t!("watch.title").into_owned())
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .on_action(|_: &NextStop, window, cx| window.focus_next(cx))
            .on_action(|_: &PrevStop, window, cx| window.focus_prev(cx))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(title_bar(window))
            .child(body(rows, banner, count, watching, cx))
    }
}

fn title_bar(window: &Window) -> AnyElement {
    div()
        .flex_none()
        .h(theme::s_16() + theme::s_16() + theme::s_8())
        .flex()
        .items_center()
        .child(
            div()
                .id("watch-titlebar")
                .window_control_area(WindowControlArea::Drag)
                .flex_1()
                .h_full()
                .px(theme::s_16())
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(
                    svg()
                        .path(Icon::Clock.path())
                        .size(theme::icon())
                        .flex_none()
                        .text_color(theme::text_muted()),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::fs_13())
                        .text_color(theme::text_muted())
                        .child(t!("watch.title").into_owned()),
                ),
        )
        .child(div().pr(theme::s_8()).child(caption_buttons(window)))
        .into_any_element()
}

fn body(
    rows: Vec<Row>,
    banner: Option<Banner>,
    count: usize,
    watching: usize,
    cx: &mut Context<WatchWindow>,
) -> AnyElement {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .px(theme::s_16())
        .pb(theme::s_8())
        .gap(theme::s_8())
        .child(hint())
        .child(buttons(cx))
        .children(banner.map(banner_line))
        .child(table(rows, cx))
        .child(footer(count, watching))
        .into_any_element()
}

fn hint() -> AnyElement {
    div()
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .child(t!("watch.hint").into_owned())
        .into_any_element()
}

fn buttons(cx: &mut Context<WatchWindow>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .gap(theme::s_8())
        .child(add_button(
            "watch-add-folder",
            t!("watch.add_folder").into_owned(),
            ButtonVariant::Primary,
            cx,
            false,
        ))
        .child(add_button(
            "watch-add-file",
            t!("watch.add_file").into_owned(),
            ButtonVariant::Standard,
            cx,
            true,
        ))
        .child(
            Button::new("watch-add-pane", t!("watch.add_pane").into_owned())
                .variant(ButtonVariant::Standard)
                .size(ButtonSize::Small)
                .key_stop()
                .on_click(cx.listener(|this, _, _, cx| {
                    let folder = current_pane(cx);
                    this.store.update(cx, |store, cx| match folder {
                        Some(path) => store.add_folder(&path.to_string_lossy(), cx),
                        None => store.add_probed("", crate::watch::model::Probe::File, false, cx),
                    });
                })),
        )
        .into_any_element()
}

fn add_button(
    id: &'static str,
    label: String,
    variant: ButtonVariant,
    cx: &mut Context<WatchWindow>,
    file: bool,
) -> AnyElement {
    Button::new(id, label)
        .variant(variant)
        .size(ButtonSize::Small)
        .key_stop()
        .on_click(cx.listener(move |_this, _, window, cx| {
            let owner = crate::shell::window_ref(window);
            let request = pick_request(file);
            let (tx, rx) = flume::bounded::<Vec<(String, super::model::Probe)>>(1);
            crate::platform::spawn_thread("watch-pick", move || {
                let picked =
                    crate::platform::folder_watch::pick(&request, owner).unwrap_or_default();
                let probed: Vec<(String, crate::watch::model::Probe)> = picked
                    .iter()
                    .map(|path| {
                        let text = path.display().to_string();
                        let probe = crate::platform::folder_watch::classify(&text);
                        (text, probe)
                    })
                    .collect();
                let _ = tx.send(probed);
            });
            let file = file;
            cx.spawn(async move |this, cx| {
                let Ok(probed) = rx.recv_async().await else {
                    return;
                };
                let _ = this.update(cx, |this, cx| {
                    this.store.update(cx, |store, cx| {
                        if probed.is_empty() {
                            return;
                        }
                        for (path, probe) in probed {
                            store.add_probed(&path, probe, file, cx);
                        }
                    });
                });
            })
            .detach();
        }))
        .into_any_element()
}

fn pick_request(file: bool) -> crate::shell::PickRequest {
    if file {
        crate::shell::PickRequest {
            title: t!("watch.pick_file").into_owned(),
            filter_name: t!("watch.pick_file").into_owned(),
            patterns: "*.*".to_owned(),
            folder: None,
            folders: false,
            many: true,
        }
    } else {
        crate::shell::PickRequest {
            title: t!("watch.pick_folder").into_owned(),
            filter_name: String::new(),
            patterns: String::new(),
            folder: None,
            folders: true,
            many: true,
        }
    }
}

fn current_pane(cx: &mut App) -> Option<std::path::PathBuf> {
    let window = crate::app_windows::last_window(cx)?;
    window
        .update(cx, |workspace, _, cx| workspace.watchable_folder(cx))
        .ok()
        .flatten()
}

fn banner_line(banner: Banner) -> AnyElement {
    let text = match banner {
        Banner::NotFolder => t!("watch.not_folder"),
        Banner::Missing => t!("watch.missing_folder"),
        Banner::Dup => t!("watch.already"),
        Banner::Limit => t!("watch.limit", n = crate::watch::model::MAX_WATCHES),
        Banner::NotFile => t!("watch.not_file"),
        Banner::FileMissing => t!("watch.file_missing"),
        Banner::AlreadyFile => t!("watch.already_file"),
    };
    div()
        .id("watch-banner")
        .a11y_live(gpui::Role::Alert, text.clone().into_owned())
        .text_size(theme::fs_12())
        .text_color(theme::danger())
        .child(text.into_owned())
        .into_any_element()
}

fn table(rows: Vec<Row>, cx: &mut Context<WatchWindow>) -> AnyElement {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(header())
        .child(if rows.is_empty() {
            div()
                .id("watch-empty")
                .py(theme::s_16())
                .text_size(theme::fs_13())
                .text_color(theme::text_muted())
                .child(t!("watch.empty").into_owned())
                .into_any_element()
        } else {
            div()
                .id("watch-rows")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .children(rows.into_iter().map(|row| watch_row(row, cx)))
                .into_any_element()
        })
        .into_any_element()
}

fn header() -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_8())
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .child(cell(t!("col.name").into_owned(), true))
        .child(cell(t!("watch.path").into_owned(), true))
        .child(fixed(t!("watch.sub").into_owned(), 88.))
        .child(fixed(t!("watch.status").into_owned(), 96.))
        .child(cell(t!("watch.last").into_owned(), true))
        .child(fixed(t!("watch.actions").into_owned(), 148.))
        .into_any_element()
}

fn watch_row(row: Row, cx: &mut Context<WatchWindow>) -> AnyElement {
    let id = row.id;
    let tint = theme::tab_row_tint(status_color(row.status, theme::is_dark()));
    div()
        .id(gpui::SharedString::from(format!("watch-row-{id}")))
        .flex()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_8())
        .py(theme::s_4())
        .rounded(theme::r_8())
        .when(row.paused, |el| el.bg(tint))
        .child(name_cell(id, super::model::leaf_name(&row.path)))
        .child(cell(super::model::parent_of(&row.path), true))
        .child(sub_cell(&row, cx))
        .child(fixed(status_label(row.status), 96.).text_color(status_rgb(row.status)))
        .child(cell(last_text(&row), true))
        .child(actions(id, row.paused, cx))
        .into_any_element()
}

fn sub_cell(row: &Row, cx: &mut Context<WatchWindow>) -> AnyElement {
    let id = row.id;
    let on = row.subfolders;
    let view = cx.entity();
    div()
        .w(gpui::px(88.))
        .flex_none()
        .child(if row.file {
            div().into_any_element()
        } else {
            Checkbox::new(
                format!("watch-sub-{id}"),
                t!("watch.include").into_owned(),
                on,
            )
            .key_stop()
            .on_toggle(move |_, _, cx| {
                view.update(cx, |this, cx| {
                    this.store
                        .update(cx, |store, cx| store.toggle_subfolders(id, cx));
                });
            })
            .into_any_element()
        })
        .into_any_element()
}

fn actions(id: u64, paused: bool, cx: &mut Context<WatchWindow>) -> AnyElement {
    let run = if paused {
        t!("watch.resume")
    } else {
        t!("watch.stop")
    };
    div()
        .w(gpui::px(148.))
        .flex_none()
        .flex()
        .gap(theme::s_4())
        .child(
            Button::new(format!("watch-run-{id}"), run.into_owned())
                .size(ButtonSize::Small)
                .key_stop()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |store, cx| store.toggle_run(id, cx));
                })),
        )
        .child(
            Button::new(format!("watch-delete-{id}"), t!("menu.delete").into_owned())
                .variant(ButtonVariant::Danger)
                .size(ButtonSize::Small)
                .key_stop()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.store.update(cx, |store, cx| store.delete(id, cx));
                })),
        )
        .into_any_element()
}

fn name_cell(id: u64, text: String) -> AnyElement {
    let spoken = text.clone();
    div()
        .id(gpui::SharedString::from(format!("watch-name-{id}")))
        .flex_1()
        .min_w_0()
        .truncate()
        .a11y_text(move || spoken)
        .child(text)
        .into_any_element()
}

fn footer(count: usize, watching: usize) -> AnyElement {
    let summary = t!("watch.summary", n = count, w = watching).into_owned();
    let while_open = t!("watch.while_open").into_owned();
    let summary_spoken = summary.clone();
    let while_spoken = while_open.clone();
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme::s_8())
        .pt(theme::s_4())
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .child(
            div()
                .id("watch-summary")
                .a11y_text(move || summary_spoken)
                .child(summary),
        )
        .child(
            div()
                .id("watch-while")
                .a11y_text(move || while_spoken)
                .child(while_open),
        )
        .into_any_element()
}

fn cell(text: String, grow: bool) -> gpui::Div {
    div()
        .when(grow, |cell| cell.flex_1().min_w_0())
        .truncate()
        .child(text)
}

fn fixed(text: String, width: f32) -> gpui::Div {
    div().w(gpui::px(width)).flex_none().truncate().child(text)
}

fn status_rgb(status: Status) -> gpui::Rgba {
    theme::tab_swatch(status_color(status, theme::is_dark()))
}

pub(crate) fn status_label(status: Status) -> String {
    match status {
        Status::Watching => t!("watch.watching"),
        Status::Paused => t!("watch.paused"),
        Status::Missing => t!("watch.missing"),
        Status::Failed => t!("watch.failed"),
    }
    .into_owned()
}

pub(crate) fn kind_label(kind: ChangeKind) -> String {
    match kind {
        ChangeKind::Added => t!("watch.added"),
        ChangeKind::Removed => t!("watch.removed"),
        ChangeKind::Modified => t!("watch.modified"),
        ChangeKind::Renamed => t!("watch.renamed"),
    }
    .into_owned()
}

fn last_text(row: &Row) -> String {
    let (Some(ms), Some(kind)) = (row.last_ms, row.last_kind) else {
        if row.status == Status::Missing {
            return "—".to_owned();
        }
        return t!("watch.no_change").into_owned();
    };
    let when = crate::platform::folder_watch::format_local(ms);
    let kind_s = kind_label(kind);
    let name = row.last_name.clone().unwrap_or_default();
    match (when.is_empty(), name.is_empty()) {
        (true, true) => kind_s,
        (true, false) => format!("{name} {kind_s}"),
        (false, true) => format!("{when} · {kind_s}"),
        (false, false) => format!("{when} · {name} {kind_s}"),
    }
}

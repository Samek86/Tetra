//! The batch rename window: the plan on the left, every new name on the right.

use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Subscription, Window,
    WindowControlArea, div, prelude::*,
};
use rust_i18n::t;

use super::model::{self, CaseMode, Issue, NumberWhere, Plan, Row, Source};
use super::{ApplyRename, CONTEXT, CloseRename};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, Checkbox};
use crate::explorer::caption_buttons;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, UiFont as _};

#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is its own switch on the preview"
)]
pub(crate) struct RenameWindow {
    focus: FocusHandle,
    dir: PathBuf,
    items: Vec<Source>,
    existing: HashSet<String>,
    today: i64,
    template: Entity<TextInput>,
    find: Entity<TextInput>,
    replace: Entity<TextInput>,
    start: Entity<TextInput>,
    step: Entity<TextInput>,
    pad: Entity<TextInput>,
    filter: Entity<TextInput>,
    case_mode: CaseMode,
    case_sensitive: bool,
    keep_ext: bool,
    number: bool,
    where_num: NumberWhere,
    skip_taken: bool,
    rows: Vec<Row>,
    _subs: Vec<Subscription>,
}

impl RenameWindow {
    pub(crate) fn new(
        dir: PathBuf,
        items: Vec<Source>,
        existing: HashSet<String>,
        today: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        let template = cx.new(|cx| TextInput::new("{name}", cx).key_stop());
        template.update(cx, |input, cx| input.set_text("{name}", cx));
        let find = cx.new(|cx| TextInput::new(t!("rename.find").into_owned(), cx).key_stop());
        let replace = cx.new(|cx| TextInput::new(t!("rename.replace").into_owned(), cx).key_stop());
        let start = cx.new(|cx| TextInput::new("1", cx).key_stop());
        start.update(cx, |input, cx| input.set_text("1", cx));
        let step = cx.new(|cx| TextInput::new("1", cx).key_stop());
        step.update(cx, |input, cx| input.set_text("1", cx));
        let pad = cx.new(|cx| TextInput::new("0", cx).key_stop());
        pad.update(cx, |input, cx| input.set_text("0", cx));
        let filter = cx.new(|cx| TextInput::new(t!("rename.filter").into_owned(), cx).key_stop());
        let mut subs = Vec::new();
        for input in [&template, &find, &replace, &start, &step, &pad, &filter] {
            subs.push(cx.subscribe(input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Changed) {
                    this.refresh(cx);
                }
            }));
        }
        let mut this = Self {
            focus,
            dir,
            items,
            existing,
            today,
            template,
            find,
            replace,
            start,
            step,
            pad,
            filter,
            case_mode: CaseMode::Keep,
            case_sensitive: false,
            keep_ext: true,
            number: false,
            where_num: NumberWhere::Suffix,
            skip_taken: true,
            rows: Vec::new(),
            _subs: subs,
        };
        this.refresh(cx);
        window.focus(&this.template.focus_handle(cx), cx);
        this
    }

    pub(crate) fn load(
        &mut self,
        dir: PathBuf,
        items: Vec<Source>,
        existing: HashSet<String>,
        today: i64,
        cx: &mut Context<Self>,
    ) {
        self.dir = dir;
        self.items = items;
        self.existing = existing;
        self.today = today;
        self.refresh(cx);
    }

    #[expect(
        clippy::unused_self,
        reason = "Escape is delivered as a method on the open window"
    )]
    fn close(&mut self, _: &CloseRename, window: &mut Window, cx: &mut Context<Self>) {
        window.remove_window();
        cx.notify();
    }

    fn plan(&self, cx: &App) -> Plan {
        let number = |input: &Entity<TextInput>, fallback: i64| {
            input
                .read(cx)
                .text()
                .trim()
                .parse::<i64>()
                .unwrap_or(fallback)
        };
        Plan {
            template: {
                let text = self.template.read(cx).text().to_owned();
                if text.is_empty() {
                    "{name}".into()
                } else {
                    text
                }
            },
            find: self.find.read(cx).text().to_owned(),
            replace: self.replace.read(cx).text().to_owned(),
            case_sensitive: self.case_sensitive,
            case_mode: self.case_mode,
            number: self.number,
            start: number(&self.start, 1),
            step: number(&self.step, 1),
            pad: self
                .pad
                .read(cx)
                .text()
                .trim()
                .parse::<u8>()
                .unwrap_or(0)
                .min(8),
            where_num: self.where_num,
            keep_ext: self.keep_ext,
            skip_taken: self.skip_taken,
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.rows = model::preview(&self.plan(cx), &self.items, &self.existing, self.today);
        cx.notify();
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pairs: Vec<(PathBuf, String)> = model::applicable(&self.rows)
            .into_iter()
            .map(|(old, new)| (self.dir.join(old), new))
            .collect();
        if pairs.is_empty() {
            return;
        }
        let Some(host) = crate::app_windows::last_window(cx) else {
            return;
        };
        let _ = host.update(cx, |workspace, _, cx| {
            workspace.active_view().update(cx, |explorer, cx| {
                explorer.apply_batch_rename(pairs, cx);
            });
        });
        self.close(&CloseRename, window, cx);
    }
}

impl Focusable for RenameWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for RenameWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        let blocked = self
            .rows
            .iter()
            .any(|row| row.changed && row.issue.is_some());
        let ready = self
            .rows
            .iter()
            .filter(|row| row.changed && row.issue.is_none())
            .count();
        let problems = self.rows.iter().filter(|row| row.issue.is_some()).count();
        let query = self.filter.read(cx).text().to_lowercase();
        div()
            .id("batch-rename")
            .a11y_lazy(gpui::Role::Dialog, || t!("rename.title").into_owned())
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(|this, _: &ApplyRename, window, cx| {
                if this
                    .rows
                    .iter()
                    .any(|row| row.changed && row.issue.is_some())
                {
                    return;
                }
                this.apply(window, cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(title_bar(window))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.controls(cx))
                    .child(self.preview(&query)),
            )
            .child(footer(ready, problems, blocked, cx))
    }
}

impl RenameWindow {
    fn controls(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        div()
            .id("rename-controls")
            .w(crate::theme::scaled_px(320.))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .p(theme::s_16())
            .border_r_1()
            .border_color(theme::line())
            .child(label(t!("rename.template")))
            .child(self.template.clone())
            .child(hint(t!("rename.tokens")))
            .child(label(t!("rename.find")))
            .child(self.find.clone())
            .child(label(t!("rename.replace")))
            .child(self.replace.clone())
            .child(check(
                "rename-case-sensitive",
                t!("rename.case_sensitive"),
                self.case_sensitive,
                cx,
                |this, cx| {
                    this.case_sensitive = !this.case_sensitive;
                    this.refresh(cx);
                },
            ))
            .child(label(t!("rename.case")))
            .child(case_row(self.case_mode, cx))
            .child(check(
                "rename-keep-ext",
                t!("rename.keep_ext"),
                self.keep_ext,
                cx,
                |this, cx| {
                    this.keep_ext = !this.keep_ext;
                    this.refresh(cx);
                },
            ))
            .child(check(
                "rename-number",
                t!("rename.number"),
                self.number,
                cx,
                |this, cx| {
                    this.number = !this.number;
                    this.refresh(cx);
                },
            ))
            .child(
                div()
                    .flex()
                    .gap(theme::s_8())
                    .child(num_field(t!("rename.start"), self.start.clone()))
                    .child(num_field(t!("rename.step"), self.step.clone()))
                    .child(num_field(t!("rename.pad"), self.pad.clone())),
            )
            .child(where_row(self.where_num, cx))
            .child(check(
                "rename-skip",
                t!("rename.skip_taken"),
                self.skip_taken,
                cx,
                |this, cx| {
                    this.skip_taken = !this.skip_taken;
                    this.refresh(cx);
                },
            ))
            .into_any_element()
    }

    fn preview(&self, query: &str) -> gpui::AnyElement {
        let rows = self.rows.iter().filter(|row| {
            query.is_empty()
                || row.old_name.to_lowercase().contains(query)
                || row.new_name.to_lowercase().contains(query)
        });
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .p(theme::s_16())
            .gap(theme::s_8())
            .child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .truncate()
                    .child(self.dir.display().to_string()),
            )
            .child(self.filter.clone())
            .child(
                div()
                    .id("rename-rows")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .children(rows.map(preview_row)),
            )
            .into_any_element()
    }
}

fn title_bar(window: &Window) -> gpui::AnyElement {
    div()
        .flex_none()
        .h(theme::s_16() + theme::s_16() + theme::s_8())
        .flex()
        .items_center()
        .child(
            div()
                .id("rename-titlebar")
                .window_control_area(WindowControlArea::Drag)
                .flex_1()
                .h_full()
                .px(theme::s_16())
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(svg_icon(Icon::Rename))
                .child(t!("rename.title").into_owned()),
        )
        .child(div().pr(theme::s_8()).child(caption_buttons(window)))
        .into_any_element()
}

fn svg_icon(icon: Icon) -> gpui::Svg {
    gpui::svg()
        .path(icon.path())
        .size(theme::icon())
        .flex_none()
        .text_color(theme::text_muted())
}

fn label(text: std::borrow::Cow<'static, str>) -> gpui::AnyElement {
    div()
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .child(text.into_owned())
        .into_any_element()
}

fn hint(text: std::borrow::Cow<'static, str>) -> gpui::AnyElement {
    div()
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(text.into_owned())
        .into_any_element()
}

fn check(
    id: &'static str,
    text: std::borrow::Cow<'static, str>,
    on: bool,
    cx: &mut Context<RenameWindow>,
    toggle: impl Fn(&mut RenameWindow, &mut Context<RenameWindow>) + 'static,
) -> gpui::AnyElement {
    let view = cx.entity();
    Checkbox::new(id, text.into_owned(), on)
        .key_stop()
        .on_toggle(move |_, _, cx| {
            view.update(cx, |this, cx| toggle(this, cx));
        })
        .into_any_element()
}

fn num_field(
    caption: std::borrow::Cow<'static, str>,
    input: Entity<TextInput>,
) -> gpui::AnyElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(caption))
        .child(input)
        .into_any_element()
}

fn case_row(mode: CaseMode, cx: &mut Context<RenameWindow>) -> gpui::AnyElement {
    let modes = [
        (CaseMode::Keep, t!("rename.case_keep")),
        (CaseMode::Lower, t!("rename.case_lower")),
        (CaseMode::Upper, t!("rename.case_upper")),
        (CaseMode::Title, t!("rename.case_title")),
    ];
    div()
        .flex()
        .flex_wrap()
        .gap(theme::s_4())
        .children(modes.map(|(next, text)| {
            choice(text.into_owned(), mode == next, cx, move |this, cx| {
                this.case_mode = next;
                this.refresh(cx);
            })
        }))
        .into_any_element()
}

fn where_row(place: NumberWhere, cx: &mut Context<RenameWindow>) -> gpui::AnyElement {
    div()
        .flex()
        .gap(theme::s_4())
        .child(choice(
            t!("rename.prefix").into_owned(),
            place == NumberWhere::Prefix,
            cx,
            |this, cx| {
                this.where_num = NumberWhere::Prefix;
                this.refresh(cx);
            },
        ))
        .child(choice(
            t!("rename.suffix").into_owned(),
            place == NumberWhere::Suffix,
            cx,
            |this, cx| {
                this.where_num = NumberWhere::Suffix;
                this.refresh(cx);
            },
        ))
        .into_any_element()
}

fn choice(
    text: String,
    on: bool,
    cx: &mut Context<RenameWindow>,
    set: impl Fn(&mut RenameWindow, &mut Context<RenameWindow>) + 'static,
) -> gpui::AnyElement {
    div()
        .id(format!("rename-choice-{text}"))
        .px(theme::s_8())
        .h(theme::s_16() + theme::s_8())
        .flex()
        .items_center()
        .rounded(theme::r_8())
        .border_1()
        .border_color(if on { theme::signal() } else { theme::line() })
        .bg(if on {
            theme::signal_wash()
        } else {
            theme::surface()
        })
        .cursor_pointer()
        .child(text)
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, _, _, cx| set(this, cx)),
        )
        .into_any_element()
}

fn preview_row(row: &Row) -> gpui::AnyElement {
    let issue = row.issue.map(issue_text);
    div()
        .px(theme::s_8())
        .py(theme::s_4())
        .rounded(theme::r_8())
        .bg(if row.issue.is_some() {
            theme::danger_wash(false)
        } else {
            theme::paper()
        })
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(name_cell(&row.old_name, false, row.changed))
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::text_subtle())
                        .child("→"),
                )
                .child(name_cell(
                    &row.new_name,
                    row.changed && row.issue.is_none(),
                    row.changed,
                )),
        )
        .children(issue.map(|text| {
            div()
                .text_size(theme::fs_12())
                .text_color(theme::danger())
                .child(text)
        }))
        .into_any_element()
}

fn name_cell(text: &str, accent: bool, changed: bool) -> gpui::AnyElement {
    div()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_color(if accent {
            theme::signal()
        } else if changed {
            theme::text()
        } else {
            theme::text_muted()
        })
        .child(text.to_owned())
        .into_any_element()
}

fn issue_text(issue: Issue) -> String {
    match issue {
        Issue::Empty => t!("rename.issue_empty"),
        Issue::Invalid => t!("rename.issue_invalid"),
        Issue::Reserved => t!("rename.issue_reserved"),
        Issue::Trailing => t!("rename.issue_trailing"),
        Issue::TooLong => t!("rename.issue_long"),
        Issue::Duplicate => t!("rename.issue_duplicate"),
        Issue::Exists => t!("rename.issue_exists"),
        Issue::Cycle => t!("rename.issue_cycle"),
    }
    .into_owned()
}

fn footer(
    ready: usize,
    problems: usize,
    blocked: bool,
    cx: &mut Context<RenameWindow>,
) -> gpui::AnyElement {
    div()
        .flex_none()
        .px(theme::s_16())
        .py(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .border_t_1()
        .border_color(theme::line())
        .child(
            div()
                .flex_1()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("rename.summary", ready = ready, problems = problems).into_owned()),
        )
        .child(
            Button::new("rename-skip-apply", t!("rename.apply_clean").into_owned())
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Standard)
                .disabled(ready == 0)
                .key_stop()
                .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))),
        )
        .child(
            Button::new("rename-apply", t!("rename.apply").into_owned())
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Primary)
                .disabled(blocked || ready == 0)
                .key_stop()
                .on_click(cx.listener(|this, _, window, cx| {
                    if this
                        .rows
                        .iter()
                        .any(|row| row.changed && row.issue.is_some())
                    {
                        return;
                    }
                    this.apply(window, cx);
                })),
        )
        .into_any_element()
}

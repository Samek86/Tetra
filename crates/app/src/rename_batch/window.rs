//! The batch rename window: the plan as step cards on the left, every new name as a table on
//! the right. The controls are the shared ones (`crate::components`), so the window reads like
//! the settings pages in both themes.

use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, HighlightStyle, IntoElement, KeyDownEvent,
    Render, StyledText, Subscription, Window, WindowControlArea, div, prelude::*,
};
use rust_i18n::t;

use super::model::{self, CaseMode, Issue, NumberWhere, Plan, Row, Source};
use super::{ApplyRename, CONTEXT, CloseRename};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, Card, Checkbox, Segmented, Switch};
use crate::explorer::caption_buttons;
use crate::keynav::KeyStop as _;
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
    find_open: bool,
    only_problems: bool,
    rows: Vec<Row>,
    _subs: Vec<Subscription>,
}

impl RenameWindow {
    pub(crate) fn new(
        dir: PathBuf,
        items: Vec<Source>,
        existing: HashSet<String>,
        today: i64,
        preset: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        let start = preset.unwrap_or("{name}");
        let template = cx.new(|cx| TextInput::new(start, cx).key_stop());
        template.update(cx, |input, cx| input.set_text(start, cx));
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
            find_open: true,
            only_problems: false,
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
        preset: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if let Some(preset) = preset {
            self.template
                .update(cx, |input, cx| input.set_text(preset, cx));
        }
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

    /// Rows that would change and can, rows that stay, and rows a problem blocks.
    fn counts(&self) -> (usize, usize, usize) {
        let mut ready = 0;
        let mut same = 0;
        let mut problems = 0;
        for row in &self.rows {
            if !row.changed {
                same += 1;
            } else if row.issue.is_some() {
                problems += 1;
            } else {
                ready += 1;
            }
        }
        (ready, same, problems)
    }

    fn insert_token(&mut self, token: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.template.update(cx, |input, cx| {
            let range = input.selection();
            let text = input.text().to_owned();
            let next = format!("{}{token}{}", &text[..range.start], &text[range.end..]);
            let caret = range.start + token.len();
            input.replace_text(next, cx);
            input.select_range(caret..caret, cx);
        });
        window.focus(&self.template.focus_handle(cx), cx);
        self.refresh(cx);
    }

    fn set_template(&mut self, text: &'static str, cx: &mut Context<Self>) {
        self.template
            .update(cx, |input, cx| input.replace_text(text, cx));
        self.refresh(cx);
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
        let (ready, same, problems) = self.counts();
        let query = self.filter.read(cx).text().to_lowercase();
        div()
            .id("batch-rename")
            .a11y_lazy(gpui::Role::Dialog, || t!("rename.title").into_owned())
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(|this, _: &ApplyRename, window, cx| {
                if this.counts().2 > 0 {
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
            .child(self.title_bar(window))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.controls(cx))
                    .child(self.preview(&query, ready, same, problems, cx)),
            )
            .child(Self::footer(ready, problems, cx))
    }
}

impl RenameWindow {
    fn title_bar(&self, window: &Window) -> gpui::AnyElement {
        div()
            .flex_none()
            .h(theme::s_16() + theme::s_16() + theme::s_8())
            .flex()
            .items_center()
            .border_b_1()
            .border_color(theme::line())
            .child(
                div()
                    .id("rename-titlebar")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px(theme::s_16())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(svg_icon(Icon::Rename))
                    .child(
                        div()
                            .flex_none()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(t!("rename.title").into_owned()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_subtle())
                            .child(format!(
                                "{} — {}",
                                self.dir.display(),
                                t!("rename.selected", count = self.items.len())
                            )),
                    ),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }

    fn controls(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let template = self.template.read(cx).text().to_owned();
        let has_number = model::has_number_token(&template);
        div()
            .id("rename-controls")
            .w(theme::scaled_px(348.))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .px(theme::s_16())
            .pb(theme::s_16())
            .border_r_1()
            .border_color(theme::line())
            .child(self.pattern_section(&template, cx))
            .child(self.find_section(cx))
            .child(self.number_section(has_number, cx))
            .child(self.options_section(cx))
            .into_any_element()
    }

    fn pattern_section(&self, template: &str, cx: &mut Context<Self>) -> gpui::AnyElement {
        let tokens: [(&'static str, String); 5] = [
            ("{name}", t!("rename.token_name").into_owned()),
            ("{n}", t!("rename.token_number").into_owned()),
            ("{n:3}", "001".into()),
            ("{date}", t!("rename.token_date").into_owned()),
            ("{ext}", t!("rename.token_ext").into_owned()),
        ];
        let presets: [(&'static str, String); 3] = [
            ("{name}", t!("rename.preset_keep").into_owned()),
            ("{name} ({n})", t!("rename.preset_name_number").into_owned()),
            ("{date}_{name}", t!("rename.preset_date_name").into_owned()),
        ];
        section(
            1,
            t!("rename.step_pattern").into_owned(),
            div()
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .child(self.template.clone())
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(theme::s_6())
                        .children(tokens.map(|(token, gloss)| token_pill(token, gloss, cx))),
                )
                .child(div().flex().flex_wrap().gap(theme::s_6()).children(
                    presets.map(|(text, label)| preset_pill(text, label, template == text, cx)),
                ))
                .child(hint(t!("rename.date_hint"))),
        )
    }

    fn find_section(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let open = self.find_open;
        let fold_label = if open {
            t!("rename.fold").into_owned()
        } else {
            t!("rename.unfold").into_owned()
        };
        let view = cx.entity();
        let fold = div()
            .id("rename-find-fold")
            .flex_none()
            .pb(theme::s_8())
            .px(theme::s_4())
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .cursor_pointer()
            .hover(|s| s.text_color(theme::text()))
            .a11y_toggle(fold_label.clone(), open)
            .key_stop()
            .child(fold_label)
            .on_mouse_down(gpui::MouseButton::Left, {
                let view = view.clone();
                move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.find_open = !this.find_open;
                        cx.notify();
                    });
                }
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if pressed(event) {
                    view.update(cx, |this, cx| {
                        this.find_open = !this.find_open;
                        cx.notify();
                    });
                }
            });
        let card = Card::new()
            .title(format!("2 \u{b7} {}", t!("rename.step_find")))
            .wrap_heading(move |heading| {
                div()
                    .flex()
                    .items_end()
                    .child(div().flex_1().min_w_0().child(heading))
                    .child(fold)
                    .into_any_element()
            });
        let card = if open {
            card.child(
                div()
                    .p(theme::s_12())
                    .flex()
                    .flex_col()
                    .gap(theme::s_8())
                    .child(
                        div()
                            .flex()
                            .gap(theme::s_8())
                            .child(field(t!("rename.find"), self.find.clone()))
                            .child(field(t!("rename.replace"), self.replace.clone())),
                    )
                    .child(check(
                        "rename-case-sensitive",
                        t!("rename.case_sensitive"),
                        self.case_sensitive,
                        cx,
                        |this, cx| {
                            this.case_sensitive = !this.case_sensitive;
                            this.refresh(cx);
                        },
                    )),
            )
        } else {
            card
        };
        card.into_any_element()
    }

    fn number_section(&self, has_number: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
        let switch_row = switch_row(
            "rename-number",
            t!("rename.number_switch").into_owned(),
            Some(t!("rename.number_switch_desc").into_owned()),
            self.number && !has_number,
            has_number,
            cx,
            |this, on, cx| {
                this.number = on;
                this.refresh(cx);
            },
        );
        let where_row = div()
            .flex()
            .flex_col()
            .gap(theme::s_4())
            .child(label(t!("rename.where")))
            .child(where_segments(
                self.where_num,
                !self.number || has_number,
                cx,
            ));
        let gated = div()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .child(switch_row)
            .child(where_row);
        let gated = if has_number || !self.number {
            dimmed(gated.into_any_element())
        } else {
            gated.into_any_element()
        };
        section(
            3,
            t!("rename.step_number").into_owned(),
            div()
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .child(gated)
                .when(has_number, |d| d.child(hint(t!("rename.number_note"))))
                .child(
                    div()
                        .flex()
                        .gap(theme::s_8())
                        .child(field(t!("rename.start"), self.start.clone()))
                        .child(field(t!("rename.step"), self.step.clone()))
                        .child(field(t!("rename.pad"), self.pad.clone())),
                ),
        )
    }

    fn options_section(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        section(
            4,
            t!("rename.step_options").into_owned(),
            div()
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .child(label(t!("rename.case")))
                .child(case_segments(self.case_mode, cx))
                .child(switch_row(
                    "rename-keep-ext",
                    t!("rename.keep_ext").into_owned(),
                    Some(t!("rename.keep_ext_desc").into_owned()),
                    self.keep_ext,
                    false,
                    cx,
                    |this, on, cx| {
                        this.keep_ext = on;
                        this.refresh(cx);
                    },
                ))
                .child(switch_row(
                    "rename-skip",
                    t!("rename.skip_taken").into_owned(),
                    Some(t!("rename.skip_taken_desc").into_owned()),
                    self.skip_taken,
                    false,
                    cx,
                    |this, on, cx| {
                        this.skip_taken = on;
                        this.refresh(cx);
                    },
                )),
        )
    }

    fn preview(
        &self,
        query: &str,
        ready: usize,
        same: usize,
        problems: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let only_problems = self.only_problems;
        let shown: Vec<(&Row, bool)> = self
            .rows
            .iter()
            .zip(self.items.iter())
            .filter(|(row, _)| {
                (!only_problems || row.issue.is_some())
                    && (query.is_empty()
                        || row.old_name.to_lowercase().contains(query)
                        || row.new_name.to_lowercase().contains(query))
            })
            .map(|(row, item)| (row, item.is_dir))
            .collect();
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .p(theme::s_16())
            .gap(theme::s_12())
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(theme::s_8())
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(t!("rename.preview").into_owned()),
                    )
                    .child(count_pill(
                        t!("rename.count_changed", count = ready).into_owned(),
                        PillTone::Accent,
                    ))
                    .child(count_pill(
                        t!("rename.count_same", count = same).into_owned(),
                        PillTone::Plain,
                    ))
                    .when(problems > 0, |d| {
                        d.child(count_pill(
                            t!("rename.count_problem", count = problems).into_owned(),
                            PillTone::Danger,
                        ))
                    })
                    .child(div().flex_1())
                    .child(check(
                        "rename-only-problems",
                        t!("rename.only_problems"),
                        self.only_problems,
                        cx,
                        |this, cx| {
                            this.only_problems = !this.only_problems;
                            cx.notify();
                        },
                    ))
                    .child(
                        div()
                            .w(theme::scaled_px(180.))
                            .flex_none()
                            .child(self.filter.clone()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .rounded(theme::r_8())
                    .bg(theme::card())
                    .border_1()
                    .border_color(theme::line())
                    .overflow_hidden()
                    .child(table_head())
                    .child(
                        div()
                            .id("rename-rows")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .children(
                                shown
                                    .into_iter()
                                    .map(|(row, is_dir)| preview_row(row, is_dir)),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn footer(ready: usize, problems: usize, cx: &mut Context<Self>) -> gpui::AnyElement {
        let summary = if problems > 0 {
            t!("rename.summary", ready = ready, problems = problems).into_owned()
        } else if ready > 0 {
            t!(
                "rename.summary_ready",
                ready = ready,
                key = crate::commands::key_or_label("undo", cx)
            )
            .into_owned()
        } else {
            t!("rename.summary_none").into_owned()
        };
        div()
            .flex_none()
            .px(theme::s_16())
            .py(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .border_t_1()
            .border_color(theme::line())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(summary),
            )
            .child(
                Button::new("rename-cancel", t!("confirm.cancel").into_owned())
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Standard)
                    .key_stop()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.close(&CloseRename, window, cx);
                    })),
            )
            .when(problems > 0, |d| {
                d.child(
                    Button::new("rename-skip-apply", t!("rename.apply_clean").into_owned())
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Standard)
                        .disabled(ready == 0)
                        .key_stop()
                        .on_click(cx.listener(|this, _, window, cx| this.apply(window, cx))),
                )
            })
            .child(
                Button::new("rename-apply", t!("rename.apply").into_owned())
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Primary)
                    .disabled(problems > 0 || ready == 0)
                    .key_stop()
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.counts().2 > 0 {
                            return;
                        }
                        this.apply(window, cx);
                    })),
            )
            .into_any_element()
    }
}

/// One numbered step: the shared card, its title carrying the step number, one padded body.
fn section(step: u8, title: String, body: gpui::Div) -> gpui::AnyElement {
    Card::new()
        .title(format!("{step} · {title}"))
        .child(div().p(theme::s_12()).child(body))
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

fn field(caption: std::borrow::Cow<'static, str>, input: Entity<TextInput>) -> gpui::AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(caption))
        .child(input)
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

/// A settings-style row: title and a line under it, the shared switch at the right.
fn switch_row(
    id: &'static str,
    title: String,
    desc: Option<String>,
    on: bool,
    disabled: bool,
    cx: &mut Context<RenameWindow>,
    set: impl Fn(&mut RenameWindow, bool, &mut Context<RenameWindow>) + 'static,
) -> gpui::AnyElement {
    let view = cx.entity();
    div()
        .flex()
        .items_center()
        .gap(theme::s_12())
        .py(theme::s_4())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .child(div().child(title.clone()))
                .children(desc.map(|text| {
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_subtle())
                        .child(text)
                })),
        )
        .child(
            Switch::new(id, on)
                .label(title)
                .key_stop()
                .disabled(disabled)
                .on_toggle(move |next, _, cx| {
                    view.update(cx, |this, cx| set(this, next, cx));
                }),
        )
        .into_any_element()
}

/// A section that does not apply right now: dimmed, and a cover takes the clicks while the
/// wheel still scrolls the column (as the settings pages do).
fn dimmed(section: gpui::AnyElement) -> gpui::AnyElement {
    div()
        .relative()
        .child(div().opacity(0.45).child(section))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .block_mouse_except_scroll()
                .cursor_default(),
        )
        .into_any_element()
}

/// A token that drops itself into the pattern at the caret when pressed.
fn token_pill(
    token: &'static str,
    gloss: String,
    cx: &mut Context<RenameWindow>,
) -> gpui::AnyElement {
    div()
        .id(format!("rename-token-{token}"))
        .flex()
        .items_center()
        .gap(theme::s_4())
        .px(theme::s_8())
        .py(theme::s_2())
        .rounded(theme::scaled_px(999.))
        .border_1()
        .border_color(theme::signal_line())
        .bg(theme::signal_wash())
        .text_size(theme::fs_12())
        .text_color(theme::signal())
        .cursor_pointer()
        .hover(|s| s.border_color(theme::signal()))
        .a11y_button(format!("{token} {gloss}"))
        .key_stop()
        .child(token)
        .child(div().text_color(theme::text_muted()).child(gloss))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, _, window, cx| this.insert_token(token, window, cx)),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if pressed(event) {
                this.insert_token(token, window, cx);
            }
        }))
        .into_any_element()
}

/// A ready-made pattern; the one in use is lit.
fn preset_pill(
    text: &'static str,
    label: String,
    on: bool,
    cx: &mut Context<RenameWindow>,
) -> gpui::AnyElement {
    div()
        .id(format!("rename-preset-{text}"))
        .px(theme::s_8())
        .py(theme::s_2())
        .rounded(theme::scaled_px(999.))
        .border_1()
        .border_color(if on { theme::signal() } else { theme::line() })
        .bg(if on {
            theme::signal_wash()
        } else {
            theme::surface()
        })
        .text_size(theme::fs_12())
        .text_color(if on {
            theme::signal()
        } else {
            theme::text_muted()
        })
        .cursor_pointer()
        .hover(|s| s.border_color(theme::signal_line()))
        .a11y_toggle(label.clone(), on)
        .key_stop()
        .child(label)
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, _, _, cx| this.set_template(text, cx)),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
            if pressed(event) {
                this.set_template(text, cx);
            }
        }))
        .into_any_element()
}

fn pressed(event: &KeyDownEvent) -> bool {
    matches!(event.keystroke.key.as_str(), "enter" | "space")
}

/// One segment of a segmented track, pressable by mouse and keyboard.
fn segment_choice(
    id: String,
    text: String,
    on: bool,
    disabled: bool,
    cx: &mut Context<RenameWindow>,
    set: impl Fn(&mut RenameWindow, &mut Context<RenameWindow>) + 'static,
) -> gpui::AnyElement {
    let set = std::rc::Rc::new(set);
    let by_mouse = std::rc::Rc::clone(&set);
    let el = div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(theme::scaled_px(24.))
        .px(theme::s_8())
        .flex()
        .items_center()
        .justify_center()
        .text_size(theme::fs_12())
        .whitespace_nowrap()
        .a11y(gpui::Role::RadioButton, text.clone())
        .aria_toggled(crate::a11y::toggled(on))
        .a11y_disabled(disabled)
        .key_stop()
        .child(text);
    let el = crate::components::segment(el, on, theme::text_subtle());
    if disabled {
        return el.text_color(theme::text_disabled()).into_any_element();
    }
    el.cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, _, _, cx| by_mouse(this, cx)),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
            if pressed(event) {
                set(this, cx);
            }
        }))
        .into_any_element()
}

fn case_segments(mode: CaseMode, cx: &mut Context<RenameWindow>) -> gpui::AnyElement {
    let modes = [
        (CaseMode::Keep, t!("rename.case_keep")),
        (CaseMode::Lower, t!("rename.case_lower")),
        (CaseMode::Upper, t!("rename.case_upper")),
        (CaseMode::Title, t!("rename.case_title")),
    ];
    Segmented::new()
        .into_div()
        .children(modes.map(|(next, text)| {
            segment_choice(
                format!("rename-case-{next:?}"),
                text.into_owned(),
                mode == next,
                false,
                cx,
                move |this, cx| {
                    this.case_mode = next;
                    this.refresh(cx);
                },
            )
        }))
        .into_any_element()
}

fn where_segments(
    place: NumberWhere,
    disabled: bool,
    cx: &mut Context<RenameWindow>,
) -> gpui::AnyElement {
    Segmented::new()
        .into_div()
        .child(segment_choice(
            "rename-where-prefix".into(),
            t!("rename.prefix").into_owned(),
            place == NumberWhere::Prefix,
            disabled,
            cx,
            |this, cx| {
                this.where_num = NumberWhere::Prefix;
                this.refresh(cx);
            },
        ))
        .child(segment_choice(
            "rename-where-suffix".into(),
            t!("rename.suffix").into_owned(),
            place == NumberWhere::Suffix,
            disabled,
            cx,
            |this, cx| {
                this.where_num = NumberWhere::Suffix;
                this.refresh(cx);
            },
        ))
        .into_any_element()
}

#[derive(Clone, Copy)]
enum PillTone {
    Accent,
    Plain,
    Danger,
}

fn count_pill(text: String, tone: PillTone) -> gpui::AnyElement {
    let (bg, fg, border) = match tone {
        PillTone::Accent => (theme::signal_wash(), theme::signal(), theme::signal_wash()),
        PillTone::Plain => (theme::frame(), theme::text_muted(), theme::line()),
        PillTone::Danger => (
            theme::danger_wash(false),
            theme::danger(),
            theme::danger_wash(false),
        ),
    };
    div()
        .flex_none()
        .px(theme::s_8())
        .py(theme::s_2())
        .rounded(theme::scaled_px(999.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(theme::fs_12())
        .text_color(fg)
        .child(text)
        .into_any_element()
}

fn table_head() -> gpui::AnyElement {
    div()
        .flex_none()
        .h(theme::scaled_px(32.))
        .px(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .border_b_1()
        .border_color(theme::line())
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(div().w(theme::icon()).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(t!("rename.col_old").into_owned()),
        )
        .child(div().w(theme::s_16()).flex_none())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(t!("rename.col_new").into_owned()),
        )
        .child(
            div()
                .w(theme::scaled_px(96.))
                .flex_none()
                .flex()
                .justify_end()
                .child(t!("rename.col_status").into_owned()),
        )
        .into_any_element()
}

fn preview_row(row: &Row, is_dir: bool) -> gpui::AnyElement {
    let bad = row.issue.is_some();
    div()
        .min_h(theme::scaled_px(38.))
        .px(theme::s_12())
        .py(theme::s_4())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .border_b_1()
        .border_color(theme::line())
        .when(bad, |d| d.bg(theme::danger_wash(false)))
        .when(!row.changed && !bad, |d| d.opacity(0.55))
        .child(svg_icon(if is_dir { Icon::Folder } else { Icon::PageLine }))
        .child(name_cell(&row.old_name, theme::text_muted()))
        .child(
            div()
                .w(theme::s_16())
                .flex_none()
                .flex()
                .justify_center()
                .text_color(theme::text_subtle())
                .child("→"),
        )
        .child(new_name_cell(row))
        .child(
            div()
                .w(theme::scaled_px(96.))
                .flex_none()
                .flex()
                .justify_end()
                .child(status_pill(row)),
        )
        .into_any_element()
}

fn name_cell(text: &str, color: gpui::Rgba) -> gpui::AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(color)
        .child(text.to_owned())
        .into_any_element()
}

/// The new name with the part that changed lit in the accent, as the mockup drew it.
fn new_name_cell(row: &Row) -> gpui::AnyElement {
    let base = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap();
    if row.issue.is_some() {
        return base
            .text_color(theme::danger())
            .child(row.new_name.clone())
            .into_any_element();
    }
    if !row.changed {
        return base
            .text_color(theme::text_muted())
            .child(row.new_name.clone())
            .into_any_element();
    }
    let range = changed_range(&row.old_name, &row.new_name);
    let text = StyledText::new(row.new_name.clone()).with_highlights([(
        range,
        HighlightStyle {
            color: Some(theme::signal().into()),
            background_color: Some(theme::signal_wash().into()),
            ..HighlightStyle::default()
        },
    )]);
    base.text_color(theme::text())
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(text)
        .into_any_element()
}

/// The byte range of `new` that differs from `old`: common prefix and suffix trimmed by
/// character, so the highlight lands on whole characters. When nothing at the front is
/// shared the stem was replaced wholesale, so the suffix stops at the extension they share:
/// `IMG_2041.jpg` becoming `여행 001.jpg` lights the whole new stem, not all but the `1`
/// the two names happen to end their stems with.
fn changed_range(old: &str, new: &str) -> std::ops::Range<usize> {
    let mut start = 0;
    for (a, b) in old.chars().zip(new.chars()) {
        if a != b {
            break;
        }
        start += a.len_utf8();
    }
    // How far back the suffix may trim: to `start`, or only over a shared extension when
    // the front shares nothing.
    let (old_floor, new_floor) = if start == 0 {
        match (old.rsplit_once('.'), new.rsplit_once('.')) {
            (Some((old_stem, old_ext)), Some((new_stem, new_ext)))
                if !old_stem.is_empty()
                    && !new_stem.is_empty()
                    && !old_ext.is_empty()
                    && old_ext.eq_ignore_ascii_case(new_ext) =>
            {
                (old.len() - old_ext.len() - 1, new.len() - new_ext.len() - 1)
            }
            _ => (old.len(), new.len()),
        }
    } else {
        (start, start)
    };
    let mut old_end = old.len();
    let mut new_end = new.len();
    while old_end > old_floor && new_end > new_floor {
        let a = old[..old_end].chars().next_back().unwrap_or('\0');
        let b = new[..new_end].chars().next_back().unwrap_or('\0');
        if a != b {
            break;
        }
        old_end -= a.len_utf8();
        new_end -= b.len_utf8();
    }
    start..new_end
}

fn status_pill(row: &Row) -> gpui::AnyElement {
    if let Some(issue) = row.issue {
        return div()
            .flex_none()
            .px(theme::s_8())
            .py(theme::s_2())
            .rounded(theme::scaled_px(999.))
            .bg(theme::danger())
            .text_size(theme::fs_12())
            .text_color(theme::on_signal())
            .child(issue_short(issue))
            .into_any_element();
    }
    if row.changed {
        return count_pill(t!("rename.badge_changed").into_owned(), PillTone::Accent);
    }
    count_pill(t!("rename.badge_same").into_owned(), PillTone::Plain)
}

fn issue_short(issue: Issue) -> String {
    match issue {
        Issue::Empty => t!("rename.issue_short_empty"),
        Issue::Invalid => t!("rename.issue_short_invalid"),
        Issue::Reserved => t!("rename.issue_short_reserved"),
        Issue::Trailing => t!("rename.issue_short_trailing"),
        Issue::TooLong => t!("rename.issue_short_long"),
        Issue::Duplicate => t!("rename.issue_short_duplicate"),
        Issue::Exists => t!("rename.issue_short_exists"),
        Issue::Cycle => t!("rename.issue_short_cycle"),
    }
    .into_owned()
}

#[cfg(test)]
mod tests {
    use super::changed_range;

    #[test]
    fn the_highlight_covers_only_what_changed() {
        assert_eq!(changed_range("IMG_2041.jpg", "여행 001.jpg"), 0..10);
        assert_eq!(changed_range("a.txt", "a (1).txt"), 1..5);
        assert_eq!(changed_range("same.txt", "same.txt"), 8..8);
        assert_eq!(changed_range("메모.txt", "메모 (2).txt"), 6..10);
        // A replaced stem lights whole; only the shared extension stays plain.
        assert_eq!(changed_range("a001.jpg", "b001.jpg"), 0..4);
        assert_eq!(changed_range("a.jpg", "b.png"), 0..5);
        assert_eq!(changed_range("ab", "cb"), 0..2);
    }
}

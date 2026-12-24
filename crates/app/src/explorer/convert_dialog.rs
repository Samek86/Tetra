//! Convert's dialogs, all in Tetra's common UI (`Dialog`, `Segmented`, `Checkbox`,
//! `DialogButtons`): Shift+click asks quality and scale, and the pictures↔PDF rows ask
//! their details on a plain click too.

use std::path::PathBuf;

use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, Focusable, KeyBinding, KeyDownEvent,
    Subscription, Window, actions, anchored, deferred, div, point, prelude::*, px,
};
use rust_i18n::t;

use super::Explorer;
use super::convert::{
    self, DPI_CHOICES, Fit, Margin, Options, Orientation, OutFormat, PageSize, PdfQuality,
};
use crate::a11y::A11yExt as _;
use crate::components::{
    Button, Checkbox, Dialog, DialogButtons, DialogWidth, Segmented, error_line,
};
use crate::keynav::KeyStop as _;
use crate::net_dialog::{field, label};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

actions!(convert_dialog, [ConvertDialogCancel]);

const CONTEXT: &str = "ConvertDialog";

/// The last conversion's choices, so the dialog opens as it was left. This run only:
/// nothing is written to the settings file for a conversion.
static LAST: parking_lot::Mutex<Option<Options>> = parking_lot::Mutex::new(None);

pub(super) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "escape",
        ConvertDialogCancel,
        Some(CONTEXT),
    )]);
}

/// Which dialog a Convert row opens.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Quality and scale (Shift+click on a picture or video format).
    Simple,
    /// Pictures to PDF: combine, page size, orientation, fit, margin, quality.
    ToPdf,
    /// A PDF's pages to pictures: resolution, pages, quality, folder.
    FromPdf,
}

/// What is wrong with a field, for the error line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bad {
    Number,
    Pages,
}

/// One Convert, asked about before it runs.
pub(crate) struct ConvertDialog {
    quality: Entity<TextInput>,
    scale: Entity<TextInput>,
    pages: Entity<TextInput>,
    error: Option<Bad>,
    mode: Mode,
    /// The segmented choices, edited in place; the fields are read back on confirm.
    opts: Options,
    format: OutFormat,
    targets: Vec<PathBuf>,
    scope: FocusHandle,
    _quality: Subscription,
    _scale: Subscription,
    _pages: Subscription,
}

impl Explorer {
    pub(crate) fn open_convert(
        &mut self,
        targets: Vec<PathBuf>,
        format: OutFormat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = if format == OutFormat::Pdf {
            Mode::ToPdf
        } else if targets.iter().all(|path| convert::is_pdf_source(path)) {
            Mode::FromPdf
        } else {
            Mode::Simple
        };
        let opts = LAST.lock().clone().unwrap_or_default();
        let quality = cx.new(|cx| TextInput::new("90", cx).key_stop());
        quality.update(cx, |input, cx| input.set_text(opts.quality.to_string(), cx));
        let scale = cx.new(|cx| TextInput::new("100", cx).key_stop());
        scale.update(cx, |input, cx| {
            input.set_text(opts.scale_percent.to_string(), cx);
        });
        let pages = cx.new(|cx| TextInput::new("1-3, 5", cx).key_stop());
        pages.update(cx, |input, cx| input.set_text(opts.pages.clone(), cx));
        let quality_sub = cx.subscribe_in(&quality, window, Self::on_convert_field);
        let scale_sub = cx.subscribe_in(&scale, window, Self::on_convert_field);
        let pages_sub = cx.subscribe_in(&pages, window, Self::on_convert_field);
        let scope = cx.focus_handle();
        match mode {
            Mode::Simple => window.focus(&quality.focus_handle(cx), cx),
            Mode::FromPdf => window.focus(&pages.focus_handle(cx), cx),
            Mode::ToPdf => window.focus(&scope, cx),
        }
        self.convert_dialog = Some(ConvertDialog {
            quality,
            scale,
            pages,
            error: None,
            mode,
            opts,
            format,
            targets,
            scope,
            _quality: quality_sub,
            _scale: scale_sub,
            _pages: pages_sub,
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
                    && dialog.error.take().is_some()
                {
                    cx.notify();
                }
            }
        }
    }

    /// Edits the open dialog's choices (a segment or the check box was pressed).
    fn edit_convert(&mut self, edit: impl FnOnce(&mut Options), cx: &mut Context<Self>) {
        if let Some(dialog) = self.convert_dialog.as_mut() {
            edit(&mut dialog.opts);
            cx.notify();
        }
    }

    fn confirm_convert(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.convert_dialog.as_ref() else {
            return;
        };
        let mut opts = dialog.opts.clone();
        let bad = match dialog.mode {
            Mode::Simple => {
                let quality = dialog.quality.read(cx).text().to_owned();
                let scale = dialog.scale.read(cx).text().to_owned();
                match (
                    convert::parse_quality(&quality),
                    convert::parse_scale(&scale),
                ) {
                    (Ok(quality), Ok(scale_percent)) => {
                        opts.quality = quality;
                        opts.scale_percent = scale_percent;
                        None
                    }
                    _ => Some(Bad::Number),
                }
            }
            Mode::ToPdf => None,
            Mode::FromPdf => {
                let pages = dialog.pages.read(cx).text().to_owned();
                if convert::parse_page_spec(&pages).is_err() {
                    Some(Bad::Pages)
                } else if dialog.format == OutFormat::Jpeg {
                    let quality = dialog.quality.read(cx).text().to_owned();
                    match convert::parse_quality(&quality) {
                        Ok(quality) => {
                            opts.quality = quality;
                            opts.pages = pages;
                            None
                        }
                        Err(()) => Some(Bad::Number),
                    }
                } else {
                    opts.pages = pages;
                    None
                }
            }
        };
        if let Some(bad) = bad {
            if let Some(dialog) = self.convert_dialog.as_mut() {
                dialog.error = Some(bad);
            }
            cx.notify();
            return;
        }
        let Some(dialog) = self.convert_dialog.take() else {
            return;
        };
        *LAST.lock() = Some(opts.clone());
        window.focus(&self.list_focus, cx);
        self.start_convert(dialog.targets, dialog.format, opts);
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
        let (mode, format, error) = (dialog.mode, dialog.format, dialog.error);
        let opts = dialog.opts.clone();
        let targets = dialog.targets.clone();
        let quality = dialog.quality.clone();
        let scale = dialog.scale.clone();
        let pages = dialog.pages.clone();
        let scope = dialog.scope.clone();
        let title = match mode {
            Mode::Simple => t!("menu.convert").into_owned(),
            Mode::ToPdf => t!("convert.title_pdf").into_owned(),
            Mode::FromPdf => t!("convert.title_pages").into_owned(),
        };
        let mut panel = Dialog::new("convert-opts", title)
            .p(theme::s_16())
            .gap(theme::s_12())
            .viewport(window.viewport_size())
            .focus_scope(&scope)
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &ConvertDialogCancel, window, cx| {
                this.close_convert(window, cx);
            }))
            .on_dismiss(cx.listener(|this, _: &gpui::MouseDownEvent, window, cx| {
                this.close_convert(window, cx);
            }));
        if mode != Mode::Simple {
            panel = panel
                .width(DialogWidth::Form)
                .message(preview(&targets, format, mode, &opts));
        }
        panel = match mode {
            Mode::Simple => panel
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
                )),
            Mode::ToPdf => Self::to_pdf_rows(panel, &targets, &opts, cx),
            Mode::FromPdf => {
                Self::pdf_pages_rows(panel, format, &opts, &quality, &pages, window, cx)
            }
        };
        let panel = panel
            .when_some(error, |dialog, bad| {
                let text = match bad {
                    Bad::Number => t!("convert.bad_number").into_owned(),
                    Bad::Pages => t!("convert.bad_pages").into_owned(),
                };
                dialog.child(
                    error_line(text.clone())
                        .id("convert-bad")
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

    /// Pictures to PDF: combine, page size, orientation, fit, margin, quality.
    #[expect(
        clippy::too_many_lines,
        reason = "six choice rows of the same shape, read together"
    )]
    fn to_pdf_rows(
        panel: Dialog,
        targets: &[PathBuf],
        opts: &Options,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let original = opts.page_size == PageSize::Original;
        let panel = panel.when(targets.len() > 1, |panel| {
            panel.child(choice_row(
                t!("convert.combine").into_owned(),
                vec![
                    segment(
                        "convert-combine-one".to_owned(),
                        t!("convert.combine_one").into_owned(),
                        opts.combine_pdf,
                        false,
                        cx,
                        |this, cx| this.edit_convert(|opts| opts.combine_pdf = true, cx),
                    ),
                    segment(
                        "convert-combine-each".to_owned(),
                        t!("convert.combine_each").into_owned(),
                        !opts.combine_pdf,
                        false,
                        cx,
                        |this, cx| this.edit_convert(|opts| opts.combine_pdf = false, cx),
                    ),
                ],
            ))
        });
        panel
            .child(choice_row(
                t!("convert.page_size").into_owned(),
                PageSize::ALL
                    .into_iter()
                    .map(|size| {
                        let text = match size {
                            PageSize::Original => t!("convert.page_original").into_owned(),
                            PageSize::A4 => "A4".to_owned(),
                            PageSize::A5 => "A5".to_owned(),
                            PageSize::B5 => "B5".to_owned(),
                            PageSize::Letter => "Letter".to_owned(),
                        };
                        segment(
                            format!("convert-page-{size:?}"),
                            text,
                            opts.page_size == size,
                            false,
                            cx,
                            move |this, cx| this.edit_convert(|opts| opts.page_size = size, cx),
                        )
                    })
                    .collect(),
            ))
            .child(choice_row(
                t!("convert.orientation").into_owned(),
                Orientation::ALL
                    .into_iter()
                    .map(|orientation| {
                        let text = match orientation {
                            Orientation::Auto => t!("convert.orient_auto").into_owned(),
                            Orientation::Portrait => t!("convert.orient_portrait").into_owned(),
                            Orientation::Landscape => t!("convert.orient_landscape").into_owned(),
                        };
                        segment(
                            format!("convert-orient-{orientation:?}"),
                            text,
                            opts.orientation == orientation,
                            original,
                            cx,
                            move |this, cx| {
                                this.edit_convert(|opts| opts.orientation = orientation, cx);
                            },
                        )
                    })
                    .collect(),
            ))
            .child(choice_row(
                t!("convert.fit").into_owned(),
                Fit::ALL
                    .into_iter()
                    .map(|fit| {
                        let text = match fit {
                            Fit::Contain => t!("convert.fit_contain").into_owned(),
                            Fit::Cover => t!("convert.fit_cover").into_owned(),
                        };
                        segment(
                            format!("convert-fit-{fit:?}"),
                            text,
                            opts.fit == fit,
                            original,
                            cx,
                            move |this, cx| this.edit_convert(|opts| opts.fit = fit, cx),
                        )
                    })
                    .collect(),
            ))
            .child(choice_row(
                t!("convert.margin").into_owned(),
                Margin::ALL
                    .into_iter()
                    .map(|margin| {
                        let text = match margin {
                            Margin::None => t!("convert.margin_none").into_owned(),
                            Margin::Small => t!("convert.margin_small").into_owned(),
                            Margin::Normal => t!("convert.margin_normal").into_owned(),
                        };
                        segment(
                            format!("convert-margin-{margin:?}"),
                            text,
                            opts.margin == margin,
                            original,
                            cx,
                            move |this, cx| this.edit_convert(|opts| opts.margin = margin, cx),
                        )
                    })
                    .collect(),
            ))
            .child(choice_row(
                t!("convert.quality_preset").into_owned(),
                PdfQuality::ALL
                    .into_iter()
                    .map(|quality| {
                        let text = match quality {
                            PdfQuality::Small => t!("convert.quality_small").into_owned(),
                            PdfQuality::Normal => t!("convert.quality_normal").into_owned(),
                            PdfQuality::Large => t!("convert.quality_large").into_owned(),
                        };
                        segment(
                            format!("convert-pdf-quality-{quality:?}"),
                            text,
                            opts.pdf_quality == quality,
                            false,
                            cx,
                            move |this, cx| {
                                this.edit_convert(|opts| opts.pdf_quality = quality, cx);
                            },
                        )
                    })
                    .collect(),
            ))
    }

    /// A PDF's pages to pictures: resolution, pages, quality (JPEG), folder.
    fn pdf_pages_rows(
        panel: Dialog,
        format: OutFormat,
        opts: &Options,
        quality: &Entity<TextInput>,
        pages: &Entity<TextInput>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Dialog {
        let view = cx.entity();
        panel
            .child(choice_row(
                t!("convert.resolution").into_owned(),
                DPI_CHOICES
                    .into_iter()
                    .map(|dpi| {
                        segment(
                            format!("convert-dpi-{dpi}"),
                            dpi.to_string(),
                            opts.dpi == dpi,
                            false,
                            cx,
                            move |this, cx| this.edit_convert(|opts| opts.dpi = dpi, cx),
                        )
                    })
                    .collect(),
            ))
            .child(labeled_field(
                "convert-pages",
                t!("convert.pages").into_owned(),
                pages,
                window,
                cx,
            ))
            .when(format == OutFormat::Jpeg, |panel| {
                panel.child(labeled_field(
                    "convert-quality",
                    t!("convert.quality").into_owned(),
                    quality,
                    window,
                    cx,
                ))
            })
            .child(
                Checkbox::new(
                    "convert-into-folder",
                    t!("convert.into_folder").into_owned(),
                    opts.into_folder,
                )
                .key_stop()
                .on_toggle(move |want, _, cx| {
                    view.update(cx, |this, cx| {
                        this.edit_convert(|opts| opts.into_folder = want, cx);
                    });
                }),
            )
    }
}

/// What will be written, under the title: the first file's name as it will come out.
fn preview(targets: &[PathBuf], format: OutFormat, mode: Mode, opts: &Options) -> String {
    let stem = targets
        .first()
        .and_then(|path| path.file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "image".to_owned());
    match mode {
        Mode::ToPdf if opts.combine_pdf || targets.len() < 2 => format!("{stem}.pdf"),
        Mode::ToPdf => format!("{stem}.pdf …"),
        Mode::FromPdf if opts.into_folder => {
            format!("{stem}/{stem}-001.{}", format.extension())
        }
        Mode::FromPdf => format!("{stem}-001.{}", format.extension()),
        Mode::Simple => String::new(),
    }
}

/// A labeled row of choices: the label over a segmented track, as in View options.
fn choice_row(text: String, segments: Vec<gpui::AnyElement>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(label(text))
        .child(
            Segmented::new()
                .into_div()
                // Enter on a choice presses it, not Convert.
                .key_context(crate::components::dialog::BUTTONS_CONTEXT)
                .children(segments),
        )
}

/// One segment of a choice row, pressable by mouse and keyboard, its text centered in
/// the segment (the common segment style, as the batch rename's choices).
fn segment(
    id: String,
    text: String,
    on: bool,
    disabled: bool,
    cx: &mut Context<Explorer>,
    set: impl Fn(&mut Explorer, &mut Context<Explorer>) + 'static,
) -> gpui::AnyElement {
    let el = div()
        .id(id.clone())
        .debug_selector(move || id)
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
        .child(div().truncate().child(text));
    let el = crate::components::segment(el, on, theme::text_subtle());
    if disabled {
        return el.text_color(theme::text_disabled()).into_any_element();
    }
    let view = cx.entity();
    let view_by_key = view.clone();
    let by_key = std::rc::Rc::new(set);
    let by_mouse = std::rc::Rc::clone(&by_key);
    el.cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
            view.update(cx, |this, cx| by_mouse(this, cx));
        })
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                view_by_key.update(cx, |this, cx| by_key(this, cx));
            }
        })
        .into_any_element()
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

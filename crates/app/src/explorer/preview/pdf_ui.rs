//! Selecting and searching the text of a PDF, in the side pane and in Quick Look.
//!
//! The characters come with the rendered page. A background read of the whole document
//! ([`AppEvent::PdfText`]) lets Next and Previous reach pages that are not on screen yet.
//! The selection is stored as a string when it is made, so copying still works after a page turn.
//!
//! Ctrl+F opens the find bar only while the PDF is the surface on screen. The folder search
//! stays on the magnifier, Ctrl+Shift+F and Ctrl+K. The bar is one text field, painted on the
//! active surface alone.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use arke_core::format::format_count;
use arke_core::site::off_disk;
use arke_platform::pdf::{self, PdfHit};
use arke_platform::types::PdfTextCell;
use gpui::{
    AnyElement, Bounds, ClickEvent, Context, DispatchPhase, Entity, Focusable, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Size, Window, canvas, div, img,
    point, prelude::*, px, svg,
};
use rust_i18n::t;

use super::super::{AppEvent, ghost_button, spawn_thread};
use super::pane::PreviewEvent;
use super::zoom::fit_rect;
use super::{PdfPage, PreviewBody, PreviewPane};
use crate::assets::Icon;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// Selection and find state for both surfaces. Shared so a `&self` reset can clear it.
#[derive(Default)]
pub(super) struct PdfMarks {
    pane: Sel,
    look: Sel,
    /// The press the sheet or the find bar noted, until the pane's own press sees it.
    noted: Option<Point<Pixels>>,
    /// Characters of every page read so far, for the preview generation in [`Self::index_gen`].
    index: Vec<Arc<[PdfTextCell]>>,
    index_gen: u64,
    /// The read stopped early: a search over [`Self::index`] is not exhaustive.
    index_truncated: bool,
    /// The preview generation whose background read is running, so find opening again
    /// (or on the other surface) does not start a second one for the same document.
    index_pending: Option<u64>,
    /// The preview generation whose background read failed, so find can say the search
    /// could not run instead of claiming no matches.
    index_failed: Option<u64>,
    find: Option<Find>,
}

#[derive(Default)]
struct Sel {
    page: u32,
    anchor: u32,
    head: u32,
    /// Equal indices are a caret while this is set, and one character when it is not.
    caret: bool,
    copied: String,
    dragging: bool,
    /// A press landed on a page. Until then the default indices are not a caret to draw.
    armed: bool,
}

struct Find {
    look: bool,
    query: String,
    at: usize,
    hits: Vec<PdfHit>,
}

impl Sel {
    fn selected(&self) -> bool {
        self.armed && !self.caret
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

impl PdfMarks {
    fn surface(&self, look: bool) -> &Sel {
        if look { &self.look } else { &self.pane }
    }

    fn surface_mut(&mut self, look: bool) -> &mut Sel {
        if look { &mut self.look } else { &mut self.pane }
    }

    /// Drops both selections and the find bar. Whether the find bar was open.
    pub(super) fn reset(&mut self) -> bool {
        self.pane.clear();
        self.look.clear();
        self.noted = None;
        self.index.clear();
        self.index_gen = 0;
        self.index_truncated = false;
        self.index_pending = None;
        self.index_failed = None;
        self.find.take().is_some()
    }

    /// Drops the selection on one surface. The find bar stays.
    pub(super) fn clear_surface(&mut self, look: bool) {
        self.surface_mut(look).clear();
    }

    /// The find bar is open on Quick Look.
    pub(super) fn find_is_look(&self) -> bool {
        self.find.as_ref().is_some_and(|find| find.look)
    }

    /// A press at `at` on the sheet or the find bar.
    fn note(&mut self, at: Point<Pixels>) {
        self.noted = Some(at);
    }

    /// A press elsewhere: the selection goes, so Ctrl+C copies files again. Whether one did.
    pub(super) fn press_missed(&mut self, at: Point<Pixels>) -> bool {
        if self.noted.take() == Some(at) {
            return false;
        }
        let had = self.pane.selected() || self.look.selected();
        self.pane.clear();
        self.look.clear();
        had
    }

    pub(super) fn copied(&self, look: bool) -> Option<String> {
        let sel = self.surface(look);
        sel.selected().then(|| sel.copied.clone())
    }
}

impl PreviewPane {
    /// The find field. One for both surfaces; only the active one paints it.
    pub(super) fn new_pdf_find(cx: &mut Context<Self>) -> Entity<TextInput> {
        cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_max_len(200);
            input
        })
    }

    /// The preview on screen is a PDF.
    pub(in crate::explorer) fn shows_pdf(&self) -> bool {
        matches!(
            self.preview.as_ref().map(|preview| &preview.body),
            Some(PreviewBody::Pdf(_))
        )
    }

    /// Ctrl+F while this PDF is the surface on screen.
    pub(in crate::explorer) fn open_pdf_find(
        &mut self,
        look: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.pdf_find.update(cx, |input, cx| {
            input.set_placeholder(t!("preview.pdf_find_placeholder").into_owned(), cx);
        });
        // The whole document's characters are read on first find, not on preview:
        // most previewed PDFs are only glanced at. Until the read lands, the search
        // covers the pages already rendered, and refreshes when it does.
        self.begin_pdf_text(cx);
        let query = self.pdf_find.read(cx).text().to_owned();
        self.set_find(look, query, true, cx);
        window.focus(&self.pdf_find.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    /// Closes the find bar. Whether it was open. Focus returns to the list through
    /// [`PreviewEvent::PdfFindClosed`].
    pub(in crate::explorer) fn close_pdf_find(&mut self, cx: &mut Context<Self>) -> bool {
        let was = self.previewer.pdf.borrow_mut().find.take().is_some();
        if was {
            cx.emit(PreviewEvent::PdfFindClosed);
            cx.notify();
        }
        was
    }

    pub(super) fn on_pdf_find_input(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Cancel => {
                self.close_pdf_find(cx);
            }
            InputEvent::Confirm => self.step_find(true, cx),
            InputEvent::Changed => {
                let query = self.pdf_find.read(cx).text().to_owned();
                // One borrow, ended before set_find takes the marks again.
                let (look, open) = {
                    let marks = self.previewer.pdf.borrow();
                    let look = marks.find.as_ref().is_some_and(|find| find.look);
                    (look, marks.find.is_some())
                };
                if open {
                    self.set_find(look, query, true, cx);
                }
            }
        }
    }

    /// Characters of the document, from the background read when it has landed, else the pages
    /// already rendered.
    fn search_pages(&self) -> Vec<Arc<[PdfTextCell]>> {
        let marks = self.previewer.pdf.borrow();
        if marks.index_gen == self.previewer.generation && !marks.index.is_empty() {
            return marks.index.clone();
        }
        drop(marks);
        let Some(PreviewBody::Pdf(view)) = self.preview.as_ref().map(|preview| &preview.body)
        else {
            return Vec::new();
        };
        // Bounded again here: the count sizes this vector.
        let count = usize::try_from(view.render.pages).unwrap_or(0).min(100_000);
        let mut pages = vec![Arc::<[PdfTextCell]>::from([]); count];
        let at = usize::try_from(view.page).unwrap_or(usize::MAX);
        if let Some(slot) = pages.get_mut(at) {
            *slot = Arc::clone(&view.render.text);
        }
        for page in 0..view.render.pages {
            let Some(index) = usize::try_from(page).ok() else {
                break;
            };
            if pages.get(index).is_some_and(|cells| !cells.is_empty()) {
                continue;
            }
            if let Some(text) = view.pane.text_of(page)
                && let Some(slot) = pages.get_mut(index)
            {
                *slot = text;
            }
        }
        pages
    }

    fn set_find(&mut self, look: bool, query: String, jump: bool, cx: &mut Context<Self>) {
        let hits = pdf::search(&self.search_pages(), &query);
        let at = {
            let mut marks = self.previewer.pdf.borrow_mut();
            let kept = marks
                .find
                .as_ref()
                .filter(|find| find.query == query)
                .map_or(0, |find| find.at);
            let at = if jump && marks.find.as_ref().is_none_or(|find| find.query != query) {
                0
            } else {
                kept.min(hits.len().saturating_sub(1))
            };
            marks.find = Some(Find {
                look,
                query,
                at,
                hits: hits.clone(),
            });
            at
        };
        if jump && let Some(hit) = hits.get(at).copied() {
            self.reveal_pdf_hit(hit, cx);
        }
        cx.notify();
    }

    fn step_find(&mut self, forward: bool, cx: &mut Context<Self>) {
        let hit = {
            let mut marks = self.previewer.pdf.borrow_mut();
            let Some(find) = marks.find.as_mut() else {
                return;
            };
            let count = find.hits.len();
            if count == 0 {
                return;
            }
            find.at = if forward {
                (find.at + 1) % count
            } else {
                find.at.checked_sub(1).unwrap_or(count - 1)
            };
            find.hits[find.at]
        };
        self.reveal_pdf_hit(hit, cx);
        cx.notify();
    }

    fn reveal_pdf_hit(&mut self, hit: PdfHit, cx: &mut Context<Self>) {
        let look = self.props.look_open;
        let showing = {
            let Some(PreviewBody::Pdf(view)) = self.preview.as_ref().map(|preview| &preview.body)
            else {
                return;
            };
            if !look && view.render.pages > 1 {
                view.pane.reveal(hit.page);
            }
            view.page == hit.page && view.pending.is_none()
        };
        if look && !showing {
            self.request_pdf_page(hit.page, cx);
        }
    }

    /// Starts the background read of every page's characters. A file that is not on this PC
    /// (a server, an archive member, a cloud placeholder) is left to the pages already rendered,
    /// so nothing is downloaded for the search.
    pub(super) fn begin_pdf_text(&mut self, _cx: &mut Context<Self>) {
        let Some(preview) = self.preview.as_ref() else {
            return;
        };
        if !matches!(preview.body, PreviewBody::Pdf(_))
            || preview.entry.is_cloud_placeholder()
            || off_disk(&preview.path)
        {
            return;
        }
        let generation = self.previewer.generation;
        {
            let mut marks = self.previewer.pdf.borrow_mut();
            // Single flight per document: already read, already running, or already
            // failed for this preview — opening find again starts nothing new.
            if (marks.index_gen == generation && !marks.index.is_empty())
                || marks.index_pending == Some(generation)
                || marks.index_failed == Some(generation)
            {
                return;
            }
            marks.index_pending = Some(generation);
        }
        let path = preview.path.clone();
        let tx = self.events_tx.clone();
        spawn_thread("pdf-text", move || {
            let result = pdf::extract_file(&path).map_err(|err| err.to_string());
            if let Err(err) = &result {
                log::debug!("pdf text of {}: {err}", path.display());
            }
            let _ = tx.send(AppEvent::PdfText { generation, result });
        });
    }

    pub(super) fn handle_pdf_text(
        &mut self,
        generation: u64,
        result: Result<pdf::PdfExtract, String>,
        cx: &mut Context<Self>,
    ) {
        if generation != self.previewer.generation {
            return;
        }
        let refresh = {
            let mut marks = self.previewer.pdf.borrow_mut();
            if marks.index_pending == Some(generation) {
                marks.index_pending = None;
            }
            match result {
                Ok(extract) if !extract.pages.is_empty() => {
                    marks.index = extract.pages;
                    marks.index_gen = generation;
                    marks.index_truncated = extract.truncated;
                }
                // No pages at all, or the read failed: the search stays on the pages
                // already rendered, and the find bar says it could not search the rest.
                _ => marks.index_failed = Some(generation),
            }
            marks
                .find
                .as_ref()
                .map(|find| (find.look, find.query.clone()))
        };
        if let Some((look, query)) = refresh {
            self.set_find(look, query, false, cx);
        }
        cx.notify();
    }

    /// The find bar, at the top of the PDF on the active surface. `None` on the other one, so
    /// the text field is painted once.
    #[expect(
        clippy::too_many_lines,
        reason = "the find bar in order: label, field, step buttons, close"
    )]
    pub(super) fn pdf_find_bar(&self, look: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (label, can) = {
            let marks = self.previewer.pdf.borrow();
            let find = marks.find.as_ref()?;
            if find.look != look || self.props.look_open != look {
                return None;
            }
            let total = find.hits.len();
            // Loading, failed and no-matches are different answers: until the
            // background read lands (or when it failed) "no matches" would be a lie
            // about pages not searched yet. A trailing + marks a partial search
            // (truncated read, or the hit cap).
            let partial = marks.index_truncated && marks.index_gen == self.previewer.generation
                || total >= pdf::MAX_HITS;
            let label = if total == 0 && marks.index_pending == Some(self.previewer.generation) {
                "…".to_owned()
            } else if total == 0 && marks.index_failed == Some(self.previewer.generation) {
                t!("preview.pdf_find_failed").into_owned()
            } else if total == 0 {
                let mut label = t!("preview.pdf_find_none").into_owned();
                if partial {
                    label.push('+');
                }
                label
            } else {
                let mut label = t!(
                    "preview.pdf_find_count",
                    n = format_count(find.at + 1),
                    total = format_count(total)
                )
                .into_owned();
                if partial {
                    label.push('+');
                }
                label
            };
            (label, total > 0)
        };
        let id = if look { "ql-pdf-find" } else { "pane-pdf-find" };
        Some(
            div()
                .absolute()
                .top(theme::s_8())
                .left_0()
                .right_0()
                .px(theme::s_12())
                .flex()
                .justify_center()
                .child(
                    div()
                        .id(id)
                        .occlude()
                        .debug_selector(|| "pdf-find".into())
                        .h(theme::h_ctl() + theme::s_4())
                        .p(theme::s_2())
                        .flex()
                        .items_center()
                        .gap(theme::s_2())
                        .rounded(theme::R_FULL)
                        .bg(theme::overlay())
                        .shadow(theme::elev_float())
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &MouseDownEvent, _, _| {
                                this.previewer.pdf.borrow_mut().note(event.position);
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|this, event: &MouseDownEvent, _, _| {
                                this.previewer.pdf.borrow_mut().note(event.position);
                            }),
                        )
                        .child(
                            svg()
                                .path(Icon::Search.path())
                                .size(theme::icon_sm())
                                .flex_none()
                                .text_color(theme::text_muted()),
                        )
                        .child(div().w(theme::scaled_px(180.)).child(self.pdf_find.clone()))
                        .child(
                            div()
                                .min_w(theme::scaled_px(72.))
                                .flex()
                                .justify_center()
                                .child(label),
                        )
                        .child(ghost_button(
                            "pdf-find-prev",
                            Icon::ArrowUp,
                            can,
                            t!("preview.pdf_find_prev").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| this.step_find(false, cx)),
                        ))
                        .child(ghost_button(
                            "pdf-find-next",
                            Icon::ArrowDown,
                            can,
                            t!("preview.pdf_find_next").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| this.step_find(true, cx)),
                        ))
                        .child(ghost_button(
                            "pdf-find-close",
                            Icon::Close,
                            true,
                            t!("preview.pdf_find_close").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.close_pdf_find(cx);
                            }),
                        )),
                )
                .into_any_element(),
        )
    }

    /// The page, centered in `area`, with selection and find highlights and the pointer handling.
    pub(super) fn pdf_page_view(
        &self,
        render: &PdfPage,
        page: u32,
        area: Size<Pixels>,
        raised: bool,
        look: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let fit = fit_rect(
            Bounds::new(point(px(0.), px(0.)), area),
            render.width,
            render.height,
        );
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(self.pdf_sheet(render, page, fit.size, raised, look, cx))
            .into_any_element()
    }

    /// The sheet itself, at `size` (Quick Look zoomed uses this, the page larger than the stage).
    pub(super) fn pdf_sheet(
        &self,
        render: &PdfPage,
        page: u32,
        size: Size<Pixels>,
        raised: bool,
        look: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (range, caret, hits, dragging) = self.sheet_marks(look, page);
        let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
        let recorded = Rc::clone(&bounds);
        let text = Arc::clone(&render.text);
        let highlights = highlight_layer(&text, size, range, caret, &hits);
        let follow = dragging.then(|| drag_follow(cx.entity(), look, page, Rc::clone(&bounds)));
        let press_bounds = Rc::clone(&bounds);
        let move_bounds = Rc::clone(&bounds);
        div()
            .w(size.width)
            .h(size.height)
            .flex_none()
            .relative()
            .rounded(theme::r_4())
            .overflow_hidden()
            .cursor(gpui::CursorStyle::IBeam)
            .when(raised, |sheet| sheet.shadow(theme::elev_float()))
            .when(!raised, |sheet| {
                sheet.border_1().border_color(theme::line())
            })
            .child(
                img(Arc::clone(&render.image))
                    .size_full()
                    .object_fit(gpui::ObjectFit::Contain),
            )
            .children(highlights)
            .child(
                canvas(
                    move |placed, _, _| recorded.set(Some(placed)),
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .on_mouse_down(MouseButton::Left, {
                let this = cx.entity();
                move |event: &MouseDownEvent, _, cx| {
                    let Some(placed) = press_bounds.get() else {
                        return;
                    };
                    let at = norm(event.position, placed);
                    this.update(cx, |pane, cx| {
                        pane.pdf_press(
                            look,
                            page,
                            at,
                            event.click_count,
                            event.modifiers.shift,
                            event.position,
                            cx,
                        );
                    });
                }
            })
            .on_mouse_move({
                let this = cx.entity();
                move |event: &MouseMoveEvent, _, cx| {
                    let Some(placed) = move_bounds.get() else {
                        return;
                    };
                    let at = norm(event.position, placed);
                    this.update(cx, |pane, cx| pane.pdf_drag(look, page, at, cx));
                }
            })
            .on_mouse_up(MouseButton::Left, {
                let this = cx.entity();
                move |_: &MouseUpEvent, _, cx| {
                    this.update(cx, |pane, _| pane.pdf_release(look, page));
                }
            })
            .on_mouse_down(MouseButton::Right, {
                let this = cx.entity();
                move |event: &MouseDownEvent, _, cx| {
                    this.update(cx, |pane, cx| {
                        pane.previewer.pdf.borrow_mut().note(event.position);
                        cx.emit(PreviewEvent::TextMenu {
                            position: event.position,
                        });
                    });
                }
            })
            .children(follow)
            .into_any_element()
    }

    #[expect(
        clippy::type_complexity,
        reason = "selection range, caret, hits and dragging for one sheet"
    )]
    fn sheet_marks(
        &self,
        look: bool,
        page: u32,
    ) -> (Option<(u32, u32)>, Option<u32>, Vec<(u32, u32, bool)>, bool) {
        let marks = self.previewer.pdf.borrow();
        let sel = marks.surface(look);
        let on_page = sel.armed && sel.page == page;
        let range = (on_page && sel.selected())
            .then_some((sel.anchor.min(sel.head), sel.anchor.max(sel.head)));
        let caret = (on_page && sel.caret).then_some(sel.anchor);
        let dragging = sel.dragging && sel.page == page;
        let hits = marks.find.as_ref().map_or_else(Vec::new, |find| {
            find.hits
                .iter()
                .enumerate()
                .filter(|(_, hit)| hit.page == page)
                .map(|(index, hit)| (hit.start, hit.end, index == find.at))
                .collect()
        });
        (range, caret, hits, dragging)
    }

    fn page_cells(&self, page: u32) -> Option<Arc<[PdfTextCell]>> {
        let PreviewBody::Pdf(view) = &self.preview.as_ref()?.body else {
            return None;
        };
        if view.page == page {
            return Some(Arc::clone(&view.render.text));
        }
        view.pane.text_of(page)
    }

    fn pdf_press(
        &mut self,
        look: bool,
        page: u32,
        at: (f32, f32),
        clicks: usize,
        shift: bool,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.previewer.pdf.borrow_mut().note(position);
        let Some(cells) = self.page_cells(page) else {
            return;
        };
        let Some(hit) = pdf::hit_test(&cells, at.0, at.1) else {
            return;
        };
        let (anchor, armed, same_page) = {
            let marks = self.previewer.pdf.borrow();
            let sel = marks.surface(look);
            (sel.anchor, sel.armed, sel.page == page)
        };
        let (start, end, caret, dragging) = match clicks {
            2 if !shift => {
                let (start, end) = pdf::word_bounds(&cells, hit);
                (start, end, false, false)
            }
            3.. if !shift => {
                let (start, end) = pdf::line_bounds(&cells, hit);
                (start, end, false, false)
            }
            _ if shift && armed && same_page => (anchor, hit, anchor == hit, true),
            _ => (hit, hit, true, true),
        };
        assign(
            self.previewer.pdf.borrow_mut().surface_mut(look),
            page,
            start,
            end,
            caret,
            &cells,
            dragging,
        );
        cx.notify();
    }

    fn pdf_drag(&mut self, look: bool, page: u32, at: (f32, f32), cx: &mut Context<Self>) {
        let (dragging, anchor, head, caret) = {
            let marks = self.previewer.pdf.borrow();
            let sel = marks.surface(look);
            (
                sel.dragging && sel.page == page,
                sel.anchor,
                sel.head,
                sel.caret,
            )
        };
        if !dragging {
            return;
        }
        let Some(cells) = self.page_cells(page) else {
            return;
        };
        let Some(hit) = pdf::hit_test(&cells, at.0, at.1) else {
            return;
        };
        if head == hit && caret == (anchor == hit) {
            return;
        }
        assign(
            self.previewer.pdf.borrow_mut().surface_mut(look),
            page,
            anchor,
            hit,
            anchor == hit,
            &cells,
            true,
        );
        cx.notify();
    }

    fn pdf_release(&mut self, look: bool, page: u32) {
        let mut marks = self.previewer.pdf.borrow_mut();
        let sel = marks.surface_mut(look);
        if sel.page == page {
            sel.dragging = false;
        }
    }

    /// Ctrl+C of a PDF selection, when there is one on the surface the keys act on.
    pub(super) fn copy_pdf_text(&self) -> Option<String> {
        self.previewer.pdf.borrow().copied(self.props.look_open)
    }

    /// Select all of the page on screen.
    pub(super) fn select_all_pdf(&mut self, cx: &mut Context<Self>) {
        let look = self.props.look_open;
        let Some(page) = self.pdf_focus_page(look) else {
            return;
        };
        let Some(cells) = self.page_cells(page) else {
            return;
        };
        if cells.is_empty() {
            return;
        }
        let last = u32::try_from(cells.len() - 1).unwrap_or(0);
        assign(
            self.previewer.pdf.borrow_mut().surface_mut(look),
            page,
            0,
            last,
            false,
            &cells,
            false,
        );
        cx.notify();
    }

    fn pdf_focus_page(&self, look: bool) -> Option<u32> {
        let PreviewBody::Pdf(view) = &self.preview.as_ref()?.body else {
            return None;
        };
        if look || view.render.pages <= 1 {
            return Some(view.page);
        }
        let sel = self.previewer.pdf.borrow();
        let sel = sel.surface(look);
        if sel.armed {
            return Some(sel.page);
        }
        view.pane.focus_page().or(Some(view.page))
    }
}

fn assign(
    sel: &mut Sel,
    page: u32,
    anchor: u32,
    head: u32,
    caret: bool,
    cells: &[PdfTextCell],
    dragging: bool,
) {
    sel.page = page;
    sel.anchor = anchor;
    sel.head = head;
    sel.caret = caret;
    sel.dragging = dragging;
    sel.armed = true;
    sel.copied = if caret {
        String::new()
    } else {
        pdf::selected_text(cells, anchor, head)
    };
}

fn norm(at: Point<Pixels>, bounds: Bounds<Pixels>) -> (f32, f32) {
    let width = f32::from(bounds.size.width).max(1.);
    let height = f32::from(bounds.size.height).max(1.);
    (
        f32::from(at.x - bounds.left()) / width,
        f32::from(at.y - bounds.top()) / height,
    )
}

fn drag_follow(
    this: Entity<PreviewPane>,
    look: bool,
    page: u32,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let moved = this.clone();
            let area = Rc::clone(&bounds);
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && event.pressed_button == Some(MouseButton::Left)
                    && let Some(placed) = area.get()
                {
                    let at = norm(event.position, placed);
                    moved.update(cx, |pane, cx| pane.pdf_drag(look, page, at, cx));
                }
            });
            let up = this.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    up.update(cx, |pane, _| pane.pdf_release(look, page));
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .w(px(0.))
    .h(px(0.))
    .into_any_element()
}

fn highlight_layer(
    cells: &[PdfTextCell],
    size: Size<Pixels>,
    range: Option<(u32, u32)>,
    caret: Option<u32>,
    hits: &[(u32, u32, bool)],
) -> Vec<AnyElement> {
    let mut layer = Vec::new();
    if let Some((start, end)) = range {
        for rect in pdf::range_rects(cells, start, end) {
            layer.push(shade(rect, size, false));
        }
    }
    if let Some(index) = caret
        && let Some(cell) = cells.get(index as usize)
        && cell.ch != '\n'
    {
        let [x, y0, _, y1] = cell.rect;
        layer.push(caret_bar(x, y0, y1, size));
    }
    for &(start, end, current) in hits {
        for rect in pdf::range_rects(cells, start, end) {
            layer.push(shade(rect, size, current));
        }
    }
    layer
}

fn shade(rect: [f32; 4], size: Size<Pixels>, current: bool) -> AnyElement {
    let width = f32::from(size.width);
    let height = f32::from(size.height);
    div()
        .absolute()
        .left(px(width * rect[0]))
        .top(px(height * rect[1]))
        .w(px((width * (rect[2] - rect[0])).max(1.)))
        .h(px((height * (rect[3] - rect[1])).max(1.)))
        .bg(theme::text_selection())
        .when(current, |mark| {
            mark.border_1().border_color(theme::signal())
        })
        .into_any_element()
}

fn caret_bar(x: f32, y0: f32, y1: f32, size: Size<Pixels>) -> AnyElement {
    let height = f32::from(size.height);
    div()
        .absolute()
        .left(px(f32::from(size.width) * x))
        .top(px(height * y0))
        .w(px(1.))
        .h(px((height * (y1 - y0)).max(1.)))
        .bg(theme::signal())
        .into_any_element()
}

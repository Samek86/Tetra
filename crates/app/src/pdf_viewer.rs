//! Tetra's own PDF viewer window: the formal way to read a PDF, beside the preview pane and
//! Quick Look. Pages are drawn by the same renderer as the preview (hayro, with the operating
//! system's renderer as its fallback), text can be selected and copied, Ctrl+F finds text, and
//! the toolbar also opens the file in the app the system has associated with PDFs. The wheel
//! scrolls a zoomed page and turns the page at its end (as in Quick Look); Ctrl+wheel and a
//! touchpad pinch zoom around the pointer.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use arke_platform::pdf::{self, PdfHit};
use arke_platform::types::PdfTextCell;
use gpui::{
    App, Bounds, ClickEvent, Context, DispatchPhase, Entity, FocusHandle, Focusable, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, PinchEvent, Pixels,
    Point, Render, ScrollEvent, ScrollHandle, SharedString, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions, actions, canvas, div, img, point, prelude::*, px, size, svg,
};

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, IconButton, IconButtonSize};
use crate::explorer::{Services, caption_buttons};
use crate::platform::spawn_thread;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, UiFont as _};

const CONTEXT: &str = "PdfViewer";
const WIDTH: f32 = 980.;
const HEIGHT: f32 = 1080.;
const MIN_ZOOM: f32 = 0.5;
const MAX_ZOOM: f32 = 4.;
/// Zoom change per Ctrl+wheel notch (Quick Look's pace).
const WHEEL_ZOOM_STEP: f32 = 1.2;
/// A touchpad pinch that reaches the window as Ctrl+wheel sends many small deltas, each a
/// fraction of a notch; deltas under a notch count this many times over, as in Quick Look.
const PRECISE_GAIN: f32 = 3.;

/// Zoom notches (positive = in) of a vertical wheel delta, `line` being one line of it: three
/// lines are one notch, the Windows default for a mouse wheel.
fn wheel_notches(delta_y: Pixels, line: Pixels) -> f32 {
    let notches = delta_y / (line * 3.);
    if notches.abs() < 1. {
        notches * PRECISE_GAIN
    } else {
        notches
    }
}

/// Zoom notches of a touchpad pinch that changed the scale by `delta` (0.2 is 20 %).
fn pinch_notches(delta: f32) -> f32 {
    (1. + delta).max(0.05).ln() / WHEEL_ZOOM_STEP.ln()
}

/// Adds a wheel delta at a page's end to `carry` (in notches, down negative) and says whether
/// a whole notch has built up into a page turn: `Some(true)` next, `Some(false)` previous.
/// A touchpad sends fractions, so they add up; turning the wheel the other way starts over
/// instead of cancelling what built up.
fn page_turn_carry(carry: &mut f32, delta_y: Pixels, line: Pixels) -> Option<bool> {
    let notches = delta_y / (line * 3.);
    if *carry != 0. && (*carry < 0.) != (notches < 0.) {
        *carry = 0.;
    }
    *carry += notches;
    if carry.abs() < 1. {
        return None;
    }
    let down = *carry < 0.;
    *carry = 0.;
    Some(down)
}

actions!(
    pdf_viewer,
    [
        ClosePdfViewer,
        PdfPrevPage,
        PdfNextPage,
        PdfFirstPage,
        PdfLastPage,
        PdfZoomIn,
        PdfZoomOut,
        PdfZoomFit,
        PdfFind,
        PdfCopy,
        PdfSelectAll,
        PdfOpenDefault
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", ClosePdfViewer, ctx),
        KeyBinding::new("left", PdfPrevPage, ctx),
        KeyBinding::new("pageup", PdfPrevPage, ctx),
        KeyBinding::new("right", PdfNextPage, ctx),
        KeyBinding::new("pagedown", PdfNextPage, ctx),
        KeyBinding::new("home", PdfFirstPage, ctx),
        KeyBinding::new("end", PdfLastPage, ctx),
        KeyBinding::new("ctrl-=", PdfZoomIn, ctx),
        KeyBinding::new("ctrl-+", PdfZoomIn, ctx),
        KeyBinding::new("ctrl--", PdfZoomOut, ctx),
        KeyBinding::new("ctrl-0", PdfZoomFit, ctx),
        KeyBinding::new("ctrl-f", PdfFind, ctx),
        KeyBinding::new("ctrl-c", PdfCopy, ctx),
        KeyBinding::new("ctrl-a", PdfSelectAll, ctx),
        KeyBinding::new("ctrl-o", PdfOpenDefault, ctx),
    ]);
}

/// The viewer windows open now, by file, so opening the same PDF again brings its window
/// forward instead of stacking another copy of it.
#[derive(Default)]
struct OpenViewers(HashMap<PathBuf, gpui::WindowHandle<PdfViewerWindow>>);

impl gpui::Global for OpenViewers {}

/// Opens `path` in Tetra's PDF viewer at `page` (0-based), or brings its window forward.
pub(crate) fn open(path: PathBuf, page: u32, services: Services, cx: &mut App) {
    if cx.try_global::<OpenViewers>().is_none() {
        cx.set_global(OpenViewers::default());
    }
    let existing = cx
        .try_global::<OpenViewers>()
        .and_then(|open| open.0.get(&path).copied());
    if let Some(handle) = existing
        && handle
            .update(cx, |viewer, window, cx| {
                viewer.go_to(page, cx);
                window.activate_window();
            })
            .is_ok()
    {
        return;
    }
    let title = file_name(&path);
    let (bounds, display_id) =
        crate::window_place::centered_on_current_display(size(px(WIDTH), px(HEIGHT)), cx);
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id,
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            focus: true,
            window_min_size: Some(size(px(560.), px(480.))),
            window_background: if theme::mica() {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            },
            ..Default::default()
        },
        |window, cx| {
            if let Some(hwnd) = crate::shell::window_ref(window) {
                crate::platform::sys::label_app_window(hwnd);
            }
            cx.new(|cx| PdfViewerWindow::new(path.clone(), page, services, window, cx))
        },
    );
    match opened {
        Ok(handle) => {
            cx.update_global::<OpenViewers, _>(|open, _| {
                open.0.insert(path, handle);
            });
        }
        Err(err) => log::error!("cannot open the PDF viewer: {err:#}"),
    }
}

fn file_name(path: &std::path::Path) -> String {
    // Both separators: a Windows path can be shown on Linux (a remote or archive item).
    let text = path.to_string_lossy();
    let name = text.rsplit(['\\', '/']).next().unwrap_or_default();
    if name.is_empty() {
        text.into_owned()
    } else {
        name.to_owned()
    }
}

/// One rendered page, ready to draw.
struct Page {
    image: Arc<gpui::RenderImage>,
    width: u32,
    height: u32,
    pages: u32,
    text: Arc<[PdfTextCell]>,
}

/// What a background job sends back.
enum Done {
    Page {
        page: u32,
        target: (u32, u32),
        result: Result<Page, String>,
    },
    Text {
        generation: u64,
        result: Result<pdf::PdfExtract, String>,
    },
    DefaultApp(Result<(), String>),
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent viewer flags: loading, in flight, selecting, find open/loading/failed/truncated"
)]
pub(crate) struct PdfViewerWindow {
    focus: FocusHandle,
    path: PathBuf,
    services: Services,
    tx: flume::Sender<Done>,
    _jobs: gpui::Task<()>,
    page: u32,
    pages: Option<u32>,
    rendered: Option<Page>,
    rendered_page: Option<u32>,
    loading: bool,
    error: Option<String>,
    notice: Option<String>,
    /// Zoom over the fit-to-window size; 1 is fit.
    zoom: f32,
    /// The box (device pixels) the page on screen was rendered for, and the window size and
    /// scale it was asked at, so a resize asks again only when the box really changes.
    asked: Option<(u32, (u32, u32))>,
    /// A render is running. Requests made meanwhile do not spawn more threads (a
    /// zoom or resize drag would pile up renders of sizes already left behind):
    /// only the latest is kept in [`Self::pending`] and started when this one lands.
    in_flight: bool,
    pending: Option<(u32, (u32, u32))>,
    /// The last request that failed. It is not retried on its own — the render loop
    /// would spin on it — but a page turn, zoom or resize asks again.
    failed: Option<(u32, (u32, u32))>,
    scroll: ScrollHandle,
    scrollbar_drag: crate::scrollbar::ScrollbarDrag,
    hscrollbar_drag: crate::scrollbar::ScrollbarDrag,
    /// Wheel notches built up at a page's end, not yet a whole page turn.
    wheel_carry: f32,
    /// Where the page was drawn at the last layout, for turning mouse positions into page
    /// coordinates (selection).
    page_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Selected cells on the page on screen: anchor and head, inclusive.
    selection: Option<(u32, u32)>,
    selecting: bool,
    find_open: bool,
    find: Entity<TextInput>,
    find_pages: Option<Vec<Arc<[PdfTextCell]>>>,
    /// The background text read stopped early: find does not cover the whole document.
    find_truncated: bool,
    find_loading: bool,
    find_failed: bool,
    find_hits: Vec<PdfHit>,
    find_at: usize,
    find_generation: u64,
}

impl PdfViewerWindow {
    fn new(
        path: PathBuf,
        page: u32,
        services: Services,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let (tx, rx) = flume::unbounded::<Done>();
        let jobs = cx.spawn(async move |this, cx| {
            while let Ok(done) = rx.recv_async().await {
                if this.update(cx, |this, cx| this.on_done(done, cx)).is_err() {
                    break;
                }
            }
        });
        let find = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_max_len(200);
            input
        });
        cx.subscribe(&find, |this, _, event: &InputEvent, cx| {
            this.on_find_input(event, cx);
        })
        .detach();
        Self {
            focus,
            path,
            services,
            tx,
            _jobs: jobs,
            page,
            pages: None,
            rendered: None,
            rendered_page: None,
            loading: false,
            error: None,
            notice: None,
            zoom: 1.,
            asked: None,
            in_flight: false,
            pending: None,
            failed: None,
            scroll: ScrollHandle::new(),
            scrollbar_drag: crate::scrollbar::ScrollbarDrag::default(),
            hscrollbar_drag: crate::scrollbar::ScrollbarDrag::default(),
            wheel_carry: 0.,
            page_bounds: Rc::default(),
            selection: None,
            selecting: false,
            find_open: false,
            find,
            find_pages: None,
            find_truncated: false,
            find_loading: false,
            find_failed: false,
            find_hits: Vec::new(),
            find_at: 0,
            find_generation: 0,
        }
    }

    fn on_done(&mut self, done: Done, cx: &mut Context<Self>) {
        match done {
            Done::Page {
                page,
                target,
                result,
            } => {
                self.in_flight = false;
                let succeeded = result.is_ok();
                match result {
                    Ok(rendered) => {
                        let pages = rendered.pages.max(1);
                        self.pages = Some(pages);
                        if self.page >= pages {
                            self.page = pages.saturating_sub(1);
                        }
                        if let Some(old) = self.rendered.replace(rendered) {
                            crate::media::drop_image_later(old.image, cx);
                        }
                        // The renderer clamps a page past the end to the last one:
                        // what is on screen is that page, not the one asked for.
                        self.rendered_page = Some(page.min(pages.saturating_sub(1)));
                        self.error = None;
                        self.failed = None;
                    }
                    Err(error) => {
                        self.error = Some(error);
                        // Asked is cleared so a later ask can retry; `failed` keeps
                        // the render loop from retrying this exact request by itself.
                        self.asked = None;
                        self.failed = Some((page, target));
                    }
                }
                // The latest request made while this one ran, unless it is the one
                // that just failed.
                if let Some(want) = self.pending.take()
                    && self.failed != Some(want)
                    && !(succeeded && want == (page, target))
                {
                    self.asked = Some(want);
                    self.spawn_render(want);
                }
                self.loading = self.in_flight;
            }
            Done::Text { generation, result } => {
                if generation != self.find_generation {
                    return;
                }
                self.find_loading = false;
                if let Ok(extract) = result {
                    self.find_pages = Some(extract.pages);
                    self.find_truncated = extract.truncated;
                    self.find_failed = false;
                } else {
                    self.find_pages = None;
                    self.find_failed = true;
                }
                self.run_find(cx);
            }
            Done::DefaultApp(Err(error)) => {
                self.notice = Some(
                    t!(
                        "error.open_failed",
                        name = file_name(&self.path),
                        error = error
                    )
                    .into_owned(),
                );
            }
            Done::DefaultApp(Ok(())) => {}
        }
        cx.notify();
    }

    /// Asks for the current page at `target` device pixels, unless that exact page and box
    /// are already on screen or on their way.
    fn request(&mut self, target: (u32, u32)) {
        let want = (self.page, target);
        if self.asked == Some(want) || self.failed == Some(want) {
            return;
        }
        self.asked = Some(want);
        if self.in_flight {
            // Latest wins: an older pending request is simply replaced.
            self.pending = Some(want);
            return;
        }
        self.spawn_render(want);
    }

    fn spawn_render(&mut self, want: (u32, (u32, u32))) {
        let (page, target) = want;
        self.in_flight = true;
        self.loading = true;
        let shell = Arc::clone(&self.services.shell);
        let path = self.path.clone();
        let tx = self.tx.clone();
        spawn_thread("pdf-viewer-page", move || {
            let result = shell
                .render_pdf(&path, page, target)
                .map_err(|err| err.to_string())
                .and_then(|render| {
                    let (width, height, pages) =
                        (render.image.width, render.image.height, render.pages);
                    crate::media::to_render_image(render.image)
                        .map(|image| Page {
                            image,
                            width,
                            height,
                            pages,
                            text: render.text,
                        })
                        .ok_or_else(|| t!("preview.pdf_unreadable").into_owned())
                });
            let _ = tx.send(Done::Page {
                page,
                target,
                result,
            });
        });
    }

    fn go_to(&mut self, page: u32, cx: &mut Context<Self>) {
        let last = self.pages.map_or(page, |pages| pages.saturating_sub(1));
        let page = page.min(last);
        if page != self.page {
            self.page = page;
            self.selection = None;
            self.asked = None;
            self.failed = None;
            self.wheel_carry = 0.;
            self.scroll.set_offset(point(px(0.), px(0.)));
            cx.notify();
        }
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        if forward {
            self.go_to(self.page.saturating_add(1), cx);
        } else {
            self.go_to(self.page.saturating_sub(1), cx);
        }
    }

    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        if (zoom - self.zoom).abs() > f32::EPSILON {
            self.zoom = zoom;
            self.asked = None;
            self.failed = None;
            cx.notify();
        }
    }

    /// Ctrl+wheel / pinch: zoom by `notches` (positive = in), keeping the page point under
    /// `at` where it is. The page grows by the zoom ratio around its top-left, so the scroll
    /// offset gives back the growth between that corner and the pointer; layout clamps the
    /// offset when the page ends up smaller than the stage (then it just recenters).
    fn zoom_around(&mut self, at: Point<Pixels>, notches: f32, cx: &mut Context<Self>) {
        if notches == 0. {
            return;
        }
        let before = self.zoom;
        self.set_zoom(before * WHEEL_ZOOM_STEP.powf(notches), cx);
        let ratio = self.zoom / before;
        if (ratio - 1.).abs() <= f32::EPSILON {
            return;
        }
        let bounds = self.page_bounds.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return;
        }
        let offset = self.scroll.offset();
        self.scroll.set_offset(point(
            offset.x - (at.x - bounds.origin.x) * (ratio - 1.),
            offset.y - (at.y - bounds.origin.y) * (ratio - 1.),
        ));
    }

    /// The wheel over the stage. Ctrl+wheel zooms; the plain wheel scrolls a zoomed page
    /// while it can and turns the page at its end, landing on the next page's top (or the
    /// previous page's bottom) so reading flows on. Returns whether the wheel was used, so
    /// the stage's own scrolling is stopped only then.
    fn on_wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) -> bool {
        let line = theme::scaled_px(20.);
        let delta = event.delta.pixel_delta(line);
        // Ctrl is what zooms, Alt beside it or not, as in the image viewer.
        if event.modifiers.control {
            self.zoom_around(event.position, wheel_notches(delta.y, line), cx);
            return true;
        }
        if delta.y == px(0.) || event.modifiers.shift {
            return false;
        }
        let Some(pages) = self.pages else {
            return false;
        };
        if pages < 2 {
            return false;
        }
        let down = delta.y < px(0.);
        let offset = self.scroll.offset();
        let max = self.scroll.max_offset();
        let at_edge = if down {
            offset.y <= -max.y + px(0.5)
        } else {
            offset.y >= px(-0.5)
        };
        if !at_edge {
            self.wheel_carry = 0.;
            return false;
        }
        let Some(down) = page_turn_carry(&mut self.wheel_carry, delta.y, line) else {
            // Part of a notch (a touchpad): taken, so the page does not bounce at its end
            // while the rest of the gesture builds up.
            return true;
        };
        let before = self.page;
        self.step(down, cx);
        if self.page != before {
            // Keep the sideways position of a zoomed page; going back lands at its end.
            self.scroll.set_offset(point(offset.x, px(0.)));
            if !down {
                self.scroll.scroll_to_bottom();
            }
        }
        true
    }

    /// Opens the file in the app associated with PDFs. A PDF whose default app is Tetra
    /// itself is not handed over: that would only start Tetra with it again.
    fn open_default_app(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        let shell = Arc::clone(&self.services.shell);
        let path = self.path.clone();
        let tx = self.tx.clone();
        spawn_thread("pdf-viewer-open", move || {
            let result = if shell.opens_with_arke(&path) {
                Err(t!("preview.open_in_tetra").into_owned())
            } else {
                shell.open(&path, None).map_err(|err| err.to_string())
            };
            let _ = tx.send(Done::DefaultApp(result));
        });
        cx.notify();
    }

    fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find_open = true;
        self.find.update(cx, |input, cx| {
            input.set_placeholder(t!("preview.pdf_find_placeholder").into_owned(), cx);
        });
        if self.find_pages.is_none() && !self.find_loading {
            self.find_generation += 1;
            let generation = self.find_generation;
            self.find_loading = true;
            self.find_failed = false;
            let path = self.path.clone();
            let tx = self.tx.clone();
            spawn_thread("pdf-viewer-text", move || {
                // The whole document's text, for find. A failure is reported as one,
                // not as an empty document with no matches.
                let result = pdf::extract_file(&path).map_err(|err| err.to_string());
                let _ = tx.send(Done::Text { generation, result });
            });
        } else if self.find_pages.is_some() {
            self.run_find(cx);
        }
        window.focus(&self.find.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_find();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Closes find and frees the whole document's characters it held; a read still
    /// running is disowned, so its result cannot refill what was just freed.
    fn end_find(&mut self) {
        self.find_open = false;
        self.find_hits.clear();
        self.find_pages = None;
        self.find_truncated = false;
        self.find_failed = false;
        self.find_loading = false;
        self.find_generation += 1;
    }

    fn on_find_input(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Cancel => {
                self.end_find();
                cx.notify();
            }
            InputEvent::Confirm => self.step_find(true, cx),
            InputEvent::Changed => self.run_find(cx),
        }
    }

    fn run_find(&mut self, cx: &mut Context<Self>) {
        let query = self.find.read(cx).text().to_owned();
        self.find_hits = match &self.find_pages {
            Some(pages) if !query.trim().is_empty() => pdf::search(pages, &query),
            _ => Vec::new(),
        };
        self.find_at = 0;
        if let Some(hit) = self.find_hits.first().copied() {
            self.reveal_hit(hit, cx);
        }
        cx.notify();
    }

    fn step_find(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.find_hits.is_empty() {
            return;
        }
        let total = self.find_hits.len();
        self.find_at = if forward {
            (self.find_at + 1) % total
        } else {
            (self.find_at + total - 1) % total
        };
        let hit = self.find_hits[self.find_at];
        self.reveal_hit(hit, cx);
        cx.notify();
    }

    fn reveal_hit(&mut self, hit: PdfHit, cx: &mut Context<Self>) {
        self.selection = Some((hit.start, hit.end));
        if hit.page != self.page {
            self.page = hit.page;
            self.asked = None;
            self.failed = None;
        }
        cx.notify();
    }

    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some((start, end)) = self.selection else {
            return;
        };
        let Some(page) = &self.rendered else {
            return;
        };
        if self.rendered_page != Some(self.page) {
            return;
        }
        let text = pdf::selected_text(&page.text, start, end);
        if text.is_empty() {
            return;
        }
        if let Err(err) = self.services.shell.set_clipboard_text(&text) {
            log::info!("pdf viewer copy failed: {err}");
        }
        cx.notify();
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        if let Some(page) = &self.rendered
            && self.rendered_page == Some(self.page)
            && !page.text.is_empty()
        {
            self.selection = Some((0, u32::try_from(page.text.len() - 1).unwrap_or(u32::MAX)));
            cx.notify();
        }
    }

    /// Mouse position as normalized page coordinates, from where the page was last drawn.
    fn page_at(&self, position: Point<Pixels>) -> Option<(f32, f32)> {
        let bounds = self.page_bounds.get();
        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
            return None;
        }
        let x = f32::from(position.x - bounds.origin.x) / f32::from(bounds.size.width);
        let y = f32::from(position.y - bounds.origin.y) / f32::from(bounds.size.height);
        Some((x.clamp(0., 1.), y.clamp(0., 1.)))
    }

    fn press_page(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if event.button != MouseButton::Left {
            return;
        }
        let Some((x, y)) = self.page_at(event.position) else {
            return;
        };
        let Some(page) = &self.rendered else {
            return;
        };
        if self.rendered_page != Some(self.page) {
            return;
        }
        let Some(hit) = pdf::hit_test(&page.text, x, y) else {
            self.selection = None;
            cx.notify();
            return;
        };
        self.selection = Some(if event.click_count >= 3 {
            pdf::line_bounds(&page.text, hit)
        } else if event.click_count == 2 {
            pdf::word_bounds(&page.text, hit)
        } else {
            (hit, hit)
        });
        self.selecting = event.click_count == 1;
        cx.notify();
    }

    fn drag_page(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.selecting {
            return;
        }
        let Some((x, y)) = self.page_at(event.position) else {
            return;
        };
        let Some(page) = &self.rendered else {
            return;
        };
        if let (Some((anchor, _)), Some(hit)) = (self.selection, pdf::hit_test(&page.text, x, y))
            && self.selection != Some((anchor, hit))
        {
            self.selection = Some((anchor, hit));
            cx.notify();
        }
    }
}

impl Focusable for PdfViewerWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PdfViewerWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        // The stage under the toolbar, less its padding: the box the page fits in at zoom 1.
        let stage = size(
            (viewport.width - theme::s_16() * 2.).max(px(1.)),
            (viewport.height - theme::h_bar() - theme::s_16() * 2.).max(px(1.)),
        );
        let target = (
            (f32::from(stage.width) * scale * self.zoom).round().max(1.) as u32,
            (f32::from(stage.height) * scale * self.zoom)
                .round()
                .max(1.) as u32,
        );
        self.request(target);
        div()
            .id("pdf-viewer")
            .debug_selector(|| "pdf-viewer".into())
            .a11y_lazy(gpui::Role::Document, || file_name(&self.path))
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ClosePdfViewer, window, cx| {
                // Esc closes the find bar first, then the window.
                if this.find_open {
                    this.close_find(window, cx);
                } else {
                    window.remove_window();
                }
            }))
            // While find is open the keys belong to its field: arrows move its cursor and
            // Ctrl+C / Ctrl+A act on its text, not on the page.
            .on_action(cx.listener(|this, _: &PdfPrevPage, _, cx| {
                if !this.find_open {
                    this.step(false, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfNextPage, _, cx| {
                if !this.find_open {
                    this.step(true, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfFirstPage, _, cx| {
                if !this.find_open {
                    this.go_to(0, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfLastPage, _, cx| {
                if !this.find_open {
                    let last = this.pages.map_or(this.page, |p| p.saturating_sub(1));
                    this.go_to(last, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfZoomIn, _, cx| {
                let zoom = this.zoom * 1.25;
                this.set_zoom(zoom, cx);
            }))
            .on_action(cx.listener(|this, _: &PdfZoomOut, _, cx| {
                let zoom = this.zoom / 1.25;
                this.set_zoom(zoom, cx);
            }))
            .on_action(cx.listener(|this, _: &PdfZoomFit, _, cx| this.set_zoom(1., cx)))
            .on_action(cx.listener(|this, _: &PdfFind, window, cx| {
                this.open_find(window, cx);
            }))
            .on_action(cx.listener(|this, _: &PdfCopy, _, cx| {
                if !this.find_open {
                    this.copy_selection(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfSelectAll, _, cx| {
                if !this.find_open {
                    this.select_all(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PdfOpenDefault, _, cx| {
                this.open_default_app(cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(self.toolbar(window, cx))
            .children(self.find_bar(window, cx))
            .children(self.notice.as_ref().map(|notice| {
                div()
                    .flex_none()
                    .px(theme::s_16())
                    .py(theme::s_6())
                    .text_size(theme::fs_12())
                    .text_color(theme::danger())
                    .child(notice.clone())
            }))
            .child(self.stage(stage, cx))
    }
}

impl PdfViewerWindow {
    #[expect(
        clippy::too_many_lines,
        reason = "the toolbar's controls in the order they are drawn"
    )]
    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let pages = self.pages.unwrap_or(0);
        let page_label = if self.loading && pages == 0 {
            "…".to_owned()
        } else if pages > 0 {
            t!(
                "preview.page_of",
                page = arke_core::format::format_count((self.page as usize).saturating_add(1)),
                pages = arke_core::format::format_count(pages as usize)
            )
            .into_owned()
        } else {
            String::new()
        };
        div()
            .flex_none()
            .h(theme::h_bar())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .pl(theme::s_16())
            .pr(theme::s_8())
            .child(
                div()
                    .id("pdf-viewer-titlebar")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(
                        svg()
                            .path(Icon::Preview.path())
                            .size(theme::icon())
                            .flex_none()
                            .text_color(theme::text_muted()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(theme::FW_STRONG)
                            .child(file_name(&self.path)),
                    ),
            )
            .child(icon_button(
                "pdf-viewer-prev",
                Icon::ArrowLeft,
                self.page > 0,
                t!("preview.prev_page").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| this.step(false, cx)),
            ))
            .child(
                div()
                    .min_w(theme::scaled_px(96.))
                    .flex()
                    .justify_center()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(page_label),
            )
            .child(icon_button(
                "pdf-viewer-next",
                Icon::ArrowRight,
                pages > 0 && self.page.saturating_add(1) < pages,
                t!("preview.next_page").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| this.step(true, cx)),
            ))
            .child(divider())
            .child(
                Button::new("pdf-viewer-zoom-out", "−")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Quiet)
                    .disabled(self.zoom <= MIN_ZOOM)
                    .key_stop()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let zoom = this.zoom / 1.25;
                        this.set_zoom(zoom, cx);
                    }))
                    .into_any_element(),
            )
            .child(
                Button::new(
                    "pdf-viewer-zoom-fit",
                    format!("{}%", (self.zoom * 100.).round() as i32),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Quiet)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_zoom(1., cx)))
                .into_any_element(),
            )
            .child(icon_button(
                "pdf-viewer-zoom-in",
                Icon::Plus,
                self.zoom < MAX_ZOOM,
                t!("preview.zoom_in").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    let zoom = this.zoom * 1.25;
                    this.set_zoom(zoom, cx);
                }),
            ))
            .child(divider())
            .child(
                Button::new(
                    "pdf-viewer-open-default",
                    t!("preview.open_default_app").into_owned(),
                )
                .icon(Icon::External)
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Standard)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.open_default_app(cx);
                }))
                .into_any_element(),
            )
            .child(caption_buttons(window))
            .into_any_element()
    }

    fn find_bar(&self, window: &Window, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.find_open {
            return None;
        }
        let total = self.find_hits.len();
        // Loading, failed and no-matches are different answers; a trailing + marks
        // a partial search (truncated read, or the hit cap).
        let partial = self.find_truncated || total >= pdf::MAX_HITS;
        let label = if self.find.read(cx).text().trim().is_empty() {
            String::new()
        } else if total == 0 && self.find_loading {
            "…".to_owned()
        } else if total == 0 && self.find_failed {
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
                n = arke_core::format::format_count(self.find_at + 1),
                total = arke_core::format::format_count(total)
            )
            .into_owned();
            if partial {
                label.push('+');
            }
            label
        };
        let _ = window;
        Some(
            div()
                .flex_none()
                .px(theme::s_16())
                .pb(theme::s_8())
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("pdf-viewer-find")
                        .debug_selector(|| "pdf-viewer-find".into())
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
                        .child(
                            svg()
                                .path(Icon::Search.path())
                                .size(theme::icon_sm())
                                .flex_none()
                                .text_color(theme::text_muted()),
                        )
                        .child(div().w(theme::scaled_px(220.)).child(self.find.clone()))
                        .child(
                            div()
                                .min_w(theme::scaled_px(72.))
                                .flex()
                                .justify_center()
                                .child(label),
                        )
                        .child(icon_button(
                            "pdf-viewer-find-prev",
                            Icon::ArrowUp,
                            total > 0,
                            t!("preview.pdf_find_prev").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.step_find(false, cx);
                            }),
                        ))
                        .child(icon_button(
                            "pdf-viewer-find-next",
                            Icon::ArrowDown,
                            total > 0,
                            t!("preview.pdf_find_next").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.step_find(true, cx);
                            }),
                        ))
                        .child(icon_button(
                            "pdf-viewer-find-close",
                            Icon::Close,
                            true,
                            t!("preview.pdf_find_close").into_owned(),
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.close_find(window, cx);
                            }),
                        )),
                )
                .into_any_element(),
        )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the stage in order: error, loading, page, selection, scrollbars"
    )]
    fn stage(&self, stage: gpui::Size<Pixels>, cx: &mut Context<Self>) -> gpui::AnyElement {
        if let Some(error) = &self.error
            && self.rendered.is_none()
        {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .px(theme::s_16())
                .text_center()
                .text_color(theme::text_subtle())
                .child(error.clone())
                .into_any_element();
        }
        let Some(page) = &self.rendered else {
            // Still drawing is not unreadable: the first page takes a moment.
            let label = if self.loading {
                "…".to_owned()
            } else {
                t!("preview.pdf_unreadable").into_owned()
            };
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::text_subtle())
                .child(label)
                .into_any_element();
        };
        // The page at the zoom asked for: fit inside the stage at zoom 1, larger (and
        // scrolled) past it, smaller below it.
        let fit = (f32::from(stage.width) / page.width.max(1) as f32)
            .min(f32::from(stage.height) / page.height.max(1) as f32);
        let shown = size(
            px(page.width as f32 * fit * self.zoom),
            px(page.height as f32 * fit * self.zoom),
        );
        let measure = Rc::clone(&self.page_bounds);
        let sheet = div()
            .relative()
            .w(shown.width)
            .h(shown.height)
            .flex_none()
            .bg(gpui::white())
            .shadow(theme::elev_2())
            .child(
                img(Arc::clone(&page.image))
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            )
            .children(self.selection_rects(page, shown))
            .child(
                gpui::canvas(move |bounds, _, _| measure.set(bounds), |_, (), _, _| {})
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.press_page(event, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.drag_page(event, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.selecting = false;
                }),
            );
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("pdf-viewer-stage")
                    .debug_selector(|| "pdf-viewer-stage".into())
                    .flex_1()
                    .min_h_0()
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .min_w_full()
                            .min_h_full()
                            .p(theme::s_16())
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(sheet),
                    ),
            )
            .child(Self::wheel_capture(cx))
            .children(self.scrollbars())
            .into_any_element()
    }

    fn scrollbars(&self) -> [gpui::AnyElement; 2] {
        [
            crate::scrollbar::scrollbar(self.scroll.clone(), Rc::clone(&self.scrollbar_drag))
                .into_any_element(),
            crate::scrollbar::hscrollbar(self.scroll.clone(), Rc::clone(&self.hscrollbar_drag))
                .into_any_element(),
        ]
    }

    /// Invisible layer over the stage taking Ctrl+wheel (zoom), a pinch, and the wheel at a
    /// page's end (page turns) before the stage scrolls (capture phase, as in Quick Look).
    /// A wheel the viewer does not use is left to scroll the zoomed page.
    fn wheel_capture(cx: &mut Context<Self>) -> gpui::AnyElement {
        let this = cx.entity();
        canvas(
            |bounds, _, _| bounds,
            move |_, bounds, window, _| {
                let pinched = this.clone();
                window.on_mouse_event(move |e: &PinchEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture || !bounds.contains(&e.position) {
                        return;
                    }
                    pinched.update(cx, |this, cx| {
                        this.zoom_around(e.position, pinch_notches(e.delta), cx);
                    });
                    cx.stop_propagation();
                });
                window.on_mouse_event(move |e: &ScrollEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture || !bounds.contains(&e.position) {
                        return;
                    }
                    if this.update(cx, |this, cx| this.on_wheel(e, cx)) {
                        cx.stop_propagation();
                    }
                });
            },
        )
        // Pinned to the corner: without insets an absolute box sits where it would flow,
        // below the stage's content.
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// Highlight rectangles for the selection (and the current find hit, which is the
    /// selection while find is open), over the page as drawn.
    fn selection_rects(&self, page: &Page, shown: gpui::Size<Pixels>) -> Vec<gpui::AnyElement> {
        if self.rendered_page != Some(self.page) {
            return Vec::new();
        }
        let Some((start, end)) = self.selection else {
            return Vec::new();
        };
        pdf::range_rects(&page.text, start, end)
            .into_iter()
            .map(|[x0, y0, x1, y1]| {
                div()
                    .absolute()
                    .left(shown.width * x0)
                    .top(shown.height * y0)
                    .w(shown.width * (x1 - x0).max(0.))
                    .h(shown.height * (y1 - y0).max(0.))
                    .bg(theme::text_selection())
                    .into_any_element()
            })
            .collect()
    }
}

fn divider() -> gpui::AnyElement {
    div()
        .w(px(1.))
        .h(theme::s_16())
        .mx(theme::s_2())
        .bg(theme::line())
        .into_any_element()
}

fn icon_button(
    id: &'static str,
    icon: Icon,
    enabled: bool,
    tip: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> gpui::AnyElement {
    let tip = SharedString::from(tip);
    IconButton::new(id, icon, tip.clone())
        .size(IconButtonSize::Small)
        .quiet()
        .disabled(!enabled)
        .into_div()
        .when(enabled, |d| d.on_click(on_click))
        .tooltip(crate::workspace::tooltip(tip))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_stays_in_bounds() {
        assert_eq!(MIN_ZOOM.clamp(MIN_ZOOM, MAX_ZOOM), MIN_ZOOM);
        assert_eq!(MAX_ZOOM.clamp(MIN_ZOOM, MAX_ZOOM), MAX_ZOOM);
    }

    #[test]
    fn a_wheel_notch_is_three_lines() {
        let line = px(20.);
        // Wheel up (positive) zooms in one notch; wheel down zooms out.
        assert_eq!(wheel_notches(px(60.), line), 1.);
        assert_eq!(wheel_notches(px(-60.), line), -1.);
        // A touchpad's small deltas weigh more, so a pinch zooms at the fingers' pace.
        assert!((wheel_notches(px(20.), line) - 1.).abs() < f32::EPSILON);
        assert_eq!(pinch_notches(0.), 0.);
        assert!((pinch_notches(0.2) - 1.).abs() < 0.01);
    }

    #[test]
    fn page_turns_build_up_from_touchpad_fractions() {
        let line = px(20.);
        let mut carry = 0.;
        // One mouse notch down turns at once.
        assert_eq!(page_turn_carry(&mut carry, px(-60.), line), Some(true));
        assert_eq!(carry, 0.);
        // Touchpad fractions add up to a turn, and only then.
        assert_eq!(page_turn_carry(&mut carry, px(-20.), line), None);
        assert_eq!(page_turn_carry(&mut carry, px(-20.), line), None);
        assert_eq!(page_turn_carry(&mut carry, px(-20.), line), Some(true));
        // Turning back starts over instead of cancelling, then turns back.
        assert_eq!(page_turn_carry(&mut carry, px(-40.), line), None);
        assert_eq!(page_turn_carry(&mut carry, px(40.), line), None);
        assert_eq!(page_turn_carry(&mut carry, px(40.), line), Some(false));
        assert_eq!(carry, 0.);
    }

    #[test]
    fn the_title_is_the_file_name() {
        assert_eq!(
            file_name(std::path::Path::new(r"C:\docs\report.pdf")),
            "report.pdf"
        );
        assert_eq!(
            file_name(std::path::Path::new("/home/a/report.pdf")),
            "report.pdf"
        );
    }
}

//! Tetra's own Markdown viewer window: the formal way to read a Markdown file, beside the
//! preview pane and Quick Look, in PoitoMark2's view-mode style (see `explorer::markdown_view`).
//! Read-only: the wheel scrolls, Ctrl+wheel zooms, Ctrl+F finds, text can be selected and
//! copied, the file reloads itself when it changes on disk, and the toolbar also opens it in
//! the app the system has associated with Markdown. The module is independent of the explorer:
//! it only shares the renderer, the text selection surface and the folder-image loader.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use gpui::{
    App, ClickEvent, Context, DispatchPhase, Entity, FocusHandle, Focusable, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, PinchEvent, Render, ScrollHandle, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowOptions, actions, canvas, div,
    point, prelude::*, px, size, svg,
};
use rust_i18n::t;

use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, IconButton, IconButtonSize};
use crate::explorer::markdown_view::{MdState, count_matches, markdown_find, page_column};
use crate::explorer::{MdImages, Services, TextSelect, caption_buttons, load_markdown_images};
use crate::platform::spawn_thread;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, UiFont as _};

const CONTEXT: &str = "MarkdownViewer";
const WIDTH: f32 = 980.;
const HEIGHT: f32 = 1080.;
const MIN_ZOOM: f32 = 0.5;
const MAX_ZOOM: f32 = 3.;
const MAX_BYTES: u64 = 8 * 1024 * 1024;

actions!(
    markdown_viewer,
    [
        CloseMarkdownViewer,
        MarkdownZoomIn,
        MarkdownZoomOut,
        MarkdownZoomFit,
        MarkdownFind,
        MarkdownCopy,
        MarkdownSelectAll,
        MarkdownOpenDefault,
        MarkdownToggleFullWidth
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", CloseMarkdownViewer, ctx),
        KeyBinding::new("ctrl-=", MarkdownZoomIn, ctx),
        KeyBinding::new("ctrl-+", MarkdownZoomIn, ctx),
        KeyBinding::new("ctrl--", MarkdownZoomOut, ctx),
        KeyBinding::new("ctrl-0", MarkdownZoomFit, ctx),
        KeyBinding::new("ctrl-f", MarkdownFind, ctx),
        KeyBinding::new("ctrl-c", MarkdownCopy, ctx),
        KeyBinding::new("ctrl-a", MarkdownSelectAll, ctx),
        KeyBinding::new("ctrl-o", MarkdownOpenDefault, ctx),
        KeyBinding::new("f7", MarkdownToggleFullWidth, ctx),
    ]);
}

/// The viewer windows open now, by file, so opening the same file again brings its window
/// forward instead of stacking another copy of it.
#[derive(Default)]
struct OpenViewers(HashMap<PathBuf, gpui::WindowHandle<MarkdownViewerWindow>>);

impl gpui::Global for OpenViewers {}

/// Opens `path` in Tetra's Markdown viewer, or brings its window forward.
pub(crate) fn open(path: PathBuf, services: Services, cx: &mut App) {
    if cx.try_global::<OpenViewers>().is_none() {
        cx.set_global(OpenViewers::default());
    }
    let existing = cx
        .try_global::<OpenViewers>()
        .and_then(|open| open.0.get(&path).copied());
    if let Some(handle) = existing
        && handle
            .update(cx, |_, window, _| window.activate_window())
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
            cx.new(|cx| MarkdownViewerWindow::new(path.clone(), services, window, cx))
        },
    );
    match opened {
        Ok(handle) => {
            cx.update_global::<OpenViewers, _>(|open, _| {
                open.0.insert(path, handle);
            });
        }
        Err(err) => log::error!("cannot open the Markdown viewer: {err:#}"),
    }
}

fn file_name(path: &std::path::Path) -> String {
    let text = path.to_string_lossy();
    let name = text.rsplit(['\\', '/']).next().unwrap_or_default();
    if name.is_empty() {
        text.into_owned()
    } else {
        name.to_owned()
    }
}

/// What a background load sends back.
enum Done {
    Loaded {
        generation: u64,
        doc: Box<arke_core::markdown::Doc>,
        images: MdImages,
        stamp: Option<(SystemTime, u64)>,
    },
    Failed {
        generation: u64,
        error: String,
        /// The file's stamp when the load was attempted (`None`: it wasn't
        /// there), so the watch retries only once the stamp moves on.
        stamp: Option<(SystemTime, u64)>,
    },
    DefaultApp(Result<(), String>),
}

pub(crate) struct MarkdownViewerWindow {
    focus: FocusHandle,
    path: PathBuf,
    services: Services,
    tx: flume::Sender<Done>,
    _jobs: gpui::Task<()>,
    _watch: gpui::Task<()>,
    _release: gpui::Subscription,
    doc: Option<Arc<arke_core::markdown::Doc>>,
    images: MdImages,
    error: Option<String>,
    notice: Option<String>,
    zoom: f32,
    scroll: ScrollHandle,
    scrollbar_drag: crate::scrollbar::ScrollbarDrag,
    select: TextSelect,
    md_state: MdState,
    generation: u64,
    /// A load is in flight: the watch never starts a second one.
    loading: bool,
    /// The stamp the last load attempted. The watch reloads only when the
    /// file's stamp differs, so a failure (deleted, too large, unreadable)
    /// isn't retried every second, and a file that appears or changes is
    /// picked up again.
    attempted: Attempted,
    find_open: bool,
    find: Entity<TextInput>,
    find_total: usize,
    find_at: usize,
}

impl MarkdownViewerWindow {
    fn new(path: PathBuf, services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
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
        // Auto-reload: poll the file's stamp once a second while the window lives.
        let watch = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let alive = this.update(cx, |this, cx| {
                    // Reload when the stamp moves on from the last attempt,
                    // whether or not a document is shown: a file that was
                    // missing at open loads when it appears, and one deleted
                    // under a shown document fails once and says so instead
                    // of leaving the stale page up in silence.
                    if should_reload(this.loading, this.attempted, stamp_of(&this.path)) {
                        this.load(cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let find = cx.new(|cx| {
            let mut input = TextInput::new("", cx);
            input.set_max_len(200);
            input
        });
        cx.subscribe(&find, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Changed => this.refind(cx),
            InputEvent::Confirm => this.step_find(true, cx),
            InputEvent::Cancel => {
                this.find_open = false;
                cx.notify();
            }
        })
        .detach();
        // The window closed: its pictures out of every window's GPU atlas.
        let release = cx.on_release(|this, cx| drop_images(&this.images, cx));
        let mut this = Self {
            focus,
            path,
            services,
            tx,
            _jobs: jobs,
            _watch: watch,
            _release: release,
            doc: None,
            images: Arc::new(HashMap::new()),
            error: None,
            notice: None,
            zoom: 1.,
            scroll: ScrollHandle::new(),
            scrollbar_drag: crate::scrollbar::ScrollbarDrag::default(),
            select: TextSelect::default(),
            md_state: MdState::default(),
            generation: 0,
            loading: false,
            attempted: Attempted::Never,
            find_open: false,
            find,
            find_total: 0,
            find_at: 0,
        };
        this.load(cx);
        this
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.generation += 1;
        let generation = self.generation;
        let path = self.path.clone();
        let stamp = stamp_of(&path);
        let fs = Arc::clone(&self.services.fs);
        let shell = Arc::clone(&self.services.shell);
        let tx = self.tx.clone();
        spawn_thread("md-viewer-load", move || {
            // A panic must still answer, or `loading` would wedge the watch.
            let loaded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                load_doc(&path, fs.as_ref(), shell.as_ref())
            }));
            let done = match loaded {
                Ok(Ok((doc, images, loaded_stamp))) => Done::Loaded {
                    generation,
                    doc: Box::new(doc),
                    images,
                    stamp: loaded_stamp,
                },
                Ok(Err(error)) => Done::Failed {
                    generation,
                    error,
                    stamp,
                },
                Err(_) => {
                    log::error!("markdown viewer: loading {} panicked", path.display());
                    Done::Failed {
                        generation,
                        error: t!("convert.err_read", name = file_name(&path)).into_owned(),
                        stamp,
                    }
                }
            };
            let _ = tx.send(done);
        });
        cx.notify();
    }

    fn on_done(&mut self, done: Done, cx: &mut Context<Self>) {
        match done {
            Done::Loaded {
                generation,
                doc,
                images,
                stamp,
            } => {
                if generation != self.generation {
                    // Stale: its pictures were never shown, so free them from
                    // the GPU atlas instead of leaking a texture per reload.
                    drop_images(&images, cx);
                    return;
                }
                self.loading = false;
                self.attempted = Attempted::At(stamp);
                self.doc = Some(Arc::from(doc));
                let replaced = std::mem::replace(&mut self.images, images);
                drop_images(&replaced, cx);
                self.error = None;
                self.select.clear();
                self.refind(cx);
            }
            Done::Failed {
                generation,
                error,
                stamp,
            } => {
                if generation == self.generation {
                    self.loading = false;
                    self.attempted = Attempted::At(stamp);
                    // Shown over a stale document too (deleted or broken
                    // under it), not only when nothing loaded yet.
                    self.error = Some(error);
                }
            }
            Done::DefaultApp(Err(error)) => self.notice = Some(error),
            Done::DefaultApp(Ok(())) => self.notice = None,
        }
        cx.notify();
    }

    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        cx.notify();
    }

    fn open_default_app(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        let shell = Arc::clone(&self.services.shell);
        let path = self.path.clone();
        let tx = self.tx.clone();
        spawn_thread("md-viewer-open", move || {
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
        window.focus(&self.find.read(cx).focus_handle(cx), cx);
        self.refind(cx);
    }

    fn query(&self, cx: &App) -> String {
        self.find.read(cx).text().trim().to_owned()
    }

    fn refind(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        self.find_total = self
            .doc
            .as_ref()
            .map_or(0, |doc| count_matches(doc, &query));
        if self.find_at >= self.find_total {
            self.find_at = 0;
        }
        cx.notify();
    }

    fn step_find(&mut self, forward: bool, cx: &mut Context<Self>) {
        if self.find_total == 0 {
            return;
        }
        self.find_at = if forward {
            (self.find_at + 1) % self.find_total
        } else {
            (self.find_at + self.find_total - 1) % self.find_total
        };
        // Scroll roughly to the match: matches are spread through the document in order.
        let max = self.scroll.max_offset();
        if max.y > px(0.) && self.find_total > 1 {
            let ratio = self.find_at as f32 / (self.find_total - 1) as f32;
            let y = -max.y * ratio;
            self.scroll.set_offset(point(self.scroll.offset().x, y));
        }
        cx.notify();
    }

    fn copy_selection(&mut self, cx: &mut Context<Self>) {
        let Some((from, to)) = self.select.selected() else {
            return;
        };
        let text = self.select.recorded_text(from, to);
        if text.is_empty() {
            return;
        }
        let shell = Arc::clone(&self.services.shell);
        spawn_thread("md-viewer-copy", move || {
            if let Err(err) = shell.set_clipboard_text(&text) {
                log::warn!("markdown viewer: couldn't copy: {err}");
            }
        });
        cx.notify();
    }

    /// PoitoMark2's `preview_full_width`, Tetra's `markdown_full_width` setting.
    fn full_width(cx: &mut App) -> bool {
        crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .markdown_full_width
    }

    /// F7 / the toolbar button, as in PoitoMark2: flip the setting and save it.
    fn toggle_full_width(cx: &mut Context<Self>) {
        crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(|st| st.markdown_full_width = !st.markdown_full_width, cx);
        });
        cx.notify();
    }

    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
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
                    .id("md-viewer-titlebar")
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
            .child(
                Button::new("md-viewer-zoom-out", "−")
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
                    "md-viewer-zoom-fit",
                    format!("{}%", (self.zoom * 100.).round() as i32),
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Quiet)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.set_zoom(1., cx)))
                .into_any_element(),
            )
            .child(icon_button(
                "md-viewer-zoom-in",
                Icon::Plus,
                self.zoom < MAX_ZOOM,
                t!("preview.zoom_in").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    let zoom = this.zoom * 1.25;
                    this.set_zoom(zoom, cx);
                }),
            ))
            .child(icon_button(
                "md-viewer-full-width",
                Icon::ViewColumns,
                true,
                if Self::full_width(cx) {
                    t!("preview.markdown_limited_width").into_owned()
                } else {
                    t!("preview.markdown_full_width").into_owned()
                },
                cx.listener(|_, _: &ClickEvent, _, cx| {
                    Self::toggle_full_width(cx);
                }),
            ))
            .child(divider())
            .child(
                Button::new(
                    "md-viewer-open-default",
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

    fn find_bar(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.find_open {
            return None;
        }
        let total = self.find_total;
        let label = if self.query(cx).is_empty() {
            String::new()
        } else if total == 0 {
            t!("preview.pdf_find_none").into_owned()
        } else {
            t!(
                "preview.pdf_find_count",
                n = arke_core::format::format_count(self.find_at + 1),
                total = arke_core::format::format_count(total)
            )
            .into_owned()
        };
        Some(
            div()
                .flex_none()
                .px(theme::s_16())
                .pb(theme::s_8())
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("md-viewer-find")
                        .debug_selector(|| "md-viewer-find".into())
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
                            "md-viewer-find-prev",
                            Icon::ArrowUp,
                            total > 0,
                            t!("preview.pdf_find_prev").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.step_find(false, cx);
                            }),
                        ))
                        .child(icon_button(
                            "md-viewer-find-next",
                            Icon::ArrowDown,
                            total > 0,
                            t!("preview.pdf_find_next").into_owned(),
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.step_find(true, cx);
                            }),
                        ))
                        .child(icon_button(
                            "md-viewer-find-close",
                            Icon::Close,
                            true,
                            t!("preview.pdf_find_close").into_owned(),
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.find_open = false;
                                window.focus(&this.focus, cx);
                                cx.notify();
                            }),
                        )),
                )
                .into_any_element(),
        )
    }

    fn stage(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        if let Some(error) = &self.error
            && self.doc.is_none()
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
        let Some(doc) = &self.doc else {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::text_subtle())
                .child("…")
                .into_any_element();
        };
        self.select.begin_frame();
        let query = self.query(cx);
        let find = (self.find_open && !query.is_empty()).then_some(query.as_str());
        // PoitoMark2's page column (see `markdown_view::page_column`): full width or the
        // centered 840px card, by the `markdown_full_width` setting.
        let page = markdown_find(
            doc,
            &self.images,
            &self.md_state,
            &self.select,
            self.zoom,
            find,
            self.find_at,
            window,
            cx,
        );
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("md-viewer-stage")
                    .debug_selector(|| "md-viewer-stage".into())
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .cursor(gpui::CursorStyle::IBeam)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, e: &MouseDownEvent, _, cx| {
                            this.select.note_press(e.position);
                            if this
                                .select
                                .press(e.position, e.click_count, e.modifiers.shift)
                            {
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                        if this.select.held()
                            && e.pressed_button == Some(MouseButton::Left)
                            && this.select.drag(e.position)
                        {
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, _| this.select.release()),
                    )
                    .bg(crate::explorer::markdown_view::page_surface())
                    .child(page_column(page, Self::full_width(cx))),
            )
            .child(Self::wheel_capture(cx))
            .child(crate::scrollbar::scrollbar(
                self.scroll.clone(),
                Rc::clone(&self.scrollbar_drag),
            ))
            .into_any_element()
    }

    /// Ctrl+wheel and pinch zoom, taken in the capture phase before the stage scrolls;
    /// a plain wheel is left to scroll the document.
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
                        let zoom = this.zoom * (1. + e.delta);
                        this.set_zoom(zoom, cx);
                    });
                    cx.stop_propagation();
                });
                let wheeled = this;
                window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture
                        || !bounds.contains(&e.position)
                        || !e.modifiers.control
                    {
                        return;
                    }
                    // The shared sign: Ctrl+wheel up zooms in, down zooms out.
                    let notches =
                        crate::explorer::wheel_notches(e.delta, crate::explorer::lines_per_notch());
                    wheeled.update(cx, |this, cx| {
                        let zoom = this.zoom * 1.2f32.powf(notches);
                        this.set_zoom(zoom, cx);
                    });
                    cx.stop_propagation();
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

impl Focusable for MarkdownViewerWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for MarkdownViewerWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::workspace::apply_theme(window, cx);
        div()
            .id("md-viewer")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &CloseMarkdownViewer, window, cx| {
                if this.find_open {
                    this.find_open = false;
                    window.focus(&this.focus, cx);
                    cx.notify();
                } else {
                    window.remove_window();
                }
            }))
            .on_action(cx.listener(|this, _: &MarkdownZoomIn, _, cx| {
                let zoom = this.zoom * 1.25;
                this.set_zoom(zoom, cx);
            }))
            .on_action(cx.listener(|this, _: &MarkdownZoomOut, _, cx| {
                let zoom = this.zoom / 1.25;
                this.set_zoom(zoom, cx);
            }))
            .on_action(cx.listener(|this, _: &MarkdownZoomFit, _, cx| this.set_zoom(1., cx)))
            .on_action(cx.listener(|this, _: &MarkdownFind, window, cx| {
                this.open_find(window, cx);
            }))
            .on_action(cx.listener(|this, _: &MarkdownCopy, _, cx| {
                if !this.find_open {
                    this.copy_selection(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &MarkdownSelectAll, _, cx| {
                if !this.find_open
                    && let Some(last) = this.select.pieces().checked_sub(1)
                {
                    this.select.select_all(last);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &MarkdownOpenDefault, _, cx| {
                this.open_default_app(cx);
            }))
            .on_action(cx.listener(|_, _: &MarkdownToggleFullWidth, _, cx| {
                Self::toggle_full_width(cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(self.toolbar(window, cx))
            .children(self.find_bar(cx))
            .children(
                self.error
                    .as_ref()
                    .filter(|_| self.doc.is_some())
                    .map(|error| {
                        div()
                            .flex_none()
                            .px(theme::s_16())
                            .py(theme::s_6())
                            .text_size(theme::fs_12())
                            .text_color(theme::danger())
                            .child(error.clone())
                    }),
            )
            .children(self.notice.as_ref().map(|notice| {
                div()
                    .flex_none()
                    .px(theme::s_16())
                    .py(theme::s_6())
                    .text_size(theme::fs_12())
                    .text_color(theme::danger())
                    .child(notice.clone())
            }))
            .child(self.stage(window, cx))
    }
}

fn stamp_of(path: &std::path::Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Reads and parses the file and its folder pictures. Background thread.
type LoadedDoc = (
    arke_core::markdown::Doc,
    MdImages,
    Option<(SystemTime, u64)>,
);

/// Frees pictures that stop being shown from every window's GPU atlas;
/// dropping the map alone leaves their textures in video memory. One picture
/// can sit under several sources (aliases of one file), so each is freed once.
fn drop_images(images: &MdImages, cx: &mut App) {
    let mut freed = HashSet::new();
    for picture in images.values() {
        if freed.insert(Arc::as_ptr(&picture.image)) {
            crate::media::drop_image_later(Arc::clone(&picture.image), cx);
        }
    }
}

fn load_doc(
    path: &std::path::Path,
    fs: &dyn arke_core::Fs,
    shell: &dyn crate::shell::Shell,
) -> Result<LoadedDoc, String> {
    let decode = |bytes: &[u8]| shell.decode_ansi(bytes);
    let (text, stamp) = read_markdown_text(path, &decode)?;
    let placeholder = t!("preview.md_image");
    let doc = arke_core::markdown::parse_with(&text, &placeholder);
    let images = match path.parent() {
        Some(dir) => {
            let sources = doc.local_images();
            load_markdown_images(fs, dir, &sources)
                .into_iter()
                .collect::<HashMap<_, _>>()
        }
        None => HashMap::new(),
    };
    Ok((doc, Arc::new(images), stamp))
}

/// Whether the watch starts a load: never while one is in flight, and only
/// when the file's stamp has moved on from the last attempt's. A missing
/// file (`current` is `None`) after a shown document still counts, so its
/// deletion is attempted once and reported; the same missing stamp after
/// that failure doesn't retry until the file appears.
/// The file stamp a load last attempted: `At(None)` is an attempt that found
/// no file there, distinct from never having attempted one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attempted {
    Never,
    At(Option<(SystemTime, u64)>),
}

fn should_reload(loading: bool, attempted: Attempted, current: Option<(SystemTime, u64)>) -> bool {
    !loading && attempted != Attempted::At(current)
}

/// Reads a Markdown file's text, at most [`MAX_BYTES`], with its stamp from
/// before the read. `legacy` is the system code page decoder, as the preview
/// passes it to [`arke_core::text::decode_text`].
fn read_markdown_text(
    path: &std::path::Path,
    legacy: &dyn Fn(&[u8]) -> String,
) -> Result<(String, Option<(SystemTime, u64)>), String> {
    use std::io::Read as _;

    let stamp = stamp_of(path);
    if let Some((_, len)) = stamp
        && len > MAX_BYTES
    {
        return Err(t!("preview.md_too_large").into_owned());
    }
    // Bounded by the read itself, not the metadata above: a file whose stamp
    // couldn't be taken, or that grows while being read, must not be read
    // whole however large it is.
    let file = std::fs::File::open(path).map_err(|err| err.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| err.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(t!("preview.md_too_large").into_owned());
    }
    // The preview's decoding: BOM, UTF-16 and the system code page (Shift-JIS
    // on a Japanese system) instead of lossy UTF-8 mojibake. Data it calls
    // binary keeps the old lossy reading rather than refusing the file.
    let text = arke_core::text::decode_text(&bytes, legacy).map_or_else(
        || String::from_utf8_lossy(&bytes).into_owned(),
        |(text, _encoding)| text,
    );
    Ok((text, stamp))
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
    fn watch_reloads_only_when_the_stamp_moves_on() {
        let stamp = Some((SystemTime::UNIX_EPOCH, 10));
        let changed = Some((SystemTime::UNIX_EPOCH, 11));
        // One load at a time, whatever changed meanwhile.
        assert!(!should_reload(true, Attempted::Never, stamp));
        assert!(!should_reload(true, Attempted::At(stamp), changed));
        // Nothing attempted yet.
        assert!(should_reload(false, Attempted::Never, stamp));
        assert!(should_reload(false, Attempted::Never, None));
        // Same stamp as the last attempt: no retry, shown or missing.
        assert!(!should_reload(false, Attempted::At(stamp), stamp));
        assert!(!should_reload(false, Attempted::At(None), None));
        // Appeared, changed, or deleted under a shown document.
        assert!(should_reload(false, Attempted::At(None), stamp));
        assert!(should_reload(false, Attempted::At(stamp), changed));
        assert!(should_reload(false, Attempted::At(stamp), None));
    }

    #[test]
    fn read_markdown_text_bounds_and_decodes() {
        let dir = std::env::temp_dir().join(format!("tetra-md-viewer-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let legacy = |bytes: &[u8]| {
            // Stands in for the system decoder: Shift-JIS for one character.
            if bytes == [0x82, 0xa0] {
                "\u{3042}".to_owned()
            } else {
                String::from_utf8_lossy(bytes).into_owned()
            }
        };

        let utf16 = dir.join("utf16.md");
        let mut bytes = vec![0xff, 0xfe];
        for unit in "# Title\n".encode_utf16() {
            bytes.extend(unit.to_le_bytes());
        }
        std::fs::write(&utf16, bytes).unwrap();
        let (text, stamp) = read_markdown_text(&utf16, &legacy).unwrap();
        assert_eq!(text, "# Title\n");
        assert!(stamp.is_some());

        let sjis = dir.join("sjis.md");
        std::fs::write(&sjis, [0x82, 0xa0]).unwrap();
        assert_eq!(read_markdown_text(&sjis, &legacy).unwrap().0, "\u{3042}");

        let huge = dir.join("huge.md");
        std::fs::write(&huge, vec![b'a'; MAX_BYTES as usize + 1]).unwrap();
        assert!(read_markdown_text(&huge, &legacy).is_err());

        assert!(read_markdown_text(&dir.join("gone.md"), &legacy).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_name_takes_the_leaf() {
        assert_eq!(
            file_name(std::path::Path::new("a/b/readme.md")),
            "readme.md"
        );
        assert_eq!(file_name(std::path::Path::new("readme.md")), "readme.md");
    }
}

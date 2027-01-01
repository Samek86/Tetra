//! Tetra's own Office viewer window: Word, Excel and PowerPoint documents (the old
//! binary formats included) rendered by MiruOffice (`miruoffice-gpui`), beside the
//! preview pane and Quick Look, which show the same entity. Read-only: zoom, scroll,
//! sheet tabs and slide navigation live inside the MiruOffice view; the file reloads
//! itself when it changes on disk, and the toolbar also opens it in the app the
//! system has associated with it. Macros are never run.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use gpui::{
    App, ClickEvent, Context, Entity, FocusHandle, KeyBinding, Render, SharedString,
    TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowOptions, actions, div,
    prelude::*, px, size, svg,
};
use miruoffice_gpui::OfficeView;

use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::explorer::{Services, caption_buttons};
use crate::platform::spawn_thread;
use crate::theme::{self, UiFont as _};

const CONTEXT: &str = "OfficeViewer";
const WIDTH: f32 = 1100.;
const HEIGHT: f32 = 900.;
/// Largest file the viewer opens: MiruOffice's own cap. The preview pane's is
/// smaller (it reads on cursor hover; this window is an explicit open).
const MAX_BYTES: u64 = 100 * 1024 * 1024;

actions!(
    office_viewer,
    [
        CloseOfficeViewer,
        OfficeOpenDefault,
        OfficeZoomIn,
        OfficeZoomOut,
        OfficeZoomReset
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", CloseOfficeViewer, ctx),
        KeyBinding::new("ctrl-o", OfficeOpenDefault, ctx),
        // Zoom keys, as in every Tetra viewer (Ctrl+wheel up zooms in,
        // down zooms out, inside the MiruOffice view itself).
        KeyBinding::new("ctrl-=", OfficeZoomIn, ctx),
        KeyBinding::new("ctrl-+", OfficeZoomIn, ctx),
        KeyBinding::new("ctrl--", OfficeZoomOut, ctx),
        KeyBinding::new("ctrl-0", OfficeZoomReset, ctx),
    ]);
}

/// The viewer windows open now, by file, so opening the same file again brings its
/// window forward instead of stacking another copy of it.
#[derive(Default)]
struct OpenViewers(HashMap<PathBuf, gpui::WindowHandle<OfficeViewerWindow>>);

impl gpui::Global for OpenViewers {}

/// Opens `path` in Tetra's Office viewer, or brings its window forward.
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
            // Full-window, as asked: the preview is small, this window is for reading.
            window_bounds: Some(WindowBounds::Maximized(bounds)),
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
            cx.new(|cx| OfficeViewerWindow::new(path.clone(), services, window, cx))
        },
    );
    match opened {
        Ok(handle) => {
            cx.update_global::<OpenViewers, _>(|open, _| {
                open.0.insert(path, handle);
            });
        }
        Err(err) => log::error!("cannot open the Office viewer: {err:#}"),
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
        bytes: Vec<u8>,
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

/// The stamp the last load attempted, as in the Markdown viewer: the watch
/// reloads only when the file's stamp differs, so a failure isn't retried
/// every second, and a file that appears or changes is picked up again.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attempted {
    Never,
    At(Option<(SystemTime, u64)>),
}

fn should_reload(loading: bool, attempted: Attempted, current: Option<(SystemTime, u64)>) -> bool {
    !loading && attempted != Attempted::At(current)
}

fn stamp_of(path: &std::path::Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

pub(crate) struct OfficeViewerWindow {
    focus: FocusHandle,
    path: PathBuf,
    services: Services,
    tx: flume::Sender<Done>,
    _jobs: gpui::Task<()>,
    _watch: gpui::Task<()>,
    view: Option<Entity<OfficeView>>,
    error: Option<String>,
    notice: Option<String>,
    generation: u64,
    /// A load is in flight: the watch never starts a second one.
    loading: bool,
    attempted: Attempted,
}

impl OfficeViewerWindow {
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
                    if should_reload(this.loading, this.attempted, stamp_of(&this.path)) {
                        this.load(cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        let mut this = Self {
            focus,
            path,
            services,
            tx,
            _jobs: jobs,
            _watch: watch,
            view: None,
            error: None,
            notice: None,
            generation: 0,
            loading: false,
            attempted: Attempted::Never,
        };
        this.load(cx);
        this
    }

    /// Reads the file's bytes in the background; the MiruOffice entity is made
    /// from them on the UI thread (it parses on its own background executor).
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
        let tx = self.tx.clone();
        spawn_thread("office-viewer-load", move || {
            // A panic must still answer, or `loading` would wedge the watch.
            let loaded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                read_bytes(&path, fs.as_ref())
            }));
            let done = match loaded {
                Ok(Ok(bytes)) => Done::Loaded {
                    generation,
                    bytes,
                    stamp,
                },
                Ok(Err(error)) => Done::Failed {
                    generation,
                    error,
                    stamp,
                },
                Err(_) => {
                    log::error!("office viewer: loading {} panicked", path.display());
                    Done::Failed {
                        generation,
                        error: t!("preview.office_open_failed").into_owned(),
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
                bytes,
                stamp,
            } => {
                if generation != self.generation {
                    return;
                }
                self.loading = false;
                self.attempted = Attempted::At(stamp);
                // Encrypted, oversize, a container that doesn't match its
                // extension: said here, with the default app one button away.
                match miruoffice_gpui::open_document(bytes, &file_name(&self.path), cx) {
                    Ok(view) => {
                        self.view = Some(view);
                        self.error = None;
                    }
                    Err(err) => {
                        log::info!("office viewer: {} refused: {err}", self.path.display());
                        self.view = None;
                        self.error = Some(t!("preview.office_open_failed").into_owned());
                    }
                }
            }
            Done::Failed {
                generation,
                error,
                stamp,
            } => {
                if generation != self.generation {
                    return;
                }
                self.loading = false;
                self.attempted = Attempted::At(stamp);
                self.view = None;
                self.error = Some(error);
            }
            Done::DefaultApp(result) => {
                self.notice = result.err();
            }
        }
        cx.notify();
    }

    /// The document's current zoom (1.0 before it loads), for the zoom tests.
    #[cfg(test)]
    pub(crate) fn zoom(&self, cx: &App) -> f32 {
        self.view
            .as_ref()
            .map_or(1.0, |view| view.read(cx).zoom(cx))
    }

    fn zoom_by_steps(&mut self, steps: Option<i32>, cx: &mut Context<Self>) {
        if let Some(view) = &self.view {
            let view = view.clone();
            view.update(cx, |view, cx| view.zoom_by_steps(steps, cx));
        }
    }

    fn open_default_app(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        let shell = Arc::clone(&self.services.shell);
        let path = self.path.clone();
        let tx = self.tx.clone();
        spawn_thread("office-viewer-open", move || {
            let result = if shell.opens_with_arke(&path) {
                Err(t!("preview.open_in_tetra").into_owned())
            } else {
                shell.open(&path, None).map_err(|err| err.to_string())
            };
            let _ = tx.send(Done::DefaultApp(result));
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
                    .id("office-viewer-titlebar")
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
                Button::new(
                    "office-viewer-open-default",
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

    fn stage(&self) -> gpui::AnyElement {
        if let Some(view) = &self.view {
            return div()
                .flex_1()
                .min_h_0()
                .child(view.clone())
                .into_any_element();
        }
        let text: SharedString = match &self.error {
            Some(error) => error.clone().into(),
            None => t!("info.loading").into_owned().into(),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .px(theme::s_16())
            .text_center()
            .text_color(theme::text_subtle())
            .child(text)
            .into_any_element()
    }
}

impl Render for OfficeViewerWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::workspace::apply_theme(window, cx);
        div()
            .id("office-viewer")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseOfficeViewer, window, _| {
                window.remove_window();
            }))
            .on_action(cx.listener(|this, _: &OfficeOpenDefault, _, cx| {
                this.open_default_app(cx);
            }))
            .on_action(cx.listener(|this, _: &OfficeZoomIn, _, cx| {
                this.zoom_by_steps(Some(1), cx);
            }))
            .on_action(cx.listener(|this, _: &OfficeZoomOut, _, cx| {
                this.zoom_by_steps(Some(-1), cx);
            }))
            .on_action(cx.listener(|this, _: &OfficeZoomReset, _, cx| {
                this.zoom_by_steps(None, cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(self.toolbar(window, cx))
            .children(self.notice.as_ref().map(|notice| {
                div()
                    .flex_none()
                    .px(theme::s_16())
                    .py(theme::s_6())
                    .text_size(theme::fs_12())
                    .text_color(theme::danger())
                    .child(notice.clone())
            }))
            .child(self.stage())
    }
}

/// The file's bytes, at most [`MAX_BYTES`]. Background thread. Through `Fs`, so
/// a file in an archive or on a server opens as its preview does.
fn read_bytes(path: &std::path::Path, fs: &dyn arke_core::Fs) -> Result<Vec<u8>, String> {
    if let Some((_, len)) = stamp_of(path)
        && len > MAX_BYTES
    {
        return Err(t!("preview.office_open_too_large").into_owned());
    }
    // Bounded by the read itself, not the stamp above: a file whose stamp
    // couldn't be taken, or that grows while being read, must not be read
    // whole however large it is.
    fs.read(path, MAX_BYTES).map_err(|err| {
        log::info!("office viewer: reading {} failed: {err}", path.display());
        t!("preview.office_open_failed").into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reloads_only_when_the_stamp_moves() {
        let stamp = Some((SystemTime::UNIX_EPOCH, 10));
        assert!(should_reload(false, Attempted::Never, stamp));
        assert!(!should_reload(true, Attempted::Never, stamp));
        assert!(!should_reload(false, Attempted::At(stamp), stamp));
        assert!(should_reload(
            false,
            Attempted::At(stamp),
            Some((SystemTime::UNIX_EPOCH, 11))
        ));
        assert!(should_reload(false, Attempted::At(stamp), None));
        assert!(!should_reload(false, Attempted::At(None), None));
    }
}

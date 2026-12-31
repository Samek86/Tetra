//! Tetra's own image viewer window, beside the preview pane and Quick Look, like the PDF and
//! Markdown viewers. The viewing core is a selective port of ViewRS (pandaJS404/ViewRS, MIT;
//! see THIRD_PARTY_NOTICES.md): a display proxy decoded off the UI thread at the stage's
//! size, SIMD downscaling through `fast_image_resize` (in `arke_core::thumbs`), neighbour
//! prefetch into a memory-sized cache, cursor-centred zoom, rotation/flip, a thumbnail
//! strip, slideshow and GIF/WebP animation playback. The loading pipeline follows the
//! dedicated-viewer shape: a JPEG's EXIF preview stands in while the picture decodes, the
//! proxy is DCT-decoded near the display size instead of whole, decodes are deduplicated
//! and cancelled when navigated away from, and prefetch and thumbnails wait behind the
//! picture on screen. Editing, printing, updating and file associations are not taken.
//! Tetra's common UI draws it; the stage is the video stage colour in both themes.

use std::cell::Cell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use arke_core::filetype::{FileKind, kind_for_extension};
use arke_core::thumbs::Thumbnail;
use gpui::{
    App, Bounds, ClickEvent, Context, DispatchPhase, FocusHandle, Focusable, KeyBinding,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PinchEvent, Pixels, Point, Render,
    RenderImage, ScrollHandle, SharedString, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowOptions, actions, canvas, div, img, point, prelude::*, px, size, svg,
};

use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, IconButton, IconButtonSize};
use crate::explorer::{Services, caption_buttons};
use crate::platform::spawn_thread;
use crate::theme::{self, UiFont as _};

const CONTEXT: &str = "ImageViewer";
const WIDTH: f32 = 1100.;
const HEIGHT: f32 = 760.;
/// The largest display proxy: a picture is first decoded at the stage's physical size,
/// stepped, and never past this. Zooming past it decodes again at [`FULL_SIDE`].
const PROXY_SIDE: u32 = 2048;
/// Decoded again at this long side when the user zooms past the proxy.
const FULL_SIDE: u32 = 4096;
const THUMB_SIDE: u32 = 144;
/// Pictures kept decoded at most; the byte budget (`picture_cache_budget`, a sixteenth of
/// the machine's memory up to 600MiB) is the real bound, and the farthest from the
/// picture on screen goes first.
const CACHE_ITEMS: usize = 64;
/// Neighbours each way decoded ahead, and background decodes of each kind at once: the
/// picture on screen always goes first, so these wait while it loads.
const PREFETCH_RADIUS: isize = 4;
const PREFETCH_JOBS: usize = 2;
const THUMB_JOBS: usize = 2;

/// The proxy long side for a stage of `stage_w`×`stage_h` logical pixels on a display
/// scaled by `scale_factor`: the physical size, rounded up to a 256px step so resizing
/// a little reuses the cache, between 1024 and [`PROXY_SIDE`].
fn proxy_side_for(stage_w: f32, stage_h: f32, scale_factor: f32) -> u32 {
    let physical = stage_w.max(stage_h) * scale_factor.max(1.);
    let stepped = (physical / 256.).ceil() * 256.;
    (stepped as u32).clamp(1024, PROXY_SIDE)
}

/// Pictures a plain-wheel movement of `notches` steps through, carrying the part of a
/// notch a touchpad sent (`carry`) into the next movement. Wheel up is positive and
/// goes to the previous picture, wheel down to the next, so the count is the negated
/// whole notches; a fast spin of several notches steps several pictures at once.
fn wheel_steps(carry: &mut f32, notches: f32) -> isize {
    *carry += notches;
    let whole = carry.trunc();
    *carry -= whole;
    -(whole as isize)
}

/// Strip thumbnails kept: the ±12 window around a few stops, never the whole folder.
const THUMB_CACHE_ITEMS: usize = 128;
const THUMB_CACHE_BYTES: usize = 16 * 1024 * 1024;
/// Failed prefetch/thumbnail keys remembered at most; past that the set starts over rather
/// than growing with every broken file in a huge folder.
const FAILED_CAP: usize = 2048;
const SLIDESHOW_STEP: Duration = Duration::from_secs(3);
const MIN_SCALE: f32 = 0.02;
const MAX_SCALE: f32 = 16.;

actions!(
    image_viewer,
    [
        CloseImageViewer,
        ImagePrev,
        ImageNext,
        ImageZoomIn,
        ImageZoomOut,
        ImageZoomFit,
        ImageActualSize,
        ImageRotateLeft,
        ImageRotateRight,
        ImageFlipHorizontal,
        ImageFlipVertical,
        ImageSlideshow,
        ImagePlayPause,
        ImageFullscreen,
        ImageOpenDefault
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("escape", CloseImageViewer, ctx),
        KeyBinding::new("left", ImagePrev, ctx),
        KeyBinding::new("right", ImageNext, ctx),
        KeyBinding::new("up", ImagePrev, ctx),
        KeyBinding::new("down", ImageNext, ctx),
        KeyBinding::new("ctrl-=", ImageZoomIn, ctx),
        KeyBinding::new("ctrl-+", ImageZoomIn, ctx),
        KeyBinding::new("ctrl--", ImageZoomOut, ctx),
        KeyBinding::new("ctrl-0", ImageZoomFit, ctx),
        KeyBinding::new("1", ImageActualSize, ctx),
        KeyBinding::new("r", ImageRotateRight, ctx),
        KeyBinding::new("shift-r", ImageRotateLeft, ctx),
        KeyBinding::new("h", ImageFlipHorizontal, ctx),
        KeyBinding::new("v", ImageFlipVertical, ctx),
        KeyBinding::new("space", ImagePlayPause, ctx),
        KeyBinding::new("s", ImageSlideshow, ctx),
        KeyBinding::new("f", ImageFullscreen, ctx),
        KeyBinding::new("ctrl-o", ImageOpenDefault, ctx),
    ]);
}

/// The viewer windows open now, by file, so opening the same file again brings its window
/// forward instead of stacking another copy of it (as the PDF/Markdown viewers do).
#[derive(Default)]
struct OpenViewers(HashMap<PathBuf, gpui::WindowHandle<ImageViewerWindow>>);

impl gpui::Global for OpenViewers {}

/// Opens `path` in Tetra's image viewer, or brings its window forward.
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
            window_min_size: Some(size(px(560.), px(420.))),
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
            cx.new(|cx| ImageViewerWindow::new(path.clone(), services, window, cx))
        },
    );
    match opened {
        Ok(handle) => {
            cx.update_global::<OpenViewers, _>(|open, _| {
                open.0.insert(path, handle);
            });
        }
        Err(err) => log::error!("cannot open the image viewer: {err:#}"),
    }
}

fn file_name(path: &Path) -> String {
    let text = path.to_string_lossy();
    let name = text.rsplit(['\\', '/']).next().unwrap_or_default();
    if name.is_empty() {
        text.into_owned()
    } else {
        name.to_owned()
    }
}

/// Whether `path` is a picture Tetra's viewer opens, by extension (the same set the preview
/// shows as an image, camera raw included).
pub(crate) fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| kind_for_extension(&e.to_ascii_lowercase()) == FileKind::Image)
}

/// One decoded frame: pixels at proxy size and how long an animation shows it.
struct FrameData {
    thumb: Thumbnail,
    delay: Duration,
}

/// A picture decoded for the viewer: frames (one for a still), the file's own size.
struct Loaded {
    frames: Vec<FrameData>,
    width: u32,
    height: u32,
    bytes: usize,
    /// An EXIF preview standing in while the picture itself decodes: its size is the
    /// preview's, not the file's, and it is never cached.
    preview: bool,
}

impl Loaded {
    /// The long side of the decoded frame on screen.
    fn frame_side(&self) -> u32 {
        self.frames
            .first()
            .map_or(0, |frame| frame.thumb.width.max(frame.thumb.height))
    }
}

impl Loaded {
    fn animated(&self) -> bool {
        self.frames.len() > 1
    }
}

/// One picture beside the current one, with what the listing said about it. `background`
/// is false for a cloud placeholder (reading it would download it unasked) and for a hidden
/// item: neither is prefetched nor thumbnailed, though navigating onto it opens it as usual.
#[derive(Clone)]
struct Sibling {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
    background: bool,
}

impl Sibling {
    fn opened(path: PathBuf) -> Self {
        Self {
            path,
            size: 0,
            modified: None,
            background: true,
        }
    }

    /// The negative-cache key of a failed background decode of this file as it was listed:
    /// a changed file (new size or write time) is tried again.
    fn fail_key(&self, thumb: bool) -> FailKey {
        (thumb, self.path.clone(), self.modified, self.size)
    }
}

/// A failed background decode: thumbnail (else prefetch), path, write time and size as listed.
type FailKey = (bool, PathBuf, Option<SystemTime>, u64);

/// Whether a listed entry may be read unasked, for prefetch and strip thumbnails.
fn background_ok(entry: &arke_core::Entry) -> bool {
    !entry.is_cloud_placeholder() && !entry.concealed(false)
}

/// Remembers a failed background decode, bounded: a full set starts over.
fn remember_failed(failed: &mut HashSet<FailKey>, key: FailKey) {
    if failed.len() >= FAILED_CAP && !failed.contains(&key) {
        failed.clear();
    }
    failed.insert(key);
}

/// What a background job sends back. `cancelled` tells a decode that was navigated away
/// from apart from one that failed: it is neither shown as an error nor remembered.
enum Done {
    Siblings(Vec<Sibling>),
    /// A JPEG's EXIF preview, to stand in until the picture itself arrives.
    Preview {
        generation: u64,
        path: PathBuf,
        thumb: Thumbnail,
    },
    Loaded {
        generation: u64,
        path: PathBuf,
        loaded: Option<Arc<Loaded>>,
        kind: JobKind,
        cancelled: bool,
    },
    Prefetched {
        key: FailKey,
        path: PathBuf,
        loaded: Option<Arc<Loaded>>,
        cancelled: bool,
    },
    Thumb {
        key: FailKey,
        path: PathBuf,
        image: Option<Arc<RenderImage>>,
        cancelled: bool,
    },
    DefaultApp(Result<(), String>),
}

/// A decode job in flight, by kind, with the token that cancels it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum JobKind {
    Current,
    Prefetch,
    /// The window grew past the proxy: decode again at the stage's size. Not the
    /// zoomed full decode, and never blocks it.
    Upgrade,
    Full,
}

/// Decoded pictures kept within a memory-sized byte budget. Eviction takes the picture
/// farthest from the one on screen (the dedicated-viewer rule), the oldest of those
/// first; the picture on screen itself is never evicted.
struct Cache {
    order: VecDeque<PathBuf>,
    map: HashMap<PathBuf, Arc<Loaded>>,
    bytes: usize,
    budget: usize,
}

impl Default for Cache {
    fn default() -> Self {
        Self::with_budget(arke_core::thumbs::picture_cache_budget())
    }
}

impl Cache {
    fn with_budget(budget: usize) -> Self {
        Self {
            order: VecDeque::new(),
            map: HashMap::new(),
            bytes: 0,
            budget,
        }
    }

    fn get(&mut self, path: &Path) -> Option<Arc<Loaded>> {
        let loaded = Arc::clone(self.map.get(path)?);
        self.order.retain(|p| p != path);
        self.order.push_back(path.to_path_buf());
        Some(loaded)
    }

    fn insert(&mut self, path: PathBuf, loaded: Arc<Loaded>, current: &Path, siblings: &[Sibling]) {
        if let Some(old) = self.map.insert(path.clone(), Arc::clone(&loaded)) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
            self.order.retain(|p| p != &path);
        }
        self.bytes += loaded.bytes;
        self.order.push_back(path);
        while self.order.len() > CACHE_ITEMS || self.bytes > self.budget {
            let Some(victim) = self.victim(current, siblings) else {
                break;
            };
            self.order.retain(|p| p != &victim);
            if let Some(old) = self.map.remove(&victim) {
                self.bytes = self.bytes.saturating_sub(old.bytes);
            }
        }
    }

    /// The picture to evict: farthest from `current` in the folder's order, the oldest
    /// of those first. `None` when only the current picture is left.
    fn victim(&self, current: &Path, siblings: &[Sibling]) -> Option<PathBuf> {
        // One pass over the folder for the cached pictures' places (a position search
        // per cached picture is quadratic in a huge folder), and the distance wraps:
        // stepping past the end lands on the first picture, so it is a neighbour.
        let mut places: HashMap<&Path, usize> = HashMap::new();
        for (at, sibling) in siblings.iter().enumerate() {
            if sibling.path == current || self.map.contains_key(&sibling.path) {
                places.insert(&sibling.path, at);
            }
        }
        let here = places.get(current).copied();
        let len = siblings.len();
        let distance = |path: &Path| match (here, places.get(path)) {
            (Some(here), Some(&there)) => {
                let straight = here.abs_diff(there);
                straight.min(len.saturating_sub(straight))
            }
            _ => usize::MAX,
        };
        // Strictly greater keeps the first (oldest) of equally far pictures.
        let mut victim: Option<(&PathBuf, usize)> = None;
        for path in self.order.iter().filter(|path| path.as_path() != current) {
            let far = distance(path);
            if victim.is_none_or(|(_, best)| far > best) {
                victim = Some((path, far));
            }
        }
        victim.map(|(path, _)| path.clone())
    }
}

/// Bounded LRU of strip thumbnails, newest last. Evicted and replaced images are handed
/// back for the caller to free from the GPU (`drop_image_later`); the current picture's
/// thumbnail is never the one evicted.
#[derive(Default)]
struct ThumbCache {
    order: VecDeque<PathBuf>,
    map: HashMap<PathBuf, Arc<RenderImage>>,
    bytes: usize,
}

fn image_bytes(image: &RenderImage) -> usize {
    let dims = image.size(0);
    let extent = |v: i32| usize::try_from(v).unwrap_or(0);
    extent(dims.width.0) * extent(dims.height.0) * 4
}

impl ThumbCache {
    fn contains(&self, path: &Path) -> bool {
        self.map.contains_key(path)
    }

    fn get(&self, path: &Path) -> Option<Arc<RenderImage>> {
        self.map.get(path).cloned()
    }

    fn insert(
        &mut self,
        path: PathBuf,
        image: Arc<RenderImage>,
        keep: &Path,
    ) -> Vec<Arc<RenderImage>> {
        let mut dropped = Vec::new();
        if let Some(old) = self.map.insert(path.clone(), Arc::clone(&image)) {
            self.bytes = self.bytes.saturating_sub(image_bytes(&old));
            self.order.retain(|p| p != &path);
            dropped.push(old);
        }
        self.bytes += image_bytes(&image);
        self.order.push_back(path);
        while self.order.len() > THUMB_CACHE_ITEMS || self.bytes > THUMB_CACHE_BYTES {
            let Some(at) = self.order.iter().position(|p| p != keep) else {
                break;
            };
            let Some(oldest) = self.order.remove(at) else {
                break;
            };
            if let Some(old) = self.map.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(image_bytes(&old));
                dropped.push(old);
            }
        }
        dropped
    }

    fn remove(&mut self, path: &Path) -> Option<Arc<RenderImage>> {
        let old = self.map.remove(path)?;
        self.bytes = self.bytes.saturating_sub(image_bytes(&old));
        self.order.retain(|p| p != path);
        Some(old)
    }
}

/// The strip's window of a folder of `len` pictures around `index`: all of it up to 200,
/// else 121 around the current one, clamped so the window stays full at the end.
fn strip_window(len: usize, index: usize) -> (usize, usize) {
    if len <= 200 {
        (0, len)
    } else {
        let from = index.saturating_sub(60).min(len - 121);
        (from, from + 121)
    }
}

/// Where `index` sits among the strip's children: the window's first picture is
/// child 0, not picture `from` of the folder.
fn strip_scroll_index(len: usize, index: usize) -> usize {
    index - strip_window(len, index).0
}

/// One strip thumbnail's width; the strip's padding and gap are the theme's `s_12`/`s_8`.
const THUMB_W: f32 = 72.;

/// The strip's scroll offset (negative, as GPUI counts it) that puts child `child` of
/// `count` in the middle of a `viewport_w`-wide strip, clamped at both ends so the
/// first and last pictures sit against the edge instead of past it. GPUI's own
/// `scroll_to_item` only scrolls the least that makes the child visible, which left
/// the current picture stuck at whichever edge it entered from.
fn strip_center_offset(child: usize, count: usize, viewport_w: f32, pad: f32, gap: f32) -> f32 {
    if count == 0 || viewport_w <= 0. {
        return 0.;
    }
    let content = pad * 2. + count as f32 * THUMB_W + (count - 1) as f32 * gap;
    let center = pad + child as f32 * (THUMB_W + gap) + THUMB_W / 2.;
    -(center - viewport_w / 2.).clamp(0., (content - viewport_w).max(0.))
}

/// The scale that fits a `w`×`h` picture in a `stage_w`×`stage_h` stage. Not clamped to
/// the user-zoom minimum: a panorama far wider than the stage must still fit whole.
fn fit_scale(w: u32, h: u32, stage_w: f32, stage_h: f32) -> f32 {
    (stage_w / w.max(1) as f32).min(stage_h / h.max(1) as f32)
}

/// How the picture on screen is turned: quarter turns clockwise and flips, applied to the
/// decoded frames whenever it changes (the file itself is never touched).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Transform {
    turns: u8,
    flip_h: bool,
    flip_v: bool,
}

impl Transform {
    fn apply(self, thumb: &Thumbnail) -> Thumbnail {
        let mut out = thumb.clone();
        if self.flip_h {
            out = out.flip_horizontal();
        }
        if self.flip_v {
            out = out.flip_vertical();
        }
        for _ in 0..(self.turns % 4) {
            out = out.rotate_cw();
        }
        out
    }

    fn sideways(self) -> bool {
        self.turns % 2 == 1
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "playing, slideshow, loading and full-loading are independent viewer states"
)]
pub(crate) struct ImageViewerWindow {
    focus: FocusHandle,
    services: Services,
    tx: flume::Sender<Done>,
    _jobs: gpui::Task<()>,
    siblings: Vec<Sibling>,
    index: usize,
    current: Option<Arc<Loaded>>,
    /// The current frames as drawn (transform applied), freed from the GPU when replaced.
    drawn: Vec<(Arc<RenderImage>, Duration)>,
    frame: usize,
    playing: bool,
    play_token: u64,
    slideshow: bool,
    slideshow_token: u64,
    transform: Transform,
    /// Displayed size relative to the file's pixels; `None` fits the stage.
    scale: Option<f32>,
    pan: Point<Pixels>,
    /// Plain-wheel movement not yet worth a whole picture (touchpads send small
    /// amounts); Ctrl+wheel zooms instead and leaves this alone.
    wheel_carry: f32,
    /// When the last plain-wheel movement arrived; a carry older than a flick is
    /// dropped, so a touchpad nudge long after another doesn't step a picture.
    wheel_carry_at: Option<Instant>,
    press: Option<(Point<Pixels>, Point<Pixels>)>,
    stage: Rc<Cell<Bounds<Pixels>>>,
    cache: Cache,
    thumbs: ThumbCache,
    /// The proxy long side for the stage as it is now; grows with the window.
    proxy_side: u32,
    scale_factor: f32,
    /// Decode jobs in flight by path, with their cancel tokens: one job per picture, so
    /// navigating onto a picture being prefetched waits for that decode instead of
    /// starting a second one.
    in_flight: HashMap<PathBuf, (Arc<AtomicBool>, JobKind)>,
    thumb_in_flight: HashMap<PathBuf, Arc<AtomicBool>>,
    /// Prefetch and thumbnail work waiting its turn behind the picture on screen.
    pending_prefetch: VecDeque<Sibling>,
    pending_thumbs: VecDeque<Sibling>,
    running_prefetch: usize,
    running_thumbs: usize,
    /// The picture an EXIF preview is standing in for, until the real decode arrives.
    preview_for: Option<PathBuf>,
    /// A resize upgrade already started, by picture and side, so render does not ask twice.
    upgrade_for: Option<(PathBuf, u32)>,
    /// Background decodes that failed, by listed identity: not retried until the file changes.
    failed: HashSet<FailKey>,
    thumb_scroll: ScrollHandle,
    generation: u64,
    loading: bool,
    full_for: Option<PathBuf>,
    full_loading: bool,
    /// The generation the in-flight full decode belongs to, so its stale completion can
    /// clear `full_loading` without clearing a newer decode's.
    full_generation: u64,
    error: Option<String>,
    notice: Option<String>,
}

impl ImageViewerWindow {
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
        let mut this = Self {
            focus,
            services,
            tx,
            _jobs: jobs,
            siblings: vec![Sibling {
                background: false,
                ..Sibling::opened(path)
            }],
            index: 0,
            current: None,
            drawn: Vec::new(),
            frame: 0,
            playing: true,
            play_token: 0,
            slideshow: false,
            slideshow_token: 0,
            transform: Transform::default(),
            scale: None,
            pan: Point::default(),
            wheel_carry: 0.,
            wheel_carry_at: None,
            press: None,
            stage: Rc::new(Cell::new(Bounds::new(
                Point::default(),
                size(px(WIDTH), px(HEIGHT - 132.)),
            ))),
            cache: Cache::default(),
            thumbs: ThumbCache::default(),
            proxy_side: proxy_side_for(WIDTH, HEIGHT - 132., window.scale_factor()),
            scale_factor: window.scale_factor(),
            in_flight: HashMap::new(),
            thumb_in_flight: HashMap::new(),
            pending_prefetch: VecDeque::new(),
            pending_thumbs: VecDeque::new(),
            running_prefetch: 0,
            running_thumbs: 0,
            preview_for: None,
            upgrade_for: None,
            failed: HashSet::new(),
            thumb_scroll: ScrollHandle::new(),
            generation: 0,
            loading: false,
            full_for: None,
            full_loading: false,
            full_generation: 0,
            error: None,
            notice: None,
        };
        this.load_current(cx);
        this.load_siblings(cx);
        this
    }

    fn path(&self) -> PathBuf {
        self.siblings
            .get(self.index)
            .map_or_else(PathBuf::new, |sibling| sibling.path.clone())
    }

    fn load_siblings(&self, cx: &mut Context<Self>) {
        let path = self.path();
        let fs = Arc::clone(&self.services.fs);
        let tx = self.tx.clone();
        let _ = cx;
        spawn_thread("image-viewer-siblings", move || {
            let _ = tx.send(Done::Siblings(siblings_of(fs.as_ref(), &path)));
        });
    }

    fn load_current(&mut self, cx: &mut Context<Self>) {
        let path = self.path();
        self.generation += 1;
        self.error = None;
        self.frame = 0;
        self.playing = true;
        self.transform = Transform::default();
        self.scale = None;
        self.pan = Point::default();
        self.preview_for = None;
        self.upgrade_for = None;
        // Whatever full decode the last picture had is not this one's: a stale completion
        // must not leave `full_loading` stuck on, and a `full_for` left over from an evicted
        // full decode must not block decoding this picture at full side again.
        self.full_loading = false;
        self.full_for = None;
        // Queued work was for the last picture's neighbourhood; it is rebuilt for
        // this one when the picture shows (or fails), never run stale.
        self.pending_prefetch.clear();
        self.pending_thumbs.clear();
        self.cancel_far_jobs();
        if let Some(loaded) = self.cache.get(&path) {
            // A cached frame past the proxy side is the full decode already.
            if loaded.frame_side() > self.proxy_side {
                self.full_for = Some(path.clone());
            }
            self.loading = false;
            self.set_current(loaded, cx);
            self.prefetch(cx);
            self.maybe_upgrade(cx);
            self.maybe_full(cx);
            return;
        }
        self.loading = true;
        // Already decoding ahead: wait for that job (its completion shows the picture)
        // instead of decoding the same file twice. A prefetch sends no EXIF preview
        // ahead, so ask for one now, as a current decode would.
        if let Some((_, kind)) = self.in_flight.get(&path) {
            if *kind == JobKind::Prefetch {
                self.spawn_preview(path, cx);
            }
            return;
        }
        // Queued to prefetch: it jumps the queue and starts now.
        self.pending_prefetch.retain(|sibling| sibling.path != path);
        self.spawn_decode(path, self.proxy_side, JobKind::Current, cx);
    }

    /// Cancels decode and thumbnail jobs that are no longer near the picture on screen:
    /// a fast run through a folder does not leave every picture it passed decoding.
    /// Jobs near it finish into the cache.
    fn cancel_far_jobs(&mut self) {
        let near: HashSet<PathBuf> = (-PREFETCH_RADIUS..=PREFETCH_RADIUS)
            .filter_map(|step| self.sibling_at(step))
            .map(|sibling| sibling.path)
            .collect();
        for (path, (token, _)) in &self.in_flight {
            if !near.contains(path) {
                token.store(true, Ordering::Relaxed);
            }
        }
        let thumb_near: HashSet<PathBuf> = (-12isize..=12)
            .filter_map(|step| self.sibling_at(step))
            .map(|sibling| sibling.path)
            .collect();
        for (path, token) in &self.thumb_in_flight {
            if !thumb_near.contains(path) {
                token.store(true, Ordering::Relaxed);
            }
        }
    }

    /// A JPEG's EXIF preview alone, for a picture whose prefetch decode is being
    /// waited on: the stand-in a current decode would have sent ahead.
    fn spawn_preview(&self, path: PathBuf, cx: &mut Context<Self>) {
        let generation = self.generation;
        let fs = Arc::clone(&self.services.fs);
        let tx = self.tx.clone();
        let _ = cx;
        spawn_thread("image-viewer-preview", move || {
            if let Ok(entry) = fs.stat(&path) {
                send_exif_preview(
                    fs.as_ref(),
                    &path,
                    entry.extension(),
                    entry.size,
                    &tx,
                    generation,
                    None,
                );
            }
        });
    }

    /// Starts one decode job for `path` at `side`, registered so it can be cancelled and
    /// never duplicated. The current picture's job also sends its EXIF preview ahead.
    fn spawn_decode(&mut self, path: PathBuf, side: u32, kind: JobKind, cx: &mut Context<Self>) {
        let token = Arc::new(AtomicBool::new(false));
        self.in_flight
            .insert(path.clone(), (Arc::clone(&token), kind));
        if kind == JobKind::Prefetch {
            self.running_prefetch += 1;
        }
        let generation = self.generation;
        let key = self
            .siblings
            .iter()
            .find(|sibling| sibling.path == path)
            .map_or_else(
                || Sibling::opened(path.clone()).fail_key(false),
                |sibling| sibling.fail_key(false),
            );
        let fs = Arc::clone(&self.services.fs);
        let shell = Arc::clone(&self.services.shell);
        let svg = cx.svg_renderer();
        let tx = self.tx.clone();
        spawn_thread("image-viewer-load", move || {
            let preview = (kind == JobKind::Current).then(|| (tx.clone(), generation));
            // The proxy floor is for the stage-sized decode; a thumbnail and the
            // zoomed full decode are exact, or they come out smaller than asked.
            let exact = kind == JobKind::Full;
            let (loaded, cancelled) = decode(
                fs.as_ref(),
                shell.as_ref(),
                &svg,
                &path,
                side,
                &token,
                preview,
                exact,
            );
            let done = match kind {
                JobKind::Prefetch => Done::Prefetched {
                    key,
                    path,
                    loaded,
                    cancelled,
                },
                JobKind::Current | JobKind::Upgrade | JobKind::Full => Done::Loaded {
                    generation,
                    path,
                    loaded,
                    kind,
                    cancelled,
                },
            };
            let _ = tx.send(done);
        });
    }

    /// Neighbours decoded ahead into the cache, and strip thumbnails ±12. Cloud
    /// placeholders and hidden neighbours are left alone (reading one would download it
    /// unasked), as are files whose background decode already failed as listed. The work
    /// queues behind the picture on screen: nothing here starts while it loads.
    fn prefetch(&mut self, cx: &mut Context<Self>) {
        let mut steps: Vec<isize> = Vec::new();
        for radius in 1..=PREFETCH_RADIUS {
            steps.push(radius);
            steps.push(-radius);
        }
        let mut seen: HashSet<PathBuf> = HashSet::new();
        self.pending_prefetch = steps
            .into_iter()
            .filter_map(|step| self.sibling_at(step))
            .filter(|sibling| {
                sibling.background
                    && seen.insert(sibling.path.clone())
                    && !self.cache.map.contains_key(&sibling.path)
                    && !self.in_flight.contains_key(&sibling.path)
                    && !self.failed.contains(&sibling.fail_key(false))
            })
            .collect();
        let mut seen: HashSet<PathBuf> = HashSet::new();
        // Nearest first, as prefetch is: a HEIC thumbnail costs a whole HEVC decode, so
        // left-to-right order left the strip's middle (the picture on screen and its
        // neighbours) black longest.
        let mut thumb_steps: Vec<isize> = vec![0];
        for radius in 1..=12isize {
            thumb_steps.push(radius);
            thumb_steps.push(-radius);
        }
        let candidates: Vec<(isize, Sibling)> = thumb_steps
            .into_iter()
            .filter_map(|step| self.sibling_at(step).map(|sibling| (step, sibling)))
            .filter(|(step, sibling)| {
                // The current picture itself was opened explicitly, placeholder or not:
                // its strip thumbnail may be read. Neighbours may not.
                (*step == 0 || sibling.background) && seen.insert(sibling.path.clone())
            })
            .collect();
        self.pending_thumbs.clear();
        for (_, sibling) in candidates {
            if self.thumbs.contains(&sibling.path)
                || self.thumb_in_flight.contains_key(&sibling.path)
            {
                continue;
            }
            // A picture already decoded for the stage (the current one, a prefetched
            // neighbour) gives its strip thumbnail by shrinking that frame: decoding
            // the file again for 144px costs a whole HEVC decode for a HEIC, and the
            // big-decode lock made the strip queue behind the prefetches. This comes
            // before the failed check: an earlier thumbnail failure must not keep a
            // decoded frame's thumbnail black.
            if let Some(loaded) = self.cache.map.get(&sibling.path).cloned() {
                self.failed.remove(&sibling.fail_key(true));
                self.fill_thumb(&sibling.path, &loaded, cx);
                continue;
            }
            if self.failed.contains(&sibling.fail_key(true)) {
                continue;
            }
            // Queued or running as a prefetch: its completion fills the thumbnail
            // the same way, so no second decode of the same file starts.
            if self.in_flight.contains_key(&sibling.path)
                || self
                    .pending_prefetch
                    .iter()
                    .any(|queued| queued.path == sibling.path)
            {
                continue;
            }
            self.pending_thumbs.push_back(sibling);
        }
        self.pump(cx);
    }

    /// The strip thumbnail for a picture already decoded at stage size, shrunk from
    /// that frame rather than decoded from the file again. A placeholder (1×1) is
    /// replaced; a real thumbnail already there is kept.
    fn fill_thumb(&mut self, path: &Path, loaded: &Loaded, cx: &mut Context<Self>) {
        if let Some(existing) = self.thumbs.get(path) {
            let size = existing.size(0);
            if size.width.0 > 1 || size.height.0 > 1 {
                return;
            }
        }
        let Some(image) = loaded
            .frames
            .first()
            .map(|frame| frame.thumb.shrunk(THUMB_SIDE))
            .and_then(crate::media::to_render_image)
        else {
            return;
        };
        for dropped in self.thumbs.insert(path.to_path_buf(), image, &self.path()) {
            crate::media::drop_image_later(dropped, cx);
        }
    }

    /// Starts queued background work up to its concurrency bound, prefetch before
    /// thumbnails, and nothing while the picture on screen is still loading.
    fn pump(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        while self.running_prefetch < PREFETCH_JOBS {
            let Some(sibling) = self.pending_prefetch.pop_front() else {
                break;
            };
            // Re-checked as it starts, not only as it queued: a placeholder that has
            // become a neighbour, or a failure since recorded, is not read unasked.
            if !sibling.background
                || self.cache.map.contains_key(&sibling.path)
                || self.in_flight.contains_key(&sibling.path)
                || self.failed.contains(&sibling.fail_key(false))
            {
                continue;
            }
            self.spawn_decode(sibling.path, self.proxy_side, JobKind::Prefetch, cx);
        }
        while self.running_thumbs < THUMB_JOBS {
            let Some(sibling) = self.pending_thumbs.pop_front() else {
                break;
            };
            if (sibling.path != self.path() && !sibling.background)
                || self.thumbs.contains(&sibling.path)
                || self.thumb_in_flight.contains_key(&sibling.path)
                || self.failed.contains(&sibling.fail_key(true))
            {
                continue;
            }
            // Decoded for the stage since it queued: shrink that frame instead of
            // decoding the file a second time for the strip.
            if let Some(loaded) = self.cache.map.get(&sibling.path).cloned() {
                self.fill_thumb(&sibling.path, &loaded, cx);
                continue;
            }
            let key = sibling.fail_key(true);
            let path = sibling.path;
            // A placeholder keeps the same thumbnail from being asked for twice.
            for dropped in self
                .thumbs
                .insert(path.clone(), placeholder(), &self.path())
            {
                crate::media::drop_image_later(dropped, cx);
            }
            let token = Arc::new(AtomicBool::new(false));
            self.thumb_in_flight
                .insert(path.clone(), Arc::clone(&token));
            self.running_thumbs += 1;
            let fs = Arc::clone(&self.services.fs);
            let shell = Arc::clone(&self.services.shell);
            let svg = cx.svg_renderer();
            let tx = self.tx.clone();
            spawn_thread("image-viewer-thumb", move || {
                let (loaded, cancelled) = decode(
                    fs.as_ref(),
                    shell.as_ref(),
                    &svg,
                    &path,
                    THUMB_SIDE,
                    &token,
                    None,
                    true,
                );
                let image = loaded.and_then(|loaded| {
                    loaded
                        .frames
                        .first()
                        .map(|frame| frame.thumb.clone())
                        .and_then(crate::media::to_render_image)
                });
                let _ = tx.send(Done::Thumb {
                    key,
                    path,
                    image,
                    cancelled,
                });
            });
        }
    }

    fn sibling_at(&self, step: isize) -> Option<Sibling> {
        // Stepping wraps past either end, so the neighbours do too.
        let len = isize::try_from(self.siblings.len()).ok()?;
        if len == 0 {
            return None;
        }
        let at = (isize::try_from(self.index).ok()? + step).rem_euclid(len);
        usize::try_from(at)
            .ok()
            .and_then(|at| self.siblings.get(at).cloned())
    }

    fn set_current(&mut self, loaded: Arc<Loaded>, cx: &mut Context<Self>) {
        self.current = Some(loaded);
        self.rebuild_drawn(cx);
        self.start_animation(cx);
    }

    fn rebuild_drawn(&mut self, cx: &mut Context<Self>) {
        for (image, _) in self.drawn.drain(..) {
            crate::media::drop_image_later(image, cx);
        }
        if let Some(loaded) = &self.current {
            self.drawn = loaded
                .frames
                .iter()
                .filter_map(|frame| {
                    crate::media::to_render_image(self.transform.apply(&frame.thumb))
                        .map(|image| (image, frame.delay))
                })
                .collect();
        }
        if self.frame >= self.drawn.len() {
            self.frame = 0;
        }
    }

    fn start_animation(&mut self, cx: &mut Context<Self>) {
        self.play_token += 1;
        let token = self.play_token;
        if !self.playing || self.drawn.len() < 2 {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some(delay)) = this.update(cx, |this, _| {
                    (this.play_token == token && this.playing && this.drawn.len() > 1)
                        .then(|| this.drawn[this.frame.min(this.drawn.len() - 1)].1)
                }) else {
                    break;
                };
                cx.background_executor().timer(delay).await;
                let alive = this.update(cx, |this, cx| {
                    if this.play_token == token && this.playing && this.drawn.len() > 1 {
                        this.frame = (this.frame + 1) % this.drawn.len();
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// The current picture decoded: cache it, show it, and set the neighbours going.
    fn show_current(&mut self, path: PathBuf, loaded: Arc<Loaded>, cx: &mut Context<Self>) {
        if let Some(sibling) = self.siblings.get(self.index).cloned() {
            self.failed.remove(&sibling.fail_key(false));
            self.failed.remove(&sibling.fail_key(true));
        }
        let siblings = self.siblings.clone();
        self.cache
            .insert(path.clone(), Arc::clone(&loaded), &path, &siblings);
        // Zoomed while the EXIF preview stood in: the scale was in preview pixels.
        // Carry the same visual magnification over to the picture's own pixels.
        if let Some(preview) = &self.current
            && preview.preview
            && let Some(scale) = self.scale
            && loaded.width > 0
        {
            let ratio = preview.width as f32 / loaded.width as f32;
            self.scale = Some(scale * ratio);
            self.pan = point(self.pan.x * ratio, self.pan.y * ratio);
        }
        self.set_current(loaded, cx);
        self.prefetch(cx);
        self.maybe_upgrade(cx);
        self.maybe_full(cx);
    }

    /// The current picture would not decode: never the previous picture under this
    /// file's name, and not prefetched or thumbnailed again until it changes.
    fn fail_current(&mut self, cx: &mut Context<Self>) {
        self.current = None;
        self.rebuild_drawn(cx);
        self.error = Some(t!("preview.image_cant_open").into_owned());
        if let Some(sibling) = self.siblings.get(self.index).cloned() {
            remember_failed(&mut self.failed, sibling.fail_key(false));
            remember_failed(&mut self.failed, sibling.fail_key(true));
        }
        // The neighbours of the failed picture still decode ahead.
        self.prefetch(cx);
    }

    /// A current or full decode finished.
    fn on_loaded(
        &mut self,
        generation: u64,
        path: PathBuf,
        loaded: Option<Arc<Loaded>>,
        kind: JobKind,
        cancelled: bool,
        cx: &mut Context<Self>,
    ) {
        self.in_flight.remove(&path);
        // A job from an earlier visit to this same picture, waited on now, is
        // this picture's decode however old its generation is.
        let waited_on = path == self.path() && self.loading;
        if (generation != self.generation && !waited_on) || path != self.path() {
            // Navigated away from: a finished decode still earns its cache place
            // (going back is then instant); a cancelled one is simply dropped.
            let mut show = None;
            if let Some(loaded) = loaded {
                // Back on this picture already, with a smaller frame showing: the
                // bigger decode that just landed is what the screen is waiting for.
                if path == self.path()
                    && !self.loading
                    && self
                        .current
                        .as_ref()
                        .is_none_or(|current| loaded.frame_side() > current.frame_side())
                {
                    show = Some(Arc::clone(&loaded));
                }
                self.fill_thumb(&path, &loaded, cx);
                let current = self.path();
                let siblings = self.siblings.clone();
                self.cache.insert(path.clone(), loaded, &current, &siblings);
            } else {
                // The thumbnail queue was waiting on this decode; ask again on
                // its own instead of leaving the strip black until navigation.
                self.prefetch(cx);
            }
            if kind != JobKind::Current && generation == self.full_generation {
                self.full_loading = false;
            }
            if let Some(loaded) = show {
                if kind == JobKind::Full {
                    self.full_for = Some(path.clone());
                }
                self.set_current(loaded, cx);
            }
            self.pump(cx);
            // A decode that was blocking a full/upgrade request has finished.
            self.maybe_upgrade(cx);
            self.maybe_full(cx);
            cx.notify();
            return;
        }
        self.loading = false;
        self.full_loading = false;
        self.preview_for = None;
        match loaded {
            Some(loaded) => {
                if kind == JobKind::Full {
                    self.full_for = Some(path.clone());
                }
                self.show_current(path, loaded, cx);
            }
            None if cancelled && waited_on => {
                // Cancelled under it (a fast run away and back): start again.
                self.load_current(cx);
            }
            // Waited on and failed, whatever the kind: nothing of this picture is on
            // screen, so the previous picture must not stay under its name.
            None if waited_on && !cancelled => self.fail_current(cx),
            None if kind != JobKind::Current || cancelled => {
                // The proxy (or preview) stays on screen; not retried on every zoom.
                // An upgrade is not the full decode and never blocks it.
                if kind == JobKind::Full {
                    self.full_for = Some(path);
                }
                if cancelled && kind == JobKind::Upgrade {
                    self.upgrade_for = None;
                }
                self.pump(cx);
            }
            None => self.fail_current(cx),
        }
    }

    /// A prefetch decode finished; the picture on screen may have been waiting for it.
    fn on_prefetched(
        &mut self,
        key: FailKey,
        path: PathBuf,
        loaded: Option<Arc<Loaded>>,
        cancelled: bool,
        cx: &mut Context<Self>,
    ) {
        self.in_flight.remove(&path);
        self.running_prefetch = self.running_prefetch.saturating_sub(1);
        // The picture on screen was waiting for this very decode.
        if path == self.path() && self.loading {
            self.loading = false;
            self.preview_for = None;
            match loaded {
                Some(loaded) => self.show_current(path, loaded, cx),
                None if cancelled => {
                    // Cancelled under it (a fast run away and back): start again.
                    self.load_current(cx);
                }
                None => self.fail_current(cx),
            }
            cx.notify();
            return;
        }
        if let Some(loaded) = loaded {
            self.failed.remove(&key);
            // Its strip thumbnail comes from this decode, not a second one.
            self.fill_thumb(&path, &loaded, cx);
            let current = self.path();
            let siblings = self.siblings.clone();
            self.cache.insert(path, loaded, &current, &siblings);
            self.pump(cx);
        } else if cancelled {
            // Cancelled far away, but the picture may be a neighbour again by now:
            // rebuilding the queues puts it back if it is.
            self.prefetch(cx);
        } else {
            remember_failed(&mut self.failed, key);
            // The thumbnail was waiting on this decode; rebuilding the queues asks
            // for it on its own (and remembers that failure separately).
            self.prefetch(cx);
        }
    }

    fn on_done(&mut self, done: Done, cx: &mut Context<Self>) {
        match done {
            Done::Siblings(list) => {
                if !list.is_empty() {
                    let path = self.path();
                    self.index = list
                        .iter()
                        .position(|sibling| sibling.path == path)
                        .unwrap_or(0);
                    self.siblings = list;
                    // Opened mid-folder: the strip starts with this picture centred.
                    self.center_strip();
                    self.prefetch(cx);
                }
            }
            Done::Preview {
                generation,
                path,
                thumb,
            } => {
                // Only this visit's preview, while the picture itself is still on
                // its way: an earlier visit's could be a since-replaced file's.
                if generation == self.generation && path == self.path() && self.loading {
                    let bytes = thumb.rgba.len();
                    let (width, height) = (thumb.width, thumb.height);
                    self.preview_for = Some(path);
                    self.set_current(
                        Arc::new(Loaded {
                            frames: vec![FrameData {
                                thumb,
                                delay: Duration::ZERO,
                            }],
                            width,
                            height,
                            bytes,
                            preview: true,
                        }),
                        cx,
                    );
                }
            }
            Done::Loaded {
                generation,
                path,
                loaded,
                kind,
                cancelled,
            } => self.on_loaded(generation, path, loaded, kind, cancelled, cx),
            Done::Prefetched {
                key,
                path,
                loaded,
                cancelled,
            } => self.on_prefetched(key, path, loaded, cancelled, cx),
            Done::Thumb {
                key,
                path,
                image,
                cancelled,
            } => {
                self.thumb_in_flight.remove(&path);
                self.running_thumbs = self.running_thumbs.saturating_sub(1);
                if let Some(image) = image {
                    self.failed.remove(&key);
                    for dropped in self.thumbs.insert(path, image, &self.path()) {
                        crate::media::drop_image_later(dropped, cx);
                    }
                } else {
                    // A failed re-decode must not erase a real thumbnail already
                    // filled from a stage frame; only the 1x1 placeholder goes.
                    let placeholder = self.thumbs.get(&path).is_some_and(|existing| {
                        let size = existing.size(0);
                        size.width.0 <= 1 && size.height.0 <= 1
                    });
                    if placeholder {
                        if let Some(dropped) = self.thumbs.remove(&path) {
                            crate::media::drop_image_later(dropped, cx);
                        }
                    }
                    if cancelled {
                        // A neighbour again by now: rebuilding the queues re-asks.
                        self.prefetch(cx);
                        cx.notify();
                        return;
                    }
                    remember_failed(&mut self.failed, key);
                }
                self.pump(cx);
            }
            Done::DefaultApp(Err(error)) => self.notice = Some(error),
            Done::DefaultApp(Ok(())) => self.notice = None,
        }
        cx.notify();
    }

    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        self.step_by(if forward { 1 } else { -1 }, cx);
    }

    /// Moves `count` pictures on (negative: back), wrapping at both ends, loading only
    /// the picture landed on however many a fast wheel spin asked for.
    fn step_by(&mut self, count: isize, cx: &mut Context<Self>) {
        if self.siblings.len() < 2 || count == 0 {
            return;
        }
        let len = self.siblings.len().cast_signed();
        if count % len == 0 {
            return;
        }
        self.index = (self.index.cast_signed() + count)
            .rem_euclid(len)
            .cast_unsigned();
        self.center_strip();
        self.load_current(cx);
        cx.notify();
    }

    fn go_to(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.siblings.len() && index != self.index {
            self.index = index;
            self.center_strip();
            self.load_current(cx);
            cx.notify();
        }
    }

    /// Scrolls the thumbnail strip so the current picture's thumbnail is in its
    /// middle (clamped at the ends), not merely visible at an edge.
    fn center_strip(&self) {
        let (from, to) = strip_window(self.siblings.len(), self.index);
        // The strip spans the window like the stage does; before its first paint the
        // handle has no bounds yet, so the stage's width stands in.
        let viewport = f32::from(self.thumb_scroll.bounds().size.width);
        let viewport = if viewport > 0. {
            viewport
        } else {
            f32::from(self.stage.get().size.width)
        };
        let x = strip_center_offset(
            strip_scroll_index(self.siblings.len(), self.index),
            to - from,
            viewport,
            f32::from(theme::s_12()),
            f32::from(theme::s_8()),
        );
        let offset = self.thumb_scroll.offset();
        self.thumb_scroll.set_offset(point(px(x), offset.y));
    }

    fn toggle_slideshow(&mut self, cx: &mut Context<Self>) {
        self.slideshow = !self.slideshow;
        self.slideshow_token += 1;
        let token = self.slideshow_token;
        if self.slideshow {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(SLIDESHOW_STEP).await;
                    let alive = this.update(cx, |this, cx| {
                        if this.slideshow && this.slideshow_token == token {
                            this.step(true, cx);
                        }
                    });
                    if alive.is_err() {
                        break;
                    }
                    let on = this.update(cx, |this, _| {
                        this.slideshow && this.slideshow_token == token
                    });
                    if !matches!(on, Ok(true)) {
                        break;
                    }
                }
            })
            .detach();
        }
        cx.notify();
    }

    fn toggle_play(&mut self, cx: &mut Context<Self>) {
        if self.drawn.len() > 1 {
            self.playing = !self.playing;
            self.start_animation(cx);
        } else {
            self.toggle_slideshow(cx);
            return;
        }
        cx.notify();
    }

    fn turn(&mut self, change: impl Fn(&mut Transform), cx: &mut Context<Self>) {
        change(&mut self.transform);
        self.rebuild_drawn(cx);
        cx.notify();
    }

    /// The file's size as turned, and the fit scale for the stage as last painted.
    fn geometry(&self) -> Option<((u32, u32), f32)> {
        let loaded = self.current.as_ref()?;
        let (w, h) = if self.transform.sideways() {
            (loaded.height, loaded.width)
        } else {
            (loaded.width, loaded.height)
        };
        let stage = self.stage.get().size;
        let fit = fit_scale(w, h, f32::from(stage.width), f32::from(stage.height));
        Some(((w, h), fit))
    }

    fn shown_scale(&self) -> f32 {
        self.scale
            .unwrap_or_else(|| self.geometry().map_or(1., |(_, fit)| fit))
    }

    /// Zoom to `scale` keeping the picture point under `at` (window coordinates) there.
    fn zoom_at(&mut self, scale: f32, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(((w, h), fit)) = self.geometry() else {
            return;
        };
        let old = self.shown_scale();
        // The user-zoom floor, but never above fit: zooming out to the whole panorama
        // stays possible however small its fit scale is.
        let scale = scale.clamp(fit.min(MIN_SCALE), MAX_SCALE);
        let stage = self.stage.get();
        let origin = self.picture_origin(w, h, old, fit);
        let rel = point(at.x - stage.origin.x, at.y - stage.origin.y);
        let ratio = scale / old;
        self.pan = point(
            rel.x - (rel.x - origin.x) * ratio,
            rel.y - (rel.y - origin.y) * ratio,
        );
        self.scale = Some(scale);
        self.maybe_full(cx);
        cx.notify();
    }

    /// Where the picture's top-left sits in the stage at `scale`: centred while it fits,
    /// panned (clamped so it always covers or stays inside) once zoomed.
    fn picture_origin(&self, w: u32, h: u32, scale: f32, fit: f32) -> Point<Pixels> {
        let stage = self.stage.get().size;
        let (pw, ph) = (w as f32 * scale, h as f32 * scale);
        if scale <= fit * 1.001 {
            return point(
                px((f32::from(stage.width) - pw) / 2.),
                px((f32::from(stage.height) - ph) / 2.),
            );
        }
        let clamp_axis = |pan: Pixels, shown: f32, room: Pixels| {
            let room = f32::from(room);
            if shown <= room {
                px((room - shown) / 2.)
            } else {
                px(f32::from(pan).clamp(room - shown, 0.))
            }
        };
        point(
            clamp_axis(self.pan.x, pw, stage.width),
            clamp_axis(self.pan.y, ph, stage.height),
        )
    }

    /// Zoomed past the proxy: decode the current picture again at full side, once.
    fn maybe_full(&mut self, cx: &mut Context<Self>) {
        let path = self.path();
        if self.full_loading || self.full_for.as_ref() == Some(&path) || self.loading {
            return;
        }
        let Some(loaded) = &self.current else {
            return;
        };
        if loaded.preview || loaded.animated() {
            return;
        }
        let frame_side = loaded.frame_side();
        let original = loaded.width.max(loaded.height);
        if original <= frame_side || frame_side >= FULL_SIDE {
            return;
        }
        let proxy_scale = frame_side as f32 / original as f32;
        if self.shown_scale() <= proxy_scale {
            return;
        }
        // A decode of this picture is already running; its completion asks again.
        if self.in_flight.contains_key(&path) {
            return;
        }
        self.full_loading = true;
        self.full_generation = self.generation;
        self.spawn_decode(path, FULL_SIDE, JobKind::Full, cx);
    }

    /// The window grew (or went fullscreen) past the proxy: decode the current picture
    /// again at the new stage size, once per size, instead of stretching the proxy.
    fn maybe_upgrade(&mut self, cx: &mut Context<Self>) {
        let stage = self.stage.get().size;
        let needed = proxy_side_for(
            f32::from(stage.width),
            f32::from(stage.height),
            self.scale_factor,
        );
        self.proxy_side = self.proxy_side.max(needed);
        // Judged by the frame on screen, not by whether the window just grew: a
        // picture cached at a smaller window's proxy, or one whose upgrade was
        // deferred behind another decode, is still owed the bigger frame. The
        // completion paths call this again, so a deferred upgrade is not lost.
        // A proxy decode may land at three quarters of the side asked for; that
        // is near enough and is not asked again.
        let path = self.path();
        if self.loading
            || self.full_loading
            || self.in_flight.contains_key(&path)
            || self.upgrade_for.as_ref() == Some(&(path.clone(), needed))
        {
            return;
        }
        let Some(loaded) = &self.current else {
            return;
        };
        if loaded.preview
            || loaded.animated()
            || loaded.frame_side() >= needed * 3 / 4
            || loaded.width.max(loaded.height) <= loaded.frame_side()
        {
            return;
        }
        self.upgrade_for = Some((path.clone(), needed));
        self.full_loading = true;
        self.full_generation = self.generation;
        self.spawn_decode(path, needed, JobKind::Upgrade, cx);
    }

    fn open_default_app(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        let shell = Arc::clone(&self.services.shell);
        let path = self.path();
        let tx = self.tx.clone();
        spawn_thread("image-viewer-open", move || {
            let result = if shell.opens_with_arke(&path) {
                Err(t!("preview.open_in_tetra").into_owned())
            } else {
                shell.open(&path, None).map_err(|err| err.to_string())
            };
            let _ = tx.send(Done::DefaultApp(result));
        });
        cx.notify();
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the toolbar's buttons are one row; splitting it hides the order"
    )]
    fn toolbar(&self, window: &Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        let path = self.path();
        let dims = self
            .current
            .as_ref()
            .filter(|loaded| !loaded.preview)
            .map(|loaded| {
                let (w, h) = if self.transform.sideways() {
                    (loaded.height, loaded.width)
                } else {
                    (loaded.width, loaded.height)
                };
                format!("{w} × {h}")
            });
        let title = match dims {
            Some(dims) if self.siblings.len() > 1 => format!(
                "{} · {} · {dims}",
                file_name(&path),
                t!(
                    "preview.position",
                    index = self.index + 1,
                    total = self.siblings.len()
                )
            ),
            Some(dims) => format!("{} · {dims}", file_name(&path)),
            None => file_name(&path),
        };
        let animated = self.drawn.len() > 1;
        div()
            .flex_none()
            .h(theme::h_bar())
            .flex()
            .items_center()
            .gap(theme::s_4())
            .pl(theme::s_16())
            .pr(theme::s_8())
            .child(
                div()
                    .id("image-viewer-titlebar")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(
                        svg()
                            .path(Icon::Image.path())
                            .size(theme::icon())
                            .flex_none()
                            .text_color(theme::text_muted()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(theme::FW_STRONG)
                            .child(title),
                    ),
            )
            .child(icon_button(
                "image-viewer-prev",
                Icon::ArrowLeft,
                self.siblings.len() > 1,
                t!("preview.prev_item").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| this.step(false, cx)),
            ))
            .child(icon_button(
                "image-viewer-next",
                Icon::ArrowRight,
                self.siblings.len() > 1,
                t!("preview.next_item").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| this.step(true, cx)),
            ))
            .child(divider())
            .child(
                Button::new("image-viewer-zoom-out", "−")
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Quiet)
                    .key_stop()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let at = this.stage.get().center();
                        let scale = this.shown_scale() / 1.25;
                        this.zoom_at(scale, at, cx);
                    }))
                    .into_any_element(),
            )
            .child(
                Button::new(
                    "image-viewer-zoom-fit",
                    if self.scale.is_none()
                        || self.current.as_ref().is_some_and(|loaded| loaded.preview)
                    {
                        t!("preview.zoom_fit").into_owned()
                    } else {
                        format!("{}%", (self.shown_scale() * 100.).round() as i32)
                    },
                )
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Quiet)
                .key_stop()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.scale = None;
                    this.pan = Point::default();
                    cx.notify();
                }))
                .into_any_element(),
            )
            .child(icon_button(
                "image-viewer-zoom-in",
                Icon::Plus,
                true,
                t!("preview.zoom_in").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    let at = this.stage.get().center();
                    let scale = this.shown_scale() * 1.25;
                    this.zoom_at(scale, at, cx);
                }),
            ))
            .child(divider())
            .child(icon_button(
                "image-viewer-rotate-left",
                Icon::RotateCcw,
                true,
                t!("preview.image_rotate_left").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.turn(|t| t.turns = (t.turns + 3) % 4, cx);
                }),
            ))
            .child(icon_button(
                "image-viewer-rotate-right",
                Icon::RotateCw,
                true,
                t!("preview.image_rotate_right").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.turn(|t| t.turns = (t.turns + 1) % 4, cx);
                }),
            ))
            .child(icon_button(
                "image-viewer-flip-h",
                Icon::FlipHorizontal,
                true,
                t!("preview.image_flip_horizontal").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.turn(|t| t.flip_h = !t.flip_h, cx);
                }),
            ))
            .child(icon_button(
                "image-viewer-flip-v",
                Icon::FlipVertical,
                true,
                t!("preview.image_flip_vertical").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.turn(|t| t.flip_v = !t.flip_v, cx);
                }),
            ))
            .child(divider())
            .when(animated, |d| {
                d.child(icon_button(
                    "image-viewer-play",
                    if self.playing {
                        Icon::Pause
                    } else {
                        Icon::PlayBadge
                    },
                    true,
                    if self.playing {
                        t!("preview.image_pause").into_owned()
                    } else {
                        t!("preview.image_play").into_owned()
                    },
                    cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_play(cx)),
                ))
            })
            .child(icon_button(
                "image-viewer-slideshow",
                if self.slideshow {
                    Icon::Pause
                } else {
                    Icon::Slideshow
                },
                self.siblings.len() > 1,
                t!("preview.image_slideshow").into_owned(),
                cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_slideshow(cx)),
            ))
            .child(icon_button(
                "image-viewer-fullscreen",
                if window.is_fullscreen() {
                    Icon::FullscreenExit
                } else {
                    Icon::Fullscreen
                },
                true,
                t!("preview.image_fullscreen").into_owned(),
                cx.listener(|_, _: &ClickEvent, window, _| window.toggle_fullscreen()),
            ))
            .child(divider())
            .child(
                Button::new(
                    "image-viewer-open-default",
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

    fn stage(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let stage_cell = Rc::clone(&self.stage);
        let capture = canvas(move |bounds, _, _| stage_cell.set(bounds), |_, (), _, _| {})
            .absolute()
            .size_full();
        let body = if let Some(error) = &self.error {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .px(theme::s_16())
                .text_center()
                .text_color(theme::text_subtle())
                .child(error.clone())
                .into_any_element()
        } else if let (Some(((w, h), fit)), Some((image, _))) =
            (self.geometry(), self.drawn.get(self.frame))
        {
            let scale = self.shown_scale();
            let origin = self.picture_origin(w, h, scale, fit);
            img(Arc::clone(image))
                .absolute()
                .left(origin.x)
                .top(origin.y)
                .w(px(w as f32 * scale))
                .h(px(h as f32 * scale))
                .into_any_element()
        } else {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme::text_subtle())
                .child("…")
                .into_any_element()
        };
        div()
            .id("image-viewer-stage")
            .debug_selector(|| "image-viewer-stage".into())
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(theme::video_stage())
            .cursor(if self.scale.is_some() {
                gpui::CursorStyle::OpenHand
            } else {
                gpui::CursorStyle::PointingHand
            })
            .child(capture)
            .child(body)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, cx| {
                    if e.click_count >= 2 {
                        if this.scale.is_some() {
                            this.scale = None;
                            this.pan = Point::default();
                        } else {
                            this.zoom_at(1., e.position, cx);
                        }
                        cx.notify();
                        return;
                    }
                    this.press = Some((e.position, e.position));
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                let Some((start, last)) = this.press else {
                    return;
                };
                if e.pressed_button != Some(MouseButton::Left) {
                    this.press = None;
                    return;
                }
                if this.scale.is_some() {
                    this.pan = point(
                        this.pan.x + (e.position.x - last.x),
                        this.pan.y + (e.position.y - last.y),
                    );
                    cx.notify();
                }
                this.press = Some((start, e.position));
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| this.press = None),
            )
            .child(Self::wheel_capture(cx))
            .into_any_element()
    }

    /// The plain wheel moves to the next or previous picture, as in other image
    /// viewers; Ctrl+wheel (up zooms in, as everywhere in Tetra) and pinch zoom
    /// around the pointer.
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
                        let scale = this.shown_scale() * (1. + e.delta);
                        this.zoom_at(scale, e.position, cx);
                    });
                    cx.stop_propagation();
                });
                let wheeled = this;
                window.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture || !bounds.contains(&e.position) {
                        return;
                    }
                    let notches =
                        crate::explorer::wheel_notches(e.delta, crate::explorer::lines_per_notch());
                    // Ctrl is what zooms, Alt beside it or not: Ctrl+Alt+wheel must
                    // not fall through to stepping to another picture.
                    let zoom = e.modifiers.control;
                    wheeled.update(cx, |this, cx| {
                        if zoom {
                            let scale = this.shown_scale() * 1.2f32.powf(notches);
                            this.zoom_at(scale, e.position, cx);
                        } else {
                            let now = Instant::now();
                            if this.wheel_carry_at.is_none_or(|at| {
                                now.duration_since(at) > Duration::from_millis(300)
                            }) {
                                this.wheel_carry = 0.;
                            }
                            this.wheel_carry_at = Some(now);
                            let count = wheel_steps(&mut this.wheel_carry, notches);
                            this.step_by(count, cx);
                        }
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

    fn thumb_strip(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        if self.siblings.len() < 2 {
            return div().flex_none().into_any_element();
        }
        // A window around the current picture for very large folders; the strip scrolls.
        let (from, to) = strip_window(self.siblings.len(), self.index);
        div()
            .id("image-viewer-thumbs")
            .debug_selector(|| "image-viewer-thumbs".into())
            .flex_none()
            .h(px(84.))
            .flex()
            .items_center()
            .gap(theme::s_8())
            .px(theme::s_12())
            .overflow_x_scroll()
            .track_scroll(&self.thumb_scroll)
            .children((from..to).map(|at| {
                let path = self.siblings[at].path.clone();
                let selected = at == self.index;
                let thumb = self.thumbs.get(&path);
                div()
                    .id(SharedString::from(format!("image-viewer-thumb-{at}")))
                    .flex_none()
                    .w(px(THUMB_W))
                    .h(px(56.))
                    .rounded(theme::r_4())
                    .overflow_hidden()
                    .bg(theme::video_stage())
                    .when(selected, |d| {
                        d.border_2().border_color(theme::accent_default())
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.go_to(at, cx);
                    }))
                    .children(thumb.map(|image| {
                        img(image)
                            .size_full()
                            .object_fit(gpui::ObjectFit::Contain)
                            .into_any_element()
                    }))
                    .into_any_element()
            }))
            .into_any_element()
    }
}

impl Focusable for ImageViewerWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ImageViewerWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::workspace::apply_theme(window, cx);
        self.scale_factor = window.scale_factor();
        self.maybe_upgrade(cx);
        div()
            .id("image-viewer")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseImageViewer, window, _| {
                if window.is_fullscreen() {
                    window.toggle_fullscreen();
                } else {
                    window.remove_window();
                }
            }))
            .on_action(cx.listener(|this, _: &ImagePrev, _, cx| this.step(false, cx)))
            .on_action(cx.listener(|this, _: &ImageNext, _, cx| this.step(true, cx)))
            .on_action(cx.listener(|this, _: &ImageZoomIn, _, cx| {
                let at = this.stage.get().center();
                let scale = this.shown_scale() * 1.25;
                this.zoom_at(scale, at, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageZoomOut, _, cx| {
                let at = this.stage.get().center();
                let scale = this.shown_scale() / 1.25;
                this.zoom_at(scale, at, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageZoomFit, _, cx| {
                this.scale = None;
                this.pan = Point::default();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ImageActualSize, _, cx| {
                let at = this.stage.get().center();
                this.zoom_at(1., at, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageRotateLeft, _, cx| {
                this.turn(|t| t.turns = (t.turns + 3) % 4, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageRotateRight, _, cx| {
                this.turn(|t| t.turns = (t.turns + 1) % 4, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageFlipHorizontal, _, cx| {
                this.turn(|t| t.flip_h = !t.flip_h, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageFlipVertical, _, cx| {
                this.turn(|t| t.flip_v = !t.flip_v, cx);
            }))
            .on_action(cx.listener(|this, _: &ImageSlideshow, _, cx| {
                this.toggle_slideshow(cx);
            }))
            .on_action(cx.listener(|this, _: &ImagePlayPause, _, cx| {
                this.toggle_play(cx);
            }))
            .on_action(cx.listener(|_, _: &ImageFullscreen, window, _| {
                window.toggle_fullscreen();
            }))
            .on_action(cx.listener(|this, _: &ImageOpenDefault, _, cx| {
                this.open_default_app(cx);
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .when(!window.is_fullscreen(), |d| {
                d.child(self.toolbar(window, cx))
            })
            .children(self.notice.as_ref().map(|notice| {
                div()
                    .flex_none()
                    .px(theme::s_16())
                    .py(theme::s_6())
                    .text_size(theme::fs_12())
                    .text_color(theme::danger())
                    .child(notice.clone())
            }))
            .child(self.stage(cx))
            .when(!window.is_fullscreen(), |d| d.child(self.thumb_strip(cx)))
    }
}

/// A 1×1 transparent picture standing in for a thumbnail on its way.
#[expect(clippy::expect_used, reason = "a 1x1 RGBA buffer always converts")]
fn placeholder() -> Arc<RenderImage> {
    crate::media::to_render_image(Thumbnail {
        width: 1,
        height: 1,
        rgba: vec![0, 0, 0, 0],
    })
    .expect("1x1")
}

/// The pictures beside `path`, name order (natural: `img2` before `img10`), itself included,
/// with each entry's size, write time and whether it may be read unasked. Background thread.
fn siblings_of(fs: &dyn arke_core::Fs, path: &Path) -> Vec<Sibling> {
    let Some(parent) = path.parent() else {
        return vec![Sibling::opened(path.to_path_buf())];
    };
    let Ok(entries) = fs.read_dir(parent) else {
        return vec![Sibling::opened(path.to_path_buf())];
    };
    let mut list: Vec<Sibling> = entries
        .flatten()
        .filter(|entry| !entry.is_dir_like())
        .filter(|entry| is_image_path(Path::new(&*entry.name)))
        .map(|entry| Sibling {
            path: parent.join(&*entry.name),
            size: entry.size,
            modified: entry.modified,
            background: background_ok(&entry),
        })
        .collect();
    list.sort_by(|a, b| natural_cmp(&file_name(&a.path), &file_name(&b.path)));
    if !list.iter().any(|sibling| sibling.path == path) {
        // Opened explicitly, though the listing doesn't show it: reading it is asked for.
        list.push(Sibling::opened(path.to_path_buf()));
    }
    list
}

/// Name order with number runs compared by value, case-insensitively.
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut a, mut b) = (a.as_str(), b.as_str());
    loop {
        match (a.chars().next(), b.chars().next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let (na, rest_a) = take_number(a);
                let (nb, rest_b) = take_number(b);
                match na.cmp(&nb) {
                    std::cmp::Ordering::Equal => {
                        a = rest_a;
                        b = rest_b;
                    }
                    other => return other,
                }
            }
            (Some(x), Some(y)) => match x.cmp(&y) {
                std::cmp::Ordering::Equal => {
                    a = &a[x.len_utf8()..];
                    b = &b[y.len_utf8()..];
                }
                other => return other,
            },
        }
    }
}

fn take_number(text: &str) -> (u64, &str) {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    (text[..end].parse().unwrap_or(u64::MAX), &text[end..])
}

/// Windows' picture of `path` at `side`, for a file Tetra couldn't decode itself;
/// none off this disk, where making one could fetch the file.
fn shell_picture(shell: &dyn crate::shell::Shell, path: &Path, side: u32) -> Option<Arc<Loaded>> {
    if arke_core::site::off_disk(path) {
        return None;
    }
    shell
        .video_thumbnail(path, side)
        .ok()
        .flatten()
        .map(|thumb| {
            let (w, h) = (thumb.width, thumb.height);
            loaded_still(thumb, w, h)
        })
}

/// Decodes `path` at `side` long side: animation frames for GIF/WebP, the camera preview for
/// raw, vectors for SVG, Windows' picture for what Tetra has no decoder for (AVIF/JXL,
/// oversized), else Tetra's own proxy decoder (JPEG DCT-decoded near `side`, never whole
/// when a reduction reaches it). With `preview` (the picture on screen), a JPEG's EXIF
/// preview is sent ahead from a read of the file's head alone, to stand in while the
/// picture itself is read and decoded. Stops between stages once `cancel` is set, saying
/// so in the second value. Background thread.
fn decode(
    fs: &dyn arke_core::Fs,
    shell: &dyn crate::shell::Shell,
    svg: &gpui::SvgRenderer,
    path: &Path,
    side: u32,
    cancel: &AtomicBool,
    preview: Option<(flume::Sender<Done>, u64)>,
    exact: bool,
) -> (Option<Arc<Loaded>>, bool) {
    let cancelled = || cancel.load(Ordering::Relaxed);
    if cancelled() {
        return (None, true);
    }
    let Some(entry) = fs.stat(path).ok() else {
        return (None, false);
    };
    let ext = entry.extension().to_owned();
    let still = loaded_still;
    if arke_core::filetype::can_raw_thumbnail(&entry) && !arke_core::site::off_disk(path) {
        let loaded = arke_core::thumbs::raw_photo(fs, path, side)
            .map(|photo| still(photo.image, photo.width, photo.height));
        return (loaded, cancelled());
    }
    if ext == "svg" {
        // The preview's 8 MiB cap, not the 64 MiB thumbnail-source cap: `render_svg_thumbnail`
        // refuses more anyway, and reading it first would only waste the download.
        let Some(bytes) = fs.read(path, crate::media::SVG_MAX_SOURCE).ok() else {
            return (None, cancelled());
        };
        if cancelled() {
            return (None, true);
        }
        let loaded = crate::media::render_svg_thumbnail(svg, &bytes, side).map(|thumb| {
            let (w, h) = (thumb.width, thumb.height);
            still(thumb, w, h)
        });
        return (loaded, cancelled());
    }
    if arke_core::filetype::can_shell_image_thumbnail(&entry)
        || arke_core::filetype::can_oversized_thumbnail(&entry)
    {
        let loaded = shell
            .video_thumbnail(path, side)
            .ok()
            .flatten()
            .map(|thumb| {
                let (w, h) = (thumb.width, thumb.height);
                still(thumb, w, h)
            });
        return (loaded, cancelled());
    }
    // The EXIF preview first, from the head alone: it is on screen while the whole file
    // is read and decoded below.
    if let Some((tx, generation)) = &preview {
        send_exif_preview(fs, path, &ext, entry.size, tx, *generation, Some(cancel));
    }
    if cancelled() {
        return (None, true);
    }
    let Some(bytes) = fs
        .read(path, arke_core::filetype::MAX_THUMBNAIL_SOURCE)
        .ok()
    else {
        return (None, cancelled());
    };
    if cancelled() {
        return (None, true);
    }
    if let Some(animated) =
        arke_core::thumbs::decode_animation_cancellable(&bytes, side, Some(cancel))
    {
        let bytes_total = animated
            .frames
            .iter()
            .map(|frame| frame.image.rgba.len())
            .sum();
        return (
            Some(Arc::new(Loaded {
                frames: animated
                    .frames
                    .into_iter()
                    .map(|frame| FrameData {
                        thumb: frame.image,
                        delay: frame.delay,
                    })
                    .collect(),
                width: animated.width,
                height: animated.height,
                bytes: bytes_total,
                preview: false,
            })),
            false,
        );
    }
    if cancelled() {
        return (None, true);
    }
    let decoded = if exact {
        arke_core::thumbs::decode_photo_exact(&bytes, side, Some(cancel))
    } else {
        arke_core::thumbs::decode_photo_proxy(&bytes, side, Some(cancel))
    };
    match decoded {
        Ok(photo) => (Some(still(photo.image, photo.width, photo.height)), false),
        Err(arke_core::thumbs::DecodeError::Cancelled) => (None, true),
        // Tetra couldn't decode it (a HEIC variant heic-rs refuses, a damaged file):
        // Windows' provider may still make a picture of it, as the preview asks.
        Err(_) if !cancelled() => (shell_picture(shell, path, side), cancelled()),
        Err(_) => (None, cancelled()),
    }
}

/// Sends a JPEG's EXIF preview ahead of its decode, from a read of the file's head
/// alone. Only for a file bigger than the head, whose own decode is the wait worth
/// covering. Background thread.
/// A still picture as a [`Loaded`]: one frame, the file's own size.
fn loaded_still(thumb: Thumbnail, width: u32, height: u32) -> Arc<Loaded> {
    let bytes = thumb.rgba.len();
    Arc::new(Loaded {
        frames: vec![FrameData {
            thumb,
            delay: Duration::ZERO,
        }],
        width,
        height,
        bytes,
        preview: false,
    })
}

fn send_exif_preview(
    fs: &dyn arke_core::Fs,
    path: &Path,
    ext: &str,
    size: u64,
    tx: &flume::Sender<Done>,
    generation: u64,
    cancel: Option<&AtomicBool>,
) {
    // No preview for a file the whole read is bound to refuse, and none once
    // cancelled: the head read alone can start a placeholder's download.
    if matches!(ext, "jpg" | "jpeg" | "jfif")
        && size > arke_core::thumbs::PICTURE_HEAD
        && size <= arke_core::filetype::MAX_THUMBNAIL_SOURCE
        && !cancel.is_some_and(|cancel| cancel.load(Ordering::Relaxed))
        && let Ok(head) = fs.read_head(path, arke_core::thumbs::PICTURE_HEAD)
        && let Some(thumb) = arke_core::thumbs::exif_preview_unscaled(&head)
    {
        let _ = tx.send(Done::Preview {
            generation,
            path: path.to_path_buf(),
            thumb,
        });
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
    fn the_plain_wheel_steps_pictures_down_next_up_previous() {
        let mut carry = 0.;
        // One notch down (negative) is the next picture, one up the previous.
        assert_eq!(wheel_steps(&mut carry, -1.), 1);
        assert_eq!(wheel_steps(&mut carry, 1.), -1);
        // A touchpad's fractions add up to a picture instead of being lost.
        assert_eq!(wheel_steps(&mut carry, -0.4), 0);
        assert_eq!(wheel_steps(&mut carry, -0.4), 0);
        assert_eq!(wheel_steps(&mut carry, -0.4), 1);
        // A fast spin steps several pictures in one movement.
        assert_eq!(wheel_steps(&mut carry, -3.), 3);
        assert_eq!(wheel_steps(&mut carry, 2.5), -2);
    }

    #[test]
    fn natural_order_puts_img2_before_img10() {
        let mut names = ["img10.jpg", "Img2.jpg", "img1.jpg", "a.png"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, ["a.png", "img1.jpg", "Img2.jpg", "img10.jpg"]);
    }

    #[test]
    fn cache_evicts_the_farthest_from_the_current_picture() {
        let loaded = |bytes: usize| {
            Arc::new(Loaded {
                frames: Vec::new(),
                width: 1,
                height: 1,
                bytes,
                preview: false,
            })
        };
        let siblings: Vec<Sibling> = (0..10)
            .map(|i| Sibling::opened(PathBuf::from(format!("{i}.jpg"))))
            .collect();
        let current = Path::new("5.jpg");
        // Room for three pictures of 10 bytes: the farthest go first, however new, and
        // the current picture stays however old.
        let mut cache = Cache::with_budget(30);
        for i in [5usize, 0, 9, 4, 6] {
            cache.insert(
                PathBuf::from(format!("{i}.jpg")),
                loaded(10),
                current,
                &siblings,
            );
        }
        assert_eq!(cache.order.len(), 3);
        assert!(cache.map.contains_key(Path::new("5.jpg")), "current stays");
        assert!(cache.map.contains_key(Path::new("4.jpg")));
        assert!(cache.map.contains_key(Path::new("6.jpg")));
        assert!(!cache.map.contains_key(Path::new("0.jpg")), "farthest went");
        assert!(!cache.map.contains_key(Path::new("9.jpg")), "farthest went");
        assert!(cache.bytes <= 30);
    }

    #[test]
    fn the_proxy_side_follows_the_stage() {
        // The opening window at 100%: stepped up from 1100, not the old fixed 2048.
        assert_eq!(proxy_side_for(1100., 628., 1.), 1280);
        assert_eq!(proxy_side_for(1100., 628., 2.), 2048, "capped");
        assert_eq!(proxy_side_for(400., 300., 1.), 1024, "floored");
        assert_eq!(proxy_side_for(1920., 1080., 1.), 2048);
        assert_eq!(proxy_side_for(1400., 900., 1.), 1536);
    }

    #[test]
    fn a_panorama_fits_below_the_user_zoom_floor() {
        // 100000×1000 in a 1000×600 stage fits at 1%, under MIN_SCALE: fit must not clamp.
        let fit = fit_scale(100_000, 1_000, 1000., 600.);
        assert!((fit - 0.01).abs() < f32::EPSILON, "{fit}");
        assert!(fit < MIN_SCALE);
        assert!((fit_scale(800, 600, 1000., 600.) - 1.).abs() < f32::EPSILON);
    }

    #[test]
    fn the_strip_scrolls_to_the_window_relative_child() {
        assert_eq!(strip_window(50, 49), (0, 50));
        assert_eq!(strip_scroll_index(50, 49), 49);
        // Past 200 the strip holds 121 children; scrolling counts those, not the folder.
        assert_eq!(strip_window(300, 0), (0, 121));
        assert_eq!(strip_window(300, 150), (90, 211));
        assert_eq!(strip_scroll_index(300, 150), 60);
        // At the end the window stays full instead of shrinking around the last picture.
        assert_eq!(strip_window(300, 299), (179, 300));
        assert_eq!(strip_scroll_index(300, 299), 120);
        assert_eq!(strip_window(201, 200), (80, 201));
    }

    #[test]
    fn the_strip_centres_the_current_thumbnail() {
        // 50 thumbnails of 72 with 8 gap and 12 padding in an 1100-wide strip:
        // child 25's centre (12 + 25*80 + 36 = 2048) lands at 550.
        assert_eq!(strip_center_offset(25, 50, 1100., 12., 8.), -1498.);
        // The ends clamp instead of scrolling past the content.
        assert_eq!(strip_center_offset(0, 50, 1100., 12., 8.), 0.);
        let content = 24. + 50. * 72. + 49. * 8.;
        assert_eq!(
            strip_center_offset(49, 50, 1100., 12., 8.),
            -(content - 1100.)
        );
        // Everything fits: no scroll, wherever the current picture is.
        assert_eq!(strip_center_offset(3, 5, 1100., 12., 8.), 0.);
        assert_eq!(strip_center_offset(0, 0, 1100., 12., 8.), 0.);
    }

    #[test]
    fn strip_thumbnails_are_bounded_and_keep_the_current() {
        let image = |side: u32| {
            crate::media::to_render_image(Thumbnail {
                width: side,
                height: side,
                rgba: vec![0; (side * side * 4) as usize],
            })
            .expect("a picture")
        };
        let keep = Path::new("keep.jpg");
        let mut thumbs = ThumbCache::default();
        thumbs.insert(keep.to_path_buf(), image(144), keep);
        let mut dropped = 0;
        for i in 0..(THUMB_CACHE_ITEMS + 40) {
            dropped += thumbs
                .insert(PathBuf::from(format!("{i}.jpg")), image(144), keep)
                .len();
        }
        assert_eq!(thumbs.order.len(), THUMB_CACHE_ITEMS);
        assert!(thumbs.bytes <= THUMB_CACHE_BYTES);
        assert!(thumbs.contains(keep), "the current thumbnail stays");
        assert!(!thumbs.contains(Path::new("0.jpg")), "the oldest went");
        assert!(dropped > 0, "evicted images are handed back to free");
        // Replacing frees the old image and does not double-count its bytes.
        let before = thumbs.bytes;
        let dropped = thumbs.insert(keep.to_path_buf(), image(144), keep);
        assert_eq!(dropped.len(), 1);
        assert_eq!(thumbs.bytes, before);
    }

    #[test]
    fn placeholders_and_hidden_neighbours_are_not_read_unasked() {
        use arke_core::{Entry, EntryKind};
        let entry = |attributes| Entry::new("a.jpg", EntryKind::File, 10, None, attributes);
        assert!(background_ok(&entry(0)));
        // FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: reading downloads it.
        assert!(!background_ok(&entry(0x40_0000)));
        // FILE_ATTRIBUTE_HIDDEN.
        assert!(!background_ok(&entry(0x2)));
    }

    #[test]
    fn failed_background_decodes_are_remembered_by_listed_identity() {
        let sibling = Sibling {
            path: PathBuf::from("a.jpg"),
            size: 10,
            modified: None,
            background: true,
        };
        let mut failed = HashSet::new();
        remember_failed(&mut failed, sibling.fail_key(true));
        assert!(failed.contains(&sibling.fail_key(true)));
        assert!(
            !failed.contains(&sibling.fail_key(false)),
            "a thumbnail failure does not block the prefetch"
        );
        let changed = Sibling {
            size: 11,
            ..sibling
        };
        assert!(
            !failed.contains(&changed.fail_key(true)),
            "a changed file is tried again"
        );
    }

    #[test]
    fn image_paths_by_extension() {
        assert!(is_image_path(Path::new("a.JPG")));
        assert!(is_image_path(Path::new("a.cr3")));
        assert!(!is_image_path(Path::new("a.pdf")));
        assert!(!is_image_path(Path::new("a")));
    }
}

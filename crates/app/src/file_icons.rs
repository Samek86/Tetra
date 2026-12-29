//! File type icons on screen: the pictures of [`crate::file_art`], drawn once for each look and
//! size and kept.
//!
//! They are drawn at exactly the pixels they take on the display (GPUI's own SVG images are drawn
//! bigger and shrunk), so the small form's edges stay on whole pixels at 100%. Drawing one takes
//! a fraction of a millisecond and a screen of files needs only a few, so it is done when first
//! shown, as GPUI does for every other icon.

use std::sync::Arc;

use arke_core::file_look::Look;
use arke_core::recent::Recent;
use gpui::{AnyElement, App, Global, Pixels, RenderImage, SvgSize, Window, img, prelude::*, size};

use crate::theme;

/// Icons drawn up to this size (at 100% interface scale) take the small form.
const SMALL_UP_TO: f32 = 24.;
/// Drawn icons kept: the last used, as sizing the icons view with the slider makes many.
const KEPT: usize = 128;

/// A look, small or large, and the side in pixels it was drawn at.
type Key = (Look, bool, i32);

struct Drawn(Recent<Key, Arc<RenderImage>>);

impl Default for Drawn {
    fn default() -> Self {
        Self(Recent::new(KEPT))
    }
}

impl Global for Drawn {}

/// The icon of `look`, `side` wide.
pub(crate) fn icon(look: Look, side: Pixels) -> AnyElement {
    let small = side <= theme::scaled_px(SMALL_UP_TO);
    img(move |window: &mut Window, cx: &mut App| {
        let px = (f32::from(side) * window.scale_factor()).round().max(1.) as i32;
        drawn((look, small, px), window, cx).map(Ok)
    })
    .size(side)
    .flex_none()
    .into_any_element()
}

fn drawn(key: Key, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    if let Some(image) = cx.default_global::<Drawn>().0.get(&key) {
        return Some(Arc::clone(image));
    }
    let (look, small, px) = key;
    let renderer = cx.svg_renderer();
    let side = gpui::DevicePixels(px);
    let image = renderer
        .parse_svg(crate::file_art::svg(&look, small).as_bytes())
        .and_then(|svg| renderer.render_parsed(&svg, SvgSize::ExactSize(size(side, side))))
        .inspect_err(|err| log::warn!("file icon {look:?}: {err}"))
        .ok()?;
    let kept = &mut cx.default_global::<Drawn>().0;
    for old in kept.exchange(key, Arc::clone(&image)) {
        // Also out of GPU memory.
        cx.drop_image(old, Some(window));
    }
    Some(image)
}

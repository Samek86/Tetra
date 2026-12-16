//! Tetra's mark in the UI: 16 px at the top of the sidebar and a larger one on the About page.
//!
//! The mark is multi-color, so it is a PNG (`cargo run -p genicon` renders it from the SVGs at 2x)
//! rather than an SVG drawn as a one-color mask like the UI icons.

use std::sync::{Arc, LazyLock};

use gpui::{AnyElement, Image, ImageFormat, IntoElement, Styled, img};

use crate::theme;

static SMALL: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/tetra-32.png")));
static LARGE: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/tetra-96.png")));

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

/// Tetra's bare 16 px mark, without the sidebar's spacing.
pub(crate) fn mark_image() -> gpui::Img {
    // As large as the split buttons' filled square (26 px), so the mark reads at title-bar scale.
    img(SMALL.clone()).size(theme::scaled_px(26.))
}

/// About page mark, shown next to the app name and version. 62 px: the drawing sits within its
/// canvas with more room around it since it was centered for the taskbar (#1012), and at 56 px it
/// looked smaller than before; 62 gives it the area it had (its box 88×73 of 96 against 93×84).
pub(crate) fn about_mark() -> AnyElement {
    img(LARGE.clone())
        .size(crate::theme::scaled_px(62.))
        .flex_none()
        .into_any_element()
}

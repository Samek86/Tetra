//! Tetra's mark in the UI: at the top-left of the title row, and larger on the About page.
//!
//! The mark is multi-color, so it is a PNG (`cargo run -p genicon` renders it from the SVGs at 2x)
//! rather than an SVG drawn as a one-color mask like the UI icons.

use std::sync::{Arc, LazyLock};

use gpui::{
    AnyElement, FontWeight, Image, ImageFormat, InteractiveElement, IntoElement, ParentElement,
    Styled, div, img,
};

use crate::theme;

static SMALL: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/tetra-32.png")));
static LARGE: LazyLock<Arc<Image>> =
    LazyLock::new(|| png(include_bytes!("../assets/brand/tetra-96.png")));

fn png(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec()))
}

/// The title row's brand: the mark at 22 px (a touch smaller than the split buttons' filled
/// square) with the name beside it.
pub(crate) fn title_brand() -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        // The name sits 2 px closer to the mark and 1 px lower, so its optical center
        // lines up with the mark's.
        .gap(theme::scaled_px(6.))
        .child(
            img(SMALL.clone())
                .size(theme::scaled_px(22.))
                .debug_selector(|| "title-logo-mark".to_owned()),
        )
        .child(
            div()
                .relative()
                .top(theme::scaled_px(1.))
                .text_size(theme::fs_14())
                .font_weight(FontWeight::SEMIBOLD)
                .child("Tetra"),
        )
        .into_any_element()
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

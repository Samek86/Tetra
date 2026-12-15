//! The Tags column: one chip per tag, and `+N` when the column is too narrow for the rest.
//!
//! The full list is the chip row's tooltip. Widths are estimated, so a row does not measure text
//! while the list is painted.

use gpui::{
    AnyElement, IntoElement, ParentElement, Pixels, SharedString, Styled, div, prelude::*, px,
};
use rust_i18n::t;

use crate::tags::Chip;
use crate::theme;

/// The names, for the row's screen reader label.
pub(super) fn joined(chips: &[Chip]) -> String {
    chips
        .iter()
        .map(|chip| chip.name.as_ref())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Width of every chip in a row, for autofit. Gaps between chips are included.
pub(super) fn row_width(chips: &[Chip]) -> Pixels {
    if chips.is_empty() {
        return px(0.);
    }
    let gaps = theme::s_4() * (chips.len().saturating_sub(1) as f32);
    chips
        .iter()
        .fold(gaps, |sum, chip| sum + chip_width(&chip.name))
}

/// Pills that fit in `width`, then `+N` for the rest. `ix` keeps the overflow's id unique per row.
pub(super) fn pills(ix: usize, chips: &[Chip], width: Pixels) -> AnyElement {
    let (shown, _rest) = fit(chips, width);
    let more = chips.len().saturating_sub(shown);
    div()
        .w(width)
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::s_4())
        .overflow_hidden()
        .children(chips.iter().take(shown).map(pill))
        .when(more > 0, |row| {
            let names = joined(chips);
            row.child(
                div()
                    .id(("tags-more", ix))
                    .flex_none()
                    .h(theme::s_16())
                    .px(theme::s_4())
                    .flex()
                    .items_center()
                    .rounded(theme::r_4())
                    .bg(theme::wash())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .tooltip(crate::workspace::tooltip(names))
                    .child(t!("tags.more", n = more).into_owned()),
            )
        })
        .into_any_element()
}

fn pill(chip: &Chip) -> gpui::Div {
    div()
        .flex_none()
        .h(theme::s_16())
        .px(theme::s_4())
        .flex()
        .items_center()
        .gap(theme::s_4())
        .rounded(theme::r_4())
        .bg(theme::tab_row_tint(chip.color))
        .text_size(theme::fs_12())
        .child(
            div()
                .size(theme::s_8())
                .flex_none()
                .rounded(theme::r_4())
                .bg(theme::tab_swatch(chip.color)),
        )
        .child(SharedString::from(&*chip.name))
}

/// How many chips fit, leaving room for `+N` when some remain.
fn fit(chips: &[Chip], width: Pixels) -> (usize, bool) {
    if chips.is_empty() {
        return (0, false);
    }
    let more = theme::s_16() + theme::s_8();
    let gap = theme::s_4();
    let mut used = px(0.);
    for (i, chip) in chips.iter().enumerate() {
        let w = chip_width(&chip.name);
        let lead = if i == 0 { px(0.) } else { gap };
        let tail = if i + 1 < chips.len() {
            gap + more
        } else {
            px(0.)
        };
        if used + lead + w + tail > width && i > 0 {
            return (i, true);
        }
        if used + lead + w > width && chips.len() > 1 {
            return (0, true);
        }
        used += lead + w;
    }
    (chips.len(), false)
}

fn chip_width(name: &str) -> Pixels {
    // 8px dot, 4px gap, 4px of padding on each side, and a rough width for the name.
    let letters = name.chars().count() as f32;
    theme::s_8() + theme::s_4() + theme::s_4() + theme::s_4() + theme::scaled_px(letters * 7.)
}

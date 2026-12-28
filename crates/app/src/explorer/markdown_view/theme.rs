//! Preview theme tokens and fixed palettes.
//!
//! Ported from PoitoMark2's `crates/app/src/theme.rs` preview part (same
//! author, GPL-3.0-only; see THIRD_PARTY_NOTICES.md). PoitoMark2 resolved
//! preview colors from application settings; Tetra's preview uses the fixed
//! light and dark palettes below. Tetra's bundled Pretendard JP variable font
//! replaces PoitoMark2's UDEV Gothic for body, code and labels.

use gpui::{FontWeight, SharedString};

pub const BODY_LINE_HEIGHT: f32 = 1.7;

pub const HEADING_LINE_HEIGHT: f32 = 1.35;
pub const HEADING_MARGIN_TOP_EM: f32 = 1.6;
pub const HEADING_MARGIN_BOTTOM_EM: f32 = 0.5;
pub const HEADING_BORDER_PADDING_EM: f32 = 0.3;

pub const QUOTE_PADDING_X: f32 = 16.0;
pub const QUOTE_PADDING_Y: f32 = 12.0;
pub const QUOTE_RADIUS: f32 = 8.0;

pub const CODE_LINE_HEIGHT: f32 = 1.3;
pub const CODE_PADDING_X: f32 = 20.0;
pub const CODE_PADDING_TOP: f32 = 18.0;
pub const CODE_PADDING_BOTTOM: f32 = 12.0;
/// Original `.code-lang-label`: `padding: 2px 10px`, `left: 16px`,
/// `letter-spacing: 0.5px`, inherited body `line-height: 1.7`, 1px border.
pub const CODE_LABEL_PAD_X: f32 = 10.0;
pub const CODE_LABEL_PAD_Y: f32 = 2.0;
pub const CODE_LABEL_RADIUS: f32 = 6.0;
pub const CODE_LABEL_LEFT: f32 = 16.0;
pub const CODE_LABEL_TRACKING: f32 = 0.5;
pub const CODE_LABEL_LINE_HEIGHT: f32 = 1.7;
pub const CODE_LABEL_BORDER: f32 = 1.0;
/// Original `.copy-btn`: 30×30, inset 8px, 15px glyph.
pub const CODE_COPY_SIZE: f32 = 30.0;
pub const CODE_COPY_INSET: f32 = 8.0;
pub const CODE_COPY_ICON: f32 = 15.0;
pub const CODE_MIN_WIDTH: f32 = 140.0;

/// Full-width body padding (`preview_full_width` on).
pub const PREVIEW_PADDING_X: f32 = 32.0;
pub const PREVIEW_PADDING_Y: f32 = 24.0;
/// Spare room after the last line of the document body.
pub const BODY_END_PAD: f32 = 200.0;
/// Centered card when full width is off. The settings copy in the original
/// says 1100px; the preview CSS (`.container`) is 840px.
pub const PREVIEW_COLUMN_MAX: f32 = 840.0;
/// `.container` margin and horizontal padding around the card.
pub const PREVIEW_CONTAINER_MARGIN_Y: f32 = 32.0;
pub const PREVIEW_CONTAINER_PAD_X: f32 = 24.0;
/// `.markdown-body` padding, radius, and the light card shadow.
pub const PREVIEW_CARD_PAD_X: f32 = 36.0;
pub const PREVIEW_CARD_PAD_Y: f32 = 32.0;
pub const PREVIEW_CARD_RADIUS: f32 = 10.0;
/// PoitoMark2's `.markdown-body` card shadow (black at 8% alpha).
pub const PREVIEW_CARD_SHADOW: u32 = 0x0000_0014;
/// Box-drawing diagrams use a tighter line box than fenced code.
pub const BOX_LINE_HEIGHT: f32 = 1.25;
pub const BOX_PADDING_Y: f32 = 18.0;

/// UI font size used by the embedded TOC.
pub const FONT_NORMAL: f32 = 14.0;
/// View body weight. The original CSS is `font-weight: normal`, which here
/// is the chosen text weight (Settings › Appearance › Text clarity; 400 by
/// default, as PoitoMark2 draws it). Headings stay 700.
pub fn preview_body_weight() -> FontWeight {
    crate::theme::text_weight()
}

pub const HEADING_SIZE_FACTORS: [f32; 6] = [1.75, 1.4, 1.2, 1.05, 1.0, 0.95];

// Light preview colors (PoitoMark2's compatibility constants).
const SUBTLE_TEXT: u32 = 0x57606a;
const SUBTLE_BG: u32 = 0xf6f8fa;
const HOVER_BG: u32 = 0xe9edf0;
const LINK: u32 = 0x0969da;
const SELECTION_BG: u32 = 0xc7e5e1;
const H1: u32 = 0x1a1a1a;
const H2: u32 = 0x0969da;
const H3: u32 = 0x1f883d;
const H4: u32 = 0x9a6700;
const H5: u32 = 0x8250df;
const H6: u32 = 0xcf222e;

const BOLD: u32 = 0xb44a4a;
const ITALIC: u32 = 0x9a6700;
const INLINE_CODE: u32 = 0x6b5b95;

// Fixed light palette (PoitoMark2's light defaults).
const LIGHT_ACCENT: u32 = 0x2f5d62;
const LIGHT_SURFACE: u32 = 0xffffff;
const LIGHT_SURFACE_SUBTLE: u32 = 0xf4f6f7;
const LIGHT_TEXT: u32 = 0x1e2a2e;
const LIGHT_SUBTLE_TEXT: u32 = 0x58666d;
const LIGHT_BORDER: u32 = 0xd6dee2;
const LIGHT_HIGHLIGHT_MARK: u32 = 0xffe066;

// Fixed dark palette (PoitoMark2's inventory 12 §2.1).
const DARK_ACCENT: u32 = 0x58a6ff;
const DARK_SURFACE: u32 = 0x0d1117;
const DARK_SURFACE_SUBTLE: u32 = 0x161b22;
const DARK_TEXT: u32 = 0xe6edf3;
const DARK_SUBTLE_TEXT: u32 = 0x8b949e;
const DARK_BORDER: u32 = 0x30363d;
const DARK_HOVER_BG: u32 = 0x21262d;
/// Brighter than the old `#1F6FEB`. That blue sat close to the dark surface,
/// so a selection read as a dark patch. `#388BFD` is the next step up the
/// same blue scale and stays darker than the accent text drawn on it.
const DARK_SELECTION_BG: u32 = 0x388bfd;
const DARK_HIGHLIGHT_MARK: u32 = 0xffe066;
const DARK_H1: u32 = 0xf0f6fc;
const DARK_H2: u32 = 0x58a6ff;
const DARK_H3: u32 = 0x56d364;
const DARK_H4: u32 = 0xe3b341;
const DARK_H5: u32 = 0xd2a8ff;
const DARK_H6: u32 = 0xff7b72;
const DARK_BOLD: u32 = 0xff7b72;
const DARK_ITALIC: u32 = 0xe3b341;
const DARK_LINK: u32 = 0x58a6ff;
const DARK_QUOTE: u32 = 0x8b949e;
const DARK_MARKER: u32 = 0xd2a8ff;
const DARK_INLINE_CODE: u32 = 0x79c0ff;
const DARK_CODE_BACKGROUND: u32 = 0x161b22;

/// Tetra's bundled Pretendard JP variable font (`DEFAULT_UI_FONT` in
/// `crates/ui/src/theme.rs`). The whole preview uses this one family.
const PREVIEW_FONT_FAMILY: &str = crate::theme::DEFAULT_UI_FONT;

/// Resolved preview theme: fixed palettes, sizes, and font families.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub is_dark: bool,
    pub preview_font_family: SharedString,
    pub code_font_family: SharedString,
    pub preview_font_size: f32,
    pub accent: u32,
    pub surface: u32,
    pub surface_subtle: u32,
    pub text: u32,
    pub subtle_text: u32,
    pub border: u32,
    pub hover_bg: u32,
    pub selection_bg: u32,
    pub highlight_mark: u32,
    pub h1: u32,
    pub h2: u32,
    pub h3: u32,
    pub h4: u32,
    pub h5: u32,
    pub h6: u32,
    pub bold: u32,
    pub italic: u32,
    pub link: u32,
    pub quote: u32,
    pub marker: u32,
    pub inline_code: u32,
    pub code_background: u32,
}

impl Theme {
    /// Fixed light palette (PoitoMark2's light defaults).
    pub fn light(preview_font_size: f32) -> Self {
        let preview_font_family = SharedString::from(PREVIEW_FONT_FAMILY);
        Self {
            is_dark: false,
            code_font_family: preview_font_family.clone(),
            preview_font_family,
            preview_font_size: clamp_font_size(preview_font_size),
            accent: LIGHT_ACCENT,
            surface: LIGHT_SURFACE,
            surface_subtle: LIGHT_SURFACE_SUBTLE,
            text: LIGHT_TEXT,
            subtle_text: LIGHT_SUBTLE_TEXT,
            border: LIGHT_BORDER,
            hover_bg: HOVER_BG,
            selection_bg: SELECTION_BG,
            highlight_mark: LIGHT_HIGHLIGHT_MARK,
            h1: H1,
            h2: H2,
            h3: H3,
            h4: H4,
            h5: H5,
            h6: H6,
            bold: BOLD,
            italic: ITALIC,
            link: LINK,
            quote: SUBTLE_TEXT,
            marker: H5,
            inline_code: INLINE_CODE,
            code_background: SUBTLE_BG,
        }
    }

    /// Fixed dark palette (PoitoMark2's inventory 12 §2.1).
    pub fn dark(preview_font_size: f32) -> Self {
        let preview_font_family = SharedString::from(PREVIEW_FONT_FAMILY);
        Self {
            is_dark: true,
            code_font_family: preview_font_family.clone(),
            preview_font_family,
            preview_font_size: clamp_font_size(preview_font_size),
            accent: DARK_ACCENT,
            surface: DARK_SURFACE,
            surface_subtle: DARK_SURFACE_SUBTLE,
            text: DARK_TEXT,
            subtle_text: DARK_SUBTLE_TEXT,
            border: DARK_BORDER,
            hover_bg: DARK_HOVER_BG,
            selection_bg: DARK_SELECTION_BG,
            highlight_mark: DARK_HIGHLIGHT_MARK,
            h1: DARK_H1,
            h2: DARK_H2,
            h3: DARK_H3,
            h4: DARK_H4,
            h5: DARK_H5,
            h6: DARK_H6,
            bold: DARK_BOLD,
            italic: DARK_ITALIC,
            link: DARK_LINK,
            quote: DARK_QUOTE,
            marker: DARK_MARKER,
            inline_code: DARK_INLINE_CODE,
            code_background: DARK_CODE_BACKGROUND,
        }
    }

    pub fn heading_size(&self, level: u8) -> f32 {
        self.preview_font_size * HEADING_SIZE_FACTORS[heading_index(level)]
    }

    pub fn heading_color(&self, level: u8) -> u32 {
        match heading_index(level) {
            0 => self.h1,
            1 => self.h2,
            2 => self.h3,
            3 => self.h4,
            4 => self.h5,
            _ => self.h6,
        }
    }

    pub fn code_font_size(&self) -> f32 {
        self.preview_font_size * 0.95
    }

    pub fn code_label_size(&self) -> f32 {
        self.preview_font_size * 0.72
    }

    pub fn list_item_margin(&self) -> f32 {
        self.preview_font_size * 0.3
    }
}

fn heading_index(level: u8) -> usize {
    usize::from(level.clamp(1, 6) - 1)
}

fn clamp_font_size(size: f32) -> f32 {
    size.clamp(8.0, 48.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 0.001
    }

    #[test]
    fn light_palette_keeps_poito_defaults() {
        let theme = Theme::light(16.0);

        assert!(!theme.is_dark);
        assert_eq!(theme.preview_font_family, "Pretendard JP Variable");
        assert_eq!(theme.code_font_family, "Pretendard JP Variable");
        assert!(close(theme.preview_font_size, 16.0));

        assert_eq!(theme.accent, 0x2f5d62);
        assert_eq!(theme.surface, 0xffffff);
        assert_eq!(theme.surface_subtle, 0xf4f6f7);
        assert_eq!(theme.text, 0x1e2a2e);
        assert_eq!(theme.subtle_text, 0x58666d);
        assert_eq!(theme.border, 0xd6dee2);
        assert_eq!(theme.hover_bg, 0xe9edf0);
        assert_eq!(theme.selection_bg, 0xc7e5e1);
        assert_eq!(theme.highlight_mark, 0xffe066);

        assert_eq!(theme.h1, 0x1a1a1a);
        assert_eq!(theme.h2, 0x0969da);
        assert_eq!(theme.h3, 0x1f883d);
        assert_eq!(theme.h4, 0x9a6700);
        assert_eq!(theme.h5, 0x8250df);
        assert_eq!(theme.h6, 0xcf222e);
        assert_eq!(theme.bold, 0xb44a4a);
        assert_eq!(theme.italic, 0x9a6700);
        assert_eq!(theme.link, 0x0969da);
        assert_eq!(theme.quote, 0x57606a);
        assert_eq!(theme.marker, 0x8250df);
        assert_eq!(theme.inline_code, 0x6b5b95);
        assert_eq!(theme.code_background, 0xf6f8fa);
    }

    #[test]
    fn dark_palette_keeps_poito_defaults() {
        let theme = Theme::dark(16.0);

        assert!(theme.is_dark);
        assert_eq!(theme.accent, 0x58a6ff);
        assert_eq!(theme.surface, 0x0d1117);
        assert_eq!(theme.surface_subtle, 0x161b22);
        assert_eq!(theme.text, 0xe6edf3);
        assert_eq!(theme.subtle_text, 0x8b949e);
        assert_eq!(theme.border, 0x30363d);
        assert_eq!(theme.hover_bg, 0x21262d);
        assert_eq!(theme.selection_bg, 0x388bfd);
        assert_eq!(theme.highlight_mark, 0xffe066);

        assert_eq!(theme.h1, 0xf0f6fc);
        assert_eq!(theme.h2, 0x58a6ff);
        assert_eq!(theme.h3, 0x56d364);
        assert_eq!(theme.h4, 0xe3b341);
        assert_eq!(theme.h5, 0xd2a8ff);
        assert_eq!(theme.h6, 0xff7b72);
        assert_eq!(theme.bold, 0xff7b72);
        assert_eq!(theme.italic, 0xe3b341);
        assert_eq!(theme.link, 0x58a6ff);
        assert_eq!(theme.quote, 0x8b949e);
        assert_eq!(theme.marker, 0xd2a8ff);
        assert_eq!(theme.inline_code, 0x79c0ff);
        assert_eq!(theme.code_background, 0x161b22);
    }

    #[test]
    fn font_sizes_scale_and_clamp() {
        let theme = Theme::light(20.0);
        assert!(close(theme.heading_size(1), 20.0 * 1.75));
        assert!(close(theme.heading_size(2), 20.0 * 1.4));
        assert!(close(theme.heading_size(3), 20.0 * 1.2));
        assert!(close(theme.heading_size(4), 20.0 * 1.05));
        assert!(close(theme.heading_size(5), 20.0 * 1.0));
        assert!(close(theme.heading_size(6), 20.0 * 0.95));
        assert!(close(theme.heading_size(0), theme.heading_size(1)));
        assert!(close(theme.heading_size(9), theme.heading_size(6)));
        assert!(close(theme.code_font_size(), 20.0 * 0.95));
        assert!(close(theme.code_label_size(), 20.0 * 0.72));
        assert!(close(theme.list_item_margin(), 20.0 * 0.3));

        let small = Theme::light(4.0);
        assert!(close(small.preview_font_size, 8.0));
        assert!(close(small.code_font_size(), 8.0 * 0.95));
        assert!(close(small.code_label_size(), 8.0 * 0.72));
        assert!(close(small.list_item_margin(), 8.0 * 0.3));

        let large = Theme::dark(100.0);
        assert!(close(large.preview_font_size, 48.0));
    }

    #[test]
    fn heading_colors_follow_level() {
        let light = Theme::light(16.0);
        assert_eq!(light.heading_color(1), light.h1);
        assert_eq!(light.heading_color(2), light.h2);
        assert_eq!(light.heading_color(3), light.h3);
        assert_eq!(light.heading_color(4), light.h4);
        assert_eq!(light.heading_color(5), light.h5);
        assert_eq!(light.heading_color(6), light.h6);
        assert_eq!(light.heading_color(0), light.h1);
        assert_eq!(light.heading_color(u8::MAX), light.h6);
    }
}

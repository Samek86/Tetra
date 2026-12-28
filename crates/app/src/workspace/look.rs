//! The window's look: light or dark, accent, tint, material and the other appearance settings,
//! applied from settings and the system.

use gpui::{App, Context, Window, WindowAppearance};

use super::Workspace;
use crate::explorer::Explorer;
use crate::settings::SettingsStore;
use crate::theme;

/// Actual accent color for the setting; `None` is the default Tetra teal.
pub(crate) fn chosen_accent(accent: crate::settings::Accent) -> Option<u32> {
    match accent {
        crate::settings::Accent::Tetra => None,
        // Fall back to the default if the system color cannot be read.
        crate::settings::Accent::Windows => crate::platform::sys::system_accent(),
        crate::settings::Accent::Color(color) => Some(color),
    }
}

/// Applies light/dark mode and accent. Mode priority: ARKE_THEME, then settings, then system.
/// With Mica the window frame follows too, so Mica picks up the same color.
pub(crate) fn apply_theme(window: &mut Window, cx: &mut App) {
    let forced = std::env::var("ARKE_THEME")
        .ok()
        .and_then(|v| match v.as_str() {
            "light" => Some(false),
            "dark" => Some(true),
            _ => None,
        });
    let look = SettingsStore::global(cx).read(cx).settings.clone();
    let accent = chosen_accent(look.accent);
    // Before the accent and tint: they are worked out against the dark palette.
    theme::set_dark_gray(look.dark_shade == crate::settings::DarkShade::Gray);
    theme::set_sidebar_collapsed(look.sidebar_collapsed);
    theme::set_accent(accent);
    theme::set_tint(match look.tint {
        crate::settings::Tint::None
        | crate::settings::Tint::Paper
        | crate::settings::Tint::White => None,
        crate::settings::Tint::Accent => Some(accent.unwrap_or(theme::ARKE_ACCENT)),
        crate::settings::Tint::Color(color) => Some(color),
    });
    // The sidebar and top bar in the file list's color (#576).
    theme::set_frame_paper(look.tint == crate::settings::Tint::Paper);
    // The file list in pure white in the light theme.
    theme::set_white_paper(look.tint == crate::settings::Tint::White);
    crate::prefs::apply(&look, cx);
    theme::set_font(&look.font);
    // Text clarity: the weight ordinary text is drawn and measured at, and
    // how glyphs are fitted to the pixel grid. Both take effect on the next
    // frame (the look counter moves, glyph tiles are keyed by the fitting).
    theme::set_text_weight(look.text_weight.value());
    if cx
        .text_system()
        .set_text_raster_mode(look.text_rendering.raster_mode())
    {
        window.refresh();
    }
    theme::set_scale(look.ui_scale);
    theme::set_sidebar_base(look.sidebar_width);
    theme::set_tab_column_base(look.tab_column_width);
    // The column no longer collapses. A saved `tab_column_collapsed` still loads with the
    // rest of the file, and is ignored here so a true value cannot leave the column narrowed.
    theme::set_tab_column_collapsed(false);
    // The column is the vertical-tab layout with the sidebar open. A collapsed sidebar hides it
    // and the window draws the horizontal bar instead (`title_bar::strip_own_row`).
    theme::set_tab_column_open(
        look.tab_layout == crate::settings::TabLayout::Vertical && !look.sidebar_collapsed,
    );
    theme::set_folder_tree_base(look.folder_tree_width);
    theme::set_folder_tree_open(look.show_folder_tree);
    theme::set_bookmarks_bar_base(look.bookmarks_bar_width);
    let tree = look.show_bookmarks_bar
        && look.bookmarks_bar_place != crate::settings::BookmarksBarPlace::Top;
    theme::set_bookmarks_bar_sides(
        tree && look.bookmarks_bar_place == crate::settings::BookmarksBarPlace::Left,
        tree && look.bookmarks_bar_place == crate::settings::BookmarksBarPlace::Right,
    );
    theme::set_density(look.density);
    theme::set_backdrop(look.background_image.clone().map(|path| {
        (
            path,
            f32::from(look.background_opacity.clamp(5, 100)) / 100.,
        )
    }));
    // Material follows the setting; machines without Mica always get solid (Acrylic included).
    theme::set_mica(look.material != crate::settings::Material::Solid);
    theme::set_acrylic(look.material == crate::settings::Material::Acrylic);
    window.set_background_appearance(if theme::mica() {
        match look.material {
            crate::settings::Material::MicaAlt => gpui::WindowBackgroundAppearance::MicaAltBackdrop,
            crate::settings::Material::Acrylic => gpui::WindowBackgroundAppearance::AcrylicBackdrop,
            crate::settings::Material::Mica | crate::settings::Material::Solid => {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            }
        }
    } else {
        gpui::WindowBackgroundAppearance::Opaque
    });
    let chosen = match SettingsStore::global(cx).read(cx).settings.theme {
        crate::settings::ThemeMode::Light => Some(false),
        crate::settings::ThemeMode::Dark => Some(true),
        crate::settings::ThemeMode::System => None,
    };
    // Run as another account than the desktop's, "System" is the desktop's (#1118).
    let dark = forced
        .or(chosen)
        .or_else(|| crate::platform::sys::desktop_user_light_theme().map(|light| !light))
        .unwrap_or_else(|| is_dark(window.appearance()));
    if dark != theme::is_dark() {
        theme::set_dark(dark);
        window.refresh();
    }
    if theme::mica()
        && let Some(hwnd) = Explorer::owner_from(window)
    {
        crate::platform::sys::set_dark_frame(hwnd, dark);
    }
}

const fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

impl Workspace {
    /// Applies the configured mode and accent, and repaints everything if it differs from what this
    /// window last drew. The look is app-wide, so another window may have applied it first.
    pub(super) fn sync_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        apply_theme(window, cx);
        let look = theme::look();
        if look != self.look_seen {
            self.look_seen = look;
            window.refresh();
        }
    }
}

//! The HTML help (F1, the gear menu's Help item): a guide with a table of contents and
//! screenshots, in English, Japanese and Korean; other UI languages get the English page.
//! The page and its screenshots are built in, written out to a temp folder and opened in the
//! default browser, so it works offline and matches this version.

use std::path::PathBuf;

use gpui::App;

const EN_IMAGES: &[(&str, &[u8])] = &[
    ("hero.jpg", include_bytes!("../assets/help/en/hero.jpg")),
    ("panes.jpg", include_bytes!("../assets/help/en/panes.jpg")),
    (
        "tab-colors.jpg",
        include_bytes!("../assets/help/en/tab-colors.jpg"),
    ),
    (
        "favorites-top.jpg",
        include_bytes!("../assets/help/en/favorites-top.jpg"),
    ),
    (
        "favorite-popup.jpg",
        include_bytes!("../assets/help/en/favorite-popup.jpg"),
    ),
    (
        "compare.jpg",
        include_bytes!("../assets/help/en/compare.jpg"),
    ),
    ("basket.jpg", include_bytes!("../assets/help/en/basket.jpg")),
    ("tree.jpg", include_bytes!("../assets/help/en/tree.jpg")),
    ("photos.jpg", include_bytes!("../assets/help/en/photos.jpg")),
    (
        "tabs-horizontal.jpg",
        include_bytes!("../assets/help/en/tabs-horizontal.jpg"),
    ),
];
const JA_IMAGES: &[(&str, &[u8])] = &[
    ("hero.jpg", include_bytes!("../assets/help/ja/hero.jpg")),
    ("panes.jpg", include_bytes!("../assets/help/ja/panes.jpg")),
    (
        "tab-colors.jpg",
        include_bytes!("../assets/help/ja/tab-colors.jpg"),
    ),
    (
        "favorites-top.jpg",
        include_bytes!("../assets/help/ja/favorites-top.jpg"),
    ),
    (
        "favorite-popup.jpg",
        include_bytes!("../assets/help/ja/favorite-popup.jpg"),
    ),
    (
        "compare.jpg",
        include_bytes!("../assets/help/ja/compare.jpg"),
    ),
    ("basket.jpg", include_bytes!("../assets/help/ja/basket.jpg")),
    ("tree.jpg", include_bytes!("../assets/help/ja/tree.jpg")),
    ("photos.jpg", include_bytes!("../assets/help/ja/photos.jpg")),
    (
        "tabs-horizontal.jpg",
        include_bytes!("../assets/help/ja/tabs-horizontal.jpg"),
    ),
];
const KO_IMAGES: &[(&str, &[u8])] = &[
    (
        "archive.jpg",
        include_bytes!("../assets/help/ko/archive.jpg"),
    ),
    ("basket.jpg", include_bytes!("../assets/help/ko/basket.jpg")),
    (
        "batch-rename.jpg",
        include_bytes!("../assets/help/ko/batch-rename.jpg"),
    ),
    (
        "command-palette.jpg",
        include_bytes!("../assets/help/ko/command-palette.jpg"),
    ),
    (
        "compare.jpg",
        include_bytes!("../assets/help/ko/compare.jpg"),
    ),
    (
        "context-menu-more.jpg",
        include_bytes!("../assets/help/ko/context-menu-more.jpg"),
    ),
    (
        "context-menu.jpg",
        include_bytes!("../assets/help/ko/context-menu.jpg"),
    ),
    (
        "context-menu-pin.jpg",
        include_bytes!("../assets/help/ko/context-menu-pin.jpg"),
    ),
    (
        "favorite-popup.jpg",
        include_bytes!("../assets/help/ko/favorite-popup.jpg"),
    ),
    (
        "favorites-left.jpg",
        include_bytes!("../assets/help/ko/favorites-left.jpg"),
    ),
    (
        "favorites-manager.jpg",
        include_bytes!("../assets/help/ko/favorites-manager.jpg"),
    ),
    (
        "favorites-right.jpg",
        include_bytes!("../assets/help/ko/favorites-right.jpg"),
    ),
    (
        "favorites-top.jpg",
        include_bytes!("../assets/help/ko/favorites-top.jpg"),
    ),
    (
        "gear-menu.jpg",
        include_bytes!("../assets/help/ko/gear-menu.jpg"),
    ),
    ("hero.jpg", include_bytes!("../assets/help/ko/hero.jpg")),
    (
        "onboarding.jpg",
        include_bytes!("../assets/help/ko/onboarding.jpg"),
    ),
    ("panes.jpg", include_bytes!("../assets/help/ko/panes.jpg")),
    ("photos.jpg", include_bytes!("../assets/help/ko/photos.jpg")),
    (
        "properties.jpg",
        include_bytes!("../assets/help/ko/properties.jpg"),
    ),
    (
        "quick-look.jpg",
        include_bytes!("../assets/help/ko/quick-look.jpg"),
    ),
    ("search.jpg", include_bytes!("../assets/help/ko/search.jpg")),
    (
        "settings-menu-order.jpg",
        include_bytes!("../assets/help/ko/settings-menu-order.jpg"),
    ),
    (
        "settings.jpg",
        include_bytes!("../assets/help/ko/settings.jpg"),
    ),
    (
        "split-buttons.jpg",
        include_bytes!("../assets/help/ko/split-buttons.jpg"),
    ),
    (
        "tab-colors.jpg",
        include_bytes!("../assets/help/ko/tab-colors.jpg"),
    ),
    (
        "tab-menu.jpg",
        include_bytes!("../assets/help/ko/tab-menu.jpg"),
    ),
    (
        "tab-search.jpg",
        include_bytes!("../assets/help/ko/tab-search.jpg"),
    ),
    (
        "tabs-horizontal.jpg",
        include_bytes!("../assets/help/ko/tabs-horizontal.jpg"),
    ),
    (
        "tag-menu.jpg",
        include_bytes!("../assets/help/ko/tag-menu.jpg"),
    ),
    (
        "tag-search.jpg",
        include_bytes!("../assets/help/ko/tag-search.jpg"),
    ),
    (
        "toolbar-editor.jpg",
        include_bytes!("../assets/help/ko/toolbar-editor.jpg"),
    ),
    ("tree.jpg", include_bytes!("../assets/help/ko/tree.jpg")),
];

/// The help language for a UI locale: Japanese and Korean have their own page, the rest
/// fall back to English.
fn lang_of(locale: &str) -> &'static str {
    match locale {
        "ja" => "ja",
        "ko" => "ko",
        _ => "en",
    }
}

fn page_for(lang: &str) -> (&'static str, &'static [(&'static str, &'static [u8])]) {
    match lang {
        "ja" => (include_str!("../assets/help/ja.html"), JA_IMAGES),
        "ko" => (include_str!("../assets/help/ko.html"), KO_IMAGES),
        _ => (include_str!("../assets/help/en.html"), EN_IMAGES),
    }
}

/// Writes the help page and its screenshots under `dir` and returns the page's path.
fn write_to(dir: &std::path::Path, lang: &str) -> std::io::Result<PathBuf> {
    let (html, images) = page_for(lang);
    std::fs::create_dir_all(dir)?;
    for (name, bytes) in images {
        std::fs::write(dir.join(name), bytes)?;
    }
    let page = dir.join("index.html");
    std::fs::write(&page, html)?;
    Ok(page)
}

/// Opens the help in the default browser, in the current UI language where there is a page
/// for it. The files go to a per-version temp folder, rewritten each time so an update's
/// page replaces the old one.
pub(crate) fn open(cx: &mut App) {
    let lang = lang_of(&rust_i18n::locale());
    let dir = std::env::temp_dir()
        .join("tetra-help")
        .join(env!("CARGO_PKG_VERSION"))
        .join(lang);
    match write_to(&dir, lang) {
        Ok(page) => {
            let url = format!("file:///{}", page.to_string_lossy().replace('\\', "/"));
            crate::workspace::update_page::open_url(&url, cx);
        }
        Err(e) => log::warn!("help: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_language_falls_back_to_english() {
        assert_eq!(lang_of("ja"), "ja");
        assert_eq!(lang_of("ko"), "ko");
        assert_eq!(lang_of("en"), "en");
        assert_eq!(lang_of("de"), "en");
        assert_eq!(lang_of("zh-TW"), "en");
    }

    #[test]
    fn every_page_has_a_contents_and_its_screenshots() {
        for lang in ["en", "ja", "ko"] {
            let (html, images) = page_for(lang);
            // Thirteen chapters, each reachable from the table of contents.
            assert_eq!(html.matches("<section id=").count(), 13, "{lang}");
            assert_eq!(html.matches("href=\"#").count(), 13, "{lang}");
            for (name, bytes) in images {
                assert!(!bytes.is_empty(), "{lang}/{name}");
                assert!(
                    html.contains(&format!("src=\"{name}\"")),
                    "{lang}/{name} is embedded but never shown"
                );
            }
        }
    }
}

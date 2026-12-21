//! The HTML help (F1, the gear menu's Help item): a guide with a table of contents and
//! screenshots, published on GitHub Pages from `docs/help/<lang>/` in this repository
//! (the same arrangement as Maguro's help). Every UI language has its own page, with
//! screenshots taken in that language; anything else falls back to English.

use gpui::App;

/// The help language for a UI locale, as the path segment under `docs/help/`.
fn lang_of(locale: &str) -> &'static str {
    match locale {
        "ja" => "ja",
        "ko" => "ko",
        "zh-TW" => "zh-tw",
        "zh-CN" => "zh-cn",
        "de" => "de",
        "es" => "es",
        "pt-BR" => "pt-br",
        "ru" => "ru",
        "fr" => "fr",
        "th" => "th",
        _ => "en",
    }
}

fn url_for(locale: &str) -> String {
    format!("https://samek86.github.io/Tetra/help/{}/", lang_of(locale))
}

/// Opens the help in the default browser, in the current UI language.
pub(crate) fn open(cx: &mut App) {
    let url = url_for(&rust_i18n::locale());
    crate::workspace::update_page::open_url(&url, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ui_language_has_its_own_help_page() {
        for (locale, lang) in [
            ("en", "en"),
            ("ja", "ja"),
            ("ko", "ko"),
            ("zh-TW", "zh-tw"),
            ("zh-CN", "zh-cn"),
            ("de", "de"),
            ("es", "es"),
            ("pt-BR", "pt-br"),
            ("ru", "ru"),
            ("fr", "fr"),
            ("th", "th"),
        ] {
            assert_eq!(lang_of(locale), lang, "{locale}");
            assert_eq!(
                url_for(locale),
                format!("https://samek86.github.io/Tetra/help/{lang}/")
            );
        }
        assert_eq!(lang_of("it"), "en");
    }

    #[test]
    fn every_published_page_has_a_contents_and_its_screenshots() {
        // The pages live in the repository, not in the binary; check the files on disk
        // so a page that lost a chapter or a screenshot fails here, not on the site.
        let help = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/help");
        for lang in [
            "en", "ja", "ko", "zh-tw", "zh-cn", "de", "es", "pt-br", "ru", "fr", "th",
        ] {
            let dir = help.join(lang);
            let html = std::fs::read_to_string(dir.join("index.html"))
                .unwrap_or_else(|e| panic!("{lang}/index.html: {e}"));
            // Thirteen chapters, each reachable from the table of contents.
            assert_eq!(html.matches("<section id=").count(), 13, "{lang}");
            assert_eq!(html.matches("href=\"#").count(), 13, "{lang}");
            for src in html.match_indices("src=\"").map(|(i, _)| {
                let rest = &html[i + 5..];
                &rest[..rest.find('"').unwrap()]
            }) {
                if std::path::Path::new(src)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("jpg"))
                {
                    let path = dir.join(src);
                    assert!(
                        path.metadata().is_ok_and(|m| m.len() > 0),
                        "{lang}/{src} is shown but missing"
                    );
                }
            }
        }
    }
}

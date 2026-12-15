//! Singular and plural forms for counted messages ("1 item", "2 items").
//!
//! A counted message has two locale keys, `<key>_one` and `<key>_other`. English needs both;
//! Chinese has no plural forms, so both keys carry the same text there. Use [`tn!`] instead of
//! `t!` for these keys so the form always follows the number shown.
//!
//! Russian grammar has a third form for 2–4 (`<key>_few`: "2 файла" against "5 файлов").
//! The Russian `_other` texts are written so they read correctly for every count but one
//! ("Файлов: 3", the colon form), so no message needs `_few` today; a translator who
//! rewords one into the direct form adds `<key>_few` (Russian only — the source check
//! exempts it from the every-language rule) and it is picked up here. `_one` stays
//! exactly-one in every language: its texts spell the 1 out ("Извлечен 1 файл"), so the
//! Russian 21/31 class cannot reuse them.

/// Which form `count` takes in `locale`: `one`, `few` (Russian 2–4, 22–24, …) or `other`.
fn plural_form(locale: &str, count: usize) -> &'static str {
    if count == 1 {
        return "one";
    }
    let (last, last_two) = (count % 10, count % 100);
    if locale.starts_with("ru") && (2..=4).contains(&last) && !(12..=14).contains(&last_two) {
        return "few";
    }
    "other"
}

/// Locale key for `count` in `locale`; a `few` with no `<key>_few` text falls back to
/// `<key>_other`, whose wording covers those counts (see the module docs).
fn plural_key_in(locale: &str, key: &str, count: usize, has_few: impl Fn(&str) -> bool) -> String {
    let form = plural_form(locale, count);
    if form == "few" && !has_few(&format!("{key}_few")) {
        return format!("{key}_other");
    }
    format!("{key}_{form}")
}

/// Locale key for `count`: `<key>_one` for exactly one, `<key>_few` for a Russian 2–4
/// count whose message has that form, `<key>_other` otherwise (including zero, as in
/// "0 items").
pub(crate) fn plural_key(key: &str, count: usize) -> String {
    let locale = rust_i18n::locale();
    plural_key_in(&locale, key, count, |few| {
        crate::_rust_i18n_backend()
            .translate(&locale, few)
            .is_some()
    })
}

/// `t!` for a counted message: picks the form for `count` (a `usize`) and passes it, with
/// digit grouping, as `%{count}`. Other `name = value` arguments are passed through.
///
/// `tn!("extract.done", n)` reads `extract.done_one` or `extract.done_other`.
macro_rules! tn {
    ($key:literal, $count:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let count: usize = $count;
        rust_i18n::t!(
            crate::plural::plural_key($key, count),
            count = arke_core::format::format_count(count)
            $(, $name = $value)*
        )
    }};
}

#[cfg(test)]
mod tests {

    use super::{plural_form, plural_key, plural_key_in};

    #[test]
    fn one_is_singular_and_everything_else_plural() {
        assert_eq!(plural_key("extract.done", 1), "extract.done_one");
        assert_eq!(plural_key("extract.done", 0), "extract.done_other");
        assert_eq!(plural_key("extract.done", 2), "extract.done_other");
        assert_eq!(plural_key("extract.done", 21), "extract.done_other");
    }

    #[test]
    fn russian_few_is_two_to_four_but_not_twelve_to_fourteen() {
        for (count, form) in [
            (1, "one"),
            (2, "few"),
            (3, "few"),
            (4, "few"),
            (5, "other"),
            (11, "other"),
            (12, "other"),
            (14, "other"),
            (21, "other"),
            (22, "few"),
            (24, "few"),
            (25, "other"),
            (102, "few"),
            (112, "other"),
            (0, "other"),
        ] {
            assert_eq!(plural_form("ru", count), form, "ru {count}");
            // No other shipped language has a few form.
            assert_ne!(plural_form("de", count), "few", "de {count}");
        }
    }

    #[test]
    fn few_is_used_only_when_the_message_has_it() {
        let with = |_: &str| true;
        let without = |_: &str| false;
        assert_eq!(
            plural_key_in("ru", "extract.done", 3, with),
            "extract.done_few"
        );
        assert_eq!(
            plural_key_in("ru", "extract.done", 3, without),
            "extract.done_other",
            "the colon form in _other covers 2-4 until a _few is written"
        );
        assert_eq!(
            plural_key_in("ru", "extract.done", 5, with),
            "extract.done_other"
        );
        assert_eq!(
            plural_key_in("en", "extract.done", 3, with),
            "extract.done_other"
        );
    }

    #[test]
    fn english_reads_naturally_and_chinese_is_unchanged() {
        rust_i18n::set_locale("en");
        let en = |n: usize| tn!("extract.done", n, locale = "en").into_owned();
        assert_eq!(en(1), "Extracted 1 file");
        assert_eq!(en(2), "Extracted 2 files");
        assert_eq!(en(0), "Extracted 0 files");
        assert_eq!(en(1234), "Extracted 1,234 files");
        let zh = |n: usize| tn!("extract.done", n, locale = "zh-TW").into_owned();
        assert_eq!(zh(1), "已解壓縮 1 個檔案");
        assert_eq!(zh(3), "已解壓縮 3 個檔案");
        // Extra arguments are passed through.
        let compressed = tn!("compress.done", 1, name = "a.zip", locale = "en");
        assert_eq!(compressed, "Compressed 1 file into “a.zip”");
    }
}

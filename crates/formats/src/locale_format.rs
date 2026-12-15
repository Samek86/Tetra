//! How numbers, dates and booleans are written in each UI language, for display only.
//!
//! One table for the whole app: arke-core's counts and file sizes and the spreadsheet
//! preview's cells read it, so a German UI groups with `.`, decimals with `,` and dates
//! day-first everywhere. Nothing here is ever parsed back; stored and copied values keep
//! their own form.

/// The display conventions of one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocaleFormat {
    /// Thousands separator (`1,234` / `1.234` / `1 234`).
    pub group: char,
    /// Decimal separator (`1.5` / `1,5`).
    pub decimal: char,
    /// A space before `%` (French `12,5 %`).
    pub percent_space: bool,
    date: DateOrder,
    yes: &'static str,
    no: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateOrder {
    /// `2024/03/15` (en, ja, ko, zh), as `time.date` writes it.
    YearFirst,
    /// `15.03.2024` (de, ru).
    DayFirstDots,
    /// `15/03/2024` (es, fr, pt-BR).
    DayFirstSlashes,
}

/// The conventions of `locale` (one of Arke's ten languages; anything else reads as English).
#[must_use]
pub fn for_locale(locale: &str) -> LocaleFormat {
    let lang = locale.split(['-', '_']).next().unwrap_or(locale);
    match lang {
        "de" => LocaleFormat {
            group: '.',
            decimal: ',',
            percent_space: false,
            date: DateOrder::DayFirstDots,
            yes: "WAHR",
            no: "FALSCH",
        },
        "es" => LocaleFormat {
            group: '.',
            decimal: ',',
            percent_space: false,
            date: DateOrder::DayFirstSlashes,
            yes: "VERDADERO",
            no: "FALSO",
        },
        "fr" => LocaleFormat {
            // Narrow no-break space, as CLDR groups French.
            group: '\u{202f}',
            decimal: ',',
            percent_space: true,
            date: DateOrder::DayFirstSlashes,
            yes: "VRAI",
            no: "FAUX",
        },
        "pt" => LocaleFormat {
            group: '.',
            decimal: ',',
            percent_space: false,
            date: DateOrder::DayFirstSlashes,
            yes: "VERDADEIRO",
            no: "FALSO",
        },
        "ru" => LocaleFormat {
            group: '\u{00a0}',
            decimal: ',',
            percent_space: false,
            date: DateOrder::DayFirstDots,
            yes: "ИСТИНА",
            no: "ЛОЖЬ",
        },
        // en, ja, ko, zh-CN, zh-TW group and decimal the same way, and their Excel
        // writes TRUE/FALSE as English does.
        _ => LocaleFormat {
            group: ',',
            decimal: '.',
            percent_space: false,
            date: DateOrder::YearFirst,
            yes: "TRUE",
            no: "FALSE",
        },
    }
}

impl LocaleFormat {
    /// `n` with thousands separators (`1234567` is `1,234,567`, German `1.234.567`).
    #[must_use]
    pub fn count(&self, n: usize) -> String {
        let s = n.to_string();
        let mut out = String::with_capacity(s.len() + s.len() / 3);
        for (i, ch) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(self.group);
            }
            out.push(ch);
        }
        out
    }

    /// `value` with `decimals` places and this language's decimal separator.
    #[must_use]
    pub fn fixed(&self, value: f64, decimals: usize) -> String {
        let text = format!("{value:.decimals$}");
        if self.decimal == '.' {
            text
        } else {
            text.replace('.', &self.decimal.to_string())
        }
    }

    /// A number as stored (`1234.5`, `1.23E+05`) with this language's decimal separator.
    /// The text is shown, never parsed, so only the point moves.
    #[must_use]
    pub fn stored_number(&self, raw: &str) -> String {
        if self.decimal == '.' {
            raw.to_owned()
        } else {
            raw.replace('.', &self.decimal.to_string())
        }
    }

    /// `value` as a percentage with `decimals` places (`12.5%`, French `12,5 %`).
    #[must_use]
    pub fn percent(&self, value: f64, decimals: usize) -> String {
        let space = if self.percent_space { " " } else { "" };
        format!("{}{space}%", self.fixed(value, decimals))
    }

    /// A date in this language's order, zero-padded (`2024/03/15`, `15.03.2024`).
    #[must_use]
    pub fn date(&self, year: i32, month: u32, day: u32) -> String {
        match self.date {
            DateOrder::YearFirst => format!("{year:04}/{month:02}/{day:02}"),
            DateOrder::DayFirstDots => format!("{day:02}.{month:02}.{year:04}"),
            DateOrder::DayFirstSlashes => format!("{day:02}/{month:02}/{year:04}"),
        }
    }

    /// A boolean cell as this language's Excel writes it.
    #[must_use]
    pub const fn boolean(&self, value: bool) -> &'static str {
        if value { self.yes } else { self.no }
    }
}

#[cfg(test)]
mod tests {
    use super::for_locale;

    #[test]
    fn separators_follow_the_language() {
        for (locale, count, fixed) in [
            ("en", "1,234,567", "1.5"),
            ("ja", "1,234,567", "1.5"),
            ("ko", "1,234,567", "1.5"),
            ("zh-CN", "1,234,567", "1.5"),
            ("zh-TW", "1,234,567", "1.5"),
            ("de", "1.234.567", "1,5"),
            ("es", "1.234.567", "1,5"),
            ("fr", "1\u{202f}234\u{202f}567", "1,5"),
            ("pt-BR", "1.234.567", "1,5"),
            ("ru", "1\u{00a0}234\u{00a0}567", "1,5"),
        ] {
            let f = for_locale(locale);
            assert_eq!(f.count(1_234_567), count, "{locale}");
            assert_eq!(f.count(5), "5", "{locale}");
            assert_eq!(f.fixed(1.5, 1), fixed, "{locale}");
        }
    }

    #[test]
    fn dates_booleans_and_percents_follow_the_language() {
        assert_eq!(for_locale("en").date(2024, 3, 15), "2024/03/15");
        assert_eq!(for_locale("ja").date(2024, 3, 15), "2024/03/15");
        assert_eq!(for_locale("de").date(2024, 3, 15), "15.03.2024");
        assert_eq!(for_locale("ru").date(2024, 3, 15), "15.03.2024");
        assert_eq!(for_locale("fr").date(2024, 3, 15), "15/03/2024");
        assert_eq!(for_locale("pt-BR").date(2024, 3, 15), "15/03/2024");

        assert_eq!(for_locale("en").boolean(true), "TRUE");
        assert_eq!(for_locale("ja").boolean(false), "FALSE");
        assert_eq!(for_locale("de").boolean(true), "WAHR");
        assert_eq!(for_locale("de").boolean(false), "FALSCH");
        assert_eq!(for_locale("fr").boolean(true), "VRAI");
        assert_eq!(for_locale("es").boolean(false), "FALSO");
        assert_eq!(for_locale("pt-BR").boolean(true), "VERDADEIRO");
        assert_eq!(for_locale("ru").boolean(true), "ИСТИНА");
        assert_eq!(for_locale("ru").boolean(false), "ЛОЖЬ");

        assert_eq!(for_locale("en").percent(12.5, 1), "12.5%");
        assert_eq!(for_locale("de").percent(12.5, 1), "12,5%");
        assert_eq!(for_locale("fr").percent(12.5, 1), "12,5 %");
        assert_eq!(for_locale("de").stored_number("1234.5"), "1234,5");
        assert_eq!(for_locale("en").stored_number("1234.5"), "1234.5");
    }
}

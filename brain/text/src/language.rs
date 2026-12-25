//! The languages that Dardo hears. What it shows and what it knows by itself is written
//! in some of them, or in all.

/// In the order that a list of them has, and the words in all of them, row by row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Language {
    English,
    Spanish,
    French,
    German,
    Italian,
    Portuguese,
    Dutch,
    Polish,
    Greek,
    Arabic,
    Japanese,
    Korean,
    Chinese,
    Vietnamese,
}

impl Language {
    pub const ALL: [Language; 14] = [
        Language::English,
        Language::Spanish,
        Language::French,
        Language::German,
        Language::Italian,
        Language::Portuguese,
        Language::Dutch,
        Language::Polish,
        Language::Greek,
        Language::Arabic,
        Language::Japanese,
        Language::Korean,
        Language::Chinese,
        Language::Vietnamese,
    ];

    /// As a computer names it.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
            Language::French => "fr",
            Language::German => "de",
            Language::Italian => "it",
            Language::Portuguese => "pt",
            Language::Dutch => "nl",
            Language::Polish => "pl",
            Language::Greek => "el",
            Language::Arabic => "ar",
            Language::Japanese => "ja",
            Language::Korean => "ko",
            Language::Chinese => "zh",
            Language::Vietnamese => "vi",
        }
    }

    /// As whoever speaks it writes it.
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::German => "Deutsch",
            Language::Italian => "Italiano",
            Language::Portuguese => "Português",
            Language::Dutch => "Nederlands",
            Language::Polish => "Polski",
            Language::Greek => "Ελληνικά",
            Language::Arabic => "العربية",
            Language::Japanese => "日本語",
            Language::Korean => "한국어",
            Language::Chinese => "中文",
            Language::Vietnamese => "Tiếng Việt",
        }
    }

    /// Of "es", "es-ES" or "es_ES.UTF-8". Dardo hears no Catalan, Basque or Galician, and
    /// whoever speaks one of these speaks Spanish as well.
    pub fn of(code: &str) -> Option<Language> {
        let code = match code.split(['-', '_', '.']).next()? {
            "ca" | "eu" | "gl" => "es",
            code => code,
        };
        let mut all = Language::ALL.into_iter();
        all.find(|language| language.code().eq_ignore_ascii_case(code))
    }

    /// The one that somebody likes best whose computer is in `languages`, of those
    /// that are `there`.
    pub fn first_of(languages: &[String], there: &[Language]) -> Option<Language> {
        let mut theirs = languages.iter().filter_map(|code| Language::of(code));
        theirs.find(|language| there.contains(language))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_found_by_its_code_and_by_no_other() {
        for (number, language) in Language::ALL.into_iter().enumerate() {
            assert_eq!(language as usize, number, "{language:?}");
            assert_eq!(Language::of(language.code()), Some(language));
            assert!(!language.name().is_empty());
        }
        for (code, language) in [
            ("es-ES", Some(Language::Spanish)),
            ("en_US.UTF-8", Some(Language::English)),
            ("zh-Hant-TW", Some(Language::Chinese)),
            ("ca-ES", Some(Language::Spanish)),
            ("sv-SE", None),
            ("", None),
        ] {
            assert_eq!(Language::of(code), language, "{code}");
        }
    }

    #[test]
    fn it_is_the_one_they_like_best_of_those_that_are_there() {
        let there = [Language::English, Language::Spanish];
        let first = |codes: &[&str]| {
            let codes: Vec<String> = codes.iter().map(|code| code.to_string()).collect();
            Language::first_of(&codes, &there)
        };
        assert_eq!(first(&["en-US", "es-US"]), Some(Language::English));
        assert_eq!(first(&["ca-ES", "es-ES", "en-GB"]), Some(Language::Spanish));
        assert_eq!(first(&["fr-FR"]), None);
        assert_eq!(first(&[]), None);
    }
}

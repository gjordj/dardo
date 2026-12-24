//! All that Dardo shows and says by itself, a folder for each language. What one of
//! them lacks does not compile. Another language is a folder more and a line in
//! [`WRITTEN`].

mod en;
mod es;
mod language;
pub mod list;
pub mod window;

pub use language::Language;

pub struct Texts {
    pub list: list::Texts,
    pub window: window::Texts,
}

/// The languages that there are texts in.
pub const WRITTEN: [(Language, &Texts); 2] = [(Language::English, &en::TEXTS), (Language::Spanish, &es::TEXTS)];

/// In English where nobody has written them yet.
pub fn texts(language: Option<Language>) -> &'static Texts {
    let written = WRITTEN.into_iter().find(|(other, _)| Some(*other) == language);
    written.map_or(&en::TEXTS, |(_, texts)| texts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_reads_another_language_is_told_it_in_english() {
        let title = |language| texts(language).window.my_words;
        assert_eq!(title(Some(Language::Spanish)), "Mis palabras");
        for language in [None, Some(Language::English), Some(Language::Greek)] {
            assert_eq!(title(language), "My words");
        }
    }
}

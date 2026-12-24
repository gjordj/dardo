//! All that Dardo shows and says by itself, a folder for each language. What one of
//! them lacks does not compile. Another language is a folder more and a line in
//! [`WRITTEN`].

mod en;
mod es;
mod language;
pub mod learn;
pub mod news;
pub mod window;

pub use language::Language;

pub struct Texts {
    pub learn: learn::Texts,
    pub news: news::Texts,
    pub window: window::Texts,
}

/// The languages that there are texts in.
pub const WRITTEN: [(Language, &Texts); 2] = [(Language::English, &en::TEXTS), (Language::Spanish, &es::TEXTS)];

/// A list has no names for what is in it, so what a language lacks there is counted.
const _: () = {
    let mut at = 0;
    while at < WRITTEN.len() {
        let texts = WRITTEN[at].1;
        assert!(
            learn::are_alike(en::TEXTS.learn.groups, texts.learn.groups),
            "a language lacks something in its learn.rs, or has it at another place"
        );
        assert!(
            news::are_alike(en::TEXTS.news.versions, texts.news.versions),
            "a language lacks a version in its news.rs, or a line of one"
        );
        at += 1;
    }
};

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

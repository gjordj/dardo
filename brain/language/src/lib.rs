//! All that Dardo shows and says by itself, a folder for each language. What one of
//! them lacks does not compile. Another language is a folder more and a line in
//! [`WRITTEN`].

pub mod claude;
pub mod clock;
mod en;
mod es;
#[cfg(test)]
mod every;
pub mod first_steps;
pub mod keys;
pub mod learn;
pub mod light;
pub mod limits;
pub mod list;
pub mod menu;
pub mod menu_box;
pub mod news;
pub mod notices;
pub mod orders;
pub mod sharing;
mod shown;
mod told;
pub mod unseen;
pub mod welcome;
pub mod whats_new;
pub mod window;

pub use dardo_text::Language;
pub use shown::shown_in;
pub use told::{Around, Failed, Told};

pub struct Texts {
    pub claude: claude::Texts,
    pub clock: clock::Texts,
    pub first_steps: first_steps::Texts,
    pub keys: keys::Texts,
    pub learn: learn::Texts,
    pub light: light::Texts,
    pub limits: limits::Texts,
    pub list: list::Texts,
    pub menu: menu::Texts,
    pub menu_box: menu_box::Texts,
    pub news: news::Texts,
    pub notices: notices::Texts,
    pub orders: orders::Texts,
    pub sharing: sharing::Texts,
    pub unseen: unseen::Texts,
    pub welcome: welcome::Texts,
    pub whats_new: whats_new::Texts,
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

/// For who makes Dardo and for a terminal, whatever its user reads: the diary, what
/// is told on GitHub, `dardo doctor`.
pub const ENGLISH: &Texts = &en::TEXTS;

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

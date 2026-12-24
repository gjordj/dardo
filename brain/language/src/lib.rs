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
mod language;
pub mod light;
pub mod menu;
pub mod menu_box;
pub mod notices;
pub mod orders;
pub mod sharing;
mod shown;
mod told;
pub mod unseen;
pub mod welcome;
pub mod whats_new;
pub mod window;

pub use language::Language;
pub use shown::shown_in;
pub use told::{Around, Failed, Told};

pub struct Texts {
    pub claude: claude::Texts,
    pub clock: clock::Texts,
    pub first_steps: first_steps::Texts,
    pub keys: keys::Texts,
    pub light: light::Texts,
    pub menu: menu::Texts,
    pub menu_box: menu_box::Texts,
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

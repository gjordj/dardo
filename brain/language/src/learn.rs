//! What one can say to Dardo, for whoever wants to know all that it can do.
//!
//! One thing more is a name more in its group in `texts/en.toml`. Only what breaks nothing and
//! needs nothing first is `tried` there.

use crate::writing::Writing;
pub use crate::written::learn::Texts;
use crate::{ENGLISH, Written};

#[derive(Debug, Clone, Copy)]
pub struct Group {
    pub title: &'static str,
    pub things: &'static [Thing],
}

/// One thing that it can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Thing {
    /// What one says for it, or presses. Empty: nobody has to ask.
    pub says: &'static str,
    /// What comes of it. Empty: that is clear from what one says.
    pub does: &'static str,
    pub how: How,
    /// What one says is in English there, because nobody has written it in this language yet.
    pub is_borrowed: bool,
}

impl Thing {
    /// What one says, in the marks of the language that it is in: the wide ones of Japanese
    /// around English words leave a row no room for the rest.
    pub fn quoted(&self, writing: &Writing) -> String {
        let writing = if self.is_borrowed { &ENGLISH.writing } else { writing };
        writing.quoted(self.says)
    }
}

/// How one comes to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// These words alone do it, whatever is in front, and break nothing.
    Tried,
    /// They need this first.
    Needs(&'static str),
    /// The keys that mute it. Who has chosen others knows it by those.
    Mutes,
    /// These keys.
    Pressed,
    /// It is so by itself.
    Always,
}

impl Texts {
    /// The groups with those things that have all of these words, in what one says
    /// or in what comes of it, and in any language: who has the windows in one may
    /// speak another. `plain`: how a text reads for whom large letters and accents
    /// make no difference.
    pub fn found(&self, search: &str, plain: fn(&str) -> String) -> Vec<(&'static str, Vec<&'static Thing>)> {
        let search = plain(search);
        let has_them = |thing: &Thing| {
            let text = plain(&format!("{} {}", thing.says, thing.does));
            search.split_whitespace().all(|word| text.contains(word))
        };
        let is_meant = |group: usize, thing: usize| {
            Written::all().any(|language| has_them(&language.texts().learn.groups[group].things[thing]))
        };
        let groups = self.groups.iter().enumerate().map(|(place, group)| {
            let things = group.things.iter().enumerate();
            let things = things.filter(|(thing, _)| is_meant(place, *thing));
            (group.title, things.map(|(_, thing)| thing).collect::<Vec<_>>())
        });
        groups.filter(|(_, things)| !things.is_empty()).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// All that one can say in a language, and all that is new in some version.
    fn all(language: Written) -> impl Iterator<Item = (bool, &'static Thing)> {
        let texts = language.texts();
        let learn = texts.learn.groups.iter().flat_map(|group| group.things);
        let news = texts.news.versions.iter().flat_map(|version| version.new);
        learn.map(|thing| (false, thing)).chain(news.map(|thing| (true, thing)))
    }

    fn says(search: &str) -> Vec<&'static str> {
        let found = ENGLISH.learn.found(search, str::to_lowercase);
        let things = found.into_iter().flat_map(|(_, things)| things);
        things.map(|thing| thing.says).collect()
    }

    #[test]
    fn nothing_that_one_can_say_is_empty_or_there_twice() {
        for (_, thing) in Written::all().flat_map(all) {
            let is_said = thing.how != How::Always;
            assert_eq!(!thing.says.is_empty(), is_said, "{thing:?}");
            assert!(is_said || !thing.does.is_empty(), "{thing:?}");
            assert_ne!(thing.how, How::Needs(""), "{thing:?}");
        }
        for language in Written::all() {
            let mut there = HashSet::new();
            let things = language.texts().learn.groups.iter().flat_map(|group| group.things);
            for thing in things {
                assert!(there.insert((thing.says, thing.does)), "{language:?}: {thing:?}");
            }
        }
    }

    #[test]
    fn words_that_are_still_in_english_stand_in_english_marks() {
        let japanese = &Written::of("ja").unwrap().texts().writing;
        let quoted = |is_borrowed| {
            let thing = Thing {
                says: "Open Notes",
                does: "",
                how: How::Tried,
                is_borrowed,
            };
            thing.quoted(japanese)
        };
        assert_eq!([true, false].map(quoted), ["“Open Notes”", "「Open Notes」"]);
        for thing in Written::ENGLISH
            .texts()
            .learn
            .groups
            .iter()
            .flat_map(|group| group.things)
        {
            assert!(!thing.is_borrowed, "{thing:?}");
        }
    }

    /// Who writes a new line writes these two, and there it stays on one line. Only a Mac
    /// can measure that, and a test of the windows does. This one says it by the letters
    /// that a row has room for, wherever somebody writes.
    #[test]
    fn what_one_can_say_fits_into_its_row() {
        let two = ["en", "es"].map(|code| Written::of(code).unwrap());
        for (has_a_sign, thing) in two.into_iter().flat_map(all) {
            let most = if has_a_sign { 62 } else { 66 };
            let long = |text: &str| text.chars().count();
            // With its marks, and what is free after them.
            let says = long(thing.says) + if thing.says.is_empty() { 0 } else { 4 };
            assert!(says + long(thing.does) <= most, "{thing:?}");
            if let How::Needs(first) = thing.how {
                assert!(says + long(first) <= most, "{thing:?}");
            }
        }
    }

    #[test]
    fn a_search_finds_what_one_says_and_what_comes_of_it() {
        assert_eq!(says("milk"), ["Put milk on my list", "I have the milk"]);
        assert_eq!(says("  LIST milk "), says("milk"), "each word, wherever it is");
        assert_eq!(says("spells"), ["Learn Siobhan"], "in what comes of it");
        assert!(says("milk trombone").is_empty(), "all of them");
        let groups = ENGLISH.learn.groups.iter();
        let all: usize = groups.map(|group| group.things.len()).sum();
        assert_eq!(says(" ").len(), all, "they look for nothing yet");
    }

    #[test]
    fn a_search_finds_what_another_language_says() {
        assert_eq!(says("leche"), says("milk"));
        let spanish = Written::of("es").unwrap().texts();
        let found = |search| spanish.learn.found(search, str::to_lowercase);
        let titles = |search| found(search).into_iter().map(|(title, _)| title).collect::<Vec<_>>();
        assert_eq!(
            titles("milk"),
            ["Tu lista y tus palabras"],
            "in the words of the window"
        );
        assert_eq!(titles("milk"), titles("leche"));
    }
}

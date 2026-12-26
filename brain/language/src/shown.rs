//! In which language Dardo shows what it shows by itself. What it answers is in the one that
//! they speak: that is another thing, and they may differ.

use std::fmt;

use crate::Texts;
use crate::written::WRITTEN;

/// A language that there are texts in: one of the files in `texts`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Written(usize);

impl Written {
    /// What nobody has written in another language is in this one there, too.
    pub const ENGLISH: Written = Written(0);

    /// English, and the others by their codes.
    pub fn all() -> impl Iterator<Item = Written> {
        (0..WRITTEN.len()).map(Written)
    }

    /// Of "es", "es-ES" or "es_ES.UTF-8". Who reads one that has no file is given the one
    /// that says so, if there is one: of Catalan it can be Spanish.
    pub fn of(code: &str) -> Option<Written> {
        let code = code.split('.').next()?.replace('_', "-");
        let mut code = &*code;
        loop {
            let is_it = |other: &str| other.eq_ignore_ascii_case(code);
            let mut all = Written::all();
            let found = all.find(|language| is_it(language.code())).or_else(|| {
                let also = |language: &Written| language.texts().writing.also;
                Written::all().find(|language| also(language).iter().any(|code| is_it(code)))
            });
            if found.is_some() {
                return found;
            }
            code = code.rsplit_once('-')?.0;
        }
    }

    /// As a computer names it.
    pub fn code(self) -> &'static str {
        self.texts().writing.code
    }

    /// As whoever speaks it writes it.
    pub fn name(self) -> &'static str {
        self.texts().writing.name
    }

    pub fn texts(self) -> &'static Texts {
        WRITTEN[self.0]
    }
}

impl fmt::Debug for Written {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(self.code())
    }
}

/// `chosen`: the code of the one that they picked, if they did. `languages`: those of
/// their computer, the one that they like best first. What nobody has written yet
/// counts as if it was not there.
pub fn shown_in(chosen: Option<&str>, languages: &[String]) -> Written {
    let theirs = languages.iter().map(String::as_str);
    let mut all = chosen.into_iter().chain(theirs);
    all.find_map(Written::of).unwrap_or(Written::ENGLISH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_found_by_its_code_and_has_a_name() {
        for language in Written::all() {
            assert_eq!(Written::of(language.code()), Some(language));
            assert!(!language.name().is_empty(), "{language:?}");
        }
        assert_eq!(Written::all().next(), Some(Written::ENGLISH));
        assert_eq!(Written::ENGLISH.code(), "en");
        for (code, found) in [
            ("es-ES", Some("es")),
            ("en_US.UTF-8", Some("en")),
            ("ES", Some("es")),
            // Nobody has written it, and its people read Spanish.
            ("eu-ES", Some("es")),
            ("hi-IN", Some("hi")),
            // They chose Latin letters, and "hi" has others.
            ("hi-Latn-IN", Some("en-GB")),
            ("klingon", None),
            ("", None),
        ] {
            assert_eq!(Written::of(code).map(Written::code), found, "{code}");
        }
    }

    #[test]
    fn it_is_the_one_they_chose_or_else_the_first_of_their_computer_or_else_english() {
        for (chosen, languages, shown) in [
            // Their Mac is in English, whatever they speak to it.
            (None, &["en-US", "es-ES"][..], "en"),
            (Some("es"), &["en-US", "es-ES"], "es"),
            (Some("en"), &["es-ES"], "en"),
            (Some("es"), &[], "es"),
            (None, &["es-ES"], "es"),
            // The first of theirs that somebody has written.
            (None, &["tlh-US", "en-US", "es-ES"], "en"),
            // Nobody has written any of theirs.
            (None, &["tlh"], "en"),
            (None, &[], "en"),
            // They chose one that a later Dardo has.
            (Some("tlh"), &["es-ES"], "es"),
            (Some(""), &["es-ES"], "es"),
        ] {
            let theirs: Vec<String> = languages.iter().map(|code| code.to_string()).collect();
            assert_eq!(shown_in(chosen, &theirs).code(), shown, "{chosen:?} {languages:?}");
        }
    }
}

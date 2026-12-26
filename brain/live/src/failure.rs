//! What did not work of what the user asked for, and what was tried. They
//! read it on a card that stays until they close it.

use std::fmt;

use dardo_language::Texts;
use dardo_text::text::on_one_line;

/// More is no list that one takes in with a look.
const MOST: usize = 5;
/// Of the sentence, and of each thing that was tried, in characters.
const SENTENCE: usize = 300;
const LONGEST: usize = 120;
/// Of a sentence, in one script or another.
const ENDS: [char; 9] = ['.', '!', '?', '…', '。', '！', '？', '؟', '।'];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// In one sentence.
    pub what: String,
    /// Each with what came of it. There is none when nobody knows.
    pub tried: Vec<String>,
}

impl Failure {
    /// As the model wrote it: the sentence, and then what it tried. `None`:
    /// there is no sentence.
    pub fn read(texts: &[String]) -> Option<Failure> {
        let (what, tried) = texts.split_first()?;
        let what = on_one_line(what, SENTENCE);
        let tried = tried.iter().map(|text| on_one_line(text, LONGEST));
        (!what.is_empty()).then(|| Failure {
            what,
            tried: tried.filter(|text| !text.is_empty()).take(MOST).collect(),
        })
    }

    /// With another sentence behind the first.
    pub fn with(mut self, more: &str, texts: &Texts) -> Failure {
        if !self.what.ends_with(ENDS) {
            self.what.push('.');
        }
        self.what = texts.writing.sentences(&self.what, more);
        self
    }

    /// It ended without the model, for this reason.
    pub fn because(why: &str) -> Failure {
        Failure {
            what: on_one_line(why, SENTENCE),
            tried: vec![],
        }
    }
}

/// All of it on one line, for a model.
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.what)?;
        match &self.tried[..] {
            [] => Ok(()),
            tried => write!(f, " Tried: {}", tried.join("; ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;

    use super::*;

    fn read(texts: &[&str]) -> Option<Failure> {
        Failure::read(&texts.iter().map(|&text| text.into()).collect::<Vec<_>>())
    }

    #[test]
    fn is_a_sentence_and_what_was_tried() {
        let failure = read(&["I could not\ncopy it.", "Open it: it is gone", " ", "Load it  again"]).unwrap();
        assert_eq!(failure.what, "I could not copy it.");
        assert_eq!(failure.tried, ["Open it: it is gone", "Load it again"]);
        let told = "I could not copy it. Tried: Open it: it is gone; Load it again";
        assert_eq!(failure.to_string(), told);
        assert_eq!(read(&["No."]).unwrap().to_string(), "No.");
        assert_eq!((read(&[]), read(&[" ", "Load it again"])), (None, None));
    }

    #[test]
    fn another_sentence_comes_behind_the_first() {
        for (first, both) in [
            ("No network", "No network. 1 of 2 is done."),
            ("I could not.", "I could not. 1 of 2 is done."),
            ("できませんでした。", "できませんでした。 1 of 2 is done."),
        ] {
            let failure = read(&[first, "Load it"]).unwrap().with("1 of 2 is done.", ENGLISH);
            assert_eq!((&*failure.what, failure.tried.len()), (both, 1));
        }
    }

    #[test]
    fn it_stays_short() {
        let long = "é".repeat(500);
        let failure = read(&[&*long; 9]).unwrap();
        let letters = |text: &String| text.chars().count();
        assert_eq!(letters(&failure.what), SENTENCE);
        assert_eq!(failure.tried.iter().map(letters).collect::<Vec<_>>(), [LONGEST; MOST]);
        assert_eq!(letters(&Failure::because(&long).what), SENTENCE);
    }
}

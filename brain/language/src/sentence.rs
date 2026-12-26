//! A text with gaps, as its language has it, and how they are filled in.

use std::borrow::Cow;

/// One after another these are the text.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Part {
    Words(&'static str),
    /// The one of this number, of all that is given.
    Gap(usize),
    /// The same in a language that is read from the right.
    Apart(usize),
    /// What is drawn there, such as keys.
    Drawn,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Sentence {
    /// Where nothing is there to be filled in, or none to be counted. `None`: it is the same
    /// text then.
    pub none: Option<&'static [Part]>,
    /// One for each form that a word has after a number, or one alone.
    pub forms: &'static [&'static [Part]],
    /// Which of them a number has.
    pub form: fn(u64) -> usize,
}

impl Sentence {
    pub fn whole(&self) -> &'static [Part] {
        self.forms[self.forms.len() - 1]
    }

    pub fn whole_if(&self, is_there: bool) -> &'static [Part] {
        self.none.filter(|_| !is_there).unwrap_or(self.whole())
    }

    pub fn after(&self, number: u64) -> &'static [Part] {
        let none = self.none.filter(|_| number == 0);
        let form = self.forms.get((self.form)(number)).copied();
        none.or(form).unwrap_or(self.whole())
    }
}

pub(crate) fn filled(parts: &[Part], gaps: &[&str]) -> String {
    let parts = parts.iter().map(|part| match part {
        Part::Words(words) => (*words).into(),
        Part::Gap(number) => gaps[*number].into(),
        Part::Apart(number) => apart(gaps[*number]),
        Part::Drawn => "".into(),
    });
    parts.collect::<Vec<Cow<str>>>().concat()
}

/// A number is read alike from either side, and the "%" after it has to know that it is one.
pub(crate) fn apart(text: &str) -> Cow<'_, str> {
    let is_number = text.starts_with(char::is_numeric) && !text.contains(char::is_alphabetic);
    match text.is_empty() || is_number {
        true => text.into(),
        false => isolated(text).into(),
    }
}

/// Between two marks that nobody sees: "Notes 2.0" keeps its own direction there, and the signs
/// beside it keep that of the text. What has such marks inside is from us, and goes from the
/// right whatever it begins with.
pub(crate) fn isolated(text: &str) -> String {
    const FROM_ITS_FIRST_LETTER: char = '\u{2068}';
    const FROM_THE_RIGHT: char = '\u{2067}';
    let begins = match text.contains(FROM_ITS_FIRST_LETTER) {
        true => FROM_THE_RIGHT,
        false => FROM_ITS_FIRST_LETTER,
    };
    format!("{begins}{text}\u{2069}")
}

/// What is before what is drawn, and what is after it. Between two of them there is one more.
pub(crate) fn around<const N: usize>(parts: &[Part], gaps: &[&str]) -> [String; N] {
    let mut around = parts.split(|part| matches!(part, Part::Drawn));
    [(); N].map(|()| filled(around.next().unwrap_or_default(), gaps))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: Sentence = Sentence {
        none: Some(&[Part::Words("no steps")]),
        forms: &[
            &[Part::Gap(0), Part::Words(" step of "), Part::Gap(1)],
            &[Part::Gap(0), Part::Words(" steps of "), Part::Gap(1)],
        ],
        form: |number| usize::from(number != 1),
    };

    #[test]
    fn a_number_says_which_form_it_is() {
        let steps = |number: u64| filled(STEPS.after(number), &[&number.to_string(), "Ana"]);
        assert_eq!([0, 1, 2].map(steps), ["no steps", "1 step of Ana", "2 steps of Ana"]);
    }

    #[test]
    fn what_is_not_there_has_a_text_of_its_own() {
        assert_eq!(filled(STEPS.whole_if(false), &[]), "no steps");
        assert_eq!(filled(STEPS.whole_if(true), &["Some", "Ana"]), "Some steps of Ana");
        let always = Sentence { none: None, ..STEPS };
        assert_eq!(filled(always.whole_if(false), &["Some", "Ana"]), "Some steps of Ana");
    }

    #[test]
    fn a_name_from_elsewhere_does_not_turn_the_words_around_it() {
        let opens = [Part::Words("פתח את "), Part::Apart(0), Part::Words(".")];
        for name in ["Notes 2.0", "3 trains", "⌘1"] {
            assert_eq!(filled(&opens, &[name]), format!("פתח את \u{2068}{name}\u{2069}."));
        }
        let named = filled(&opens, &["Notes 2.0"]);
        let opened = [Part::Apart(0), Part::Words(" אחר כך")];
        assert_eq!(filled(&opened, &[&named]), format!("\u{2067}{named}\u{2069} אחר כך"));
        let share = [Part::Apart(0), Part::Words("%")];
        for number in ["40", "3.5", "09:05", ""] {
            assert_eq!(filled(&share, &[number]), format!("{number}%"));
        }
    }

    #[test]
    fn what_is_drawn_is_between_the_words_around_it() {
        let pressed = [Part::Words("Pressed "), Part::Drawn, Part::Words(" in "), Part::Gap(0)];
        assert_eq!(around::<2>(&pressed, &["Notes"]), ["Pressed ", " in Notes"]);
        assert_eq!(around::<2>(&pressed[..2], &[]), ["Pressed ", ""]);
        let either = [Part::Gap(0), Part::Drawn, Part::Words(" or "), Part::Drawn];
        assert_eq!(around::<3>(&either, &["Press "]), ["Press ", " or ", ""]);
    }
}

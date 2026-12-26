//! What can be wrong with a text. One that is shown is right, or else English is in its place.

use crate::file::{Mistake, Said};
use crate::form::Form;
use crate::gaps::{self, COUNT, Part, is_drawn};
use crate::language::{HEAD, Language, Languages, Text, is_a_text};
use crate::line::{Value, shown};

/// Nobody types these, so they are in none of our texts.
const SIGNS: [char; 2] = ['—', '·'];

/// What the head of a language can say, and what is filled in there.
const IN_THE_HEAD: [(&str, &[&str]); 24] = [
    ("name", &[]),
    ("also", &[]),
    ("belongs_to", &[]),
    ("is_from_right", &[]),
    ("nouns_are_capital", &[]),
    ("quotes", &["text"]),
    ("comma", &[]),
    ("between", &[]),
    ("and", &["before", "last"]),
    ("and_of_three", &["before", "last"]),
    ("other_and", &["before", "last"]),
    ("other_and_before", &[]),
    ("other_and_not_before", &[]),
    ("sentences", &["one", "another"]),
    ("decimal", &[]),
    ("date", &["day", "month"]),
    ("date_with_year", &["day", "month", "year"]),
    ("months", &[]),
    ("short_date", &["day", "month"]),
    ("short_months", &[]),
    ("time", &["hh", "hour", "minute"]),
    ("time_of_twelve", &["half", "hh", "hour", "minute"]),
    ("halves", &[]),
    ("forms", &[]),
];
/// What a variant reads from its language, and any other has to say itself.
const NEEDED: [&str; 14] = [
    "name",
    "quotes",
    "comma",
    "and",
    "sentences",
    "decimal",
    "date",
    "date_with_year",
    "months",
    "short_date",
    "short_months",
    "time",
    "time_of_twelve",
    "halves",
];

/// What is filled into a part of the head, in the order in which the program gives it.
pub(crate) fn gaps_of_the_head(name: &str) -> &'static [&'static str] {
    let same = IN_THE_HEAD.iter().find(|(other, _)| *other == name);
    same.map_or(&[], |(_, gaps)| *gaps)
}

/// Why this form of the text cannot be shown. `numbers`: those that the form is for. `room`:
/// for how many letters.
pub(crate) fn wrong(said: &str, text: &Text, form: Form, numbers: &[u64], room: Option<usize>) -> Option<String> {
    let parts = match gaps::parts(said) {
        Ok(parts) => parts,
        Err(what) => return Some(what),
    };
    if said.trim().is_empty() {
        return Some("it is empty".into());
    }
    if said != said.trim() || said.contains("  ") {
        return Some("it has a space too many".into());
    }
    if let Some(sign) = has_a_sign(said) {
        return Some(format!("there is a {sign} in it"));
    }
    let (there, english) = (gaps::names(said), gaps::names(text.english(form)));
    // English can say "a minute" where another one says the number.
    let is_known = |gap: &str| english.contains(&gap) || gap == COUNT && text.counts();
    if let Some(gap) = there.iter().find(|gap| !is_known(gap)) {
        return Some(format!("{{{gap}}} is not in the English one"));
    }
    // "A minute" says enough where it is for one minute alone.
    let is_clear = |gap: &str| gap == COUNT && numbers.len() == 1;
    if let Some(gap) = english.iter().find(|gap| !there.contains(gap) && !is_clear(gap)) {
        return Some(format!("{{{gap}}} is missing"));
    }
    // The program draws one after another, and knows no names.
    if drawn(&parts) != drawn(&gaps::parts(text.english(form)).unwrap_or_default()) {
        return Some("what is drawn is there twice, or in another order than in English".into());
    }
    let letters = width(&parts);
    room.filter(|room| letters > *room)
        .map(|room| format!("it is {letters} letters long, and there is room for {room}"))
}

fn drawn<'a>(parts: &[Part<'a>]) -> Vec<&'a str> {
    let gaps = parts.iter().filter_map(|part| match part {
        Part::Gap(gap) if is_drawn(gap) => Some(*gap),
        Part::Gap(_) | Part::Words(_) => None,
    });
    gaps.collect()
}

/// Catalan has one between two of its letters: "cancel·la".
fn has_a_sign(said: &str) -> Option<char> {
    let catalan = ["l·l", "L·L"]
        .iter()
        .fold(said.to_owned(), |said, letters| said.replace(letters, "ll"));
    catalan.chars().find(|letter| SIGNS.contains(letter))
}

/// Of the seconds that somebody spoke, or of a code of HTTP: where there is so little room, no more
/// than that is filled in.
const NUMBER: usize = 3;

/// In letters of ours.
fn width(parts: &[Part]) -> usize {
    let of_words = |words: &str| words.chars().map(|letter| if is_wide(letter) { 2 } else { 1 }).sum();
    let widths = parts.iter().map(|part| match part {
        Part::Words(words) => of_words(words),
        Part::Gap(_) => NUMBER,
    });
    widths.sum()
}

/// Of Chinese, Japanese and Korean.
fn is_wide(letter: char) -> bool {
    matches!(letter, '\u{1100}'..='\u{115F}' | '\u{2E80}'..='\u{A4CF}' | '\u{AC00}'..='\u{D7A3}' | '\u{F900}'..='\u{FAFF}'
        | '\u{FE30}'..='\u{FE6F}' | '\u{FF00}'..='\u{FF60}' | '\u{FFE0}'..='\u{FFE6}')
}

impl Languages {
    /// All that is wrong in any of the files. What one of them lacks is no mistake.
    pub fn check(&self) -> Vec<Mistake> {
        let of = |language: &Language| {
            let mistakes = [self.names(language), self.texts(language), head(language)];
            mistakes.into_iter().flatten().collect::<Vec<_>>()
        };
        let all = self.all().iter().flat_map(of);
        self.mistakes.iter().cloned().chain(all).collect()
    }

    /// Those that English has not, or that the language has no use for.
    fn names(&self, language: &Language) -> Vec<Mistake> {
        let texts = self.english().texts();
        let places = texts.iter().flat_map(|text| {
            let needed = text.needed(&language.rules);
            needed.into_iter().map(|(form, _)| form.of(text.place))
        });
        let places: std::collections::HashSet<_> = places.collect();
        let is_english = language.code == self.english().code;
        // "many" right below a table would be a form of the table.
        let has_no_name = |said: &Said| Form::split(&said.place).0.len() < 2;
        let others = language
            .file
            .said()
            .filter(|said| match (&said.value, is_a_text(&said.place)) {
                (Value::Text(_), true) => !places.contains(&said.place) || has_no_name(said),
                // English alone has signs for the program, and says for what there is room.
                (_, true) => !is_english,
                (_, false) => !is_english && said.place[0] != HEAD,
            });
        let what = |said: &Said| match is_english {
            true if has_no_name(said) => "a form has this name, so no text can have it",
            true => "with a number it has the forms of its rules and no others",
            false => "the English texts have none of this name",
        };
        others.map(|said| mistake(language, said, what(said))).collect()
    }

    fn texts(&self, language: &Language) -> Vec<Mistake> {
        let mut mistakes = vec![];
        for text in self.english().texts() {
            let room = self.english().room(text.place);
            let needed = text.needed(&language.rules);
            let there = needed.iter().find_map(|(form, _)| language.said(&form.of(text.place)));
            let is_missing = |form: Form| text.places(form).iter().all(|place| language.said(place).is_none());
            let missing: Vec<_> = needed
                .iter()
                .filter(|(form, _)| is_missing(*form))
                .filter_map(|(form, _)| form.of(text.place).pop())
                .collect();
            // Then all of it is shown in English.
            if let (Some(said), false) = (there, missing.is_empty()) {
                mistakes.push(mistake(
                    language,
                    said,
                    &format!("the form {} is missing", missing.join(", ")),
                ));
            }
            for (form, numbers) in needed {
                let place = form.of(text.place);
                if let (Some(said), Some(words)) = (language.said(&place), language.text(&place))
                    && let Some(what) = wrong(words, &text, form, &numbers, room)
                {
                    mistakes.push(mistake(language, said, &what));
                }
            }
        }
        mistakes
    }
}

fn head(language: &Language) -> Vec<Mistake> {
    let heads = language.file.said().filter(|said| said.place[0] == HEAD);
    let of_one = |said: &Said| {
        let name = said.place.get(1)?;
        let Some((_, gaps)) = IN_THE_HEAD.iter().find(|(known, _)| known == name) else {
            return Some(mistake(language, said, "nobody reads this"));
        };
        let what = match (&**name, &said.value) {
            ("months" | "short_months", Value::Texts(months)) => (months.len() != 12).then_some("there are 12 months"),
            ("halves", Value::Texts(halves)) => {
                (![2, 24].contains(&halves.len())).then_some("a day has two halves, or a name for each of its hours")
            }
            ("also" | "other_and_before" | "other_and_not_before", Value::Texts(_)) => None,
            ("months" | "short_months" | "halves" | "also" | "other_and_before" | "other_and_not_before", _) => {
                Some("this is a list: [\"one\", \"two\"]")
            }
            ("is_from_right" | "nouns_are_capital", value) => {
                (*value != Value::Sign("true".into())).then_some("this is true, or it is not there")
            }
            (_, Value::Text(text)) => {
                let is_known = gaps::names(text).iter().all(|gap| gaps.contains(gap));
                // Either way to write the hour is one.
                let there = gaps::names(text).len() + usize::from(gaps.contains(&"hh"));
                let is_all = is_known && gaps::parts(text).is_ok() && there == gaps.len();
                (!is_all).then_some("what is filled in is not the same as in English")
            }
            _ => Some("this is a text"),
        };
        what.map(|what| mistake(language, said, what))
    };
    let lacks = NEEDED
        .iter()
        .filter(|name| language.belongs_to().is_none() && language.head(name).is_none());
    let lacks = lacks.map(|name| Mistake {
        code: language.code.clone(),
        line: 1,
        what: format!("{HEAD}.{name} is missing"),
    });
    heads.filter_map(of_one).chain(lacks).collect()
}

fn mistake(language: &Language, said: &Said, what: &str) -> Mistake {
    Mistake {
        code: language.code.clone(),
        line: said.line,
        what: format!("{}: {what}", shown(&said.place)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "\
[language]
name = \"English\"
quotes = \"“{text}”\"
comma = \", \"
and = \"{before} and {last}\"
sentences = \"{one} {another}\"
decimal = \".\"
date = \"{day} {month}\"
date_with_year = \"{day} {month} {year}\"
months = [\"1\", \"2\", \"3\", \"4\", \"5\", \"6\", \"7\", \"8\", \"9\", \"10\", \"11\", \"12\"]
short_date = \"{day} {month}\"
short_months = [\"1\", \"2\", \"3\", \"4\", \"5\", \"6\", \"7\", \"8\", \"9\", \"10\", \"11\", \"12\"]
time = \"{hour}:{minute}\"
time_of_twelve = \"{hh}:{minute} {half}\"
halves = [\"AM\", \"PM\"]

[language.forms]
one = \"n = 1\"

[room]
\"window.quit\" = 8
\"window.took\" = 8

[window]
quit = \"Quit\"
updated = \"Updated to {version}\"
steps.one = \"{count} step\"
steps.other = \"{count} steps\"
waits.one = \"A minute\"
waits.other = \"{count} minutes\"
tried = true
took = \"{ms} ms\"
say = \"Say {drawn_yes} or {drawn_no}\"
until.other = \"until {time}\"
";

    /// What is said of a variant of English with these lines in it.
    fn told(lines: &str) -> Vec<String> {
        let other = format!("[language]\nbelongs_to = \"en\"\n\n[window]\n{lines}\n");
        let all = Languages::of(&[("en", ENGLISH), ("xx", &other)]).unwrap();
        all.check().iter().map(Mistake::to_string).collect()
    }

    #[test]
    fn what_is_right_or_missing_is_no_mistake() {
        for lines in [
            "",
            "quit = \"Ende\"",
            "updated = \"{version}: jetzt da\"",
            "steps.one = \"Ein Schritt\"\nsteps.other = \"{count} Schritte\"",
            "waits.one = \"{count} Minute\"\nwaits.other = \"{count} Minuten\"",
            "updated = \"Cancel·la {version}\"",
            "quit = \"終わりだ\"",
            "say = \"{drawn_yes}か{drawn_no}と言って\"",
            "until.other = \"bis {time}\"",
            "until.one = \"hasta la {time}\"\nuntil.other = \"hasta las {time}\"",
        ] {
            assert_eq!(told(lines), [""; 0], "{lines}");
        }
    }

    #[test]
    fn what_is_wrong_is_said_with_its_line() {
        for (line, what) in [
            ("stop = \"Halt\"", "stop: the English texts have none of this name"),
            (
                "steps.few = \"{count}\"",
                "steps.few: the English texts have none of this name",
            ),
            ("tried = true", "tried: the English texts have none of this name"),
            ("updated = \"Jetzt da\"", "updated: {version} is missing"),
            ("steps.one = \"Schritt\"", "steps.one: the form other is missing"),
            (
                "until.one = \"hasta la {time}\"",
                "until.one: the form other is missing",
            ),
            ("until.other = \"bis\"", "until.other: {time} is missing"),
            (
                "updated = \"{version} {day}\"",
                "updated: {day} is not in the English one",
            ),
            ("updated = \"{version\"", "updated: a { or a } is alone"),
            ("quit = \"\"", "quit: it is empty"),
            ("quit = \"Ende \"", "quit: it has a space too many"),
            ("updated = \"Da — {version}\"", "updated: there is a — in it"),
            (
                "quit = \"Beenden!!\"",
                "quit: it is 9 letters long, and there is room for 8",
            ),
            (
                "quit = \"終わります\"",
                "quit: it is 10 letters long, and there is room for 8",
            ),
            (
                "took = \"nach {ms} ms\"",
                "took: it is 11 letters long, and there is room for 8",
            ),
            (
                "say = \"{drawn_no} oder {drawn_yes}\"",
                "say: what is drawn is there twice, or in another order than in English",
            ),
            (
                "say = \"{drawn_yes}, {drawn_yes}, {drawn_no}\"",
                "say: what is drawn is there twice, or in another order than in English",
            ),
        ] {
            assert_eq!(told(line), [format!("xx.toml:5: window.{what}")], "{line}");
        }
        let without = told("steps.one = \"Ein Schritt\"\nsteps.other = \"Schritte\"");
        assert_eq!(without, ["xx.toml:6: window.steps.other: {count} is missing"]);
    }

    #[test]
    fn a_wrong_name_in_the_english_file_is_found_as_well() {
        for (there, instead, told) in [
            (
                "steps.one = \"{count} step\"\n",
                "",
                "steps.other: the form one is missing",
            ),
            (
                "steps.one = \"{count} step\"\nsteps.other",
                "steps",
                "steps: with a number it has the forms of its rules and no others",
            ),
            (
                "steps.one = \"{count} step\"\nsteps.other = \"{count} steps\"",
                "many = \"Many steps\"",
                "many: a form has this name, so no text can have it",
            ),
        ] {
            let english = ENGLISH.replace(there, instead);
            let mistakes = Languages::of(&[("en", &english)]).unwrap().check();
            let mistakes: Vec<_> = mistakes.iter().map(Mistake::to_string).collect();
            assert!(mistakes.contains(&format!("en.toml:27: window.{told}")), "{mistakes:?}");
        }
    }

    #[test]
    fn a_language_says_how_it_writes_a_day_a_time_and_a_list() {
        let without = ENGLISH
            .replace("decimal = \".\"\n", "")
            .replace("\"PM\"", "\"PM\", \"XM\"");
        let all = Languages::of(&[("en", ENGLISH), ("xx", &without.replace("{hour}:", "{day}:"))]).unwrap();
        let told: Vec<_> = all
            .check()
            .into_iter()
            .filter(|mistake| mistake.what.contains("language"))
            .collect();
        let told: Vec<_> = told.into_iter().map(|mistake| mistake.what).collect();
        assert_eq!(
            told,
            [
                "language.time: what is filled in is not the same as in English",
                "language.halves: a day has two halves, or a name for each of its hours",
                "language.decimal is missing",
            ]
        );
    }
}

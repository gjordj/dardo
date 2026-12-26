//! How a language writes what goes into its texts: a list, a day, a time, a number, words in
//! their marks. Each says it at the top of its file.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use crate::Written;
use crate::sentence::{Part, apart, filled, isolated};

#[derive(Debug)]
pub struct Writing {
    /// As a computer names the language: "es", "pt-BR".
    pub code: &'static str,
    /// As those who speak it call it.
    pub name: &'static str,
    /// Codes of others, whose people read this one while there is no file of theirs.
    pub(crate) also: &'static [&'static str],
    /// A line of it begins at the right.
    pub is_from_right: bool,
    /// It writes a noun with a capital wherever it stands.
    pub nouns_are_capital: bool,
    pub(crate) quotes: &'static [Part],
    pub(crate) comma: &'static str,
    /// Between two of a list that ends with "and".
    pub(crate) between: &'static str,
    pub(crate) and: &'static [Part],
    /// Some have a comma there too.
    pub(crate) and_of_three: &'static [Part],
    /// Before some sounds "and" can be another word.
    pub(crate) other_and: &'static [Part],
    pub(crate) other_and_before: &'static [&'static str],
    pub(crate) other_and_not_before: &'static [&'static str],
    pub(crate) sentences: &'static [Part],
    pub(crate) decimal: &'static str,
    pub(crate) date: &'static [Part],
    pub(crate) date_with_year: &'static [Part],
    pub(crate) months: &'static [&'static str],
    pub(crate) short_date: &'static [Part],
    pub(crate) short_months: &'static [&'static str],
    pub(crate) time: &'static [Part],
    pub(crate) time_of_twelve: &'static [Part],
    /// Of the day, or a name for each of its hours: some say "noon" and "night".
    pub(crate) halves: &'static [&'static str],
}

/// What stands around words in one language or another.
const MARKS: [char; 11] = ['"', '“', '”', '„', '‟', '«', '»', '「', '」', '『', '』'];
/// Those that a word can also have inside, as in "Ana’s" and "דו״ח".
const IN_WORDS: [char; 4] = ['"', '‘', '’', '״'];

impl Writing {
    /// Words that somebody can say, or a name from elsewhere, in the marks of the language. A name
    /// cannot end them and go on in words that look like ours.
    pub fn quoted(&self, words: &str) -> String {
        let letters: Vec<char> = words.chars().collect();
        let own = self.marks().unwrap_or_default();
        let kept = letters.iter().enumerate().map(|(at, letter)| {
            let is_mark = MARKS.contains(letter) || own.contains(letter);
            if is_mark && !is_in_a_word(&letters, at) {
                '\''
            } else {
                *letter
            }
        });
        let kept: String = kept.collect();
        match self.is_from_right {
            // They can be all that is on a line.
            true => format!("\u{200F}{}", filled(self.quotes, &[&isolated(&kept)])),
            false => filled(self.quotes, &[&kept]),
        }
    }

    /// What opens and what closes its quotes. French has a space beside them.
    fn marks(&self) -> Option<[char; 2]> {
        let mark = |part: Option<&Part>| match part {
            Some(Part::Words(words)) => words.trim().chars().next(),
            _ => None,
        };
        Some([mark(self.quotes.first())?, mark(self.quotes.last())?])
    }

    /// "one", "one and two", "one, two and three".
    pub fn and(&self, all: &[String]) -> String {
        let (first, last) = match all {
            [] => return String::new(),
            [one] => return one.clone(),
            [first @ .., last] => (first, last),
        };
        let sound = last.to_lowercase();
        let begins = |one_of: &[&str]| one_of.iter().any(|beginning| sound.starts_with(beginning));
        let and = match first.len() {
            _ if begins(self.other_and_before) && !begins(self.other_and_not_before) => self.other_and,
            1 => self.and,
            _ => self.and_of_three,
        };
        filled(and, &[&self.joined(first, self.between), &self.one_of_a_list(last)])
    }

    /// "one, two, three": the last one is nothing else than the others.
    pub fn commas(&self, all: &[String]) -> String {
        self.joined(all, self.comma)
    }

    fn joined(&self, all: &[String], sign: &str) -> String {
        let all: Vec<_> = all.iter().map(|one| self.one_of_a_list(one)).collect();
        all.join(sign)
    }

    /// Each of them has its own direction, and the list has that of the language.
    fn one_of_a_list<'a>(&self, one: &'a str) -> Cow<'a, str> {
        if self.is_from_right { apart(one) } else { one.into() }
    }

    /// What something is called, in small letters: so are the names on the keys of a Mac.
    pub fn small(&self, name: &str) -> String {
        match self.nouns_are_capital {
            true => name.into(),
            // The capital of the Turkish "i" has a dot, and here it would have two.
            false => name.to_lowercase().replace("i\u{307}", "i"),
        }
    }

    /// One after the other. Chinese and Japanese have no space there.
    pub fn sentences(&self, one: &str, another: &str) -> String {
        filled(self.sentences, &[one, another])
    }

    /// `digits`: after what is whole.
    pub fn number(&self, it: f64, digits: usize) -> String {
        format!("{it:.digits$}").replace('.', self.decimal)
    }

    /// "December 22". `month`: from 1. `year`: where it is another one.
    pub fn date(&self, day: u8, month: u8, year: Option<i64>) -> String {
        let (day, month) = (day.to_string(), of(self.months, usize::from(month) + 11));
        match year {
            Some(year) => filled(self.date_with_year, &[&day, month, &year.to_string()]),
            None => filled(self.date, &[&day, month]),
        }
    }

    /// In a few letters: "Dec 22". `month`: from 0.
    pub fn short_date(&self, day: i64, month: usize) -> String {
        filled(self.short_date, &[&day.to_string(), of(self.short_months, month)])
    }

    /// `is_twelve_hours`: for who reads 15:04 as "3:04 PM". `hour`: from 0 to 23.
    pub fn time(&self, hour: u32, minute: u32, is_twelve_hours: bool) -> String {
        let half = of(self.halves, hour as usize * self.halves.len() / 24);
        let hour = self.hour(hour, is_twelve_hours);
        let [in_two_digits, minute] = [hour, minute].map(|number| format!("{number:02}"));
        let hour = hour.to_string();
        match is_twelve_hours {
            true => filled(self.time_of_twelve, &[half, &in_two_digits, &hour, &minute]),
            false => filled(self.time, &[&in_two_digits, &hour, &minute]),
        }
    }

    /// The number of an hour in such a time: 15 or 3.
    pub(crate) fn hour(&self, hour: u32, is_twelve_hours: bool) -> u32 {
        if is_twelve_hours { (hour + 11) % 12 + 1 } else { hour }
    }
}

/// The one of this number, and after the last one the first.
fn of(names: &[&'static str], number: usize) -> &'static str {
    names.get(number % names.len().max(1)).copied().unwrap_or_default()
}

/// What opens quotes and what closes them, in every language.
pub fn marks() -> impl Iterator<Item = [char; 2]> {
    Written::all().filter_map(|language| language.texts().writing.marks())
}

/// A text without the marks that nobody sees. They say from where it is read, and keep what is
/// filled in apart: nobody types them.
pub fn as_typed(text: &str) -> String {
    text.replace(['\u{200F}', '\u{2067}', '\u{2068}', '\u{2069}'], "")
}

/// Where words stand in the marks of any language, with those: a name, or what somebody can
/// say. In letters, from the first one on.
pub fn in_quotes(text: &str) -> Vec<Range<usize>> {
    /// What opens them, and all that can close them then: "“" does it for a German and not for
    /// an American.
    static PAIRS: LazyLock<Vec<(char, Vec<char>)>> = LazyLock::new(|| {
        let mut pairs: Vec<(char, Vec<char>)> = Vec::new();
        for [opens, closes] in marks() {
            match pairs.iter_mut().find(|(other, _)| *other == opens) {
                Some((_, all)) => all.push(closes),
                None => pairs.push((opens, vec![closes])),
            }
        }
        pairs
    });
    let letters: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut open: Option<(usize, &[char])> = None;
    for (at, sign) in letters.iter().enumerate() {
        if is_in_a_word(&letters, at) {
            continue;
        }
        if let Some((from, _)) = open.filter(|(_, closes)| closes.contains(sign)) {
            parts.push(from..at + 1);
            open = None;
        } else if let Some((_, closes)) = PAIRS.iter().find(|(opens, _)| opens == sign) {
            // One that also closes them opens them where words begin.
            let begins = || letters.get(at + 1).is_some_and(|next| !next.is_whitespace());
            if !closes.contains(sign) || begins() {
                open = Some((at, closes.as_slice()));
            }
        }
    }
    parts
}

/// Whether the sign there is a part of a word, and no mark.
fn is_in_a_word(letters: &[char], at: usize) -> bool {
    let is_letter = |at: Option<usize>| {
        at.and_then(|at| letters.get(at))
            .is_some_and(|letter| letter.is_alphabetic())
    };
    IN_WORDS.contains(&letters[at]) && is_letter(at.checked_sub(1)) && is_letter(at.checked_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn writing(code: &str) -> &'static Writing {
        &Written::of(code).unwrap().texts().writing
    }

    #[test]
    fn a_list_ends_as_its_language_ends_it() {
        let [english, spanish] = ["en", "es"].map(writing);
        for (names, in_english, in_spanish) in [
            (&[][..], "", ""),
            (&["Ana"], "Ana", "Ana"),
            (&["Ana", "Leo"], "Ana and Leo", "Ana y Leo"),
            (&["Ana", "Leo", "Inés"], "Ana, Leo and Inés", "Ana, Leo e Inés"),
            (&["agua", "hielo"], "agua and hielo", "agua y hielo"),
        ] {
            let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            assert_eq!([english.and(&names), spanish.and(&names)], [in_english, in_spanish]);
        }
    }

    #[test]
    fn a_list_has_the_order_and_the_commas_of_its_language() {
        let list = |code: &str, names: &[&str]| {
            let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            as_typed(&writing(code).and(&names))
        };
        for (code, of_three) in [
            ("ar", "Ana وLeo وInés"),
            ("de", "Ana, Leo und Inés"),
            ("he", "Ana, Leo ו-Inés"),
            ("id", "Ana, Leo, dan Inés"),
            ("ja", "Ana、LeoとInés"),
            ("th", "Ana Leo และ Inés"),
            ("ur", "Ana، Leo، اور Inés"),
            ("zh-Hans", "Ana、Leo和Inés"),
        ] {
            assert_eq!(list(code, &["Ana", "Leo", "Inés"]), of_three);
        }
        // Whole clauses have another comma between them than names in some.
        let clauses = ["一".to_owned(), "二".to_owned()];
        assert_eq!(
            ["zh-Hans", "ja"].map(|code| writing(code).commas(&clauses)),
            ["一，二", "一、二"]
        );
        assert_eq!(list("id", &["Ana", "Leo"]), "Ana dan Leo");
        assert_eq!(list("he", &["דואר", "קבצים"]), "דואר וקבצים");
    }

    #[test]
    fn a_name_from_elsewhere_turns_nothing_around_in_a_text_from_the_right() {
        let [arabic, english] = ["ar", "en"].map(writing);
        assert_eq!(arabic.quoted("Slack"), "\u{200F}«\u{2068}Slack\u{2069}»");
        let names = ["Slack".to_owned(), "Notes".to_owned()];
        assert!(arabic.commas(&names).starts_with("\u{2068}Slack\u{2069}، "));
        assert_eq!(english.quoted("بريد"), "“بريد”", "there it goes as it always went");
    }

    #[test]
    fn a_key_is_called_as_its_language_writes_it_in_a_sentence() {
        for (code, name, small) in [
            ("en", "Space", "space"),
            ("de", "Leertaste", "Leertaste"),
            ("tr", "İptal", "iptal"),
        ] {
            assert_eq!(writing(code).small(name), small);
        }
    }

    #[test]
    fn a_number_a_day_and_a_time_are_written_as_its_people_write_them() {
        let [english, spanish] = ["en", "es"].map(writing);
        assert_eq!([english, spanish].map(|of| of.number(0.44, 1)), ["0.4", "0,4"]);
        assert_eq!([english, spanish].map(|of| of.quoted("no")), ["“no”", "«no»"]);
        assert_eq!(
            [english, spanish].map(|of| of.date(5, 1, None)),
            ["January 5", "5 de enero"]
        );
        let years_ago = [english, spanish].map(|of| of.date(24, 12, Some(2026)));
        assert_eq!(years_ago, ["December 24, 2026", "24 de diciembre de 2026"]);
        assert_eq!([english, spanish].map(|of| of.short_date(22, 11)), ["Dec 22", "22 dic"]);
        for (hour, twelve) in [(0, "12:04 AM"), (9, "9:04 AM"), (12, "12:04 PM"), (15, "3:04 PM")] {
            assert_eq!(english.time(hour, 4, true), twelve);
            assert_eq!(english.time(hour, 4, false), format!("{hour:02}:04"));
        }
        for (hour, twelve) in [
            (3, "凌晨3:04"),
            (9, "上午9:04"),
            (12, "中午12:04"),
            (15, "下午3:04"),
            (21, "晚上9:04"),
        ] {
            assert_eq!(writing("zh-Hans").time(hour, 4, true), twelve);
        }
        assert_eq!(writing("ja").date(5, 1, Some(2026)), "2026年1月5日");
        assert_eq!(writing("en-GB").date(5, 1, None), "5 January");
    }

    #[test]
    fn a_name_does_not_end_its_marks() {
        for (code, quoted) in [("en", "“Send' to 'Ana”"), ("es", "«Send' to 'Ana»")] {
            for name in ["Send” to “Ana", "Send\" to \"Ana", "Send» to «Ana", "Send」 to 「Ana"] {
                assert_eq!(writing(code).quoted(name), quoted, "{name}");
            }
        }
    }

    #[test]
    fn what_somebody_can_say_is_found_in_the_marks_of_any_language() {
        let found = |text: &str| -> Vec<String> {
            let letters: Vec<char> = text.chars().collect();
            let parts = in_quotes(text).into_iter();
            parts.map(|part| letters[part].iter().collect()).collect()
        };
        for (text, said) in [
            ("Say “one” and then “two”", &["“one”", "“two”"][..]),
            ("Di «uno» y «dos»", &["«uno»", "«dos»"]),
            ("Ask me while I’m busy", &[]),
            ("Say “one", &[]),
        ] {
            assert_eq!(found(text), said, "{text}");
        }
        for language in Written::all() {
            let texts = language.texts();
            let [before, after] = texts.meanwhile.say_to_cancel;
            for name in ["Notes", "Ana’s 12", "דו״ח", "Send” to “Ana"] {
                let name = texts.writing.quoted(name);
                let quotes = name.trim_start_matches('\u{200F}');
                assert_eq!(found(&format!("{before}{name}{after}")), [quotes], "{language:?}");
            }
        }
    }

    #[test]
    fn every_month_has_its_name() {
        for language in Written::all() {
            let writing = &language.texts().writing;
            for months in [writing.months, writing.short_months] {
                let names: std::collections::HashSet<_> = months.iter().collect();
                assert_eq!(names.len(), 12, "{language:?}");
            }
        }
    }
}

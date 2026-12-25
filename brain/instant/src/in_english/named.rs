//! Orders with a name in them: "mach bitte Notizen auf" is "open Notizen". What the name is of, and whether there is one,
//! is for `phrase.rs` and for the computer.

use std::cmp::Reverse;
use std::collections::HashSet;

use dardo_lines::apps::in_latin_letters;
use dardo_lines::itself::NAME;
use dardo_text::answers::Answers;

use super::rows::Row;
use super::{Around, BEFORE, Writing, longest_first};
use crate::pattern::ways;

/// "Of", and the Korean for "this", which is "number two", too. They can be in a name, and are none alone: "va à l'onglet
/// de" goes on, or was "deux".
const NO_WHOLE_NAME: &str = "de|du|des|di|del|dello|della|do|da|dos|das|van|od|του|της|των|của|的|이번";

/// Between two words, as a space is.
pub const COMMAS: [char; 3] = [',', '،', '、'];

/// A word, or a letter where words run on.
struct Word {
    letters: String,
    /// Where it stands in the text.
    from: usize,
    to: usize,
    /// The one before it is another word: "nu" is none in "nu.nl", nor "l" in "l'app".
    is_apart: bool,
}

/// What a row has for this, ready to be held against what somebody says. Everywhere one space stands between two words,
/// and the longest are first.
pub struct Named {
    runs_on: bool,
    /// The longest word of each way. A sentence without any of them is no such order.
    verbs: HashSet<String>,
    /// They change nothing.
    softly: Vec<String>,
    before: Vec<String>,
    /// Of the agent.
    name: Vec<String>,
    can_you: Vec<String>,
    after: Vec<String>,
    no_name: Vec<String>,
    no_whole_name: Vec<String>,
    ways: Vec<Way>,
}

/// What stands around the name in one way to say it.
struct Way {
    before: String,
    after: String,
    /// In English, with `_`.
    order: &'static str,
}

fn words(text: &str, writing: &Writing) -> Vec<Word> {
    let mut words = vec![];
    let mut end = 0;
    while let Some(skipped) = text[end..].find(char::is_alphanumeric) {
        let from = end + skipped;
        let gap = &text[end..from];
        let rest = &text[from..];
        let len = match writing.runs_on {
            true => rest.chars().next().map_or(0, char::len_utf8),
            false => rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len()),
        };
        end = from + len;
        words.push(Word {
            letters: writing.letters(&text[from..end]),
            from,
            to: end,
            is_apart: !gap.is_empty() && gap.chars().all(|c| c.is_whitespace() || COMMAS.contains(&c)),
        });
    }
    words
}

/// What follows these words. `None`: it does not begin with them.
fn after<'w>(said: &'w [Word], words: &str) -> Option<&'w [Word]> {
    words.split_whitespace().try_fold(said, |said, word| {
        let (first, rest) = said.split_first()?;
        (first.letters == word).then_some(rest)
    })
}

/// What stands before these words. `None`: it does not end with them.
fn before<'w>(said: &'w [Word], words: &str) -> Option<&'w [Word]> {
    words.split_whitespace().rev().try_fold(said, |said, word| {
        let (last, rest) = said.split_last()?;
        (last.letters == word).then_some(rest)
    })
}

/// Whether it is one of these and no more.
fn is_one_of(said: &[Word], all: &[String]) -> bool {
    all.iter()
        .any(|words| after(said, words).is_some_and(<[Word]>::is_empty))
}

impl Named {
    pub fn new(row: &Row, answers: &Answers, writing: &Writing) -> Named {
        let plain = |text: &str| -> String {
            let words = words(text, writing);
            words.into_iter().map(|word| word.letters).collect::<Vec<_>>().join(" ")
        };
        let cell = |cell: &str| -> Vec<String> { cell.split('|').map(plain).collect() };
        let all = |patterns: &[&str]| -> Vec<String> {
            let ways = patterns.iter().flat_map(|pattern| ways(pattern));
            ways.map(|way| plain(&way)).collect()
        };
        let mut around_a_name = vec![];
        for (order, patterns) in row.named {
            for way in patterns.iter().flat_map(|pattern| ways(pattern)) {
                let (before, after) = way.split_once('_').unwrap_or((way.as_str(), ""));
                around_a_name.push(Way {
                    before: plain(before),
                    after: plain(after),
                    order,
                });
            }
        }
        // "Ouvre l'app Notes" is more than "ouvre" and a name.
        around_a_name.sort_by_key(|way| Reverse(way.before.len() + way.after.len()));
        let longest = |way: &Way| {
            let words = way.before.split(' ').chain(way.after.split(' '));
            words.max_by_key(|word| word.len()).map(String::from)
        };
        Named {
            runs_on: writing.runs_on,
            verbs: around_a_name.iter().filter_map(longest).collect(),
            softly: longest_first(
                [all(row.softly), all(row.but_to_send), cell(answers.please)]
                    .concat()
                    .into_iter(),
            ),
            before: longest_first(cell(&[answers.before, BEFORE].join("|")).into_iter()),
            name: cell(NAME),
            can_you: longest_first(all(row.can_you).into_iter()),
            // Not the name of the agent: "ouvre Dardo".
            after: longest_first(cell(answers.thanks).into_iter()),
            no_name: cell(row.no_name),
            no_whole_name: cell(NO_WHOLE_NAME),
            ways: around_a_name,
        }
    }

    /// Whether there may be an order in a sentence with this word.
    pub fn has(&self, word: &str) -> bool {
        self.verbs.contains(word)
    }

    /// The sentence in English. `None`: it is no such order in this language.
    pub fn read(&self, text: &str, writing: &Writing) -> Option<String> {
        let words = words(text, writing);
        let (mut said, mut around) = self.without_the_end(&words);
        let (way, name) = loop {
            let fits = |way| Some((way, Way::name(way, said)?));
            if let Some(found) = self.ways.iter().find_map(fits) {
                break found;
            }
            (said, around) = self.without_one(said, around)?;
        };
        let (name, around) = self.bare(name, way, around);
        // "Com" is no word of its own in "example.com".
        let words = || name.chunk_by(|_, next| !next.is_apart);
        if words().any(|word| self.is_no_name(word)) || words().all(|word| is_one_of(word, &self.no_whole_name)) {
            return None;
        }
        let name = &text[name.first()?.from..name.last()?.to];
        // "Reviens dans 5".
        if !name.contains(char::is_alphabetic) {
            return None;
        }
        let name = in_latin_letters(name).unwrap_or(name);
        Some(around.told(&way.order.replace('_', name)))
    }

    /// Without all that may stand behind a request.
    fn without_the_end<'w>(&self, mut said: &'w [Word]) -> (&'w [Word], Around) {
        let mut around = Around::default();
        loop {
            let before = |all: &[String]| all.iter().find_map(|words| before(said, words));
            if let Some(rest) = before(&self.softly).or_else(|| before(&self.after)) {
                said = rest;
            } else if let Some(rest) = before(&self.can_you) {
                (said, around.asks) = (rest, true);
            } else {
                return (said, around);
            }
        }
    }

    /// Without one thing that may stand in front of a request.
    fn without_one<'w>(&self, said: &'w [Word], around: Around) -> Option<(&'w [Word], Around)> {
        let after = |all: &[String]| all.iter().find_map(|words| after(said, words));
        if let Some(rest) = after(&self.softly).or_else(|| after(&self.before)) {
            return Some((rest, around));
        }
        if let Some(rest) = after(&self.name) {
            return Some((
                rest,
                Around {
                    is_named: true,
                    ..around
                },
            ));
        }
        Some((after(&self.can_you)?, Around { asks: true, ..around }))
    }

    /// The name without what is said around it, too: "kannst du bitte Slack mal öffnen".
    fn bare<'w>(&self, mut name: &'w [Word], way: &Way, mut around: Around) -> (&'w [Word], Around) {
        let less = |name, around| match way.before.is_empty() {
            true => self.without_one(name, around),
            false => {
                let mut softly = self.softly.iter();
                softly.find_map(|words| after(name, words)).map(|rest| (rest, around))
            }
        };
        // What begins a longer word is no word of its own: "음" in "음악".
        let is_apart = |(rest, _): &(&[Word], Around)| rest.first().is_some_and(|word| word.is_apart);
        while let Some((rest, more)) = less(name, around).filter(is_apart) {
            (name, around) = (rest, more);
        }
        let less = |name: &'w [Word]| {
            let rest = self.softly.iter().find_map(|words| before(name, words))?;
            (!self.runs_on && !rest.is_empty()).then_some(rest)
        };
        while let Some(rest) = less(name) {
            name = rest;
        }
        (name, around)
    }

    /// "Mach mal auf" names nothing.
    fn is_no_name(&self, said: &[Word]) -> bool {
        is_one_of(said, &self.no_name) || is_one_of(said, &self.softly)
    }
}

impl Way {
    /// What stands where the name goes. "The App Store" is no app of the name "Store".
    fn name<'w>(&self, said: &'w [Word]) -> Option<&'w [Word]> {
        let name = before(after(said, &self.before)?, &self.after)?;
        let is_the_store = self.order.ends_with(" app") && matches!(name, [only] if only.letters == "store");
        (!name.is_empty() && !is_the_store).then_some(name)
    }
}

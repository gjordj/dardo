//! What somebody asks for in one of the twelve languages beside English and Spanish, as the English sentence for the
//! same: "mach bitte etwas leiser" is "quieter a bit". `phrase.rs` reads that one. So what makes a sentence an
//! order (the app in front, what was done last, a microphone that is always open) is said once, for all fourteen.
//!
//! The whole sentence has to be in the table, but for the name of an app or a tab (`named.rs`) and for a number, which
//! is a three there. It is held against every row, since nobody knows the language of one word, and where two rows read
//! it in two ways it is no order: a model reads that, as it reads all that is in none.

mod named;
mod rows;

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::LazyLock;

use dardo_lines::itself::NAME;
use dardo_text::Language;
use dardo_text::answers::{ANSWERS, Answers};
use dardo_text::text::{len, lower, strip};
use dardo_text::unicode::{nfkc, without_marks};

use self::named::{COMMAS, Named};
use self::rows::{ROWS, Row};
use crate::pattern::ways;

/// In letters. Nobody needs more for one order, however politely.
const LONGEST: usize = 100;
/// Words in quotation marks are something to act on, and a second line is something else.
const NO_ORDER: [char; 11] = ['\n', '"', '“', '”', '„', '«', '»', '「', '」', '『', '』'];
/// The one of Greek looks like a semicolon.
const QUESTION_MARKS: [char; 4] = ['?', '？', '؟', ';'];
/// In Unicode the letters of the languages that write without spaces come after all the others.
const FIRST_THAT_RUNS_ON: char = '\u{3000}';
/// They stand before a request in all of them. What each one has beside these is in `answers.rs`.
const BEFORE: &str = "ok|okay|hey";
/// The orders by which something goes out to somebody.
const SENDS: [&str; 2] = ["send it", "send"];
/// Those in which a number says all: nothing else in them is about a tab.
const NUMBERS: [&str; 2] = ["3", "go to 3"];

static TABLE: LazyLock<Vec<Spoken>> = LazyLock::new(|| {
    let pairs = ROWS
        .iter()
        .flat_map(|row| ANSWERS.iter().map(move |answers| (row, answers)));
    let pairs = pairs.filter(|(row, answers)| row.language == answers.language);
    pairs.map(|(row, answers)| Spoken::new(row, answers)).collect()
});

/// The table is made when somebody first says something, who would wait for it. For a thread of its own, when the
/// program starts.
pub fn warm() {
    LazyLock::force(&TABLE);
}

/// The sentences in English, the likeliest first: "zurück" is the song before, and back to the last page. None: it is
/// no order in the twelve, or not a certain one.
pub fn in_english(text: &str) -> Vec<String> {
    read_by(TABLE.iter(), text)
}

/// The same, for who speaks this one of them.
pub fn in_english_from(language: Language, text: &str) -> Vec<String> {
    read_by(TABLE.iter().filter(|row| row.language == language), text)
}

fn read_by<'t>(rows: impl Iterator<Item = &'t Spoken> + Clone, text: &str) -> Vec<String> {
    let text = strip(text);
    if len(text) > LONGEST || text.contains(NO_ORDER) || text.starts_with(['\'', '‘']) {
        return vec![];
    }
    let marked = nfkc(&lower(text));
    let bare = without_marks(&marked);
    let runs_on = marked.contains(|c: char| c >= FIRST_THAT_RUNS_ON);
    let said = |row: &Spoken| row.writing.that_count(&marked, &bare);
    let rows = rows.filter(|row| row.writing.runs_on == runs_on);
    let mut read = agreed(rows.clone().filter_map(|row| row.read(&said(row))));
    if read.is_empty() {
        read = agreed(rows.filter_map(|row| Some(vec![row.read_with_a_name(text, &said(row))?])));
    }
    let mark = if text.ends_with(QUESTION_MARKS) { "?" } else { "" };
    read.into_iter().map(|said| said + mark).collect()
}

/// What each of them reads, if it is the same.
fn agreed(mut read: impl Iterator<Item = Vec<String>>) -> Vec<String> {
    let first = read.next().unwrap_or_default();
    if read.all(|other| other == first) {
        first
    } else {
        vec![]
    }
}

fn is_sign(c: char) -> bool {
    !c.is_alphanumeric()
}

/// "Pause, Dardo" is for the agent, and "pause Dardo" is about it.
fn calls(letters: &str) -> bool {
    let before = letters.rfind(NAME).map(|at| letters[..at].trim_end());
    before.is_some_and(|before| before.ends_with(COMMAS))
}

/// How a language is written.
struct Writing {
    needs_marks: bool,
    /// Where marks do not count but at the end of a word, these do.
    marked_ends: Vec<String>,
    runs_on: bool,
    /// The forms of a word, each with the one that it is read as. In the order of the alphabet where there are spaces.
    forms: Vec<(String, String)>,
}

/// A row, ready to be held against what somebody says. All the words in it are as [`Writing::plain`] writes them, and in
/// a list the longest stand first: nothing is to be left of "ein kleines bisschen".
struct Spoken {
    language: Language,
    writing: Writing,
    /// Every word that is in the row, or every letter where words run on. Nearly all that people say has another one, and
    /// then nobody looks any further.
    known: HashSet<String>,
    unfinished: HashSet<String>,
    no_number: HashSet<String>,
    please: Vec<String>,
    /// All that changes nothing, "please" too. This and the next two may stand anywhere, so each of them is written with
    /// the gaps around it.
    softly: Vec<String>,
    /// Those of `softly` that change what is to be sent.
    but_to_send: Vec<String>,
    a_bit: Vec<String>,
    /// Of the agent.
    name: Vec<String>,
    before: Vec<String>,
    after: Vec<String>,
    can_you: Vec<String>,
    /// In the order of the alphabet. For the same words the likeliest order stands first.
    ways: Vec<Way>,
    named: Named,
}

/// One way to give an order.
struct Way {
    said: String,
    /// In English.
    order: &'static str,
    is_one_word: bool,
}

/// What stood around an order.
#[derive(Clone, Copy, Default)]
struct Around {
    /// "Can you", at one of its ends.
    asks: bool,
    is_named: bool,
    /// The agent's name behind it is there to call the agent.
    is_called: bool,
    /// "Okay", "please".
    had_more: bool,
    /// "Schick mir das": whoever says it wants to have it.
    is_for_them: bool,
    /// "Een": one, or an article.
    is_unclear: bool,
}

impl Writing {
    fn new(row: &Row, answers: &Answers) -> Writing {
        let mut writing = Writing {
            needs_marks: answers.needs_marks,
            marked_ends: row.marked_ends.iter().flat_map(|ends| ways(ends)).collect(),
            runs_on: answers.runs_on,
            forms: vec![],
        };
        for forms in row.forms {
            let forms = writing.letters(forms);
            let mut forms = forms.split('|');
            let first = forms.next().unwrap_or_default();
            let others = forms.map(|form| (form.to_owned(), first.to_owned()));
            writing.forms.extend(others);
        }
        if !writing.runs_on {
            writing.forms.sort_unstable();
        }
        writing
    }

    /// Between two words.
    fn gap(&self) -> &'static str {
        if self.runs_on { "" } else { " " }
    }

    fn between_gaps(&self, words: &str) -> String {
        let gap = self.gap();
        format!("{gap}{words}{gap}")
    }

    fn letters(&self, said: &str) -> String {
        let marked = nfkc(&lower(said));
        self.that_count(&marked, &without_marks(&marked)).into_owned()
    }

    /// Of the same words with all their marks and `bare` of them, the letters that count here.
    fn that_count<'a>(&self, marked: &'a str, bare: &'a str) -> Cow<'a, str> {
        let ends = &self.marked_ends;
        if self.needs_marks {
            return marked.into();
        }
        if !ends.iter().any(|end| marked.contains(end.as_str())) {
            return bare.into();
        }
        let words = marked.split_inclusive(is_sign).map(|word| {
            let letters = word.trim_end_matches(is_sign);
            match ends.iter().any(|end| letters.ends_with(end.as_str())) {
                true => word.to_owned(),
                false => without_marks(word),
            }
        });
        words.collect::<String>().into()
    }

    /// Every way in these patterns, in the letters that count.
    fn ways(&self, patterns: &[&str]) -> Vec<String> {
        let ways = patterns.iter().flat_map(|pattern| ways(&self.letters(pattern)));
        ways.collect()
    }

    /// The words, or where they run on the letters. `letters`: those that count.
    fn words<'a>(&'a self, letters: &'a str) -> impl Iterator<Item = &'a str> {
        let words = letters.split_inclusive(move |c: char| self.runs_on || is_sign(c));
        let words = words.map(move |word| word.trim_end_matches(is_sign));
        words.filter(|word| !word.is_empty())
    }

    /// One for all the ways to write the same words. `letters`: those that count.
    fn plain(&self, letters: &str) -> String {
        let words = self.words(letters);
        if self.runs_on {
            let whole: String = words.collect();
            return self.forms.iter().fold(whole, |said, (form, first)| {
                let has_it = said.contains(form.as_str());
                if has_it {
                    said.replace(form.as_str(), first)
                } else {
                    said
                }
            });
        }
        let mut words: Vec<&str> = words.map(|word| self.first_form(word)).collect();
        // "Lauter, lauter!"
        while words.len() > 1 && words[0] == words[1] {
            words.remove(0);
        }
        words.join(" ")
    }

    fn first_form<'a>(&'a self, word: &'a str) -> &'a str {
        let at = self.forms.binary_search_by(|(form, _)| form.as_str().cmp(word));
        at.map_or(word, |at| self.forms[at].1.as_str())
    }

    /// Without these, wherever they stand. `None`: it has none of them.
    fn without(&self, said: &str, words: &[String]) -> Option<String> {
        let mut rest = self.between_gaps(said);
        let whole = rest.len();
        for word in words {
            while let Some(at) = rest.find(word.as_str()) {
                rest.replace_range(at..at + word.len(), self.gap());
            }
        }
        (rest.len() < whole).then(|| strip(&rest).to_owned())
    }

    /// What follows the first of these words that it begins with.
    fn after<'a>(&self, said: &'a str, words: &[String]) -> Option<&'a str> {
        let mut words = words.iter();
        words.find_map(|word| said.strip_prefix(word.as_str())?.strip_prefix(self.gap()))
    }

    /// What stands before the first of these that it ends with.
    fn before<'a>(&self, said: &'a str, words: &[String]) -> Option<&'a str> {
        let mut words = words.iter();
        words.find_map(|word| said.strip_suffix(word.as_str())?.strip_suffix(self.gap()))
    }
}

impl Spoken {
    fn new(row: &Row, answers: &Answers) -> Spoken {
        let writing = Writing::new(row, answers);
        let cell = |cell: &str| -> Vec<String> { writing.letters(cell).split('|').map(String::from).collect() };
        let please = longest_first(cell(answers.please).iter().map(|way| writing.plain(way)));
        let anywhere =
            |ways: Vec<String>| longest_first(ways.iter().map(|way| writing.between_gaps(&writing.plain(way))));
        let but_to_send = writing.ways(row.but_to_send);
        let softly = anywhere([writing.ways(row.softly), but_to_send.clone(), please.clone()].concat());
        let bare = |way: &String| {
            let said = writing.plain(way);
            writing.without(&said, &softly).unwrap_or(said)
        };
        let words = |ways: Vec<String>| longest_first(ways.iter().map(bare));
        let a_bit = words(writing.ways(row.a_bit));
        let mut all = vec![];
        for &(order, patterns) in &row.orders {
            all.extend(writing.ways(patterns).iter().map(|way| Way {
                said: bare(way),
                order,
                is_one_word: !way.contains(' '),
            }));
        }
        // The orders of the same words stay as they stand in the row.
        all.sort_by(|a, b| a.said.cmp(&b.said));
        all.dedup_by(|next, way| {
            let is_same = next.said == way.said && next.order == way.order;
            way.is_one_word |= is_same && next.is_one_word;
            is_same
        });
        // Of a pattern the signs in it are none.
        let patterns = [
            row.forms,
            row.softly,
            row.but_to_send,
            row.unfinished,
            row.can_you,
            row.a_bit,
        ];
        let patterns = patterns.into_iter().flatten();
        let patterns = patterns.chain(row.orders.iter().flat_map(|(_, ways)| *ways));
        let cells = [answers.please, answers.before, answers.thanks, BEFORE, NAME];
        let mut known = HashSet::new();
        for words in patterns.chain(&cells) {
            known.extend(writing.words(&writing.letters(words)).map(String::from));
        }
        Spoken {
            language: row.language,
            known,
            unfinished: writing.ways(row.unfinished).into_iter().collect(),
            no_number: cell(row.no_number).into_iter().collect(),
            but_to_send: anywhere(but_to_send),
            a_bit: a_bit.iter().map(|word| writing.between_gaps(word)).collect(),
            name: words(cell(NAME)),
            before: words(cell(&[answers.before, BEFORE].join("|"))),
            after: words(cell(answers.thanks)),
            can_you: words(writing.ways(row.can_you)),
            ways: all,
            named: Named::new(row, answers, &writing),
            please,
            softly,
            writing,
        }
    }

    /// `None`: it is no order in this language. `letters`: those that count in it.
    fn read(&self, letters: &str) -> Option<Vec<String>> {
        let is_known = |word: &str| self.known.contains(word) || word.bytes().all(|b| b.is_ascii_digit());
        if !self.writing.words(letters).all(is_known) {
            return None;
        }
        let last = self.writing.words(letters).last();
        if last.is_some_and(|word| self.unfinished.contains(word)) {
            return None;
        }
        let said = self.writing.plain(letters);
        let around = Around {
            had_more: self.writing.after(&said, &self.please).is_some(),
            is_for_them: self.writing.without(&said, &self.but_to_send).is_some(),
            is_called: calls(letters),
            is_unclear: self.writing.words(letters).any(|word| self.no_number.contains(word)),
            ..Around::default()
        };
        let said = self.writing.without(&said, &self.softly).unwrap_or(said);
        self.behind_more(&said, around)
    }

    /// An order with a name in it, which stays as it is in the `text`.
    fn read_with_a_name(&self, text: &str, letters: &str) -> Option<String> {
        let may_be = self.writing.words(letters).any(|word| self.named.has(word));
        let text = may_be.then(|| nfkc(text))?;
        self.named.read(&text, &self.writing)
    }

    /// "Okay, and now louder", "can you go back": what stands before an order goes first.
    fn behind_more(&self, said: &str, around: Around) -> Option<Vec<String>> {
        let less = || {
            let after = |words| self.writing.after(said, words);
            [
                (
                    after(&self.before),
                    Around {
                        had_more: true,
                        ..around
                    },
                ),
                (
                    after(&self.name),
                    Around {
                        is_named: true,
                        ..around
                    },
                ),
                (after(&self.can_you), Around { asks: true, ..around }),
            ]
        };
        self.before_more(said, around).or_else(|| {
            less()
                .into_iter()
                .find_map(|(said, around)| self.behind_more(said?, around))
        })
    }

    /// And then what stands behind it.
    fn before_more(&self, said: &str, around: Around) -> Option<Vec<String>> {
        let less = || {
            let before = |words| self.writing.before(said, words);
            let name = if around.is_called { before(&self.name) } else { None };
            [
                (before(&self.can_you), Around { asks: true, ..around }),
                (before(&self.after), around),
                (name, around),
            ]
        };
        self.alone(said, around).or_else(|| {
            less()
                .into_iter()
                .find_map(|(said, around)| self.before_more(said?, around))
        })
    }

    /// An order and nothing else, but how much of it.
    fn alone(&self, said: &str, around: Around) -> Option<Vec<String>> {
        let told = |said: &str, little| -> Option<Vec<String>> {
            let ways = self.ways_to_say(said).iter();
            let ways = ways.filter(|way| !(around.is_for_them && SENDS.contains(&way.order)));
            let ways = ways.filter(|way| !(around.is_unclear && NUMBERS.contains(&way.order)));
            let told: Vec<String> = ways.map(|way| way.told(little, around)).collect();
            (!told.is_empty()).then_some(told)
        };
        let with_its_number = || -> Option<Vec<String>> {
            let (said, number) = with_a_three(said)?;
            let told = told(&said, false)?;
            Some(told.iter().map(|order| order.replace('3', number)).collect())
        };
        let a_bit = || match self.writing.without(said, &self.a_bit)?.as_str() {
            "" => Some(vec!["a bit".into()]),
            said => told(said, true),
        };
        told(said, false).or_else(with_its_number).or_else(a_bit)
    }

    fn ways_to_say(&self, said: &str) -> &[Way] {
        let first = self.ways.partition_point(|way| way.said.as_str() < said);
        let from = &self.ways[first..];
        &from[..from.partition_point(|way| way.said == said)]
    }
}

impl Way {
    fn told(&self, little: bool, around: Around) -> String {
        // "Okay, pause" is said to others, and "okay, a bit louder" is not.
        let had_more = around.had_more && self.is_one_word && !little;
        // Nor is "okay, go back", but "okay, zurück" is: one word there. "Can you go back" is, too, and in English. What
        // is to be sent may go behind an "okay".
        let is_put_as_one = had_more && self.order.contains(' ') && !SENDS.contains(&self.order);
        let order = if little {
            format!("{} a bit", self.order)
        } else {
            self.order.into()
        };
        Around {
            asks: around.asks || is_put_as_one,
            had_more: had_more && !is_put_as_one,
            ..around
        }
        .told(&order)
    }
}

impl Around {
    /// The order, with what makes it a sentence that people say to each other, too: "can you mute", "okay, mute". Not
    /// with the name of the agent.
    fn told(self, order: &str) -> String {
        let before = [(self.is_named, NAME), (self.had_more, "okay"), (self.asks, "can you")];
        let before = before.into_iter().filter(|(is_so, _)| *is_so);
        before
            .map(|(_, words)| words)
            .chain([order])
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// "Tab 5" as it stands in the table, "tab 3", and the five. It is the last number: "uma" is one, too.
fn with_a_three(said: &str) -> Option<(String, &str)> {
    let (said, after) = said.split_at(said.rfind(|c: char| c.is_ascii_digit())? + 1);
    let before = said.trim_end_matches(|c: char| c.is_ascii_digit());
    Some((format!("{before}3{after}"), &said[before.len()..]))
}

/// The words of a list, of which some may be nothing.
fn longest_first(words: impl Iterator<Item = String>) -> Vec<String> {
    let mut words: Vec<String> = words.filter(|word| !word.is_empty()).collect();
    words.sort_unstable_by_key(|word| Reverse(word.len()));
    words
}

#[cfg(test)]
mod tests {
    use dardo_gate::is_yes_or_no;
    use dardo_lines::buttons::testing::every_word;
    use dardo_lines::buttons::{Name, plain};
    use dardo_lines::testing::line;
    use dardo_speech::{is_mute, is_stop};

    use super::*;
    use crate::phrase::{Situation, in_english_or_spanish, recognize};
    use crate::shortcut::ANYWHERE;
    use crate::{Intent, Last};

    /// What a yes to a question that waits may also be: "weiter" is "go on", and the next song.
    const GOES_ON: [&str; 3] = ["keep going", "next", "play"];
    /// What is written on buttons, and the orders that say the same.
    const ON_BUTTONS: [(&str, &[&str]); 18] = [
        ("Continue", &GOES_ON),
        ("Next", &GOES_ON),
        ("Back", &["previous", "go back"]),
        ("Previous", &["previous", "go back"]),
        ("Try Again", &["again"]),
        ("More", &["again"]),
        ("Close", &["close it"]),
        ("Copy", &["copy"]),
        ("Paste", &["paste"]),
        ("Undo", &["undo"]),
        ("Select All", &["select all"]),
        ("New Tab", &["new tab"]),
        ("Refresh", &["reload the page"]),
        ("Play", &["play"]),
        ("Pause", &["pause"]),
        ("Mute", &["mute"]),
        ("Close Tab", &["close it", "close the tab"]),
        ("Send", &SENDS),
    ];

    /// Every way to say an order that is in the table, as somebody writes it.
    fn every_way() -> Vec<(&'static str, String)> {
        let orders = ROWS.iter().flat_map(|row| &row.orders);
        let ways = orders.flat_map(|(order, patterns)| patterns.iter().map(move |pattern| (*order, ways(pattern))));
        ways.flat_map(|(order, ways)| ways.into_iter().map(move |way| (order, way)))
            .collect()
    }

    /// After nothing, and right after what more can be asked of.
    fn situations() -> Vec<Situation<'static>> {
        let lines = [
            "scroll 640 400 down",
            "press nexttrack",
            "press playpause",
            "press volumeup",
            "type \"hello\"",
        ];
        let lasts = lines.map(|text| Last::of(&line(text), 0.0));
        let lasts = lasts.into_iter().chain([None, Some(Last::stays(0.0))]);
        let in_the_terminal = Situation {
            app: Some("Terminal"),
            ..ANYWHERE
        };
        lasts
            .map(|last| Situation { last, ..ANYWHERE })
            .chain([in_the_terminal])
            .collect()
    }

    #[test]
    fn every_language_has_a_row_with_the_same_orders() {
        let orders = |row: &Row| row.orders.map(|(order, _)| order);
        let languages: Vec<Language> = ANSWERS.iter().map(|row| row.language).collect();
        assert_eq!(ROWS.iter().map(|row| row.language).collect::<Vec<_>>(), languages);
        assert_eq!(TABLE.len(), ROWS.len());
        for row in &ROWS {
            assert_eq!(orders(row), orders(&ROWS[0]), "{:?}", row.language);
        }
        assert_eq!(HashSet::from(orders(&ROWS[0])).len(), ROWS[0].orders.len());
    }

    #[test]
    fn each_of_them_does_something_when_it_is_said_in_english() {
        let situations = situations();
        for (order, _) in ROWS[0].orders {
            let does = |situation| in_english_or_spanish(order, situation).is_some();
            assert!(situations.iter().any(does), "{order}");
        }
    }

    #[test]
    fn a_form_is_read_as_the_first_one() {
        for row in TABLE.iter().map(|row| &row.writing) {
            for (form, first) in &row.forms {
                assert_eq!(
                    row.plain(form),
                    row.plain(first),
                    "“{form}” is a form of another word, too"
                );
            }
        }
    }

    /// So no two rows read one way as two orders, either: then it would be none.
    #[test]
    fn every_way_is_read_as_its_order() {
        let ways = every_way();
        assert!(ways.len() > 6000, "{}", ways.len());
        for (order, way) in ways {
            let read = in_english(&way);
            assert!(
                read.iter().any(|read| read == order),
                "“{way}” is {read:?}, not “{order}”"
            );
        }
    }

    #[test]
    fn a_number_is_the_one_that_they_said() {
        let mut checked = 0;
        for way in TABLE.iter().flat_map(|row| &row.ways) {
            assert_eq!(way.said.contains('3'), way.order.contains('3'), "{}", way.said);
            if way.said.contains('3') {
                for number in ["1", "2", "9"] {
                    let said = way.said.replace('3', number);
                    assert_eq!(in_english(&said), [way.order.replace('3', number)], "{said}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 1000, "{checked}");
    }

    #[test]
    fn a_name_stays_as_they_said_it() {
        let name = "Final Cut Pro";
        for row in &ROWS {
            assert_eq!(row.named.map(|(order, _)| order), ROWS[0].named.map(|(order, _)| order));
            for (order, patterns) in row.named {
                for way in patterns.iter().flat_map(|pattern| ways(pattern)) {
                    let said = way.replace('_', name);
                    assert_eq!(in_english(&said), [order.replace('_', name)], "{said}");
                }
            }
        }
    }

    /// Whoever speaks English or Spanish says some of these words, too.
    #[test]
    fn what_was_an_order_in_english_or_spanish_is_the_same_one() {
        for (_, way) in every_way() {
            let was = in_english_or_spanish(&way, &ANYWHERE);
            // "Open een nieuw tabblad" was an app of that name.
            if was.is_some() && !matches!(was, Some(Intent::Open(_))) {
                assert_eq!(recognize(&way, &ANYWHERE), was, "{way}");
            }
        }
    }

    #[test]
    fn what_answers_a_question_is_no_order() {
        for row in &ANSWERS {
            let cells = [
                row.stop,
                row.cancel,
                row.mute,
                row.yes,
                row.no,
                row.thanks,
                row.please,
                row.before,
                row.fillers,
                row.pays,
                row.yes_to_all,
                row.ask_no_more,
                row.ask_first,
            ];
            for way in cells.iter().flat_map(|cell| cell.split('|')) {
                assert_eq!(in_english(way), Vec::<String>::new(), "“{way}” in {:?}", row.language);
            }
            for way in row.go_on.split('|') {
                let goes_on = |read: &String| GOES_ON.iter().any(|order| read.ends_with(order));
                let read = in_english(way);
                assert!(read.iter().all(goes_on), "“{way}” is {read:?} in {:?}", row.language);
            }
            // A yes to what sends, and the order for it when nothing waits.
            for way in row.sends.split('|') {
                let sends = |read: &String| SENDS.iter().any(|order| read.ends_with(order));
                let read = in_english(way);
                assert!(read.iter().all(sends), "“{way}” is {read:?} in {:?}", row.language);
            }
        }
        for (order, way) in every_way() {
            let answers = is_stop(&way) || is_mute(&way) || is_yes_or_no(&way);
            // "Envíalo" is a yes as well, and a request when nothing waits.
            let may = GOES_ON.contains(&order) || SENDS.contains(&order);
            assert!(!answers || may, "“{way}” is {order}, and an answer");
        }
    }

    /// "閉じて" asks for it. "閉じてる" and "閉じるね" say what somebody is doing.
    #[test]
    fn what_they_are_doing_themselves_is_no_order_in_japanese() {
        let row = ROWS.iter().find(|row| row.language == Language::Japanese).unwrap();
        let ways = row
            .orders
            .iter()
            .flat_map(|(_, patterns)| patterns.iter().flat_map(|pattern| ways(pattern)));
        let forms = row.forms.iter().flat_map(|forms| forms.split('|')).map(String::from);
        let mut checked = 0;
        for way in ways.chain(forms) {
            let theirs: &[&str] = match way.chars().last() {
                Some('て' | 'で') => &["る", "るね"],
                Some('る') => &["ね"],
                _ => &["してる", "するね"],
            };
            for said in theirs.iter().map(|end| format!("{way}{end}")) {
                assert_eq!(in_english(&said), Vec::<String>::new(), "{said}");
                checked += 1;
            }
        }
        assert!(checked > 1000, "{checked}");
    }

    #[test]
    fn a_word_that_is_on_buttons_means_the_same_here() {
        let mut checked = 0;
        for (word, _) in every_word() {
            let is_written_as = |button: &str| {
                let mut names = Language::ALL
                    .iter()
                    .filter_map(|&language| Name::new(word, language, None));
                names.any(|name| name.means(&plain(button)))
            };
            for order in in_english(word) {
                let mut same = ON_BUTTONS.iter().filter(|(_, orders)| orders.contains(&order.as_str()));
                assert!(same.any(|(button, _)| is_written_as(button)), "“{word}” is {order}");
                checked += 1;
            }
        }
        assert!(checked > 200, "{checked}");
    }

    #[test]
    fn what_stands_around_an_order_makes_no_other_of_it() {
        for (said, read) in [
            ("Lauter, lauter!", "louder"),
            ("Okay, lauter.", "okay louder"),
            ("Bitte lauter", "okay louder"),
            ("Okay, etwas lauter bitte.", "louder a bit"),
            ("Dardo, lauter, danke!", "dardo louder"),
            ("Pausa, Dardo.", "pause"),
            ("Lauter, danke, Dardo!", "louder"),
            ("Lauter, Dardo, bitte.", "louder"),
            ("Quoi de neuf dans Dardo ?", "what's new?"),
            ("Kannst du bitte die Musik lauter machen?", "can you louder?"),
            ("Dardo, kannst du lauter machen", "dardo can you louder"),
            ("Euh, alors, onglet suivant s'il te plaît", "next tab"),
            ("Ok, recharge.", "can you reload the page"),
            ("Ok, recharge la page.", "reload the page"),
            ("Dardo, ok, recharge.", "dardo can you reload the page"),
            ("Ok, inviala.", "okay send it"),
            ("音量を下げてくれますか？", "can you quieter?"),
            ("あの、ミュートして", "okay mute"),
            ("음, 볼륨 조금만 줄여 줄래?", "can you quieter a bit?"),
            ("Ein kleines bisschen", "a bit"),
        ] {
            assert_eq!(in_english(said), [read], "{said}");
        }
        assert_eq!(in_english("Zurück"), ["previous", "go back"]);
        for said in [
            "",
            "?",
            "Dardo",
            "Pause Dardo.",
            "Pausa Dardo",
            "lauter Dardo",
            "bitte",
            "\"lauter\"",
            "„lauter“",
            "'zoom in'",
            "lauter\nleiser",
            "lauter und leiser",
            "das war lauter",
            "lauter bitte lauter danke lauter",
            "wo ist der nächste Tab",
        ] {
            assert_eq!(in_english(said), Vec::<String>::new(), "{said}");
        }
    }

    /// Whatever stands around it is cut in one order only, or this would take for ever.
    #[test]
    fn a_long_row_of_courtesies_is_soon_read() {
        let said = format!("{}x{}", "ok hey ".repeat(7), " merci".repeat(8));
        assert!(len(&said) <= LONGEST);
        assert_eq!(in_english(&said), Vec::<String>::new());
    }
}

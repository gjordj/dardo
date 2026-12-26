//! A yes, a no and thanks in the languages that have a row in `dardo_text::answers`, and
//! whether they want to be asked. English and Spanish are in `word_tables`.

use std::sync::LazyLock;

use dardo_text::answers::{ANSWERS, Answers, JA};
use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use regex::{Captures, Regex};

use crate::reading::normalize;
use crate::spoken::{pattern, plain, whole, without_signs};
use crate::word_tables as tables;

/// The English that people mix into every language: "ok, danke", "nein, stop".
const OK: &str = "ok|okay";
const STOP: &str = "stop";
/// They stand beside the thanks in `Answers`.
const HUMS: [&str; 8] = ["うん", "음", "흠", "嗯", "嗯嗯", "ừ", "ừm", "dạ"];

/// Cells of a row.
type Cells = fn(&'static Answers) -> Vec<&'static str>;

/// A yes, whatever it is about.
pub static YES: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![OK, row.yes], beside_a_yes));
/// A yes to something that waits for them.
pub static GOES: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![OK, row.yes, row.go_on], beside_a_yes));
/// A yes that money may go by.
pub static PAYS: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.pays], beside_a_no));
/// A yes to messages that says what goes out.
pub static SENDS: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.sends], beside_a_no));
/// They have done what only they could do.
pub static DONE: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.done], beside_a_no));
/// Neither a yes nor a no.
pub static THANKS: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.thanks], |_| vec![]));
/// Thanks and praise, whatever yes is with it. Whoever only hums, "嗯，好的", thanks nobody.
pub static WITH_THANKS: LazyLock<Rows> = LazyLock::new(|| {
    let thanks: Cells = |row| row.thanks.split('|').filter(|way| !HUMS.contains(way)).collect();
    Rows::of(thanks, beside_a_no)
});
pub static NO: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![STOP, row.stop, row.cancel, row.no], beside_a_no));
/// A no only to a line that waits for them.
pub static ESCAPE: LazyLock<Rows> = LazyLock::new(|| {
    Rows::of(
        |_| vec![tables::ESCAPE, tables::ESCAPE_ELSEWHERE],
        |row| vec![OK, STOP, row.stop, row.cancel, row.no, row.thanks],
    )
});
/// They want no more questions, and nothing else, or a yes: "ja, frag nicht mehr".
static ASKS_NOTHING: LazyLock<Rows> =
    LazyLock::new(|| Rows::of(|row| vec![row.yes_to_all, row.ask_no_more], beside_a_no));

/// All that they said is one "ja", with nothing else that says yes: "Ja.", "ja, sofort". It is
/// a yes only where nobody speaks Spanish.
pub fn says_ja(words: &str) -> bool {
    static JA_ALONE: LazyLock<Regex> = LazyLock::new(|| in_any_row(false, ja, beside_a_no));
    let line = without_signs(&plain(words));
    // More of them are a laugh for anybody, and "já" is Portuguese for "now".
    let is_yes = !line.contains("ja ja") && !normalize(words).contains("já");
    is_yes && JA_ALONE.is_match(&line) && !asks(words)
}

/// All that they said is that it goes out: "oui, envoie-les". Alone it is a request, and a yes only to what sends.
pub fn says_to_send(words: &str) -> bool {
    SENDS.has(&without_signs(&plain(words)), words)
}

/// All that they said is that they want no more questions.
pub fn asks_nothing(words: &str) -> bool {
    ASKS_NOTHING.has(&without_signs(&plain(words)), words)
}

/// They want to be asked before it is done. A sentence is that, or ends with it: "schreib Ana,
/// aber frag mich vorher". So "frag mich erst, wenn du fertig bist" is none.
pub fn asks_first(sentence: &str) -> bool {
    static PLAIN: LazyLock<Regex> = LazyLock::new(|| ends_in_any_row(false));
    static MARKED: LazyLock<Regex> = LazyLock::new(|| ends_in_any_row(true));
    let is_marked = MARKED.is_match(&in_parts(&normalize(sentence)));
    is_marked || PLAIN.is_match(&in_parts(&plain(sentence)))
}

/// What answers a question when nothing else is said with it, all of it in one language.
pub struct Rows {
    plain: Regex,
    /// For the languages that need their marks.
    marked: Regex,
}

impl Rows {
    /// One of the `words` makes it one, whichever of the `others` is with it.
    fn of(words: Cells, others: Cells) -> Rows {
        Rows {
            plain: in_any_row(false, words, others),
            marked: in_any_row(true, words, others),
        }
    }

    /// `line`: the `words` as they are when they are plain, and without signs.
    pub fn has(&self, line: &str, words: &str) -> bool {
        // "Khoan" has no mark to lose.
        let is_marked = || match words.is_ascii() {
            true => self.marked.is_match(line),
            false => self.marked.is_match(&without_signs(&normalize(words))),
        };
        (self.plain.is_match(line) || is_marked()) && !asks(words)
    }
}

/// "はい？" is "pardon?", and so is "Ναι;": a Greek asks with a semicolon.
fn asks(words: &str) -> bool {
    words.contains(['?', '？', '؟', ';', '\u{37e}'])
}

fn ja(row: &'static Answers) -> Vec<&'static str> {
    if row.says_ja { vec![JA] } else { vec![] }
}

fn beside_a_yes(row: &'static Answers) -> Vec<&'static str> {
    [ja(row), vec![row.thanks]].concat()
}

/// And beside what says itself that money goes out, or that something is done.
fn beside_a_no(row: &'static Answers) -> Vec<&'static str> {
    [ja(row), vec![OK, row.yes, row.go_on, row.thanks]].concat()
}

fn in_any_row(needs_marks: bool, words: Cells, others: Cells) -> Regex {
    let rows = ANSWERS
        .iter()
        .filter(|row| row.needs_marks == needs_marks && !words(row).is_empty());
    let rows: Vec<String> = rows.map(|row| in_row(row, &words(row), &others(row))).collect();
    whole(&format!("(?:{})", rows.join("|")))
}

/// Any of the `words`, and nothing but these and the `others` around it.
fn in_row(row: &Answers, words: &[&str], others: &[&str]) -> String {
    let before = ways(row, &[&OPENINGS[..], &HESITATIONS, &[row.before]].concat());
    let words = ways(row, words);
    let others = ways(
        row,
        &[others, &[row.please, row.fillers, "dardo"], &COURTESIES, &MURMURS].concat(),
    );
    let before = format!("(?:{before})*");
    format!("(?:{before}(?:{others}))*{before}(?:{words})(?:{before}(?:{words}|{others}))*")
}

/// Each way to say it, with the space behind it.
fn ways(row: &Answers, cells: &[&str]) -> String {
    let cells = as_it_reads(row, cells);
    if !row.runs_on {
        return format!("(?:{})(?: |$)", cells.replace('-', "[ -]"));
    }
    let ways = cells.split('|').map(|way| {
        // One letter alone may begin another word: "不" is no, and "不错" is not bad.
        let behind = if way.chars().count() == 1 { "(?: |$)" } else { " ?" };
        format!("{}{behind}", way.replace(' ', " ?").replace('-', "[ -]"))
    });
    ways.collect::<Vec<_>>().join("|")
}

fn as_it_reads(row: &Answers, cells: &[&str]) -> String {
    let cells = cells.join("|");
    if row.needs_marks {
        normalize(&cells)
    } else {
        plain(&cells)
    }
}

/// The words, with a tab where they paused. In Arabic "and" is written on to the next word.
fn in_parts(line: &str) -> String {
    static BETWEEN: LazyLock<Regex> = LazyLock::new(|| pattern(r"[^\w'-]+"));
    let between = |signs: &Captures| if signs[0].trim().is_empty() { " " } else { "\t" };
    BETWEEN.replace_all(line, between).trim().replace(" و", "\tو")
}

fn ends_in_any_row(needs_marks: bool) -> Regex {
    let rows = ANSWERS.iter().filter(|row| row.needs_marks == needs_marks);
    let rows: Vec<String> = rows.map(asks_first_in).collect();
    pattern(&format!("(?:{})$", rows.join("|")))
}

fn asks_first_in(row: &Answers) -> String {
    let part = |cells: &[&str]| part(row, cells);
    let (first, me, you, act) = (
        part(&[row.ask_first]),
        part(&[row.ask_me, row.ask_first]),
        part(&[row.before_you]),
        part(&[row.act]),
    );
    let polite = format!("(?:{})*", part(&[&[row.please, "dardo"][..], &COURTESIES].concat()));
    let around = format!("(?:{})*", part(&[row.before, row.please, "dardo"]));
    let behind = [&[row.please, row.fillers, row.thanks, OK, "dardo"][..], &COURTESIES].concat();
    let behind = format!("(?:{})*", part(&behind));
    if row.runs_on {
        // Nobody has to pause before the two halves.
        let begins = format!(r"(?:^|\t|{}){around}", part(&[row.but]));
        return format!(r"(?:{begins}{first}|{act}\S{{0,6}}?\s?{you}{polite}{me}){behind}");
    }
    let begins = format!(r"(?:^|\t|(?:^|\s){}){around}", part(&[row.but, row.before]));
    let before = format!(r"{you}(?:\S+\s){{0,4}}?{act}(?:\S+(?:\s|$)){{0,5}}?");
    format!("{begins}(?:{first}|{me}{polite}{before}|{before}{polite}{me}){behind}")
}

/// Each way to say a part of a sentence, with what is between it and the next one.
fn part(row: &Answers, cells: &[&str]) -> String {
    let (within, behind) = match row.runs_on {
        true => (r"\s?", r"\s?"),
        false => (r"\s", r"(?:\s|$)"),
    };
    let cells = as_it_reads(row, cells).replace('-', r"[\s-]");
    format!("(?:{}){behind}", cells.replace(' ', within))
}

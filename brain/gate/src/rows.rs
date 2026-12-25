//! A yes, a no and thanks in the languages that have a row in `dardo_text::answers`. English
//! and Spanish are in `word_tables`.

use std::sync::LazyLock;

use dardo_text::answers::{ANSWERS, Answers, JA};
use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use regex::Regex;

use crate::reading::normalize;
use crate::spoken::{plain, whole, without_signs};

/// The English that people mix into every language: "ok, danke", "nein, stop".
const OK: &str = "ok|okay";
const STOP: &str = "stop";

/// Cells of a row.
type Cells = fn(&'static Answers) -> Vec<&'static str>;

/// A yes, whatever it is about.
pub static YES: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![OK, row.yes], beside_a_yes));
/// A yes to something that waits for them.
pub static GOES: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![OK, row.yes, row.go_on], beside_a_yes));
/// A yes that money may go by.
pub static PAYS: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.pays], beside_a_no));
/// They have done what only they could do.
pub static DONE: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.done], beside_a_no));
/// Neither a yes nor a no.
pub static THANKS: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![row.thanks], |_| vec![]));
pub static NO: LazyLock<Rows> = LazyLock::new(|| Rows::of(|row| vec![STOP, row.stop, row.cancel, row.no], beside_a_no));

/// All that they said is one "ja", with nothing else that says yes: "Ja.", "ja, sofort". It is
/// a yes only where nobody speaks Spanish.
pub fn says_ja(words: &str) -> bool {
    static JA_ALONE: LazyLock<Regex> = LazyLock::new(|| in_any_row(false, ja, beside_a_no));
    let line = without_signs(&plain(words));
    // More of them are a laugh for anybody, and "já" is Portuguese for "now".
    let is_yes = !line.contains("ja ja") && !normalize(words).contains("já");
    is_yes && JA_ALONE.is_match(&line) && !asks(words)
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
    let cells = cells.join("|");
    let cells = if row.needs_marks {
        normalize(&cells)
    } else {
        plain(&cells)
    };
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

//! Whether what runs in a terminal is through, by the text that its window shows: Claude Code, Codex CLI, or a plain
//! shell. Another such program is another shape in [`stands`].

use dardo_protocol::brain::Stands;
use dardo_text::text::lower;

/// Over the box of Claude Code and under it.
pub const LINE: char = '─';
/// Before what is in the box, and before what was sent.
pub const PROMPT: char = '❯';
pub const ANSWER: char = '⏺';
/// The same in Codex.
const PROMPT_OF_CODEX: char = '›';
/// What Claude Code shows in an empty box while something waits. More may stand after it.
const EMPTY: &str = "Pressuptoeditqueuedmessages";
/// Both show it for as long as they are at work.
const AT_WORK: &str = "esctointerrupt";
/// Before the line of Claude Code that says how long it has been at it, or was.
const SIGNS: [char; 7] = ['✻', '✽', '✶', '✳', '✢', '·', '*'];
/// Before what belongs to an answer, and before an error of Codex.
const MARKS: [char; 4] = [ANSWER, '●', '⎿', '•'];
const ERROR_OF_CODEX: char = '■';
/// How the last words begin when something went wrong and it does not go on.
const ERRORS: [&str; 6] = [
    "API Error",
    "Credit balance is too low",
    "Invalid API key",
    "Claude usage limit reached",
    "You've hit your",
    "You’ve hit your",
];
/// What other programs end a question with, beside a question mark.
const ASKS: [&str; 7] = [
    "[y/n]",
    "[y/n]:",
    "(y/n)",
    "(y/n):",
    "(yes/no)",
    "password:",
    "ok to proceed? (y)",
];
/// A terminal can give all that it has shown for hours. Only the end of it counts, in characters.
const END: usize = 8000;
/// The lines at the end of an answer that can say how it ended, and the most that Codex shows under its prompt.
const LAST: usize = 6;
/// A longer line is no prompt of a shell.
const LONGEST_PROMPT: usize = 200;

/// The end of what a terminal shows, which is enough for all that is here.
pub fn end_of(text: &str) -> &str {
    let text = text.trim_end();
    let start = text.char_indices().rev().nth(END - 1);
    &text[start.map_or(0, |(at, _)| at)..]
}

/// What the program there waits for, if anybody can tell. That it has come to rest is for whoever looks twice.
pub fn stands(text: &str) -> Stands {
    let text = end_of(text);
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let Some(last) = lines.last() else {
        return Stands::Unclear;
    };
    if is_prompt_of_a_shell(last) {
        return Stands::Done;
    }
    let shown = squashed(text);
    if boxed(&shown).is_some() {
        return of_claude_code(&shown, &lines);
    }
    if asked(&shown).is_some() {
        return Stands::Asks;
    }
    if let Some(stands) = of_codex(&lines) {
        return stands;
    }
    let last = lower(last);
    match last.ends_with(['?', '？']) || ASKS.iter().any(|ends| last.ends_with(ends)) {
        true => Stands::Asks,
        false => Stands::Unclear,
    }
}

/// Whether this text, and nothing else, is written where the program takes its next order.
pub fn holds(text: &str, written: &str) -> bool {
    let (text, written) = (end_of(text), squashed(written));
    let shown = squashed(text);
    if written.is_empty() {
        return false;
    }
    if let Some(boxed) = boxed(&shown) {
        return boxed == written;
    }
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    if let Some(at) = prompt_of_codex(&lines) {
        // What stands under it comes after it, and what was there before it would come first.
        let from_there = squashed(&lines[at..].concat());
        return from_there
            .strip_prefix(PROMPT_OF_CODEX)
            .is_some_and(|there| there.starts_with(&written));
    }
    // A long one goes on in the next line.
    (1..=lines.len().min(LAST)).any(|count| {
        let there = squashed(&lines[lines.len() - count..].concat());
        let before = there.strip_suffix(&written);
        before.is_some_and(|before| before.ends_with(['$', '%', '#', '>', PROMPT]))
    })
}

/// Without white space: a program breaks its lines where its window ends.
pub fn squashed(text: &str) -> String {
    text.split_whitespace().collect()
}

/// What is written in the box of Claude Code. `None`: there is no box. `shown`: see [`squashed`].
pub fn boxed(shown: &str) -> Option<&str> {
    let (above, _) = shown.rsplit_once(LINE)?;
    let (_, written) = above.trim_end_matches(LINE).rsplit_once(LINE)?;
    let text = written.strip_prefix(PROMPT)?;
    Some(if text.starts_with(EMPTY) { "" } else { text })
}

/// The question that stands in place of its box, with the mark at what is chosen in it.
pub fn asked(shown: &str) -> Option<&str> {
    let (before, chosen) = shown.rsplit_once(PROMPT)?;
    let start = before.rfind(LINE).map_or(0, |line| line + LINE.len_utf8());
    begins_with_a_number(chosen).then(|| &shown[start..])
}

/// "1. Yes"
fn begins_with_a_number(text: &str) -> bool {
    let number = text.split_once('.').map_or("", |(number, _)| number);
    !number.is_empty() && number.bytes().all(|letter| letter.is_ascii_digit())
}

/// With its box there, which it also has while it is at work.
fn of_claude_code(shown: &str, lines: &[&str]) -> Stands {
    let under_the_box = shown.rsplit_once(LINE).map_or("", |(_, under)| under);
    let is_a_rule = |line: &&str| line.starts_with(LINE);
    let mut rules = (0..lines.len()).rev().filter(|&at| is_a_rule(&lines[at]));
    let over_the_box = rules.nth(1).map_or(&[][..], |rule| &lines[..rule]);
    let last = &over_the_box[over_the_box.len().saturating_sub(LAST)..];
    let is_a_sign = |line: &&&str| line.starts_with(SIGNS);
    // "✻ Moonwalking… (4s)", and "✻ Cooked for 4s" once that is over.
    let is_at_it = last.iter().filter(is_a_sign).any(|line| line.contains('…'));
    match under_the_box.contains(AT_WORK) || is_at_it {
        true => Stands::Working,
        false => how_it_ended(last.iter().filter(|line| !is_a_sign(line))),
    }
}

/// `None`: this is not Codex.
fn of_codex(lines: &[&str]) -> Option<Stands> {
    let at = prompt_of_codex(lines)?;
    let (over_it, there) = lines.split_at(at);
    let last = &over_it[over_it.len().saturating_sub(LAST)..];
    if last.iter().chain(there).any(|line| squashed(line).contains(AT_WORK)) {
        return Some(Stands::Working);
    }
    // Its questions have the mark at what is chosen in them.
    let chosen = there[0].trim_start_matches(PROMPT_OF_CODEX).trim_start();
    Some(match begins_with_a_number(chosen) {
        true => Stands::Asks,
        false => how_it_ended(last.iter()),
    })
}

/// The line where Codex takes the next order.
fn prompt_of_codex(lines: &[&str]) -> Option<usize> {
    let at = lines.iter().rposition(|line| line.starts_with(PROMPT_OF_CODEX))?;
    (lines.len() - at <= LAST).then_some(at)
}

/// By the last lines before the place for the next order.
fn how_it_ended<'a>(last: impl DoubleEndedIterator<Item = &'a &'a str>) -> Stands {
    let is_theirs = |line: &str| line.starts_with([PROMPT, PROMPT_OF_CODEX]);
    let mut answer = last.rev().take_while(|line| !is_theirs(line)).peekable();
    let asks = answer.peek().is_some_and(|line| line.ends_with(['?', '？']));
    let is_an_error = |line: &&str| {
        let says = line.trim_start_matches(MARKS).trim_start();
        line.starts_with(ERROR_OF_CODEX) || ERRORS.iter().any(|error| says.starts_with(error))
    };
    match answer.any(is_an_error) {
        true => Stands::Failed,
        false if asks => Stands::Asks,
        false => Stands::Done,
    }
}

/// With nothing written after it: "me@mac ~ %", "bash-3.2$", "~/code>", "❯".
fn is_prompt_of_a_shell(line: &str) -> bool {
    let mut letters = line.chars();
    let (Some(sign), before) = (letters.next_back(), letters.next_back()) else {
        return false;
    };
    if line.len() > LONGEST_PROMPT {
        return false;
    }
    match sign {
        '$' | '#' | PROMPT => true,
        // "50%" is how far something is.
        '%' => before.is_none_or(char::is_whitespace),
        // Neither "</html>" nor "====>".
        '>' => !line.contains('<') && before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '~' | '/')),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: &str = "────────────────────────────────────────";

    fn claude(above: &str, written: &str, under: &str) -> String {
        format!("❯ fix the tests\n{above}\n{RULE}\n❯\u{a0}{written}\n{RULE}\n  {under}\n\n\n")
    }

    fn codex(above: &str, prompt: &str) -> String {
        format!("› fix the tests\n\n{above}\n\n{prompt}\n\n  gpt-5-codex high · 82% left · ~/code\n")
    }

    const AT_REST: &str = "⏸ manual mode on";
    const BUSY: &str = "⏸ manual mode on · esc to interrupt";
    const ASKS_FOR_A_PERMISSION: &str = "
⏺ Bash(touch hello.txt)
  ⎿  Waiting…
────────────────────────────────────────
 Bash command
 Create an empty file
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 touch hello.txt
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 tab to amend · esc to cancel";

    #[test]
    fn claude_code_is_through_when_its_box_waits_and_nothing_is_at_work() {
        for (above, under, how) in [
            ("⏺ All 12 pass.\n✻ Cooked for 9s · done 11:43 PM", AT_REST, Stands::Done),
            ("⏺ All 12 pass.", "? for shortcuts", Stands::Done),
            ("✻ Moonwalking…", BUSY, Stands::Working),
            // A narrow window cuts the end of a line off.
            ("✽ Moonwalking… (4s)\n  ⎿  Tip: Use /clear", AT_REST, Stands::Working),
            ("⏺ All 12 pass.", BUSY, Stands::Working),
            // It speaks of that.
            ("⏺ Now it says \"esc to interrupt\".", AT_REST, Stands::Done),
            ("⏺ Shall I push it?\n✻ Cooked for 9s", AT_REST, Stands::Asks),
            (
                "  ⎿  API Error: 529 Overloaded\n✻ Cooked for 9s",
                AT_REST,
                Stands::Failed,
            ),
            ("  ⎿  You've hit your limit · resets 3am", AT_REST, Stands::Failed),
        ] {
            assert_eq!(stands(&claude(above, "", under)), how, "{above} {under}");
        }
        assert_eq!(stands(&claude("⏺ Done.", "and then", AT_REST)), Stands::Done);
        // An older error, before what they asked for last.
        let later = "  ⎿  API Error: 529\n❯ again\n⏺ All 12 pass.";
        assert_eq!(stands(&claude(later, "", AT_REST)), Stands::Done);
    }

    #[test]
    fn codex_is_through_when_its_prompt_waits_and_nothing_is_at_work() {
        for (above, prompt, how) in [
            ("• All 12 pass.", "› Ask Codex to do anything", Stands::Done),
            (
                "• Working (12s • esc to interrupt)",
                "› Ask Codex to do anything",
                Stands::Working,
            ),
            ("• Shall I push it?", "› Explain this codebase", Stands::Asks),
            (
                "■ You've hit your usage limit.",
                "› Explain this codebase",
                Stands::Failed,
            ),
            (
                "  Would you like to run the following command?\n  $ touch hello.txt",
                "› 1. Yes, proceed (y)\n  2. No (esc)\n  Press enter to confirm or esc to cancel",
                Stands::Asks,
            ),
        ] {
            assert_eq!(stands(&codex(above, prompt)), how, "{above} {prompt}");
        }
    }

    #[test]
    fn a_question_of_claude_code_is_told_from_its_end() {
        assert_eq!(stands(ASKS_FOR_A_PERMISSION), Stands::Asks);
        let at_no = ASKS_FOR_A_PERMISSION.replace("❯ 1. Yes\n   2. No", "  1. Yes\n ❯ 2. No");
        assert_eq!(stands(&at_no), Stands::Asks);
    }

    #[test]
    fn a_shell_is_through_when_its_prompt_is_back() {
        for prompt in [
            "me@mac code %",
            "me@mac:~/code$",
            "bash-3.2$",
            "root@box:/#",
            "me@mac ~/code>",
            "~/code\n❯",
            "%",
        ] {
            assert_eq!(stands(&format!("ok\n{prompt} \n\n")), Stands::Done, "{prompt}");
        }
        // It was left, and its box is still there above.
        let left = claude("⏺ Bye!", "", BUSY) + "me@mac code %";
        assert_eq!(stands(&left), Stands::Done);
        for at_work in [
            "me@mac code % cargo test",
            "Downloading 50%",
            "[=====>",
            "=====>",
            "</html>",
            "Compiling dardo-lines",
            "",
            "\n\n",
        ] {
            assert_eq!(stands(at_work), Stands::Unclear, "{at_work}");
        }
        for asks in ["Overwrite it? [y/N]", "Password:", "Ok to proceed? (y)", "Which one?"] {
            assert_eq!(stands(asks), Stands::Asks, "{asks}");
        }
    }

    /// Hours of it.
    #[test]
    fn only_the_end_of_a_long_text_counts() {
        let long = "é line of a log\n".repeat(100_000) + &claude("⏺ Done.", "", AT_REST);
        assert_eq!(end_of(&long).chars().count(), END);
        assert_eq!(stands(&long), Stands::Done);
    }

    #[test]
    fn what_was_written_is_there_alone_or_not() {
        let run = "run the tests";
        for (text, is_alone) in [
            (claude("⏺ Done.", run, AT_REST), true),
            (claude("⏺ Done.", "run the\n  tests", AT_REST), true),
            (claude("⏺ Done.", "also run the tests", AT_REST), false),
            (claude("⏺ Done.", "", AT_REST), false),
            (codex("• Done.", "› run the tests"), true),
            (codex("• Done.", "› also run the tests"), false),
            (codex("• Done.", "› Ask Codex to do anything"), false),
            ("me@mac code % run the tests".into(), true),
            ("me@mac code % run\nthe tests".into(), true),
            ("me@mac code % sudo run the tests".into(), false),
            ("me@mac code %".into(), false),
            (ASKS_FOR_A_PERMISSION.into(), false),
        ] {
            assert_eq!(holds(&text, run), is_alone, "{text}");
        }
        assert!(!holds("me@mac code %", " "));
    }
}

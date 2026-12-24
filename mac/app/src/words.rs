//! What the user asked for and what came of it, in words for them: a line such
//! as `click 712 116` on `"Send"` is told as `Clicked "Send"`.

use std::borrow::Cow;
use std::sync::LazyLock;

use dardo_instant::in_words;
use dardo_lines::{drawing, verb_of};
use dardo_protocol::brain::{End, Order, OrderBegan, OrderLine};
use dardo_stage::keys::Keys;
use dardo_text::pattern::{Pattern, group};
use dardo_text::text::squash;
use dardo_text::tongue::Tongue;

use crate::shortcut::caps;

/// What stands after the verb of a line, without what a model puts around it.
static REST: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r"[^A-Za-z_]*[A-Za-z_]*\s*(.*?)`*$"));
/// What a line looks for on the screen.
static LOOKS_FOR: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r#"[^@]*@("(?:[^"\\]|\\.)*"|\(\d+ letters?\))"#));
/// It stands in place of a text that can be a secret.
static COUNT: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r"\((\d+) (letters?)\)"));

/// How the reason ends when a line was denied, and who said no then.
const DENIED: [(&str, &str); 3] = [
    ("(not confirmed)", "you said no"),
    ("(stopped by the user)", "you stopped it"),
    ("(nobody answered)", "you were asked, and did not answer"),
];

/// What a line did with keys, for who sees them as they are on the keyboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyed {
    pub did: &'static str,
    pub keys: Keys,
    /// What it pressed them in, after them. Empty: nobody knows.
    pub there: String,
}

/// What came of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Came {
    Done,
    /// It ran, and the screen was the same after it.
    NothingChanged,
    /// For this reason.
    NotDone(String),
}

/// What they said, on one line.
pub fn said(words: &str) -> String {
    plain(&squash(words))
}

/// What goes on: with the name of whoever asked, when it was another program.
pub fn asks(order: &OrderBegan) -> String {
    of(order.who.as_deref(), said(&order.said))
}

/// The same of one that is over, also when nobody knows what they said.
pub fn asked(order: &Order) -> String {
    let said = match said(&order.said) {
        said if !said.is_empty() => said,
        _ if order.ended == End::Failed => "Not understood".into(),
        _ => "Without words".into(),
    };
    of(order.who.as_deref(), said)
}

fn of(who: Option<&str>, said: String) -> String {
    match who {
        Some(who) => format!("{who}: {said}"),
        None => said,
    }
}

/// As they can be said once more. `None`: they are hidden, or there are none.
pub fn to_say_again(order: &Order) -> Option<&str> {
    let said = order.said.trim();
    let is_there = !said.is_empty() && !COUNT.is_whole(said);
    is_there.then_some(said)
}

pub fn ended(order: &Order) -> &'static str {
    let is_theirs = order.who.is_none();
    match order.ended {
        End::Done if order.did.is_empty() && is_theirs => "It answered you",
        End::Done if order.did.is_empty() => "It answered",
        End::Done => "Done",
        End::Asked if is_theirs => "It asked you something",
        End::Asked => "It asked something",
        End::Silent => "It was for somebody else",
        End::WentOn => "You went on before it was done",
        End::Failed => "It did not work",
        End::ByEsc => "You stopped it with Esc",
        End::ByVoice => "You stopped it by voice",
        End::ByHand => "You stopped it",
        End::Stopped => "It was stopped",
    }
}

/// `None`: nobody said it.
pub fn why(order: &Order) -> Option<String> {
    order.why.as_deref().map(plain)
}

/// `None`: it used none, or it is hidden which. [`did`] says it then.
pub fn keyed(OrderLine { line, on, .. }: &OrderLine) -> Option<Keyed> {
    let (verb, rest) = parts(line);
    let did = with_keys(&verb)?;
    let there = on.as_ref().filter(|_| verb == "press");
    Some(Keyed {
        did,
        keys: Keys::Together(caps(rest)?),
        there: there.map(|on| plain(&format!("in {on}"))).unwrap_or_default(),
    })
}

fn with_keys(verb: &str) -> Option<&'static str> {
    match verb {
        "press" => Some("Pressed"),
        "hold" => Some("Held"),
        "release" => Some("Let go of"),
        _ => None,
    }
}

/// The verb of a line, and the rest of it.
fn parts(line: &str) -> (String, &str) {
    let rest = REST.at_start(line).map_or("", |found| group(&found, 1));
    (verb_of(line).unwrap_or_default(), rest)
}

pub fn did(OrderLine { line, wrote, on, .. }: &OrderLine) -> String {
    let (verb, rest) = parts(line);
    let to = |did: &str| {
        let it = on.as_deref().or_else(|| looks_for(wrote.as_ref().unwrap_or(line)));
        it.map_or_else(|| did.into(), |it| format!("{did} {it}"))
    };
    let into = |did: &str| {
        let on = on.iter().map(|on| format!(" in {on}")).collect::<String>();
        format!("{did} {rest}{on}")
    };
    let at = |did: &str| format!("{did} {}", on.as_deref().unwrap_or("something"));
    let told = match &*verb {
        "click" => to("Clicked"),
        "double" => to("Double-clicked"),
        "press" if rest.starts_with(['#', '@']) => to("Clicked"),
        "type" => into("Typed"),
        "focus" => to("Went to"),
        "tab" if rest == "last" => "Went to the last tab of the terminal".into(),
        "tab" if rest.parse::<u8>().is_ok() => format!("Went to tab {rest} of the terminal"),
        "tab" => format!("Went to {rest}"),
        "open" => match rest.strip_suffix("\" to read") {
            Some(page) => format!("Looked at {}", page.trim_matches('"')),
            None => format!("Opened {}", rest.trim_matches('"')),
        },
        "cancel" => "Cancelled what an app asked".into(),
        "drag" => "Dragged".into(),
        "move" => "Moved the pointer".into(),
        "scroll" => "Scrolled".into(),
        "copy" => "Copied a picture".into(),
        "wait" => "Waited".into(),
        "inspect" => "Looked closer".into(),
        "show" => "Gave you time to look".into(),
        "stop" => "Stopped what went on".into(),
        "tasks" => "Looked at your list".into(),
        "plan" => format!("Made a list of {rest}"),
        "tick" => "Crossed one off the list".into(),
        "say" => format!("Told you something: {rest}"),
        "done" => format!("Said that it was done: {rest}"),
        "note" => format!("Took a note: {rest}"),
        "task" => format!("Put it on your list: {rest}"),
        "untask" => format!("Took it off your list: {rest}"),
        "remember" => format!("Remembered something: {rest}"),
        "forget" => format!("Forgot something: {rest}"),
        "delegate" => format!("Began a task in the background: {rest}"),
        "learn" => format!("Learned a word: {rest}"),
        "unlearn" => format!("Forgot a word: {rest}"),
        "shortcut" => "Changed your shortcuts".into(),
        "answer" => "Answered".into(),
        "point" => at("Pointed at"),
        "box" | "highlight" => at("Highlighted"),
        "circle" | "ellipse" => at("Circled"),
        "label" | "text" | "card" => "Wrote something on the screen".into(),
        "erase" => "Erased a drawing".into(),
        "report" => "Wrote a report on GitHub, for you to send".into(),
        "clear" => "Cleared the drawings".into(),
        verb if drawing::draws(verb) => "Drew something on the screen".into(),
        verb => match with_keys(verb) {
            Some(did) if verb == "press" => into(did),
            Some(did) => format!("{did} {}", held(rest)),
            None => format!("Wrote what is no command: {line}"),
        },
    };
    plain(&told)
}

fn looks_for(line: &str) -> Option<&str> {
    LOOKS_FOR.at_start(line).map(|found| group(&found, 1))
}

fn held(it: &str) -> &str {
    match it {
        "all" => "everything",
        it if it.starts_with("mouse") => "the mouse button",
        it => it,
    }
}

pub fn came(line: &OrderLine) -> Came {
    match &*line.how {
        OrderLine::OK => Came::Done,
        OrderLine::NOTHING_CHANGED => Came::NothingChanged,
        how => Came::NotDone(plain(&why_not(how))),
    }
}

/// Why it did not work, beside a line as it was written. `None`: that says it
/// already.
pub fn explained(line: &OrderLine) -> Option<String> {
    match came(line) {
        Came::NotDone(why) => Some(why).filter(|why| !plain(&line.how).contains(&**why)),
        Came::Done | Came::NothingChanged => None,
    }
}

/// It is written for a model.
fn why_not(how: &str) -> Cow<'_, str> {
    let (kind, why) = how.split_once(": ").unwrap_or_default();
    match kind {
        "error" => in_words(why, Tongue::English),
        "denied" => match DENIED.iter().find(|(end, _)| why.ends_with(end)) {
            Some((_, who)) => (*who).into(),
            None => format!("it may not do that: {why}").into(),
        },
        "not run" if why.starts_with("the user was asked") => "you were asked, and said something else".into(),
        "not run" | "skipped" => why.into(),
        _ => how.into(),
    }
}

/// `(7 letters)` is "7 hidden letters".
pub(crate) fn plain(text: &str) -> String {
    COUNT.replace(text, |count| format!("{} hidden {}", group(count, 1), group(count, 2)))
}

#[cfg(test)]
mod tests {
    use dardo_protocol::brain::By;

    use super::*;

    fn line(line: &str, on: Option<&str>, how: &str) -> OrderLine {
        OrderLine {
            line: line.into(),
            wrote: None,
            on: on.map(String::from),
            how: how.into(),
            after_ms: 400,
            seen: None,
        }
    }

    fn order(said: &str, ended: End) -> Order {
        Order {
            at: 0.0,
            said: said.into(),
            by: By::Voice,
            who: None,
            app: None,
            did: vec![],
            ended,
            why: None,
            took_ms: 900,
        }
    }

    #[test]
    fn a_line_is_told_as_what_was_done() {
        let save = Some("\"Save\"");
        for (written, on, told) in [
            ("click 712 116", None, "Clicked"),
            ("- `click 712 116 right`", save, "Clicked \"Save\""),
            (
                "click 712 116",
                Some("the button in \"Mail\""),
                "Clicked the button in \"Mail\"",
            ),
            ("click @\"Send it\" right", None, "Clicked \"Send it\""),
            ("press #1", save, "Clicked \"Save\""),
            ("press @\"Send\"", None, "Clicked \"Send\""),
            ("double 1 2", save, "Double-clicked \"Save\""),
            ("focus #1", save, "Went to \"Save\""),
            ("press cmd+shift+t", None, "Pressed cmd+shift+t"),
            ("press return", Some("\"Message\""), "Pressed return in \"Message\""),
            ("hold shift", None, "Held shift"),
            ("hold mouse right", None, "Held the mouse button"),
            ("release mouse", None, "Let go of the mouse button"),
            ("release all", None, "Let go of everything"),
            ("open \"Notes\"", None, "Opened Notes"),
            (
                "open \"https://example.com\" to read",
                None,
                "Looked at https://example.com",
            ),
            ("tab \"Audio\"", None, "Went to \"Audio\""),
            ("- `tab 3`", None, "Went to tab 3 of the terminal"),
            ("tab last", None, "Went to the last tab of the terminal"),
            ("cancel", None, "Cancelled what an app asked"),
            ("cancel any", None, "Cancelled what an app asked"),
            ("scroll 640 212 down 3", save, "Scrolled"),
            ("wait 300", None, "Waited"),
            ("tasks", None, "Looked at your list"),
            ("plan 3", None, "Made a list of 3"),
            ("tick", None, "Crossed one off the list"),
            ("point", None, "Pointed at something"),
            ("circle", save, "Circled \"Save\""),
            ("highlight", None, "Highlighted something"),
            ("label", save, "Wrote something on the screen"),
            ("arrow", None, "Drew something on the screen"),
            ("answer", None, "Answered"),
            ("shortcut (15 letters)", None, "Changed your shortcuts"),
            ("erase", None, "Erased a drawing"),
            ("clear", None, "Cleared the drawings"),
            ("report", None, "Wrote a report on GitHub, for you to send"),
        ] {
            assert_eq!(did(&line(written, on, "ok")), told, "{written}");
        }
    }

    #[test]
    fn keys_are_told_as_they_are_on_the_keyboard() {
        let read = |line: &OrderLine| {
            let Keyed { did, keys, there } = keyed(line)?;
            Some((did, keys.words(), there))
        };
        for (written, on, told) in [
            ("press cmd+shift+t", None, Some(("Pressed", "shift, command and T", ""))),
            (
                "- `press return`",
                Some("\"Message\""),
                Some(("Pressed", "return", "in \"Message\"")),
            ),
            (
                "press return",
                Some("(1 letter)"),
                Some(("Pressed", "return", "in 1 hidden letter")),
            ),
            ("hold shift", Some("\"Message\""), Some(("Held", "shift", ""))),
            ("release shift", None, Some(("Let go of", "shift", ""))),
            // It clicks.
            ("press #1", Some("\"Save\""), None),
            ("press @\"Send\"", None, None),
            ("press (1 letter)", None, None),
            ("hold mouse right", None, None),
            ("release all", None, None),
            ("type (7 letters)", None, None),
        ] {
            let told = told.map(|(did, keys, there)| (did, keys.to_owned(), there.to_owned()));
            assert_eq!(read(&line(written, on, "ok")), told, "{written}");
        }
    }

    #[test]
    fn it_says_what_was_there_or_else_what_it_looked_for() {
        for (on, told) in [
            (Some("cell \"Pau\""), "Clicked cell \"Pau\""),
            // The app has no name for it.
            (None, "Clicked \"Ana\""),
        ] {
            let line = OrderLine {
                wrote: Some("click @\"Ana\"".into()),
                ..line("click 712 116", on, "ok")
            };
            assert_eq!(did(&line), told);
        }
    }

    #[test]
    fn a_text_that_is_not_kept_is_said_to_be_hidden() {
        for (written, on, told) in [
            ("type (7 letters)", None, "Typed 7 hidden letters"),
            (
                "type (12 letters)",
                Some("\"Message\""),
                "Typed 12 hidden letters in \"Message\"",
            ),
            ("press (1 letter)", None, "Pressed 1 hidden letter"),
            ("click @(1 letter)", None, "Clicked 1 hidden letter"),
            ("click 1 2", Some("(1 letter)"), "Clicked 1 hidden letter"),
            ("say (16 letters)", None, "Told you something: 16 hidden letters"),
            (
                "delegate (7 letters)",
                None,
                "Began a task in the background: 7 hidden letters",
            ),
            ("remember (14 letters)", None, "Remembered something: 14 hidden letters"),
            ("forget (4 letters)", None, "Forgot something: 4 hidden letters"),
            ("(9 letters)", None, "Wrote what is no command: 9 hidden letters"),
        ] {
            assert_eq!(did(&line(written, on, "ok")), told, "{written}");
        }
        let hidden = order("(22 letters)", End::Done);
        assert_eq!((&*asked(&hidden), to_say_again(&hidden)), ("22 hidden letters", None));
        let failed = Order {
            why: Some("“(22 letters)” did not run: no app or folder by that name".into()),
            ..order("(22 letters)", End::Failed)
        };
        let told = why(&failed).unwrap();
        assert_eq!(told, "“22 hidden letters” did not run: no app or folder by that name");
    }

    #[test]
    fn what_did_not_run_says_why() {
        for (how, told) in [
            ("error: no_echo", "the terminal does not show the text"),
            ("error: bad_command: scroll needs a number", "scroll needs a number"),
            (
                "error: cannot type (7 letters) here",
                "cannot type 7 hidden letters here",
            ),
            ("denied: risk 0.80 (not confirmed)", "you said no"),
            ("denied: it sends (stopped by the user)", "you stopped it"),
            (
                "denied: it sends (nobody answered)",
                "you were asked, and did not answer",
            ),
            (
                "denied: dangerous shell text",
                "it may not do that: dangerous shell text",
            ),
            (
                "not run: the user was asked about it, and said this instead: \"wait\"",
                "you were asked, and said something else",
            ),
            (
                "not run: the one before it did not finish",
                "the one before it did not finish",
            ),
            ("skipped: interrupted", "interrupted"),
            ("could not find \"Send\" on screen", "could not find \"Send\" on screen"),
        ] {
            assert_eq!(came(&line("click 1 2", None, how)), Came::NotDone(told.into()), "{how}");
        }
        assert_eq!(came(&line("click 1 2", None, "ok")), Came::Done);
        assert_eq!(came(&line("click 1 2", None, "nothing changed")), Came::NothingChanged);
    }

    #[test]
    fn beside_a_line_as_it_was_written_only_what_that_does_not_say_is_explained() {
        for (how, told) in [
            ("ok", None),
            ("nothing changed", None),
            ("error: no_echo", Some("the terminal does not show the text")),
            ("denied: risk 0.80 (not confirmed)", Some("you said no")),
            ("error: bad_command: scroll needs a number", None),
            ("error: cannot type (7 letters) here", None),
            ("could not find \"Send\" on screen", None),
        ] {
            assert_eq!(explained(&line("click 1 2", None, how)).as_deref(), told, "{how}");
        }
    }

    #[test]
    fn what_another_program_asked_for_says_which_one() {
        let who = Some("Claude Code".to_owned());
        let began = OrderBegan {
            at: 0.0,
            said: "open the\nbudget".into(),
            who: who.clone(),
        };
        assert_eq!(asks(&began), "Claude Code: open the budget");
        assert_eq!(asks(&OrderBegan { who: None, ..began }), "open the budget");
        for (how, told) in [
            (End::Done, "It answered"),
            (End::Asked, "It asked something"),
            // It was the user who did.
            (End::ByEsc, "You stopped it with Esc"),
            (End::WentOn, "You went on before it was done"),
        ] {
            let order = Order {
                who: who.clone(),
                ..order("open the budget", how)
            };
            assert_eq!((&*asked(&order), ended(&order)), ("Claude Code: open the budget", told));
        }
    }

    #[test]
    fn an_order_is_one_line_in_their_words() {
        let notes = order(" Open Notes\n and write ", End::Done);
        assert_eq!(asked(&notes), "Open Notes and write");
        assert_eq!(to_say_again(&notes), Some("Open Notes\n and write"));
        for (ended, told) in [(End::Failed, "Not understood"), (End::ByEsc, "Without words")] {
            let silent = order("", ended);
            assert_eq!((&*asked(&silent), to_say_again(&silent)), (told, None));
        }
        assert_eq!(ended(&order("What time is it?", End::Done)), "It answered you");
        let did = vec![line("press tab", None, "ok")];
        let done = Order {
            did,
            ..order("next tab", End::Done)
        };
        assert_eq!(ended(&done), "Done");
    }
}

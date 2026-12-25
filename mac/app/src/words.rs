//! What the user asked for and what came of it, in words for them: a line such
//! as `click 712 116` on `"Send"` is told as `Clicked "Send"`.

use std::borrow::Cow;
use std::sync::LazyLock;

use dardo_instant::in_words;
use dardo_language::orders::{Did, Texts, Why};
use dardo_language::{Language, texts};
use dardo_lines::{drawing, verb_of};
use dardo_protocol::brain::{End, Order, OrderBegan, OrderLine};
use dardo_stage::keys::Keys;
use dardo_text::pattern::{Pattern, group};
use dardo_text::text::squash;

use crate::shortcut::caps;
use crate::tongue::of_a_reader;

/// What stands after the verb of a line, without what a model puts around it.
static REST: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r"[^A-Za-z_]*[A-Za-z_]*\s*(.*?)`*$"));
/// What a line looks for on the screen.
static LOOKS_FOR: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r#"[^@]*@("(?:[^"\\]|\\.)*"|\(\d+ letters?\))"#));
/// It stands in place of a text that can be a secret.
static COUNT: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(r"\((\d+) letters?\)"));

type Says = fn(&Why) -> &'static str;

/// How the reason ends when a line was denied, and who said no then.
const DENIED: [(&str, Says); 3] = [
    ("(not confirmed)", |why| why.you_said_no),
    ("(stopped by the user)", |why| why.you_stopped_it),
    ("(nobody answered)", |why| why.you_did_not_answer),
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

fn orders(reads: Option<Language>) -> &'static Texts {
    &texts(reads).orders
}

/// What they said, on one line. `reads`: the language of who reads it.
fn said(words: &str, texts: &Texts) -> String {
    plain(&squash(words), texts)
}

/// What goes on: with the name of whoever asked, when it was another program.
pub fn asks(order: &OrderBegan, reads: Option<Language>) -> String {
    let texts = orders(reads);
    of(order.who.as_deref(), said(&order.said, texts), texts)
}

/// The same of one that is over, also when nobody knows what they said.
pub fn asked(order: &Order, reads: Option<Language>) -> String {
    let texts = orders(reads);
    let said = match said(&order.said, texts) {
        said if !said.is_empty() => said,
        _ if order.ended == End::Failed => texts.not_understood.into(),
        _ => texts.without_words.into(),
    };
    of(order.who.as_deref(), said, texts)
}

fn of(who: Option<&str>, said: String, texts: &Texts) -> String {
    match who {
        Some(who) => (texts.who_said)(who, &said),
        None => said,
    }
}

/// As they can be said once more. `None`: they are hidden, or there are none.
pub fn to_say_again(order: &Order) -> Option<&str> {
    let said = order.said.trim();
    let is_there = !said.is_empty() && !COUNT.is_whole(said);
    is_there.then_some(said)
}

pub fn ended(order: &Order, reads: Option<Language>) -> &'static str {
    let is_theirs = order.who.is_none();
    let ended = &orders(reads).ended;
    match order.ended {
        End::Done if order.did.is_empty() && is_theirs => ended.answered_you,
        End::Done if order.did.is_empty() => ended.answered,
        End::Done => ended.done,
        End::Asked if is_theirs => ended.asked_you,
        End::Asked => ended.asked,
        End::Silent => ended.for_somebody_else,
        End::WentOn => ended.went_on,
        End::Failed => ended.failed,
        End::ByEsc => ended.by_esc,
        End::ByVoice => ended.by_voice,
        End::ByHand => ended.by_hand,
        End::Stopped => ended.stopped,
    }
}

/// `None`: nobody said it.
pub fn why(order: &Order, reads: Option<Language>) -> Option<String> {
    order.why.as_deref().map(|why| plain(why, orders(reads)))
}

/// `None`: it used none, or it is hidden which. [`did`] says it then.
pub fn keyed(OrderLine { line, on, .. }: &OrderLine, reads: Option<Language>) -> Option<Keyed> {
    let texts = orders(reads);
    let (verb, rest) = parts(line);
    let did = match &*verb {
        "press" => texts.did.pressed,
        "hold" => texts.did.held,
        "release" => texts.did.let_go,
        _ => return None,
    };
    let there = on.as_ref().filter(|_| verb == "press");
    Some(Keyed {
        did,
        keys: Keys::Together(caps(rest, &dardo_language::texts(reads).keys.names)?),
        there: there.map(|on| plain(&(texts.did.there)(on), texts)).unwrap_or_default(),
    })
}

/// The verb of a line, and the rest of it.
fn parts(line: &str) -> (String, &str) {
    let rest = REST.at_start(line).map_or("", |found| group(&found, 1));
    (verb_of(line).unwrap_or_default(), rest)
}

pub fn did(OrderLine { line, wrote, on, .. }: &OrderLine, reads: Option<Language>) -> String {
    let texts = orders(reads);
    let did = &texts.did;
    let (verb, rest) = parts(line);
    let on = on.as_deref();
    // Of who sees no name of it: what the line looked for.
    let it = || on.or_else(|| looks_for(wrote.as_ref().unwrap_or(line)));
    let told = match &*verb {
        "click" => (did.clicked)(it()),
        "double" => (did.double_clicked)(it()),
        "press" if rest.starts_with(['#', '@']) => (did.clicked)(it()),
        "press" => (did.pressed_hidden)(rest, on),
        "hold" => (did.held_it)(held(rest, did)),
        "release" => (did.let_go_of_it)(held(rest, did)),
        "type" => (did.typed)(rest, on),
        "focus" => (did.went_to)(it()),
        "tab" if rest == "last" => did.last_tab.into(),
        "tab" if rest.parse::<u8>().is_ok() => (did.numbered_tab)(rest),
        "tab" => (did.went_to)(Some(rest)),
        "choose" => (did.chose)(rest),
        "open" => match rest.strip_suffix("\" to read") {
            Some(page) => (did.looked_at)(page.trim_matches('"')),
            None => (did.opened)(rest.trim_matches('"')),
        },
        "cancel" => did.cancelled.into(),
        "drag" => did.dragged.into(),
        "move" => did.moved.into(),
        "scroll" => did.scrolled.into(),
        "copy" => did.copied.into(),
        "wait" => did.waited.into(),
        "inspect" => did.looked_closer.into(),
        "show" => did.gave_time.into(),
        "stop" => did.stopped.into(),
        "tasks" => did.looked_at_your_list.into(),
        "plan" | "messages" => (did.made_a_list)(rest),
        "tick" => did.crossed_off.into(),
        "skip" => did.skipped_one.into(),
        "failed" => did.one_did_not_work.into(),
        "say" => (did.told_you)(rest),
        "done" => (did.said_done)(rest),
        "note" => (did.noted)(rest),
        "task" => (did.put_on_your_list)(rest),
        "untask" => (did.took_off_your_list)(rest),
        "remember" => (did.remembered)(rest),
        "forget" => (did.forgot_it)(rest),
        "delegate" => (did.began_a_task)(rest),
        "learn" => (did.learned)(rest),
        "unlearn" => (did.forgot)(rest),
        "shortcut" => did.changed_your_shortcuts.into(),
        "answer" => did.answered.into(),
        "point" => (did.pointed_at)(on),
        "box" | "highlight" => (did.highlighted)(on),
        "circle" | "ellipse" => (did.circled)(on),
        "label" | "text" | "card" => did.wrote.into(),
        "erase" => did.erased.into(),
        "report" => did.reported.into(),
        "clear" => did.cleared.into(),
        verb if drawing::draws(verb) => did.drew.into(),
        _ => (did.no_command)(line),
    };
    plain(&told, texts)
}

fn looks_for(line: &str) -> Option<&str> {
    LOOKS_FOR.at_start(line).map(|found| group(&found, 1))
}

fn held<'a>(it: &'a str, did: &Did) -> &'a str {
    match it {
        "all" => did.everything,
        it if it.starts_with("mouse") => did.mouse_button,
        it => it,
    }
}

pub fn came(line: &OrderLine, reads: Option<Language>) -> Came {
    match &*line.how {
        OrderLine::OK => Came::Done,
        OrderLine::NOTHING_CHANGED => Came::NothingChanged,
        how => Came::NotDone(plain(&why_not(how, reads), orders(reads))),
    }
}

/// Why it did not work, beside a line as it was written. `None`: that says it
/// already.
pub fn explained(line: &OrderLine, reads: Option<Language>) -> Option<String> {
    match came(line, reads) {
        Came::NotDone(why) => Some(why).filter(|why| !plain(&line.how, orders(reads)).contains(&**why)),
        Came::Done | Came::NothingChanged => None,
    }
}

/// It is written for a model.
fn why_not(how: &str, reads: Option<Language>) -> Cow<'_, str> {
    let texts = &orders(reads).why;
    let (kind, why) = how.split_once(": ").unwrap_or_default();
    match kind {
        "error" => in_words(why, of_a_reader(reads)),
        "denied" => match DENIED.iter().find(|(end, _)| why.ends_with(end)) {
            Some((_, who)) => who(texts).into(),
            None => (texts.may_not)(why).into(),
        },
        "not run" if why.starts_with("the user was asked") => texts.you_said_something_else.into(),
        "not run" | "skipped" => why.into(),
        _ => how.into(),
    }
}

/// `(7 letters)` is "7 hidden letters".
pub(crate) fn plain(text: &str, texts: &Texts) -> String {
    COUNT.replace(text, |count| (texts.hidden)(group(count, 1)))
}

#[cfg(test)]
mod tests {
    use dardo_protocol::brain::By;

    use super::*;

    const ENGLISH: Option<Language> = Some(Language::English);
    const SPANISH: Option<Language> = Some(Language::Spanish);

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
            ("choose \"File > Save\"", None, "Chose \"File > Save\""),
            ("- `tab 3`", None, "Went to tab 3 of the terminal"),
            ("tab last", None, "Went to the last tab of the terminal"),
            ("cancel", None, "Cancelled what an app asked"),
            ("cancel any", None, "Cancelled what an app asked"),
            ("scroll 640 212 down 3", save, "Scrolled"),
            ("wait 300", None, "Waited"),
            ("tasks", None, "Looked at your list"),
            ("plan 3", None, "Made a list of 3"),
            ("messages 4", None, "Made a list of 4"),
            ("tick", None, "Crossed one off the list"),
            ("skip 12", None, "Skipped one of the list"),
            ("failed 7", None, "Could not do one of the list"),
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
            assert_eq!(did(&line(written, on, "ok"), ENGLISH), told, "{written}");
        }
    }

    #[test]
    fn keys_are_told_as_they_are_on_the_keyboard() {
        let read = |line: &OrderLine| {
            let Keyed { did, keys, there } = keyed(line, ENGLISH)?;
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
            assert_eq!(did(&line, ENGLISH), told);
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
            ("remember (14 letters)", None, "Will remember it: 14 hidden letters"),
            ("forget (4 letters)", None, "Forgot it: 4 hidden letters"),
            ("(9 letters)", None, "Wrote what is no command: 9 hidden letters"),
        ] {
            assert_eq!(did(&line(written, on, "ok"), ENGLISH), told, "{written}");
        }
        let hidden = order("(22 letters)", End::Done);
        assert_eq!(
            (&*asked(&hidden, ENGLISH), to_say_again(&hidden)),
            ("22 hidden letters", None)
        );
        let failed = Order {
            why: Some("“(22 letters)” did not run: no app or folder by that name".into()),
            ..order("(22 letters)", End::Failed)
        };
        let told = why(&failed, ENGLISH).unwrap();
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
            let came = came(&line("click 1 2", None, how), ENGLISH);
            assert_eq!(came, Came::NotDone(told.into()), "{how}");
        }
        assert_eq!(came(&line("click 1 2", None, "ok"), ENGLISH), Came::Done);
        let nothing = line("click 1 2", None, "nothing changed");
        assert_eq!(came(&nothing, ENGLISH), Came::NothingChanged);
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
            let explained = explained(&line("click 1 2", None, how), ENGLISH);
            assert_eq!(explained.as_deref(), told, "{how}");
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
        assert_eq!(asks(&began, ENGLISH), "Claude Code: open the budget");
        assert_eq!(asks(&OrderBegan { who: None, ..began }, ENGLISH), "open the budget");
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
            let read = (asked(&order, ENGLISH), ended(&order, ENGLISH));
            assert_eq!(read, ("Claude Code: open the budget".to_owned(), told));
        }
    }

    #[test]
    fn an_order_is_one_line_in_their_words() {
        let notes = order(" Open Notes\n and write ", End::Done);
        assert_eq!(asked(&notes, ENGLISH), "Open Notes and write");
        assert_eq!(to_say_again(&notes), Some("Open Notes\n and write"));
        for (ended, told) in [(End::Failed, "Not understood"), (End::ByEsc, "Without words")] {
            let silent = order("", ended);
            assert_eq!((&*asked(&silent, ENGLISH), to_say_again(&silent)), (told, None));
        }
        assert_eq!(ended(&order("What time is it?", End::Done), ENGLISH), "It answered you");
        let did = vec![line("press tab", None, "ok")];
        let done = Order {
            did,
            ..order("next tab", End::Done)
        };
        assert_eq!(ended(&done, ENGLISH), "Done");
    }

    #[test]
    fn who_reads_spanish_reads_it_in_spanish() {
        let send = Some("\"Enviar\"");
        for (written, on, told) in [
            ("click 712 116", None, "Hizo clic"),
            ("click 712 116", send, "Hizo clic en \"Enviar\""),
            ("focus #1", None, "Fue a algo"),
            (
                "type (7 letters)",
                Some("\"Nota\""),
                "Escribió 7 letras ocultas en \"Nota\"",
            ),
            ("type (1 letter)", None, "Escribió 1 letra oculta"),
            ("press (1 letter)", None, "Pulsó 1 letra oculta"),
            ("release all", None, "Soltó todo"),
            ("hold mouse right", None, "Mantuvo pulsado el botón del ratón"),
            ("open \"Notas\"", None, "Abrió Notas"),
            ("point", None, "Señaló algo"),
            ("tab 3", None, "Fue a la pestaña 3 del terminal"),
        ] {
            assert_eq!(did(&line(written, on, "ok"), SPANISH), told, "{written}");
        }
        let keyed = keyed(&line("press cmd+space", send, "ok"), SPANISH).unwrap();
        assert_eq!((keyed.did, &*keyed.there), ("Pulsó", "en \"Enviar\""));
        let Keys::Together(caps) = &keyed.keys else {
            panic!("both at once");
        };
        assert_eq!(
            caps.iter().map(|cap| &*cap.name).collect::<Vec<_>>(),
            ["comando", "espacio"]
        );

        for (how, told) in [
            ("denied: risk 0.80 (not confirmed)", "dijiste que no"),
            ("error: no_echo", "el terminal no muestra el texto"),
        ] {
            let came = came(&line("click 1 2", None, how), SPANISH);
            assert_eq!(came, Came::NotDone(told.into()), "{how}");
        }
        let failed = order("", End::Failed);
        let read = (asked(&failed, SPANISH), ended(&failed, SPANISH));
        assert_eq!(read, ("No se entendió".to_owned(), "No funcionó"));
    }
}

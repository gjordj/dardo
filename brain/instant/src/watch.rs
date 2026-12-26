//! "Tell me when the second tab is done", "watch this session", "when it is done,
//! tell it to run the tests", and how people ask what is watched and end it.
//!
//! All of it has to be that order: "tell me when dinner is ready" and "tell me when
//! the download is done" are for the model.

use dardo_lines::{Nth, Tab};
use dardo_text::text::strip;

use crate::pattern::fits_any;
use crate::said::{Ends, Word, words};
use crate::tab::{counted, is_no_name, placed};
use crate::words::{quoted, without_courtesies};

#[derive(Debug, Clone, PartialEq)]
pub enum Watch {
    Start {
        /// `None`: the one that they have in front.
        which: Option<Tab>,
        /// What to tell the program there once it is done.
        then: Option<String>,
    },
    /// `None`: nothing is watched any more. Else that of this name.
    Stop(Option<String>),
    /// What is watched?
    List,
}

const TELL_ME_WHEN: [&str; 7] = [
    "tell|warn|notify|alert|ping me when|once|if",
    "tell|warn|notify|alert|ping me as soon as",
    "let me know when|once|if",
    "let me know as soon as",
    "avisame|dime|avisa cuando|si",
    "avisame|dime|avisa en cuanto",
    "me avisas|dices cuando|si",
];
const TELL_ME: [&str; 3] = ["tell|warn|notify|alert|ping me", "let me know", "avisame|dime|avisa"];
const WHEN: [&str; 4] = ["when|once", "as soon as", "cuando", "en cuanto"];
const WATCH: [&str; 4] = [
    "watch|monitor",
    "keep an eye on",
    "vigila|vigilame|monitoriza [a]",
    "echa|echale un ojo a",
];
const AND: [&str; 1] = ["and|or|then|y|o|e|luego|entonces [then|luego|entonces]"];
/// Before how it ends, when they say that twice: "or when it asks something".
const AGAIN: [&str; 1] = ["[when|if|once|cuando|si] [it|that]"];
const IS_THROUGH: [&str; 19] = [
    "[is|has] [all] done|finished|ready|through|over|idle|free|ended|stopped|completed",
    "[is|has] done|finished working|running",
    "finishes|ends|stops|completes|fails|breaks",
    "asks|needs|wants [me] [for] [something|anything|input|permission]",
    "asks|needs|wants [me] a|an question|answer",
    "is asking [me] [for] [something|anything|input|permission]",
    "is asking [me] a question",
    "has a question [for me]",
    "is waiting|stuck [for] [me|input]",
    "has|shows|gets an error",
    "[ya] termine|acabe|finalice|falle|pare",
    "[ya] termina|acaba|finaliza|falla|para",
    "[ya] ha|haya terminado|acabado|finalizado|fallado",
    "[ya] esta|está|este lista|listo|terminada|terminado|acabada|acabado",
    "[me] pregunte|pregunta [algo]",
    "[me] pida|pide|necesite|necesita [algo|permiso]",
    "tenga|tiene una pregunta",
    "[me] haga|hace una pregunta",
    "de|da un error",
];
const TELL_IT: [&str; 3] = [
    "tell|ask it|him|her|them|claude|codex [to]",
    "dile|pidele [que]",
    "dile|pidele a claude|codex [que]",
];

const THIS: [&str; 7] = [
    "it|this|that|claude|codex|here",
    "[this|the|that|my] [current] session|tab|tap|window|terminal|one|agent",
    "[this|the|that|my] claude|codex|terminal session|tab|tap|window",
    "esto|eso|aqui",
    "[esta|la|esa|mi] sesion|pestana|ventana|terminal",
    "[este|el|ese|mi] tab|tap|terminal|agente",
    "[esta|la|esa|mi] sesion|pestana|ventana de claude|codex",
];
/// What has a number.
const COUNTED: [&str; 7] = ["tab", "tap", "session", "terminal", "pestana", "sesion", "tapo"];
const KINDS: [&str; 9] = [
    "tab", "tap", "session", "terminal", "pestana", "sesion", "tapo", "window", "ventana",
];
const ARTICLES: [&str; 1] = ["the|my|la|el|mi"];
const CALLED: [&str; 1] = ["called|named|of|for|de|del|llamada|llamado"];
const IN_THE_TERMINAL: [&str; 2] = ["in|of [the|my] terminal", "de|en [la|el|mi] terminal"];

const STOP: [&str; 6] = [
    "stop watching [it|this|that|them|everything|all]",
    "stop watching [all] [this|that|the|my|these|those] session|sessions|tab|tabs|window|windows|terminal|terminals",
    "don't|dont watch it|this|that|them|anything [any] [more|anymore]",
    "deja|para de vigilar [lo|la|todo|esto|eso]",
    "deja|para de vigilar [todas] [la|las|esta|esa|estas|esas] sesion|sesiones|pestana|pestanas|ventana|ventanas",
    "deja|para de vigilarlo|vigilarla|vigilarlos|vigilarlas",
];
const STOP_THIS_ONE: [&str; 2] = ["stop watching", "deja|para de vigilar"];
const LIST: [&str; 7] = [
    "what are you watching [for me] [right] [now]",
    "what|which tabs|sessions|windows|terminals are you watching",
    "are you [still] watching [anything|something]",
    "que|qué vigilas [ahora]",
    "que|qué estas vigilando [ahora]",
    "que|qué pestanas|sesiones|ventanas|terminales vigilas",
    "que|qué pestanas|sesiones|ventanas|terminales estas vigilando",
];

/// The longest of all these ways, in words.
const LONGEST: usize = 9;
/// Longer names are for the model.
const MOST_WORDS: usize = 5;

/// `None`: they want something else.
pub fn watch(said: &str) -> Option<Watch> {
    let said = said.replace('’', "'");
    let request = without_courtesies(strip(&said)).words;
    let all = words(request);
    let keys = keys_of(&all);
    if fits_any(&STOP, &keys) {
        return Some(Watch::Stop(None));
    }
    if fits_any(&LIST, &keys) {
        return Some(Watch::List);
    }
    if let Some(from) = begins(&all, &STOP_THIS_ONE) {
        let which = which(&all[from..], request)?;
        return match which {
            Some(Tab::Named(name)) => Some(Watch::Stop(Some(name))),
            // Nobody knows its number any more.
            _ => None,
        };
    }
    starts(&all, request)
}

fn starts(all: &[Word], request: &str) -> Option<Watch> {
    if let Some(from) = begins(all, &TELL_ME_WHEN) {
        let (which, rest) = which_is_through(&all[from..], request)?;
        let then = then(rest, request)?;
        return Some(Watch::Start { which, then });
    }
    if let Some(from) = begins(all, &WHEN) {
        let (which, rest) = which_is_through(&all[from..], request)?;
        // "When it is done" is the start of something else.
        let then = Some(then(rest, request)??);
        return Some(Watch::Start { which, then });
    }
    let from = begins(all, &WATCH)?;
    let named = &all[from..];
    (1..=named.len()).find_map(|to| {
        let which = which(&named[..to], request)?;
        let then = then(tells_me(&named[to..], request), request)?;
        Some(Watch::Start { which, then })
    })
}

/// "The second tab is done", "termine la segunda pestaña", and "termine" alone. With what comes after it.
fn which_is_through<'a, 'b>(words: &'b [Word<'a>], request: &str) -> Option<(Option<Tab>, &'b [Word<'a>])> {
    let before = (1..words.len()).find_map(|to| {
        let rest = is_through(&words[to..])?;
        Some((which(&words[..to], request)?, rest))
    });
    before.or_else(|| {
        let rest = is_through(words)?;
        let after = (1..=rest.len()).rev();
        let after = after.filter_map(|to| Some((which(&rest[..to], request)?, &rest[to..])));
        // "Termine, dile que ...": what comes next is no name.
        let after = after.filter(|(_, rest)| then(rest, request).is_some()).last();
        Some(after.unwrap_or((None, rest)))
    })
}

/// What comes after "is done or asks me something".
fn is_through<'a, 'b>(words: &'b [Word<'a>]) -> Option<&'b [Word<'a>]> {
    let mut rest = &words[begins(words, &IS_THROUGH)?..];
    while let Some(and) = begins(rest, &AND) {
        let more = &rest[and..];
        let again = begins(more, &AGAIN).unwrap_or(0);
        let Some(to) = begins(&more[again..], &IS_THROUGH) else {
            break;
        };
        rest = &more[again + to..];
    }
    Some(rest)
}

/// What comes after "and tell me when it asks something", which says no more than "watch" does.
fn tells_me<'a, 'b>(words: &'b [Word<'a>], request: &str) -> &'b [Word<'a>] {
    let more = &words[begins(words, &AND).unwrap_or(0)..];
    if let Some(to) = begins(more, &TELL_ME_WHEN)
        && let Some((None, rest)) = which_is_through(&more[to..], request)
    {
        return rest;
    }
    begins(more, &TELL_ME).map_or(words, |to| &more[to..])
}

/// "And tell it to run the tests". `None`: these words are something else.
fn then(words: &[Word], request: &str) -> Option<Option<String>> {
    if words.is_empty() {
        return Some(None);
    }
    let more = &words[begins(words, &AND).unwrap_or(0)..];
    let first = more.get(begins(more, &TELL_IT)?)?;
    let text = strip(&request[first.at..]).trim_end_matches('.');
    let text = quoted(text).unwrap_or(text);
    (!text.is_empty() && !text.contains(char::is_control)).then(|| Some(text.to_owned()))
}

/// Which tab or window that is, when all of these words say it.
fn which(words: &[Word], request: &str) -> Option<Option<Tab>> {
    let is_one_part = words.iter().rev().skip(1).all(|word| word.ends == Ends::Nothing);
    if !is_one_part {
        return None;
    }
    // "When it's done".
    let mut keys = keys_of(words);
    if let Some(last) = keys.last_mut() {
        *last = last.strip_suffix("'s").unwrap_or(last);
    }
    if fits_any(&THIS, &keys) {
        return Some(None);
    }
    let of_all = (1..keys.len()).find(|&to| fits_any(&IN_THE_TERMINAL, &keys[to..]));
    let keys = &keys[..of_all.unwrap_or(keys.len())];
    let article = usize::from(fits_any(&ARTICLES, &keys[..1]));
    let nth = match &keys[article..] {
        [place, kind] if COUNTED.contains(kind) => placed(place),
        [kind, number] if COUNTED.contains(kind) => counted(number).map(Nth::At),
        [kind, "number" | "numero", number] if COUNTED.contains(kind) => counted(number).map(Nth::At),
        _ => None,
    };
    if let Some(nth) = nth {
        return Some(Some(Tab::OfTheTerminal(nth)));
    }
    let (from, to) = match &keys[article..] {
        [_, .., kind] if KINDS.contains(kind) => (article, keys.len() - 1),
        [kind, called, _, ..] if KINDS.contains(kind) && fits_any(&CALLED, &[called]) => (article + 2, keys.len()),
        [kind, _, ..] if KINDS.contains(kind) => (article + 1, keys.len()),
        _ => return None,
    };
    let is_name = |key: &&str| !KINDS.contains(key) && !is_no_name(key);
    if to - from > MOST_WORDS || !keys[from..to].iter().all(is_name) {
        return None;
    }
    let end = words[to - 1].at + request[words[to - 1].at..].find(words[to - 1].bare)? + words[to - 1].bare.len();
    let start = words[from].at + request[words[from].at..].find(words[from].bare)?;
    let name = &request[start..end];
    Some(Some(Tab::Named(name.strip_suffix("'s").unwrap_or(name).to_owned())))
}

fn keys_of<'a>(words: &'a [Word]) -> Vec<&'a str> {
    words.iter().map(|word| word.key.as_str()).collect()
}

/// How many of the first words are one of these ways to say it: as many as can be.
fn begins(words: &[Word], ways: &[&str]) -> Option<usize> {
    let keys = keys_of(&words[..words.len().min(LONGEST)]);
    (1..=keys.len()).rev().find(|&count| fits_any(ways, &keys[..count]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nth(nth: u8) -> Option<Tab> {
        Some(Tab::OfTheTerminal(Nth::At(nth)))
    }

    fn named(name: &str) -> Option<Tab> {
        Some(Tab::Named(name.into()))
    }

    #[test]
    fn they_say_which_tab_to_watch() {
        for (said, which) in [
            ("Tell me when the second tab is done.", nth(2)),
            ("Dardo, tell me when tab two is finished, please.", nth(2)),
            (
                "Let me know when the last tab is done",
                Some(Tab::OfTheTerminal(Nth::Last)),
            ),
            ("Tell me when tab 3 of the terminal finishes", nth(3)),
            ("Watch the third session", nth(3)),
            ("Watch this session and tell me when it asks me something.", None),
            ("Watch this tab", None),
            ("Tell me when it's done", None),
            ("Tell me when it’s finished or asks me something", None),
            ("Let me know when Claude is done", None),
            ("Tell me when this session needs permission", None),
            ("Can you tell me when the API tab is ready?", named("API")),
            ("Tell me when the tab called Sea Bird is done", named("Sea Bird")),
            (
                "Keep an eye on the invoices window and let me know if it asks for permission",
                named("invoices"),
            ),
            ("Avísame cuando la segunda pestaña termine.", nth(2)),
            ("Avísame cuando termine la segunda pestaña.", nth(2)),
            ("Avísame cuando termine", None),
            ("Dime cuando la pestaña de Ana esté lista", named("Ana")),
            ("Vigila esta sesión y avísame cuando me pregunte algo", None),
            ("Vigila la pestaña tres", nth(3)),
        ] {
            assert_eq!(watch(said), Some(Watch::Start { which, then: None }), "{said}");
        }
    }

    #[test]
    fn they_say_what_to_tell_it_then() {
        for (said, which, then) in [
            ("When it finishes, tell it to run the tests.", None, "run the tests"),
            (
                "Tell me when the second tab is done, and then tell it to run the tests",
                nth(2),
                "run the tests",
            ),
            (
                "When the API tab is done tell it to commit and push it to GitHub",
                named("API"),
                "commit and push it to GitHub",
            ),
            (
                "Watch this session and tell me when it is done and tell it \"go on\"",
                None,
                "go on",
            ),
            ("Watch tab two and tell it to go on", nth(2), "go on"),
            ("Cuando termine, dile que ejecute los tests.", None, "ejecute los tests"),
            (
                "Cuando acabe la segunda pestaña, dile que haga commit",
                nth(2),
                "haga commit",
            ),
        ] {
            let then = Some(then.to_owned());
            assert_eq!(watch(said), Some(Watch::Start { which, then }), "{said}");
        }
    }

    #[test]
    fn they_ask_what_is_watched_and_end_it() {
        for said in [
            "Stop watching.",
            "Stop watching it",
            "Please stop watching this session",
            "Stop watching all the tabs",
            "Deja de vigilar",
            "Deja de vigilar la pestaña",
        ] {
            assert_eq!(watch(said), Some(Watch::Stop(None)), "{said}");
        }
        let api = Watch::Stop(Some("API".into()));
        assert_eq!(watch("Stop watching the API tab."), Some(api));
        for said in [
            "What are you watching?",
            "Which tabs are you watching?",
            "Are you still watching?",
            "¿Qué estás vigilando?",
            "¿Qué pestañas vigilas?",
        ] {
            assert_eq!(watch(said), Some(Watch::List), "{said}");
        }
    }

    /// A wrong order is much worse than a slow one.
    #[test]
    fn everything_else_is_for_the_model() {
        for said in [
            "",
            "Tell me when dinner is ready",
            "Tell me when the download is done",
            "Tell me when the second tab is open",
            "Tell me when the meeting starts",
            "Tell me when it's five",
            "Tell me what the second tab says",
            "When it is done",
            "When it is done, open Notes",
            "When I say mail, open Gmail",
            "Watch the video",
            "Watch the video in the second tab",
            "Watch this session and write down what it says",
            "Tell me when the second tab is done and then open Notes",
            "Go to the second tab",
            "Stop watching me",
            "Stop watching the second tab",
            "Stop",
            "Avísame cuando llegue Ana",
            "Avísame cuando termine la reunión",
            "Vigila el horno",
        ] {
            assert_eq!(watch(said), None, "{said}");
        }
    }
}

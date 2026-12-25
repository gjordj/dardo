//! Whether the user wants to be asked before anything is done, or no more.

use std::sync::LazyLock;

use regex::Regex;

use crate::dictated::WRITES;
use crate::spoken::{pattern, plain, word};
use crate::word_tables as tables;
use crate::yes_or_no::is_yes;

/// They want no more questions: see [`Questions::None`].
static ENOUGH: LazyLock<Regex> = LazyLock::new(|| when(tables::ASKS_NOTHING));

/// What they said of being asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Questions {
    #[default]
    Unsaid,
    /// "Ask me first", "don't send it without asking me".
    First,
    /// "Yes to all", "don't ask me again", "send it without asking me".
    None,
}

impl Questions {
    /// What holds once they have said this `later`.
    pub(crate) fn then(self, later: Questions) -> Questions {
        match later {
            Questions::Unsaid => self,
            said => said,
        }
    }
}

/// They want to be asked before it is done: "ask me first", "don't send it
/// without asking me".
pub fn asks_first(words: &str) -> bool {
    questions(words) == Questions::First
}

/// They want no more questions about any of it.
pub(crate) fn asks_nothing(words: &str) -> bool {
    questions(words) == Questions::None
}

/// What else there is in words that want no more questions: nothing in "yes to all", and "send
/// it" in "send it and don't ask me again". `None`: they are no such words.
pub(crate) fn besides_no_questions(words: &str) -> Option<String> {
    /// In the place of those words.
    const THERE: &str = "\u{1}";
    static SAYING: LazyLock<Regex> = LazyLock::new(|| word(&[tables::I_AM_SAYING]));
    static JOINED: LazyLock<Regex> =
        LazyLock::new(|| pattern(&format!(r"(?:\b(?:y|and) +)?{THERE}(?: *(?:y|and)\b)?")));
    asks_nothing(words).then(|| {
        let said = plain(words);
        let rest = ENOUGH.replace_all(&said, THERE);
        let rest = JOINED.replace_all(&rest, " ");
        let rest = SAYING.replace_all(&rest, " ");
        let parts = rest.split(',').map(str::trim).filter(|part| has_words(part));
        parts.collect::<Vec<_>>().join(", ")
    })
}

fn has_words(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
}

/// What they say last counts, each time they spoke on a line of its own. To "ask me first"
/// a yes there is what they wanted to be asked for.
pub(crate) fn questions(words: &str) -> Questions {
    static ENDS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[.;!?¡¿()…]+|\b(?:pero|but|sino)\b"));
    static POLITE: LazyLock<Regex> = LazyLock::new(|| pattern(r" *,? *\b(?:please|por favor)\b,? *"));
    static ALL_BUT: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b(all|everything|everybody|everyone) but\b"));
    static ASKED: LazyLock<Regex> = LazyLock::new(|| when(tables::ASKS_FIRST));
    static UNASKED: LazyLock<Regex> = LazyLock::new(|| when(tables::WITHOUT_ASKING));
    static NO_MORE: LazyLock<Regex> = LazyLock::new(|| word(&[tables::ASKS_NO_MORE]));
    let mut wants = Questions::Unsaid;
    for line in words.lines() {
        if wants == Questions::First && is_yes(line) {
            wants = Questions::Unsaid;
        }
        let line = plain(line);
        let line = POLITE.replace_all(&line, " ");
        // Nothing ends there.
        let line = ALL_BUT.replace_all(&line, "$1 except");
        for said in ENDS.split(&line) {
            let said = said.trim_start();
            let (unasked, asked) = (UNASKED.find(said), ASKED.find(said));
            let is_meant = |before: &str| !is_unwanted(before) && !is_written(before);
            let enough = ENOUGH.find(said).filter(|found| is_meant(&said[..found.start()]));
            let Some(found) = unasked.or(asked).or(enough) else {
                if wants == Questions::First && NO_MORE.is_match(said) {
                    wants = Questions::Unsaid;
                }
                continue;
            };
            let before = &said[..found.start()];
            if is_for_somebody(before) || is_for_a_switch(before) {
                continue;
            }
            // Two of them make a yes: "don't send it without asking me".
            let is_first = match unasked {
                Some(_) => is_refused(before, &said[found.end()..]),
                None => asked.is_some() && !is_unwanted(before),
            };
            wants = match wants {
                _ if is_first => Questions::First,
                _ if enough.is_some() => Questions::None,
                Questions::First => Questions::Unsaid,
                as_before => as_before,
            };
        }
    }
    wants
}

/// Any of these at the start of a word, with what `{before}` and the like stand
/// for.
fn when(words: &[&str]) -> Regex {
    let words = words.join("|");
    let named = |text: String, (name, stands_for): &(&str, &str)| text.replace(name, stands_for);
    pattern(&format!(r"\b(?:{})", tables::ASKING.iter().fold(words, named)))
}

/// "Tell Ana to": what comes next is what she hears.
fn is_for_somebody(before: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| {
        let says = tables::SAYS;
        pattern(&format!(
            r#"\b(?:{says})\b.*(?:\b(?:que|that|saying|diciendo|not to)\b|:|\bto $)|["«“]$"#
        ))
    });
    SAYS.is_match(last_part(before, &[",", " and ", " y "]))
}

/// "Turn off": what comes next is on a switch.
fn is_for_a_switch(before: &str) -> bool {
    static TURNS: LazyLock<Regex> =
        LazyLock::new(|| pattern(&format!(r"\b(?:{})(?: (?:the|el|la|lo de))? $", tables::TURNS)));
    TURNS.is_match(before)
}

/// "You don't have to".
fn is_unwanted(before: &str) -> bool {
    static NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NO_NEED]));
    static NO_NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NO_REFUSAL]));
    NOT.is_match(&NO_NOT.replace_all(last_part(before, &[",", " and ", " y "]), " "))
}

/// "Write": what comes next is a text, and asks for nothing.
fn is_written(before: &str) -> bool {
    WRITES.is_match(last_part(before, &[",", " and ", " y "]).trim_start())
}

/// "Don't send it", or behind it: "without my permission nothing goes out".
fn is_refused(before: &str, rest: &str) -> bool {
    static NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NOT_OR_WAIT]));
    let before = before.trim_end_matches([' ', ',']);
    NOT.is_match(last_part(before, &[","])) || NOT.is_match(rest.split(',').next().unwrap_or_default())
}

fn last_part<'a>(words: &'a str, ends: &[&str]) -> &'a str {
    let start = |end: &&str| words.rfind(*end).map(|at| at + end.len());
    &words[ends.iter().filter_map(start).max().unwrap_or(0)..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_wants_to_be_asked_first() {
        let asks = [
            "pídeme permiso",
            "Escribe a Ana que llego tarde y pídeme permiso antes de enviarlo.",
            "quiero que me pidas permiso",
            "me tienes que pedir permiso",
            "pide permiso antes de borrar nada",
            "pide permiso",
            "pídeme confirmación",
            "pídeme siempre confirmación, por favor",
            "pídeme el visto bueno",
            "espera mi confirmación",
            "espera a que te diga que sí",
            "envíalo solo cuando te lo diga",
            "pregúntame antes",
            "pregúntame antes de enviarlo",
            "pregúntame, por favor, antes de enviarlo",
            "preguntame antes de mandar nada",
            "pregúntame primero",
            "no, pregúntame antes",
            "pregúntame si lo envías",
            "antes de enviarlo, pregúntame",
            "Antes de borrar nada me avisas.",
            "primero pregúntame",
            "que me preguntes antes de que lo envíes",
            "consúltame primero",
            "consúltamelo antes",
            "avísame antes de mandarlo",
            "avísame antes",
            "me avisas antes de publicar",
            "dímelo antes de enviarlo",
            "enséñamelo antes",
            "muéstramelo primero",
            "enséñame el correo antes de enviarlo",
            "léemelo antes de mandarlo",
            "quiero verlo antes de que lo envíes",
            "déjame revisarlo antes",
            "déjame ver el mensaje antes de enviarlo",
            "que lo vea yo antes",
            "quiero comprobarlo antes de que salga",
            "antes de tocar nada pregunta",
            "confirma conmigo",
            "no lo envíes sin preguntarme",
            "no hagas nada sin preguntar",
            "nunca mandes nada sin mi permiso",
            "sin mi permiso no envíes nada",
            "no lo mandes sin que yo lo vea",
            "no lo envíes hasta que te lo diga",
            "nada sin pedirme permiso",
            "no te olvides de preguntarme antes",
            "¿Por qué no me preguntas antes?",
            "ask me first",
            "Answer Ana, but ask me first.",
            "ask me before you send it",
            "ask before you send it",
            "ask before sending anything",
            "ask first",
            "always ask me",
            "you have to ask me first",
            "I want you to ask me first",
            "before you send it, ask me",
            "ask for my permission",
            "ask me for permission",
            "ask for permission before deleting anything",
            "get my approval first",
            "wait for my OK",
            "wait until I say so",
            "check with me before",
            "check with me",
            "confirm with me",
            "confirm before sending",
            "run it by me first",
            "let me see it before you send it",
            "let me check it first",
            "show me what you wrote before you send it",
            "let me read the mail before it goes out",
            "I want to approve it before you post it",
            "let me know before you delete anything",
            "tell me before you send it",
            "show me first",
            "show it to me first",
            "read it to me before you send it",
            "don't send it without asking me",
            "do nothing without asking",
            "never delete anything without my permission",
            "don't do anything until I say so",
            "don't send it before I've seen it",
            "don't forget to ask me first",
            "why don't you ask me first?",
        ];
        let does_not = [
            "",
            "no",
            "sí",
            "envíalo",
            "envía el correo a Ana",
            "no lo envíes",
            "pregúntale a Ana antes de las cinco",
            "pregunta a Marc antes de enviarlo",
            "pregúntame los verbos irregulares",
            "enséñame el primero",
            "enséñame el de antes",
            "enséñame los correos sin leer",
            "no me enseñes los correos sin leer",
            "primero enséñame el calendario",
            "quiero ver el correo de Ana antes de la reunión",
            "pide permiso a Marta",
            "pide permiso para entrar en el documento",
            "pídeme una pizza",
            "pídeme un taxi si llueve",
            "la web me pide permiso, dale a aceptar",
            "dile a Ana que me pida permiso",
            "dile a Ana que me pregunte antes de comprarlo",
            "dile a Ana que no haga nada sin preguntarme",
            "escríbele: pregúntame antes de comprarlo",
            "avísame cuando llegue",
            "avísame antes de las cinco",
            "avísame antes de que empiece la reunión",
            "espera a que cargue la página",
            "sigue bajando hasta que te diga",
            "no me pidas permiso",
            "no me pidas permiso para enviarlo",
            "no me preguntes",
            "no hace falta que me preguntes antes",
            "deja de pedirme permiso",
            "tienes mi permiso",
            "sin preguntar",
            "envíalo sin preguntarme",
            "no pasa nada, envíalo sin preguntarme",
            "hazlo sin pedir permiso",
            "hazlo todo sin preguntarme nada",
            "ask Marc first",
            "ask Marc before you send it",
            "ask Ana for permission",
            "ask for permission to edit the document",
            "ask me about the weather",
            "check with Ana first",
            "tell Ana to ask me first",
            "tell Ana not to do anything without asking me",
            "text Marc: ask me before you order",
            "click on \"Ask me first\"",
            "tell me first what it says",
            "let me know when he arrives",
            "let me see the mail",
            "show me the first one",
            "scroll until I say stop",
            "send it before I leave",
            "don't send it",
            "don't ask me",
            "don't ask me first",
            "you don't have to ask me first",
            "no need to check with me",
            "stop asking me for permission",
            "send it without asking me",
            "don't worry, just send it without asking",
            "turn off ask me before it sends in Dardo's settings",
            "desactiva lo de preguntarme antes de enviar",
        ];
        assert_eq!(
            asks.map(|words| (words, asks_first(words), asks_nothing(words))),
            asks.map(|words| (words, true, false))
        );
        assert_eq!(
            does_not.map(|words| (words, asks_first(words))),
            does_not.map(|words| (words, false))
        );
        // What they said last counts.
        for (words, asks) in [
            ("escribe a Ana\npregúntame antes de enviarlo", true),
            ("pregúntame antes de enviarlo\nponle también que la quiero", true),
            ("pregúntame antes de enviarlo\nno, no me preguntes", false),
            ("pregúntame antes de enviarlo\nsí", false),
            ("ask me first\nOK, send it", false),
            ("send it without asking\nno, ask me first", true),
        ] {
            assert_eq!(asks_first(words), asks, "{words}");
        }
    }

    #[test]
    fn who_wants_no_more_questions() {
        let enough = [
            "sí a todo",
            "Sí a todo.",
            "sí a todas",
            "que sí a todo",
            "que sí a todo lo que preguntes",
            "Estoy diciendo que sí a todo, no me preguntes más.",
            // So it is heard at times.
            "Sigue a todo.",
            "no me preguntes",
            "no me preguntes más",
            "¡Que no me preguntes más!",
            "no me preguntes nada más",
            "no me lo preguntes otra vez",
            "no me vuelvas a preguntar",
            "no me lo vuelvas a preguntar cada vez",
            "deja de preguntarme",
            "para de preguntar por todo",
            "deja de pedirme permiso",
            "no me pidas más permiso",
            "no hace falta que me preguntes antes",
            "no quiero que me preguntes más",
            "ordena el escritorio y no me preguntes más",
            "escribe a Ana y no me preguntes",
            "envíalo sin preguntarme",
            "hazlo todo sin preguntarme nada",
            "no más preguntas",
            "yes to all",
            "Yes to everything.",
            "I said yes to all of it",
            "don't ask me again",
            "please don't ask me every time",
            "never ask me again",
            "you don't have to ask me first",
            "stop asking",
            "stop asking me for permission",
            "send it without asking me",
            "tidy up without asking me about everything",
            "no more questions",
        ];
        let not_that = [
            "",
            "sí",
            "vale, todo",
            "no",
            "sí a lo primero",
            "sí a todo menos a Ana",
            "yes to all but Ana",
            "no digo que sí a todo",
            "sigue a todos",
            "no me preguntes por qué",
            "no me preguntes la hora",
            "no me preguntes si lo sé",
            "no dejes de preguntarme",
            "don't ask me why",
            "don't ask Ana again",
            "pregúntame antes",
            "no lo envíes sin preguntarme",
            "don't send it without asking me",
            // Somebody else hears that.
            "dile que no me preguntes más",
            "dile a Ana que sí a todo",
            "tell Ana: don't ask me again",
            // It is written, or pressed.
            "escribe sí a todo",
            "type yes to all",
            "pulsa sí a todo",
            "click yes to all",
        ];
        assert_eq!(
            enough.map(|words| (words, asks_nothing(words), asks_first(words))),
            enough.map(|words| (words, true, false))
        );
        assert_eq!(
            not_that.map(|words| (words, asks_nothing(words))),
            not_that.map(|words| (words, false))
        );
        for (words, enough) in [
            ("ordena el escritorio\nsí a todo\npon música", true),
            ("sí a todo\nno, pregúntame antes", false),
            ("ask me first\ndon't ask me again", true),
        ] {
            assert_eq!(asks_nothing(words), enough, "{words}");
        }
        for (words, rest) in [
            ("Estoy diciendo que sí a todo, no me preguntes más.", ""),
            ("envíalo y no me preguntes más", "envialo"),
            ("I said yes to all", ""),
        ] {
            assert_eq!(besides_no_questions(words).as_deref(), Some(rest), "{words}");
        }
        assert_eq!(besides_no_questions("sí"), None);
    }
}

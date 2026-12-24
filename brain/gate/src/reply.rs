//! What the user says to a line that waits for them.

use crate::asked_for::{is_no, only_refuses};
use crate::yes_or_no::{agrees, is_neither, lets_go, says_to_pay};

/// A line that waits for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    /// It runs in a moment, unless they say something else than yes.
    pub by_itself: bool,
    /// Money goes out by it.
    pub pays: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Yes,
    No,
    /// Neither of them, but this.
    Else(String),
    /// Nothing, for as long as anybody waits.
    Nothing,
    /// Nothing, and what they were asked about is no longer there.
    Gone,
}

impl From<bool> for Reply {
    fn from(yes: bool) -> Reply {
        if yes { Reply::Yes } else { Reply::No }
    }
}

/// All that they said leaves what waits for them as it is, or lets it go.
pub fn stops_nothing(words: &str) -> bool {
    lets_go(words) || is_neither(words)
}

/// All that they said is a yes, a no, thanks or "mm-hmm": it is for whoever is at
/// work, and no request of its own.
pub fn is_an_answer(words: &str) -> bool {
    stops_nothing(words) || is_no(words) || only_refuses(words)
}

/// The same, whatever waits. "Envíalo" is a yes as well, and a request when
/// nothing does.
pub fn is_yes_or_no(words: &str) -> bool {
    agrees(words) || is_neither(words) || is_no(words)
}

impl Question {
    /// What their words are to it. `None`: nothing, and it still waits. There
    /// are none when they only made a noise. `seen`: the line that waited when
    /// they began to talk. A yes to another one is none to this, and all the
    /// rest is still no yes. Money goes by none that does not say so: "sí" is
    /// nothing to it.
    pub fn reply(&self, words: &str, seen: Option<&Question>) -> Option<Reply> {
        let is_yes = if self.pays { says_to_pay } else { lets_go };
        if words.is_empty() || is_neither(words) {
            None
        } else if is_yes(words) {
            (seen == Some(self)).then_some(Reply::Yes)
        } else if self.says_too_little(words) {
            None
        } else if is_no(words) {
            Some(Reply::No)
        } else {
            self.by_itself.then(|| Reply::Else(words.to_owned()))
        }
    }

    /// They said yes to money, and no more than that: "sí", "vale", "envíalo".
    pub fn says_too_little(&self, words: &str) -> bool {
        self.pays && lets_go(words) && !says_to_pay(words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_asks_for_nothing_else() {
        for words in [
            "sí",
            "vale, gracias",
            "sigue",
            "no",
            "espera un momento",
            "no lo envíes todavía",
            "pero no cierres nada",
            "no borres nada y no cierres nada",
            "no hagas nada",
            "don't send it yet",
        ] {
            assert!(is_an_answer(words), "{words}");
        }
        for words in [
            "",
            "abre el correo",
            "no cierres nada y abre el correo",
            "envíalo sin cerrar nada",
            "no, a Ana",
            "espera, guarda antes",
            "no encuentro el correo",
            "borra el último correo",
            "quita el wifi",
            "turn the wifi off",
            "stop the music",
        ] {
            assert!(!is_an_answer(words), "{words}");
        }
    }

    #[test]
    fn a_request_is_no_yes_by_itself() {
        for words in ["sí", "Vale, sigue.", "gracias", "no", "espera", "ok", "go on", "thanks"] {
            assert!(is_yes_or_no(words), "{words}");
        }
        for words in [
            "",
            "envíalo",
            "mail",
            "post",
            "compra",
            "close",
            "sí, envíalo",
            "correo",
        ] {
            assert!(!is_yes_or_no(words), "{words}");
        }
    }

    #[test]
    fn what_goes_by_itself_stops_at_anything_but_a_yes() {
        let named = |name: &str, by_itself| Question {
            name: name.into(),
            by_itself,
            pays: false,
        };
        let reply = |by_itself, words: &str| {
            let question = named("ask_2", by_itself);
            question.reply(words, Some(&question))
        };
        let other = |words: &str| Some(Reply::Else(words.into()));
        for (words, waits, goes) in [
            ("sí", Some(Reply::Yes), Some(Reply::Yes)),
            ("vale, envíalo", Some(Reply::Yes), Some(Reply::Yes)),
            ("Sigue.", Some(Reply::Yes), Some(Reply::Yes)),
            ("genial, continúa", Some(Reply::Yes), Some(Reply::Yes)),
            ("Sí, porfa.", Some(Reply::Yes), Some(Reply::Yes)),
            ("Bueno, no.", Some(Reply::No), Some(Reply::No)),
            ("go on", Some(Reply::Yes), Some(Reply::Yes)),
            ("OK, thanks!", Some(Reply::Yes), Some(Reply::Yes)),
            ("muchas gracias", None, None),
            ("Genial.", None, None),
            // That may have been a cough.
            ("Mm-hmm.", None, None),
            ("Hmm.", None, other("Hmm.")),
            ("Sí, pero espera.", None, other("Sí, pero espera.")),
            ("no, gracias", Some(Reply::No), Some(Reply::No)),
            ("sigue bajando", None, other("sigue bajando")),
            ("genial, pero a Marta", None, other("genial, pero a Marta")),
            ("no", Some(Reply::No), Some(Reply::No)),
            ("espera", Some(Reply::No), Some(Reply::No)),
            ("espera, guarda antes", None, other("espera, guarda antes")),
            ("no, a Ana", None, other("no, a Ana")),
            ("how much is it?", None, other("how much is it?")),
            ("", None, None),
        ] {
            assert_eq!(reply(false, words), waits, "{words}");
            assert_eq!(reply(true, words), goes, "{words}");
        }
        // They began before it was there.
        for by_itself in [true, false] {
            let question = named("ask_2", by_itself);
            for seen in [None, Some(&named("ask_1", by_itself))] {
                assert_eq!(question.reply("sí", seen), None);
                assert_eq!(question.reply("no", seen), Some(Reply::No));
            }
        }
    }

    /// "Vale" pays nothing, and stops no payment that goes by itself.
    #[test]
    fn money_goes_by_a_yes_that_says_so() {
        let money = |name: &str, by_itself| Question {
            name: name.into(),
            by_itself,
            pays: true,
        };
        let other = |words: &str| Some(Reply::Else(words.into()));
        for (words, says_too_little, waits, goes) in [
            ("Sí, paga.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Y paga.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Sipaga.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Adelante con el pago.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Go ahead and pay.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Buy it.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("sí", true, None, None),
            ("Vale.", true, None, None),
            ("ok", true, None, None),
            ("Sí, gracias.", true, None, None),
            ("sigue", true, None, None),
            ("Sí, envíalo.", true, None, None),
            ("Yes, go ahead.", true, None, None),
            ("muchas gracias", false, None, None),
            ("No.", false, Some(Reply::No), Some(Reply::No)),
            ("Cancela.", false, Some(Reply::No), Some(Reply::No)),
            ("No lo pagues.", false, Some(Reply::No), Some(Reply::No)),
            ("Don't pay it.", false, Some(Reply::No), Some(Reply::No)),
            ("No, paga Ana.", false, None, other("No, paga Ana.")),
            ("Sí, pero con la otra.", false, None, other("Sí, pero con la otra.")),
            ("¿Cuánto es?", false, None, other("¿Cuánto es?")),
        ] {
            for (by_itself, is) in [(false, waits), (true, goes)] {
                let question = money("ask_2", by_itself);
                assert_eq!(question.says_too_little(words), says_too_little, "{words}");
                assert_eq!(
                    question.reply(words, Some(&question)),
                    is,
                    "{words}, by itself: {by_itself}"
                );
            }
        }
        // They began before it was there.
        let (question, before) = (money("ask_2", false), money("ask_1", false));
        for seen in [None, Some(&before)] {
            assert_eq!(question.reply("Sí, paga.", seen), None);
        }
    }
}

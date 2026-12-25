//! What the user says to a line that waits for them.

use dardo_text::tongue::Tongue;

use crate::asked_for::{is_no, only_refuses};
use crate::rows::says_ja;
use crate::yes_or_no::{agrees, is_neither, lets_go, says_to_pay};

/// A line that waits for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    /// It runs in a moment, unless they say something else than yes.
    pub by_itself: bool,
    /// Money goes out by it.
    pub pays: bool,
    /// What is known of the languages that they speak.
    pub tongue: Tongue,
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
        // This comes first: "ありがとう、お願いします" is "thank you, please do", and reads as thanks too.
        if self.is_yes(words) {
            (seen == Some(self)).then_some(Reply::Yes)
        } else if words.is_empty() || is_neither(words) || self.says_too_little(words) {
            None
        } else if is_no(words) {
            Some(Reply::No)
        } else {
            self.by_itself.then(|| Reply::Else(words.to_owned()))
        }
    }

    fn is_yes(&self, words: &str) -> bool {
        // Who may speak Spanish laughs like that.
        let without_spanish = matches!(self.tongue, Tongue::OnlyEnglish | Tongue::Other(_) | Tongue::Neither);
        let is_ja = || without_spanish && says_ja(words);
        if self.pays {
            says_to_pay(words)
        } else {
            lets_go(words) || is_ja()
        }
    }

    /// They said yes to money, and no more than that: "sí", "vale", "envíalo".
    pub fn says_too_little(&self, words: &str) -> bool {
        self.pays && (lets_go(words) || says_ja(words)) && !says_to_pay(words)
    }
}

#[cfg(test)]
mod tests {
    use dardo_text::Language;
    use dardo_text::answers::ToSay;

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
            tongue: Tongue::Unknown,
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
            ("Oui, merci.", Some(Reply::Yes), Some(Reply::Yes)),
            ("Weiter!", Some(Reply::Yes), Some(Reply::Yes)),
            ("はい。", Some(Reply::Yes), Some(Reply::Yes)),
            ("お願いします。", Some(Reply::Yes), Some(Reply::Yes)),
            ("ありがとう、お願いします。", Some(Reply::Yes), Some(Reply::Yes)),
            ("Grazie.", None, None),
            ("Noch nicht.", Some(Reply::No), Some(Reply::No)),
            ("Basta così.", Some(Reply::No), Some(Reply::No)),
            ("Không, cảm ơn.", Some(Reply::No), Some(Reply::No)),
            // "Pardon?"
            ("はい？", None, other("はい？")),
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
            tongue: Tongue::Unknown,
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
            ("Oui, bezahlen.", false, None, other("Oui, bezahlen.")),
            ("Oui, paie.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Ja, bezahl das bitte.", false, Some(Reply::Yes), Some(Reply::Yes)),
            ("Oui.", true, None, None),
            ("Ja.", true, None, None),
            ("Ja, bitte.", true, None, None),
            ("はい、お願いします。", true, None, None),
            ("Nein, danke.", false, Some(Reply::No), Some(Reply::No)),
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

    /// They read it aloud from the card.
    #[test]
    fn what_they_are_told_to_say_does_what_it_says_in_every_language() {
        for language in Language::ALL {
            let tongue = Tongue::first_of(&[language.code().into()]);
            let ToSay { yes, no, cancel, pays } = tongue.to_say();
            let reply = |words: &str, pays| {
                let question = Question {
                    name: "ask_4".into(),
                    by_itself: false,
                    pays,
                    tongue,
                };
                question.reply(words, Some(&question))
            };
            assert_eq!(reply(yes, false), Some(Reply::Yes), "{language:?}: {yes}");
            assert_eq!(reply(yes, true), None, "{language:?}: {yes}");
            let [cancel, pays] = [cancel, pays].map(|words| words.trim_matches(['“', '”', '«', '»']));
            assert_eq!(reply(pays, true), Some(Reply::Yes), "{language:?}: {pays}");
            for (words, is_money) in [(no, false), (no, true), (&cancel, false), (&cancel, true)] {
                assert_eq!(reply(words, is_money), Some(Reply::No), "{language:?}: {words}");
            }
        }
    }

    /// "Ja, ja, ja" is a laugh in Spanish, and nobody sends a mail by it.
    #[test]
    fn a_ja_alone_is_a_yes_where_nobody_speaks_spanish() {
        use Tongue::{English, Neither, OnlyEnglish, OnlySpanish, Other, Spanish, Unknown};
        let reply = |tongue, words: &str| {
            let question = Question {
                name: "ask_2".into(),
                by_itself: false,
                pays: false,
                tongue,
            };
            question.reply(words, Some(&question))
        };
        for (words, for_all, without_spanish) in [
            ("Ja.", None, Some(Reply::Yes)),
            ("Ja, sofort.", None, Some(Reply::Yes)),
            ("Oh ja!", None, Some(Reply::Yes)),
            ("Ja, bitte.", Some(Reply::Yes), Some(Reply::Yes)),
            ("Ja, graag.", Some(Reply::Yes), Some(Reply::Yes)),
            ("Jawohl!", Some(Reply::Yes), Some(Reply::Yes)),
            ("Ja, nein.", Some(Reply::No), Some(Reply::No)),
            ("Ja, ja, ja.", None, None),
            ("¡Ja, ja! ¡Claro!", None, None),
            ("Ja?", None, None),
            // "Now" in Portuguese.
            ("Já.", None, None),
        ] {
            for tongue in [Unknown, English, Spanish, OnlySpanish] {
                assert_eq!(reply(tongue, words), for_all, "{words} {tongue:?}");
            }
            for tongue in [OnlyEnglish, Other(Language::German), Neither] {
                assert_eq!(reply(tongue, words), without_spanish, "{words} {tongue:?}");
            }
        }
    }
}

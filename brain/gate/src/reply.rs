//! What the user says to a line that waits for them.

use dardo_language::theirs;
use dardo_text::text::without_stop;
use dardo_text::tongue::Tongue;

use crate::asked_for::{is_no, only_refuses, says_yes_to};
use crate::asks_first::besides_no_questions;
use crate::effect::Effects;
use crate::rows::says_ja;
use crate::spoken::plain;
use crate::yes_or_no::{
    agrees, agrees_to_send, is_at_it, is_neither, lets_go, says_done, says_escape, says_to_pay, says_to_send,
};

/// A line that waits for the user.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    /// It runs in a moment, unless they say something else than yes.
    pub by_itself: bool,
    pub matter: Matter,
    /// Nothing when nobody told what it does.
    pub does: Effects,
    /// What is known of the languages that they speak.
    pub tongue: Tongue,
}

/// What a yes lets go, and so how much of a yes it takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Matter {
    /// Whatever a line does.
    #[default]
    Line,
    Money,
    /// All the messages on a list. It can wait for half an hour while they do something else.
    Messages {
        /// They said or heard something else since they were asked, and a yes alone may be to
        /// that.
        talked_since: bool,
    },
    /// Only they can do this, such as to tick the box that asks whether they are a person. They
    /// are asked nothing: a yes says that it is done, and lets nothing go.
    Theirs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Yes,
    /// The same, and they want no questions about the rest of it, in these words: "sí a todo".
    YesToAll(String),
    No,
    /// Neither of them, but this.
    Else(String),
    /// Nothing, for as long as anybody waits.
    Nothing,
    /// Nothing, and what they were asked about is no longer there.
    Gone,
}

impl Reply {
    pub fn is_a_yes(&self) -> bool {
        matches!(self, Reply::Yes | Reply::YesToAll(_))
    }
}

impl From<bool> for Reply {
    fn from(yes: bool) -> Reply {
        if yes { Reply::Yes } else { Reply::No }
    }
}

/// All that they said leaves what waits for them as it is, or lets it go.
fn stops_nothing(words: &str) -> bool {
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
    agrees(words) || is_neither(words) || is_no(words) || is_yes_to_all(words, agrees)
}

impl Question {
    /// What their words are to it. `None`: nothing, and it still waits. There
    /// are none when they only made a noise. `seen`: the line that waited when
    /// they began to talk. A yes to another one is none to this, and all the
    /// rest is still no yes. Money goes by none that does not say so: "sí" is
    /// nothing to it.
    pub fn reply(&self, words: &str, seen: Option<&Question>) -> Option<Reply> {
        // What was said while they talked can be what they say it to, or what they were told
        // just before that.
        let is_to_this =
            |is_yes: fn(&Question, &str) -> bool| seen.is_some_and(|seen| seen.is_same(self) && is_yes(seen, words));
        // These come first: "ありがとう、お願いします" is "thank you, please do", and reads as thanks too.
        if self.is_yes_to_all(words) {
            is_to_this(Question::is_yes_to_all).then(|| Reply::YesToAll(words.to_owned()))
        } else if self.is_yes(words) {
            is_to_this(Question::is_yes).then_some(Reply::Yes)
        } else if words.is_empty() || is_neither(words) || self.says_too_little(words) {
            None
        } else if is_no(words) || says_escape(words) || self.is_on_its_button(words, |says| says.leave) {
            Some(Reply::No)
        } else {
            // "Envíalo" is to this as well, and it deletes.
            let asks_for_another = || self.matter == Matter::Line && lets_go(words);
            let is_to_this = self.by_itself || seen.is_some_and(|seen| seen.is_same(self)) && asks_for_another();
            is_to_this.then(|| Reply::Else(words.to_owned()))
        }
    }

    /// It is that one, whatever was said since.
    pub fn is_same(&self, other: &Question) -> bool {
        self.name == other.name
    }

    fn is_yes(&self, words: &str) -> bool {
        // Who may speak Spanish laughs like that.
        let without_spanish = !self.tongue.may_be_spanish();
        let is_ja = || without_spanish && says_ja(words);
        match self.matter {
            Matter::Line => says_yes_to(words, &self.does) || is_ja(),
            Matter::Money => says_to_pay(words),
            Matter::Messages { talked_since: true } => says_to_send(words),
            Matter::Messages { talked_since: false } => agrees_to_send(words) || is_ja(),
            Matter::Theirs => {
                let has_done_it = says_done(words) || self.is_on_its_button(words, |says| says.done);
                has_done_it || !is_at_it(words) && (agrees(words) || is_ja())
            }
        }
    }

    /// They read aloud what a button under what only they can do says, or type it. In a language that has no row of
    /// answers nothing else is one.
    fn is_on_its_button(&self, words: &str, button: fn(&theirs::Texts) -> &'static str) -> bool {
        let said = plain(words);
        // "¿Ya está?" asks, and so it does with any other sign for that.
        let said = without_stop(said.trim_end_matches('!'));
        self.matter == Matter::Theirs && said == plain(button(&self.tongue.texts().theirs))
    }

    fn is_yes_to_all(&self, words: &str) -> bool {
        match self.matter {
            Matter::Line | Matter::Messages { talked_since: false } => {
                is_yes_to_all(words, |rest| says_yes_to(rest, &self.does))
            }
            Matter::Money | Matter::Messages { talked_since: true } | Matter::Theirs => false,
        }
    }

    /// They said yes, and not to what: "sí", "vale", "sí a todo". That sends no money, nor
    /// messages that they were asked about before something else. Of what only they can do they
    /// said that they do it now: "vale, voy", "un momento".
    pub fn says_too_little(&self, words: &str) -> bool {
        let is_any_yes = || says_ja(words) || is_yes_to_all(words, lets_go);
        match self.matter {
            Matter::Line | Matter::Messages { talked_since: false } => false,
            Matter::Money => (lets_go(words) || is_any_yes()) && !says_to_pay(words),
            Matter::Messages { talked_since: true } => (agrees_to_send(words) || is_any_yes()) && !says_to_send(words),
            Matter::Theirs => is_at_it(words) && !says_done(words),
        }
    }

    /// They do not want to do what only they can. Whoever waits for that goes on without it.
    pub fn leaves_it(&self, words: &str) -> bool {
        self.matter == Matter::Theirs && self.reply(words, None) == Some(Reply::No)
    }

    /// All that they said is for this alone, whatever has become of it while they talked: it leaves it as it is, lets it
    /// go, or takes it back with "escape", which is no key then.
    pub fn stays_or_goes(&self, words: &str) -> bool {
        self.is_yes(words)
            || self.is_yes_to_all(words)
            || is_neither(words)
            || self.says_too_little(words)
            || says_escape(words)
    }
}

/// They want no more questions, and what else they said `is_yes`, or nothing: "sí a todo",
/// "hazlo y no me preguntes más".
fn is_yes_to_all(words: &str, is_yes: impl Fn(&str) -> bool) -> bool {
    besides_no_questions(words).is_some_and(|rest| rest.is_empty() || is_neither(&rest) || is_yes(&rest))
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;
    use dardo_text::Language;
    use dardo_text::answers::{ANSWERS, ToSay};

    use super::*;
    use crate::effect::Effect;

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
        for words in ["Sí a todo.", "Vale, y no me preguntes más.", "Stop asking me."] {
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
            "envíalo y no me preguntes más",
        ] {
            assert!(!is_yes_or_no(words), "{words}");
        }
    }

    #[test]
    fn a_yes_to_all_is_for_the_rest_of_it_too() {
        use Effect::{Closes, Sends};
        let to_all = |words: &str| Some(Reply::YesToAll(words.into()));
        for (does, words, is_yes) in [
            (Sends, "Sí a todo.", true),
            (Sends, "Estoy diciendo que sí a todo, no me preguntes más.", true),
            (Sends, "Sigue a todo.", true),
            (Sends, "No me preguntes más.", true),
            (Sends, "Envíalo y no me preguntes más.", true),
            (Closes, "Sí, y no me lo vuelvas a preguntar.", true),
            (Closes, "Yes to all.", true),
            (Closes, "Yes, and don't ask me again, thanks.", true),
            (Sends, "Oui à tout, merci.", true),
            (Closes, "Ja, und frag nicht mehr.", true),
            // It asks for something else.
            (Sends, "Bórralo y no me preguntes más.", false),
            (Closes, "Abre Slack y no me preguntes más.", false),
            (Sends, "Sí a todo menos a Ana.", false),
            (Closes, "No me preguntes por qué.", false),
            (Sends, "Ja zu allem außer Ana.", false),
            (Closes, "Nein, frag nicht mehr.", false),
        ] {
            for by_itself in [false, true] {
                let question = |name: &str| Question {
                    name: name.into(),
                    by_itself,
                    does: [does].into(),
                    ..Question::default()
                };
                let (now, before) = (question("ask_2"), question("ask_1"));
                let other = by_itself.then(|| Reply::Else(words.into()));
                let is = if is_yes { to_all(words) } else { other };
                assert_eq!(now.reply(words, Some(&now)), is, "{words}");
                assert_eq!(now.stays_or_goes(words), is_yes, "{words}");
                // They began before it was there.
                assert_eq!(now.reply(words, Some(&before)), is.filter(|_| !is_yes), "{words}");
            }
        }
        assert!(Reply::Yes.is_a_yes() && Reply::YesToAll("sí a todo".into()).is_a_yes());
        assert!(!Reply::No.is_a_yes() && !Reply::Else("sí, pero mañana".into()).is_a_yes());
    }

    /// It pays nothing, and sends no list of messages that they were asked about before
    /// something else.
    #[test]
    fn a_yes_to_all_is_one_in_every_language() {
        for row in &ANSWERS {
            for way in row.yes_to_all.split('|').chain(row.ask_no_more.split('|')) {
                assert!(is_yes_or_no(way), "{way}");
                for by_itself in [false, true] {
                    let asks = |matter| Question {
                        name: "ask_2".into(),
                        by_itself,
                        matter,
                        does: [Effect::Closes].into(),
                        ..Question::default()
                    };
                    for matter in [Matter::Line, Matter::Messages { talked_since: false }] {
                        let question = asks(matter);
                        let reply = question.reply(way, Some(&question));
                        assert_eq!(reply, Some(Reply::YesToAll(way.into())), "{way}");
                    }
                    for matter in [Matter::Money, Matter::Messages { talked_since: true }] {
                        let question = asks(matter);
                        assert_eq!(question.reply(way, Some(&question)), None, "{way}");
                        assert!(question.says_too_little(way), "{way}");
                    }
                }
            }
        }
    }

    #[test]
    fn what_goes_by_itself_stops_at_anything_but_a_yes() {
        let named = |name: &str, by_itself| Question {
            name: name.into(),
            by_itself,
            ..Question::default()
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
            assert_eq!(
                named("ask_2", false).stays_or_goes(words),
                stops_nothing(words),
                "{words}"
            );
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

    /// They were asked whether to send it, and it was sent.
    #[test]
    fn a_word_for_something_else_is_no_yes() {
        use Effect::{Closes, Deletes, Itself, Leaves, Pays, Sends, SignsIn};
        for (does, words, is_yes) in [
            (&[Sends][..], "Envíalo.", true),
            (&[Sends], "Sí, envíalo ya.", true),
            (&[Sends], "Sigue.", true),
            (&[Sends], "Pulsa enter.", true),
            (&[Sends], "Bórralo.", false),
            (&[Sends], "Sí, bórralo.", false),
            // In Spain that is "go on", too.
            (&[Sends], "Tira.", true),
            (&[SignsIn], "Vale, tira.", true),
            (&[Sends], "Sí, tíralo.", false),
            (&[Sends], "Delete it.", false),
            (&[Sends], "Ciérralo.", false),
            (&[SignsIn], "Cancel my order.", false),
            (&[Deletes], "Sí, bórrala.", true),
            (&[Deletes], "Envíala.", false),
            (&[Deletes], "OK, send it please.", false),
            (&[Closes], "Ciérrala.", true),
            (&[Closes], "Quítala.", true),
            (&[Leaves, Closes], "Mándala.", false),
            // It is asked about all that it does.
            (&[Sends, Deletes], "Bórralo.", true),
            (&[Sends], "Envíalo, ciérralo.", true),
            (&[Sends, Pays], "Bórralo.", false),
            // Nobody knows what it does.
            (&[], "Bórralo.", true),
            (&[Itself], "Bórralo.", true),
        ] {
            for by_itself in [false, true] {
                let question = |name: &str| Question {
                    name: name.into(),
                    by_itself,
                    does: does.iter().copied().collect(),
                    ..Question::default()
                };
                let (now, before) = (question("ask_2"), question("ask_1"));
                let other = Some(Reply::Else(words.into()));
                let is = if is_yes { Some(Reply::Yes) } else { other.clone() };
                assert_eq!(now.reply(words, Some(&now)), is, "{does:?}: {words}");
                assert_eq!(now.stays_or_goes(words), is_yes, "{does:?}: {words}");
                // They began before it was there.
                let is = other.filter(|_| by_itself && !is_yes);
                assert_eq!(now.reply(words, Some(&before)), is, "{does:?}: {words}");
            }
        }
    }

    /// "J'envoie le message à Theo", and their "oui, envoie-le" stopped it.
    #[test]
    fn a_word_for_sending_is_a_yes_to_what_sends_in_every_language() {
        use Effect::{Closes, Deletes, Leaves, Pays, Sends};
        let asks = |matter, by_itself, does: &[Effect]| Question {
            name: "ask_2".into(),
            by_itself,
            matter,
            does: does.iter().copied().collect(),
            ..Question::default()
        };
        let list = |talked_since| asks(Matter::Messages { talked_since }, false, &[]);
        let says = |question: &Question, words: &str| question.reply(words, Some(question));
        for words in [
            "Oui, envoie-le.",
            "Oui, envoie-les.",
            "Ja, schick sie ab.",
            "Sì, inviale, grazie.",
            "Sim, pode mandar.",
            "Ja, verstuur maar.",
            "Tak, wyślij je.",
            "Ναι, στείλε το.",
            "نعم، أرسله.",
            "はい、送って。",
            "네, 보내 주세요.",
            "好的，发吧。",
            "Vâng, gửi luôn đi.",
        ] {
            for question in [
                asks(Matter::Line, false, &[Sends]),
                asks(Matter::Line, true, &[Sends]),
                list(false),
                list(true),
            ] {
                assert_eq!(says(&question, words), Some(Reply::Yes), "{question:?}: {words}");
                assert!(question.stays_or_goes(words), "{question:?}: {words}");
                // They began before it was there.
                assert_eq!(question.reply(words, None), None, "{question:?}: {words}");
            }
            // It takes something away, it is money, or nobody knows what it does.
            for (matter, does) in [
                (Matter::Line, &[Deletes][..]),
                (Matter::Line, &[Sends, Deletes]),
                (Matter::Line, &[Sends, Closes]),
                (Matter::Line, &[Leaves]),
                (Matter::Line, &[Sends, Pays]),
                (Matter::Line, &[]),
                (Matter::Money, &[Sends, Pays]),
                (Matter::Theirs, &[]),
            ] {
                for by_itself in [false, true] {
                    let reply = says(&asks(matter, by_itself, does), words);
                    assert!(
                        !reply.is_some_and(|reply| reply.is_a_yes()),
                        "{matter:?} {does:?}: {words}"
                    );
                }
            }
            // When nothing waits it is a request.
            assert!(!is_an_answer(words) && !is_yes_or_no(words), "{words}");
        }
        for words in [
            "Oui, envoie-les à Nora.",
            "Ja, schick sie an Nora.",
            "Ja, schick sie nicht.",
            "Schick mir das.",
        ] {
            for question in [asks(Matter::Line, false, &[Sends]), list(false), list(true)] {
                assert_eq!(says(&question, words), None, "{question:?}: {words}");
            }
            let other = Some(Reply::Else(words.into()));
            assert_eq!(says(&asks(Matter::Line, true, &[Sends]), words), other, "{words}");
        }
    }

    /// "Vale" pays nothing, and stops no payment that goes by itself.
    #[test]
    fn money_goes_by_a_yes_that_says_so() {
        let money = |name: &str, by_itself| Question {
            name: name.into(),
            by_itself,
            matter: Matter::Money,
            ..Question::default()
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
            ("Sí a todo.", true, None, None),
            ("Yes, and don't ask me again.", true, None, None),
            ("Ja zu allem.", true, None, None),
            ("Sì a tutto, paga.", false, None, other("Sì a tutto, paga.")),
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
                let leaves_it = is == Some(Reply::Yes) || says_too_little || stops_nothing(words);
                assert_eq!(question.stays_or_goes(words), leaves_it, "{words}");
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

    /// Five people would get a message by a "vale" that was said to something else.
    #[test]
    fn messages_go_by_a_yes_to_them() {
        let messages = |talked_since| Question {
            name: "ask_2".into(),
            matter: Matter::Messages { talked_since },
            ..Question::default()
        };
        let (now, later) = (messages(false), messages(true));
        for (words, at_once, after_that) in [
            ("sí", Some(Reply::Yes), None),
            ("Vale.", Some(Reply::Yes), None),
            ("Sigue.", Some(Reply::Yes), None),
            ("Sí, a todos.", Some(Reply::Yes), None),
            ("Sí a todo.", Some(Reply::YesToAll("Sí a todo.".into())), None),
            ("Oui, merci.", Some(Reply::Yes), None),
            ("Sí, envíalos.", Some(Reply::Yes), Some(Reply::Yes)),
            ("Send them all.", Some(Reply::Yes), Some(Reply::Yes)),
            ("no", Some(Reply::No), Some(Reply::No)),
            ("No los envíes.", Some(Reply::No), Some(Reply::No)),
            ("gracias", None, None),
            // That is for somebody else, and it goes on waiting.
            ("Bórralos.", None, None),
            ("Sí, paga.", None, None),
            ("A Theo no.", None, None),
            ("¿Cuántos son?", None, None),
        ] {
            assert_eq!(now.reply(words, Some(&now)), at_once, "{words}");
            assert_eq!(later.reply(words, Some(&later)), after_that, "{words}, later");
            // Something was said while they talked, or they were asked again.
            for (is, seen) in [(&later, &now), (&now, &later)] {
                assert_eq!(is.reply(words, Some(seen)), after_that, "{words}, meanwhile");
            }
            assert!(!now.says_too_little(words), "{words}");
            let is_a_yes = at_once.is_some_and(|reply| reply.is_a_yes());
            let is_too_little = is_a_yes && after_that.is_none();
            assert_eq!(later.says_too_little(words), is_too_little, "{words}");
            let leaves_it = is_a_yes || words == "gracias";
            for question in [&now, &later] {
                assert_eq!(question.stays_or_goes(words), leaves_it, "{words}");
            }
        }
    }

    /// They have ticked the box, are about to, or do not want to. What else they say is for the
    /// model.
    #[test]
    fn what_only_they_can_do_is_done_when_they_say_so() {
        let question = |name: &str, tongue| Question {
            name: name.into(),
            matter: Matter::Theirs,
            tongue,
            ..Question::default()
        };
        let now = question("ask_2", Tongue::SPANISH);
        for words in [
            "Ya está.",
            "Listo.",
            "Hecho.",
            "Vale, ya está, gracias.",
            "Ya está marcada.",
            "Ya la he marcado.",
            "He puesto la contraseña.",
            "Ya lo hice.",
            "Ahí lo tienes.",
            "Sí.",
            "Sí, sigue.",
            "Done.",
            "OK, done.",
            "I did it.",
            "I've ticked the box.",
            "It's done, go on.",
            "Yes.",
            "C'est fait.",
            "Oui.",
            "Fertig!",
            "Ja, fertig.",
            "Fatto.",
            "できました。",
            "다 했어요.",
            "好了。",
            "Xong rồi.",
        ] {
            assert_eq!(now.reply(words, Some(&now)), Some(Reply::Yes), "{words}");
            assert!(now.stays_or_goes(words), "{words}");
            // They began before it was there.
            assert_eq!(now.reply(words, None), None, "{words}");
        }
        for words in [
            "Vale.",
            "OK.",
            "Vale, voy.",
            "Ya voy.",
            "Un momento.",
            "No, espera.",
            "Todavía no.",
            "One moment.",
            "Not yet.",
            "Hold on.",
            "Gracias.",
            "Mm-hmm.",
        ] {
            assert_eq!(now.reply(words, Some(&now)), None, "{words}");
            assert!(now.stays_or_goes(words), "{words}: it goes on waiting");
        }
        for words in [
            "Déjalo.",
            "No.",
            "No, gracias.",
            "Olvídalo.",
            "Leave it.",
            "Never mind.",
            "Laisse.",
            "Nein.",
        ] {
            assert_eq!(now.reply(words, Some(&now)), Some(Reply::No), "{words}");
            assert!(now.leaves_it(words) && !Question::default().leaves_it(words), "{words}");
        }
        for words in [
            "¿Ya está?",
            "¿Dónde está?",
            "Envíalo.",
            "Ya está, envíalo.",
            "Márcala tú.",
            "Put it in.",
            "Sí a todo.",
            "¿Qué hora es?",
        ] {
            assert_eq!(now.reply(words, Some(&now)), None, "{words}");
            assert!(!now.stays_or_goes(words) && !now.leaves_it(words), "{words}");
        }
        let german = question("ask_2", Tongue::chosen("de", &[]));
        assert_eq!(german.reply("Ja.", Some(&german)), Some(Reply::Yes));
    }

    /// It takes the card away, as its button "No" does. Where nothing waits it is a key, so whoever asks there hears of
    /// no answer.
    #[test]
    fn escape_is_a_no_to_whatever_waits_and_to_nothing_else() {
        let messages = [false, true].map(|talked_since| Matter::Messages { talked_since });
        let matters = [Matter::Line, Matter::Money, Matter::Theirs]
            .into_iter()
            .chain(messages);
        let asks = |name: &str, by_itself, matter| Question {
            name: name.into(),
            by_itself,
            matter,
            ..Question::default()
        };
        for (matter, by_itself) in matters.flat_map(|matter| [(matter, false), (matter, true)]) {
            let (now, before) = (asks("ask_2", by_itself, matter), asks("ask_1", by_itself, matter));
            for words in [
                "Escape.",
                "escape",
                "Esc",
                "Escape, please.",
                "Vale, escape, gracias.",
                "No, escape!",
                "Escape, bitte.",
                "エスケープ",
                "エスケープ、お願いします。",
                "이스케이프",
                "이스케이프, 부탁해요.",
            ] {
                for seen in [Some(&now), Some(&before), None] {
                    assert_eq!(now.reply(words, seen), Some(Reply::No), "{words}: {now:?}");
                }
                assert!(now.stays_or_goes(words), "{words}: {now:?}");
                assert!(!is_no(words) && !is_an_answer(words) && !is_yes_or_no(words), "{words}");
            }
            for words in ["press escape", "pulsa escape", "escape the room", "The Great Escape"] {
                let other = by_itself.then(|| Reply::Else(words.into()));
                assert_eq!(now.reply(words, Some(&now)), other, "{words}: {now:?}");
                assert!(!now.stays_or_goes(words), "{words}: {now:?}");
            }
        }
    }

    /// They read it aloud from the card.
    #[test]
    fn what_they_are_told_to_say_does_what_it_says_in_every_language() {
        let all = Language::ALL.map(Language::code);
        for language in all.into_iter().chain(["zh-Hant"]) {
            let tongue = Tongue::first_of(&[language.into()]);
            let &ToSay {
                yes,
                no,
                cancel,
                pays,
                done,
                leave,
            } = tongue.to_say();
            let reply = |words: &str, matter| {
                let question = Question {
                    name: "ask_4".into(),
                    matter,
                    tongue,
                    ..Question::default()
                };
                question.reply(words, Some(&question))
            };
            assert_eq!(reply(yes, Matter::Line), Some(Reply::Yes), "{language:?}: {yes}");
            assert_eq!(reply(yes, Matter::Money), None, "{language:?}: {yes}");
            assert_eq!(reply(pays, Matter::Money), Some(Reply::Yes), "{language:?}: {pays}");
            for words in [no, cancel] {
                for matter in [Matter::Line, Matter::Money, Matter::Theirs] {
                    assert_eq!(reply(words, matter), Some(Reply::No), "{language:?}: {words}");
                }
            }
            for words in [yes, done] {
                assert_eq!(reply(words, Matter::Theirs), Some(Reply::Yes), "{language:?}: {words}");
            }
            assert_eq!(reply(leave, Matter::Theirs), Some(Reply::No), "{language:?}: {leave}");
        }
    }

    /// In every language that there are texts in: also where it has no row of answers, and nobody hears it.
    #[test]
    fn what_a_button_says_is_an_answer_too() {
        for language in Written::all() {
            let question = Question {
                name: "ask_5".into(),
                matter: Matter::Theirs,
                tongue: Tongue::chosen(language.code(), &[]),
                ..Question::default()
            };
            let says = &language.texts().theirs;
            for (button, is) in [(says.done, Reply::Yes), (says.leave, Reply::No)] {
                for words in [button.to_owned(), format!("{}.", button.to_lowercase())] {
                    let reply = question.reply(&words, Some(&question));
                    assert_eq!(reply.as_ref(), Some(&is), "{}: {words}", language.code());
                }
            }
            let asks = format!("{}?", says.done);
            assert_eq!(
                question.reply(&asks, Some(&question)),
                None,
                "{}: {asks}",
                language.code()
            );
            // To money it says nothing.
            let pays = Question {
                matter: Matter::Money,
                ..question
            };
            assert_eq!(pays.reply(says.done, Some(&pays)), None, "{}", language.code());
        }
    }

    /// "Ja, ja, ja" is a laugh in Spanish, and nobody sends a mail by it.
    #[test]
    fn a_ja_alone_is_a_yes_where_nobody_speaks_spanish() {
        let reply = |tongue, words: &str| {
            let question = Question {
                name: "ask_2".into(),
                tongue,
                ..Question::default()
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
            for tongue in [Tongue::UNKNOWN, Tongue::ENGLISH, Tongue::SPANISH, Tongue::ONLY_SPANISH] {
                assert_eq!(reply(tongue, words), for_all, "{words} {tongue:?}");
            }
            for tongue in [Tongue::ONLY_ENGLISH, Tongue::chosen("de", &[]), Tongue::NEITHER] {
                assert_eq!(reply(tongue, words), without_spanish, "{words} {tongue:?}");
            }
        }
    }
}

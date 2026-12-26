//! What answers them is in the language that they speak: how to stop something is
//! of no use to them in another one.

use dardo_stage::{Asks, PayWords, Stops};
use dardo_text::answers::ToSay;
use dardo_text::text::without_stop;
use dardo_text::tongue::Tongue;

use crate::shortcut::esc;

/// As it is written on the key, in every language.
const ESC: &str = "Esc";

/// A question, with the two answers in words of theirs.
pub fn asks(tongue: Tongue, about: String) -> Asks {
    let &ToSay { no, yes, .. } = tongue.to_say();
    Asks {
        about,
        no,
        yes,
        is_theirs: false,
    }
}

/// What only they can do, with the two buttons that say what became of it. They are to press and
/// not only to say: in their language, also where nobody can hear it.
pub fn theirs(tongue: Tongue, about: String) -> Asks {
    let says = &tongue.texts().theirs;
    Asks {
        about: without_stop(&about).into(),
        no: says.leave,
        yes: says.done,
        is_theirs: true,
    }
}

/// What there is to say to a payment, and what its card says in the end.
pub fn pay_words(tongue: Tongue) -> PayWords {
    let &ToSay { cancel, pays, .. } = tongue.to_say();
    let texts = &tongue.texts().payment;
    PayWords {
        say: texts.say,
        no: cancel,
        yes: pays,
        paid: texts.paid,
        cancelled: texts.canceled,
    }
}

/// How to stop what is about to happen. `is_heard`: they can say it.
pub fn stops(tongue: Tongue, is_heard: bool) -> Stops {
    let texts = tongue.texts();
    let says = &texts.meanwhile;
    let (how, by) = match is_heard {
        true => (says.say_to_cancel, texts.writing.quoted(tongue.to_say().cancel)),
        false => (says.press_to_cancel, ESC.into()),
    };
    Stops {
        how,
        by: by.into(),
        key: (!is_heard).then(esc),
        done: says.stopped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_has_the_answers_of_its_language() {
        let answers = |tongue| {
            let Asks { no, yes, .. } = asks(tongue, "Lo envío".into());
            [no, yes]
        };
        assert_eq!(answers(Tongue::SPANISH), ["No", "Sí"]);
        assert_eq!(answers(Tongue::UNKNOWN), ["No", "Yes"]);
        assert_eq!(answers(Tongue::chosen("el", &[])), ["Όχι", "Ναι"]);
    }

    #[test]
    fn what_only_they_can_do_has_the_buttons_of_its_language() {
        let card = |tongue| {
            let Asks { about, no, yes, .. } = theirs(tongue, "Marca la casilla.".into());
            (about, [no, yes])
        };
        assert_eq!(
            card(Tongue::SPANISH),
            ("Marca la casilla".into(), ["Déjalo", "Ya está"])
        );
        assert_eq!(card(Tongue::UNKNOWN).1, ["Leave it", "Done"]);
    }

    #[test]
    fn a_payment_has_words_of_its_own() {
        let words = |tongue| {
            let PayWords {
                say: [before, between, after],
                no,
                yes,
                paid,
                cancelled,
            } = pay_words(tongue);
            (format!("{before}{yes}{between}{no}{after}"), [paid, cancelled])
        };
        for (tongue, to_say, ends) in [
            (Tongue::SPANISH, "Di sí, paga o cancela", ["Pagado", "Cancelado"]),
            (Tongue::UNKNOWN, "Say yes, pay or cancel", ["Paid", "Canceled"]),
        ] {
            assert_eq!(words(tongue), (to_say.to_owned(), ends));
        }
        let PayWords { no, yes, .. } = pay_words(Tongue::chosen("de", &[]));
        assert_eq!([yes, no], ["ja, bezahlen", "stopp"]);
    }

    #[test]
    fn who_is_not_heard_has_a_key() {
        let how = |tongue, is_heard| {
            let Stops { how, by, .. } = stops(tongue, is_heard);
            let [before, after] = how;
            format!("{before}{by}{after}")
        };
        assert_eq!(how(Tongue::SPANISH, true), "Di «cancela» para cancelar");
        assert_eq!(how(Tongue::SPANISH, false), "Pulsa Esc para cancelar");
        assert_eq!(how(Tongue::ENGLISH, true), "Say “cancel” to cancel");
        assert_eq!(how(Tongue::ENGLISH, false), "Press Esc to cancel");
        let french = Tongue::chosen("fr", &[]);
        assert!(how(french, true).contains(&french.texts().writing.quoted("annuler")));
        for tongue in [Tongue::ENGLISH, Tongue::SPANISH] {
            assert_eq!(stops(tongue, true).key, None);
            assert_eq!(stops(tongue, false).key, Some(esc()), "one sees it");
        }
        let done = stops(Tongue::SPANISH, true).done;
        assert_eq!(done, "Parado", "it did not cancel what they wanted to cancel");
    }
}

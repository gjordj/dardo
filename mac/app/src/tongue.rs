//! What answers them is in the language that they speak: how to stop something is
//! of no use to them in another one.

use dardo_language::{Language, Texts, texts};
use dardo_stage::{Asks, PayWords, Stops};
use dardo_text::answers::ToSay;
use dardo_text::tongue::Tongue;

use crate::shortcut::esc;

/// Of who reads this language in the windows, for what has words in two.
pub fn of_a_reader(language: Option<Language>) -> Tongue {
    match language {
        Some(Language::Spanish) => Tongue::Spanish,
        _ => Tongue::English,
    }
}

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

/// What only they can do, with what there is to say to it.
pub fn theirs(tongue: Tongue, about: String) -> Asks {
    let &ToSay { done, leave, .. } = tongue.to_say();
    Asks {
        about,
        no: leave,
        yes: done,
        is_theirs: true,
    }
}

/// What there is to say to a payment, and what its card says in the end.
pub fn pay_words(tongue: Tongue) -> PayWords {
    let &ToSay { cancel, pays, .. } = tongue.to_say();
    let notices = &texts_in(tongue).notices;
    PayWords {
        say: tongue.pick([["Say", "or"], ["Di", "o"]]),
        no: cancel,
        yes: pays,
        paid: notices.paid,
        cancelled: notices.nothing_goes_out,
    }
}

/// What it says by itself of something that they asked for.
pub fn texts_in(tongue: Tongue) -> &'static Texts {
    texts(Some(tongue.pick([Language::English, Language::Spanish])))
}

/// How to stop what is about to happen. `is_heard`: they can say it.
pub fn stops(tongue: Tongue, is_heard: bool) -> Stops {
    Stops {
        how: tongue.pick(match is_heard {
            true => {
                let cancel = tongue.to_say().cancel;
                [["Say", cancel, "to cancel"], ["Di", cancel, "para cancelar"]]
            }
            false => [["Press", "Esc", "to cancel"], ["Pulsa", "Esc", "para cancelar"]],
        }),
        key: (!is_heard).then(esc),
        done: tongue.pick(["Canceled", "Cancelado"]),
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
        assert_eq!(answers(Tongue::Spanish), ["No", "Sí"]);
        assert_eq!(answers(Tongue::Unknown), ["No", "Yes"]);
        assert_eq!(answers(Tongue::Other(Language::Greek)), ["Όχι", "Ναι"]);
        let answers = |tongue| {
            let Asks { no, yes, .. } = theirs(tongue, "Marca la casilla".into());
            [no, yes]
        };
        assert_eq!(answers(Tongue::Spanish), ["Déjalo", "Ya está"]);
        assert_eq!(answers(Tongue::Unknown), ["Leave it", "Done"]);
    }

    #[test]
    fn a_payment_has_words_of_its_own() {
        let words = |tongue| {
            let PayWords {
                say: [say, or],
                no,
                yes,
                paid,
                cancelled,
            } = pay_words(tongue);
            (format!("{say} {yes} {or} {no}"), [paid, cancelled])
        };
        for (tongue, to_say, ends) in [
            (Tongue::Spanish, "Di «sí, paga» o «cancela»", ["Pagado", "Cancelado"]),
            (Tongue::Unknown, "Say “yes, pay” or “cancel”", ["Paid", "Canceled"]),
            (
                Tongue::Other(Language::German),
                "Say “ja, bezahlen” or “stopp”",
                ["Paid", "Canceled"],
            ),
        ] {
            assert_eq!(words(tongue), (to_say.to_owned(), ends));
        }
    }

    #[test]
    fn who_is_not_heard_has_a_key() {
        let how = |tongue, is_heard| stops(tongue, is_heard).how.join(" ");
        assert_eq!(how(Tongue::Spanish, true), "Di «cancela» para cancelar");
        assert_eq!(how(Tongue::Spanish, false), "Pulsa Esc para cancelar");
        assert_eq!(how(Tongue::English, true), "Say “cancel” to cancel");
        assert_eq!(how(Tongue::English, false), "Press Esc to cancel");
        assert_eq!(how(Tongue::Other(Language::French), true), "Say “annuler” to cancel");
        assert_eq!(how(Tongue::Other(Language::French), false), "Press Esc to cancel");
        for tongue in [Tongue::English, Tongue::Spanish] {
            assert_eq!(stops(tongue, true).key, None);
            assert_eq!(stops(tongue, false).key, Some(esc()), "one sees it");
        }
        assert_eq!(stops(Tongue::Spanish, true).done, "Cancelado");
    }
}

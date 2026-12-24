//! What is a yes, a no or thanks when it is all that somebody says.

use std::sync::LazyLock;

use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use regex::Regex;

use crate::spoken::{pattern, plain, whole, word};
use crate::word_tables as tables;

/// All that they said is a yes: "sí", "vale, envíalo", "yes, thanks".
pub fn is_yes(words: &str) -> bool {
    static YES: LazyLock<Answer> =
        LazyLock::new(|| Answer::of(tables::YES.iter().chain(requests()), [&tables::THANKS]));
    YES.is(&plain(words))
}

/// All that they said is a yes, whatever waits: "sí", "sigue", and not "envíalo".
pub fn agrees(words: &str) -> bool {
    static AGREES: LazyLock<Answer> =
        LazyLock::new(|| Answer::of(tables::YES.iter().chain([&tables::GOES_ON]), [&tables::THANKS]));
    AGREES.is(&plain(words))
}

/// To something that waits for them all that they said is a yes: "sigue",
/// "great, thanks". When nothing waits, these ask for nothing.
pub fn lets_go(words: &str) -> bool {
    static GOES: LazyLock<Answer> = LazyLock::new(|| {
        let words = tables::YES.iter().chain(requests()).chain([&tables::GOES_ON]);
        Answer::of(words, [&tables::THANKS])
    });
    GOES.is(&plain(words))
}

/// All that they said is a yes that money may go by: "sí, paga", "págalo", "go ahead and
/// pay". "Sí" is none, nor "envíalo", nor what says more or asks: "no, paga Ana", "¿paga?".
pub fn says_to_pay(words: &str) -> bool {
    static PAYS: LazyLock<Answer> = LazyLock::new(|| {
        let with_it = [&tables::GOES_ON, &tables::THANKS, &tables::WITH_PAYS];
        Answer::with(tables::BEFORE_PAYS, tables::PAYS, tables::YES.iter().chain(with_it))
    });
    let line = plain(words);
    !line.contains('?') && PAYS.is(&line)
}

/// All that they said is thanks or praise, or "mm-hmm", which may be a cough: neither a
/// yes nor a no.
pub fn is_neither(words: &str) -> bool {
    static NEITHER: LazyLock<Answer> = LazyLock::new(|| Answer::of(MURMURS.iter().chain([&tables::THANKS]), []));
    NEITHER.is(&plain(words))
}

/// All that they said is "yes" or "yes, thanks", whatever it is about.
pub fn approves(words: &str) -> bool {
    static APPROVES: LazyLock<Answer> = LazyLock::new(|| Answer::of(tables::YES, [&tables::THANKS]));
    APPROVES.is(&plain(words))
}

/// "No", "not yet", and to what it is said. `line`: it is [`plain`] already.
pub fn says_no(line: &str) -> bool {
    static NO: LazyLock<Answer> = LazyLock::new(|| {
        let also = tables::YES.iter().chain(requests()).chain([&tables::WITH_A_NO]);
        Answer::of([&tables::TAKES_BACK, &tables::NO], also)
    });
    NO.is(line)
}

/// What answers a question when nothing else is said with it.
struct Answer {
    only: Regex,
    any: Regex,
}

impl Answer {
    /// One of the `words` makes it one, whichever of the `others` is with it.
    fn of<'a>(words: impl IntoIterator<Item = &'a &'a str>, others: impl IntoIterator<Item = &'a &'a str>) -> Answer {
        let others = others.into_iter().chain([&tables::FILLERS]);
        Answer::with(tables::BEFORE_AN_ANSWER, words, others)
    }

    /// The same, and no words but these and what everybody says around them. `before`:
    /// what may stand in front of each.
    fn with<'a>(
        before: &str,
        words: impl IntoIterator<Item = &'a &'a str>,
        others: impl IntoIterator<Item = &'a &'a str>,
    ) -> Answer {
        // To send it to somebody by name is a request of its own.
        let nobody = r"[^\w\W]";
        let either = |words: Vec<&str>| words.join("|").replace("{first}", "").replace("{someone}", nobody);
        let words = either(words.into_iter().copied().collect());
        let others = others.into_iter().chain(&COURTESIES).chain(&MURMURS);
        let others = either(others.copied().collect());
        let before = [&before].into_iter().chain(&OPENINGS).chain(&HESITATIONS);
        let before = either(before.copied().collect());
        Answer {
            only: whole(&format!("(?:(?:(?:{before}) )*(?:{words}|{others})(?: |$))+")),
            any: word(&[&words]),
        }
    }

    fn is(&self, line: &str) -> bool {
        static MARKS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[^\w'-]+"));
        let line = MARKS.replace_all(line, " ");
        let line = line.trim();
        self.only.is_match(line) && self.any.is_match(line)
    }
}

/// Whatever can be asked for, in a sentence about what is there.
fn requests() -> impl Iterator<Item = &'static &'static str> {
    let requests = tables::REQUESTS.iter().flat_map(|(_, words)| words.iter());
    requests.chain(tables::RETURN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asked_for::AskedFor;
    use crate::effect::Effect::{Closes, Deletes, Sends};

    #[test]
    fn a_yes_is_all_of_it() {
        // These say yes to anything.
        for words in [
            "sí",
            "Sí.",
            "Sí, sí.",
            "vale",
            "OK",
            "venga, dale",
            "claro que sí",
            "sí, por favor",
            "sí, gracias",
            "vale, perfecto, muchas gracias",
            "hazlo",
            "confirma",
            "yes",
            "yeah, go ahead",
            "do it",
            "yes, thank you",
        ] {
            assert!(is_yes(words), "{words}");
            assert!(
                AskedFor::in_words(words).covers(&[Sends, Deletes, Closes].into(), false),
                "{words}"
            );
        }
        for words in [
            "sí, envíalo",
            "envíalo",
            "envía el mensaje",
            "que lo envíes",
            "mándalo ya",
            "bórralo",
            "mételo",
            "sí, métemelo",
            "vale, ponlo ahí",
            "put it in",
            "págalo",
            "sí, paga",
            "pulsa enter",
            "send it",
            "OK, send it please",
        ] {
            assert!(is_yes(words), "{words}");
            assert!(
                !AskedFor::in_words(words).covers(&[Sends, Deletes].into(), false),
                "{words}"
            );
        }
        for words in [
            "",
            "no",
            "no, espera",
            "claro que no",
            "si quieres",
            "ya",
            "y ahora",
            "sí, pero cambia la fecha",
            "sí, y luego abre el calendario",
            "envíalo a Juan",
            "mételo en la carpeta",
            "ponlo más grande",
            "escribe a Juan",
            "tell Juan",
            "no lo envíes",
            "vale, abre el correo",
            "sí o no",
            "it",
            "sigue",
            "great, thanks",
            "gracias",
            "gracias, pero no",
        ] {
            assert!(!is_yes(words) && !approves(words), "{words}");
        }
    }

    /// With each of these somebody means the money, and it may be written down as it
    /// sounds.
    #[test]
    fn a_yes_to_money_says_that_it_is_paid() {
        for words in [
            "Sí, paga.",
            "sí, paga",
            "Vale, paga.",
            "Págalo.",
            "Sí, págala ya.",
            "Cómpralo.",
            "vale, cómpramelas",
            "Adelante, paga.",
            "Adelante con el pago.",
            "Claro que sí, págalo.",
            "Perfecto, paga, gracias.",
            "Sí, sí, paga, por favor.",
            "Venga, compra eso.",
            "Sí, págale.",
            "Puedes pagar.",
            "Haz el pago.",
            "Sí, confirma la compra.",
            "Sí, mándale el dinero.",
            // As it is heard.
            "si paga",
            "Y paga.",
            "Sipaga.",
            "Sipágalo.",
            "Eh, sí, paga lo.",
            "Yes, pay.",
            "Yes, please pay it.",
            "Pay it.",
            "Buy it.",
            "Okay, buy that one.",
            "Go ahead and pay.",
            "Sure, go ahead and buy it, thanks.",
            "Yes, you can pay now.",
            "Yes, pay her.",
            "Place the order.",
        ] {
            assert!(says_to_pay(words), "{words}");
        }
        for words in [
            "",
            "sí",
            "Vale.",
            "ok",
            "Sí, por favor.",
            "Adelante.",
            "Hazlo.",
            "Sí, envíalo.",
            "Acepta.",
            "Confirma.",
            "Yes.",
            "Go ahead.",
            "Do it.",
            "Send it.",
            // It says something else, or is said to somebody else.
            "No, paga Ana.",
            "no paga",
            "Paga Ana.",
            "Sí, paga Ana.",
            "Paga tú.",
            "Pago yo.",
            "Paga la otra.",
            "Paga la mitad.",
            "Sí, pero paga con la otra tarjeta.",
            "No lo pagues.",
            "Sí, y luego paga la luz.",
            "La compra.",
            "La paga.",
            "Lo paga.",
            "¿Paga?",
            "¿Qué paga?",
            "¿Lo paga ya?",
            "Que pague.",
            "Págame.",
            "Don't pay.",
            "Pay Ana.",
            "Pay half of it.",
            "Yes, but pay it tomorrow.",
            "Who pays?",
            "Buy two.",
            "The payment.",
        ] {
            assert!(!says_to_pay(words), "{words}");
        }
    }

    #[test]
    fn a_yes_may_be_polite_and_take_its_time() {
        for words in [
            "Sí, porfa.",
            "Bueno, vale.",
            "Bueno, pues sí.",
            "Eh, sí.",
            "Hmm, a ver, sí.",
            "Oye, sí.",
            "Ah, vale.",
            "Venga, va.",
            "Desde luego.",
            "Así es.",
            "Sí, eso mismo.",
            "Sí, esa.",
            "Sí, así está bien.",
            "Sí. Mm-hmm.",
            "Um, yes.",
            "Oh, yes please.",
            "Well, sure.",
            "Actually, yes.",
            "Exactly.",
            "Yes, that's right.",
            "Yes, that one.",
            "Looks good to me.",
            "Yes, you can.",
        ] {
            assert!(approves(words) && lets_go(words), "{words}");
        }
        for words in [
            "Sí, pero espera.",
            "Bueno, no sé.",
            "Yes, but wait.",
            // More of it is to come.
            "Sí, y",
            "Sí, bueno…",
            "Sí, eh…",
            "Vale, pues…",
            "Claro que",
            "Yes, and",
            "Yes, well…",
            "Send the",
            // These go with a yes, and are none.
            "Bueno.",
            "Eh.",
            "Hmm.",
            "Porfa.",
            "Así.",
            "You can.",
            "That's okay.",
        ] {
            assert!(!approves(words) && !lets_go(words) && !is_neither(words), "{words}");
        }
    }
}

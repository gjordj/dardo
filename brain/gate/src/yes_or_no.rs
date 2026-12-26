//! What is a yes, a no or thanks when it is all that somebody says.

use std::sync::LazyLock;

use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use regex::{Match, Regex};

use crate::rows::{self, Rows};
use crate::spoken::{plain, whole, without_signs, word};
use crate::word_tables as tables;

/// All that they said is a yes: "sí", "vale, envíalo", "yes, thanks".
pub fn is_yes(words: &str) -> bool {
    static YES: LazyLock<Answer> =
        LazyLock::new(|| Answer::of(tables::YES.iter().chain(requests()), [&tables::THANKS], &rows::YES));
    YES.is(words)
}

/// All that they said is a yes, whatever waits: "sí", "sigue", and not "envíalo".
pub fn agrees(words: &str) -> bool {
    static AGREES: LazyLock<Answer> = LazyLock::new(|| {
        Answer::of(
            tables::YES.iter().chain([&tables::GOES_ON]),
            [&tables::THANKS],
            &rows::GOES,
        )
    });
    AGREES.is(words)
}

/// To something that waits for them all that they said is a yes: "sigue",
/// "great, thanks". When nothing waits, these ask for nothing.
pub fn lets_go(words: &str) -> bool {
    static GOES: LazyLock<Answer> = LazyLock::new(|| {
        let words = tables::YES.iter().chain(requests()).chain([&tables::GOES_ON]);
        Answer::of(words, [&tables::THANKS], &rows::GOES)
    });
    GOES.is(words)
}

/// All that they said is a yes that money may go by: "sí, paga", "págalo", "go ahead and
/// pay". "Sí" is none, nor "envíalo", nor what says more or asks: "no, paga Ana", "¿paga?".
pub fn says_to_pay(words: &str) -> bool {
    static PAYS: LazyLock<Answer> = LazyLock::new(|| {
        let with_it = [&tables::GOES_ON, &tables::THANKS, &tables::WITH_PAYS];
        let others = tables::YES.iter().chain(with_it);
        Answer::with(tables::BEFORE_PAYS, tables::PAYS, others, &rows::PAYS)
    });
    !plain(words).contains('?') && PAYS.is(words)
}

/// All that they said is a yes that several messages may go by, whatever else was talked of
/// before it: "sí, envíalos", "send them all", "oui, envoie-les". "Sí" is none.
pub fn says_to_send(words: &str) -> bool {
    static SENDS: LazyLock<Answer> = LazyLock::new(|| {
        let with_it = [&tables::GOES_ON, &tables::THANKS, &tables::ALL_OF_THEM];
        Answer::of(tables::SENDS_THEM, tables::YES.iter().chain(with_it), &rows::SENDS)
    });
    !plain(words).contains('?') && SENDS.is(words)
}

/// To messages that they have just been asked about all that they said is a yes: "sí", "sí,
/// a todos", "mándalos", and not "bórralos".
pub fn agrees_to_send(words: &str) -> bool {
    static AGREES: LazyLock<Answer> = LazyLock::new(|| {
        let words = tables::YES.iter().chain([&tables::GOES_ON]).chain(tables::SENDS_THEM);
        Answer::of(words, [&tables::THANKS, &tables::ALL_OF_THEM], &rows::GOES)
    });
    AGREES.is(words) || rows::says_to_send(words)
}

/// All that they said is that they have done what only they could do: "ya está", "vale,
/// hecho", "I've ticked it". "¿Ya está?" asks.
pub fn says_done(words: &str) -> bool {
    static DONE: LazyLock<Answer> = LazyLock::new(|| {
        let others = tables::YES.iter().chain([&tables::GOES_ON, &tables::THANKS]);
        Answer::of(tables::DONE, others, &rows::DONE)
    });
    !plain(words).contains('?') && DONE.is(words)
}

/// All that they said is that they do it now: "vale, voy", "no, espera", "one moment".
pub fn is_at_it(words: &str) -> bool {
    static AT_IT: LazyLock<Answer> = LazyLock::new(|| Answer::of(tables::AT_IT, [&tables::THANKS, &"no"], None));
    AT_IT.is(words)
}

/// All that they said is thanks or praise, or "mm-hmm", which may be a cough: neither a
/// yes nor a no.
pub fn is_neither(words: &str) -> bool {
    static NEITHER: LazyLock<Answer> =
        LazyLock::new(|| Answer::of(MURMURS.iter().chain([&tables::THANKS]), [], &rows::THANKS));
    NEITHER.is(words)
}

static THANKS: LazyLock<Regex> = LazyLock::new(|| word(&[tables::THANKS]));

/// All that they said is "yes" or "yes, thanks", whatever it is about.
pub fn approves(words: &str) -> bool {
    static APPROVES: LazyLock<Answer> = LazyLock::new(|| {
        // Their first yes is looked at for thanks, and nobody is to wait for that.
        LazyLock::force(&THANKS);
        LazyLock::force(&rows::WITH_THANKS);
        Answer::of(tables::YES, [&tables::THANKS], &rows::YES)
    });
    APPROVES.is(words)
}

/// The same, and thanks or praise are in it: "vale, gracias", "OK, great". There are none in "está bien".
pub fn approves_with_thanks(words: &str) -> bool {
    let line = without_signs(&plain(words));
    // What is left without them is still a yes, and "está" is none.
    let is_beside_a_yes = |thanks: Match| approves(&[&line[..thanks.start()], &line[thanks.end()..]].concat());
    approves(words) && (rows::WITH_THANKS.has(&line, words) || THANKS.find_iter(&line).any(is_beside_a_yes))
}

/// "No", "not yet", and to what it is said.
pub fn says_no(words: &str) -> bool {
    static NO: LazyLock<Answer> = LazyLock::new(|| {
        let also = tables::YES.iter().chain(requests()).chain([&tables::WITH_A_NO]);
        Answer::of([&tables::TAKES_BACK, &tables::NO], also, &rows::NO)
    });
    NO.is(words)
}

/// All that they said is "escape" or "esc, please". It is a no to a line that waits for them, and where none does it is
/// the key: so `says_no` knows nothing of it.
pub fn says_escape(words: &str) -> bool {
    static ESCAPE: LazyLock<Answer> = LazyLock::new(|| {
        let others = [&tables::TAKES_BACK, &tables::WITH_ESCAPE];
        Answer::of([&tables::ESCAPE], others, &rows::ESCAPE)
    });
    ESCAPE.is(words)
}

/// What answers a question when nothing else is said with it.
struct Answer {
    only: Regex,
    any: Regex,
    /// The same in the other languages. `None`: only English and Spanish have words for it.
    rows: Option<&'static LazyLock<Rows>>,
}

impl Answer {
    /// One of the `words` makes it one, whichever of the `others` is with it.
    fn of<'a>(
        words: impl IntoIterator<Item = &'a &'a str>,
        others: impl IntoIterator<Item = &'a &'a str>,
        rows: impl Into<Option<&'static LazyLock<Rows>>>,
    ) -> Answer {
        let others = others.into_iter().chain([&tables::FILLERS]);
        Answer::with(tables::BEFORE_AN_ANSWER, words, others, rows)
    }

    /// The same, and no words but these and what everybody says around them. `before`:
    /// what may stand in front of each.
    fn with<'a>(
        before: &str,
        words: impl IntoIterator<Item = &'a &'a str>,
        others: impl IntoIterator<Item = &'a &'a str>,
        rows: impl Into<Option<&'static LazyLock<Rows>>>,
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
            rows: rows.into(),
        }
    }

    fn is(&self, words: &str) -> bool {
        let line = without_signs(&plain(words));
        self.only.is_match(&line) && self.any.is_match(&line) || self.rows.is_some_and(|rows| rows.has(&line, words))
    }
}

/// Whatever can be asked for, in a sentence about what is there.
fn requests() -> impl Iterator<Item = &'static &'static str> {
    let requests = tables::REQUESTS.iter().flat_map(|(_, words)| words.iter());
    requests.chain(tables::RETURN)
}

#[cfg(test)]
mod tests {
    use dardo_text::answers::ANSWERS;

    use super::*;
    use crate::asked_for::{AskedFor, is_no};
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

    /// As it is heard, too.
    #[test]
    fn a_yes_to_messages_says_that_they_are_sent() {
        for words in [
            "Sí, envíalos.",
            "Envíalos.",
            "Vale, mándalos.",
            "Sí, sí, mándalos ya, por favor.",
            "Mándaselos a todos.",
            "Sí, envía los mensajes.",
            "Envíalo todo.",
            "Adelante, envíalos todos.",
            "Sí, puedes enviarlos.",
            "Sí, que los envíes.",
            "Perfecto, envíalos, gracias.",
            "si envialos",
            "Envía.",
            "Yes, send them.",
            "Send them all.",
            "Go ahead and send them, thanks.",
            "OK, send all of them.",
            "Sure, send it to everyone.",
            "Please send the messages now.",
            // A language each.
            "Oui, envoie-les.",
            "Envoie les tous, merci !",
            "Ja, schick sie ab.",
            "Ok, abschicken bitte.",
            "Sì, inviali.",
            "Manda pure, grazie.",
            "Sim, pode enviar.",
            "Ja, verstuur ze allemaal.",
            "Stuur maar.",
            "Tak, wyślij je.",
            "Ναι, στείλ’ τα όλα.",
            "نعم، أرسلها كلها.",
            "はい、全部送ってください。",
            "네, 다 보내 줘.",
            "好的，都发吧。",
            "Vâng, gửi đi.",
        ] {
            assert!(says_to_send(words) && agrees_to_send(words), "{words}");
        }
        for words in [
            "Sí.",
            "Vale.",
            "Sigue.",
            "Sí, todos.",
            "Sí, a todos.",
            "Adelante, por favor.",
            "Yes.",
            "Yes, all of them.",
            "Yes to all.",
            "Go on.",
            "Oui.",
            "Ja, bitte.",
            "はい。",
        ] {
            assert!(!says_to_send(words) && agrees_to_send(words), "{words}");
        }
        for words in [
            "",
            "Gracias.",
            "Todos.",
            "A todos.",
            "No los envíes.",
            "No, no los mandes.",
            "Bórralos.",
            "Sí, bórralos.",
            "Ciérralos.",
            "Págalos.",
            "Sí, paga.",
            // To somebody else, to who talks, or not all of them.
            "Envíamelos.",
            "Mándame los mensajes.",
            "Envíalos a Nora.",
            "Envía el de Nora.",
            "Envía el primero.",
            "Los envío yo.",
            "Sí, menos a Theo.",
            "Sí, pero a Theo no.",
            "Send them to Nora.",
            "Send me the messages.",
            "Send the first one.",
            "Yes, but not to Theo.",
            "Don't send them.",
            "Delete them.",
            "Envoie-les à Nora.",
            "Non, ne les envoie pas.",
            "Schick mir das.",
            "Ja, schick sie nicht.",
            "Schick sie an Theo.",
            "Inviali a Nora.",
            "Não envie.",
            "Wyślij je do Theo.",
            "不要发送。",
            "送らないで。",
            "Đừng gửi.",
        ] {
            assert!(!says_to_send(words) && !agrees_to_send(words), "{words}");
        }
        // They ask.
        assert!(!says_to_send("¿Los envía?") && !says_to_send("Send them?"));
        assert!(!says_to_send("Envoie-les ?") && !agrees_to_send("送って？"));
        // Alone these ask for something, and they are no yes to whatever waits.
        for words in ["Envoie-le.", "Schick sie ab.", "Wyślij je.", "送って。"] {
            assert!(!agrees(words) && !approves(words) && !says_to_pay(words), "{words}");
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

    /// Each way of the table, held against English, Spanish and all of the other rows.
    #[test]
    fn every_word_is_what_it_means_and_nothing_else() {
        let is = |words: &str| {
            [
                lets_go(words),
                approves(words),
                is_neither(words),
                says_no(words),
                says_to_pay(words),
            ]
        };
        for row in &ANSWERS {
            for (cell, means) in [
                (row.yes, [true, true, false, false, false]),
                (row.go_on, [true, false, false, false, false]),
                (row.thanks, [false, false, true, false, false]),
                (row.no, [false, false, false, true, false]),
                (row.stop, [false, false, false, true, false]),
                (row.cancel, [false, false, false, true, false]),
                (row.yes_to_all, [false; 5]),
                (row.ask_no_more, [false; 5]),
                (row.ask_first, [false; 5]),
            ] {
                for way in cell.split('|') {
                    assert_eq!(is(way), means, "{:?}: {way}", row.language);
                }
            }
            for way in row.pays.split('|') {
                // "Paga" alone is a request in Spanish as well, and that lets a line go.
                assert_eq!(is(way)[1..], [false, false, false, true], "{:?}: {way}", row.language);
                assert!(!agrees_to_send(way), "{:?}: {way}", row.language);
            }
            for way in row.sends.split('|') {
                // So is "manda", and none of these is a yes but to what sends.
                assert_eq!(is(way)[1..], [false; 4], "{:?}: {way}", row.language);
                assert!(
                    !agrees(way) && says_to_send(way) && agrees_to_send(way),
                    "{:?}: {way}",
                    row.language
                );
            }
            for way in row.please.split('|').chain(row.fillers.split('|')) {
                let [goes, is_yes, _, _, pays] = is(way);
                // "お願いします" is "please", and "please do".
                assert_eq!(
                    goes,
                    row.go_on.split('|').any(|yes| yes == way),
                    "{:?}: {way}",
                    row.language
                );
                assert!(!is_yes && !pays, "{:?}: {way}", row.language);
            }
        }
    }

    /// As the ears write it down, a language each line.
    #[test]
    fn a_yes_is_one_in_every_language() {
        for words in [
            "Oui. | Oui, merci. | Bien sûr ! | Vas-y. | D’accord, s’il te plaît.",
            "Ja, bitte. | Klar! | Mach das. | Ja, genau, danke. | Ok, gerne.",
            "Sì. | Sì, grazie. | Certo che sì! | Va bene, per favore.",
            "Sim. | Sim, por favor. | Claro que sim! | Pode, obrigado.",
            "Ja, graag. | Doe maar. | Jazeker, dank je. | Oké.",
            "Tak. | Tak, proszę. | Jasne, że tak. | Dobrze, dzięki.",
            "Ναι. | Ναι, παρακαλώ. | ΒΕΒΑΙΑ | Εντάξει, ευχαριστώ. | Κάν’ το.",
            "نعم | نعم، من فضلك. | أكيد. | طبعًا، شكرًا.",
            "はい。 | はい、お願いします。 | はいお願いします | もちろんです。 | うん、いいよ。",
            "네. | 네, 부탁해요. | 그래요. | 그렇게해줘. | 네, 지금 해 줘.",
            "好。 | 好的，谢谢。 | 好的谢谢 | 是的。 | 當然可以！ | 可以，請。",
            "Có. | Vâng ạ. | Dạ, được. | Đồng ý. | ĐÚNG RỒI, cảm ơn.",
        ] {
            for words in words.split(" | ") {
                assert!(lets_go(words) && approves(words) && is_yes(words), "{words}");
                assert!(!says_no(words) && !is_neither(words) && !says_to_pay(words), "{words}");
                assert!(
                    AskedFor::in_words(words).covers(&[Sends, Deletes].into(), false),
                    "{words}"
                );
            }
        }
    }

    #[test]
    fn thanks_are_in_a_yes_or_they_are_not() {
        for words in [
            "Vale, gracias.",
            "Sí, muchas gracias.",
            "Vale, perfecto, muy bien.",
            "OK, thanks!",
            "Sounds good to me, thank you very much.",
            "Great, yes.",
            "Oui, merci.",
            "Klar, danke.",
            "Va bene, grazie.",
            "はい、ありがとうございます。",
            "好的谢谢",
            "嗯，好的，谢谢。",
            "Vâng, cảm ơn.",
        ] {
            assert!(approves_with_thanks(words), "{words}");
        }
        for words in [
            "Vale.",
            "Vale, está bien.",
            "Me parece bien.",
            "Sounds good to me.",
            "Oui, bien sûr.",
            "Va bene.",
            "はい、お願いします。",
            // They hum, and thank nobody.
            "うん、やって。",
            "음, 네.",
            "흠, 좋아요.",
            "嗯，好的。",
            "嗯嗯，可以。",
            "Dạ, được.",
            "Ừ, đúng rồi.",
        ] {
            assert!(approves(words) && !approves_with_thanks(words), "{words}");
        }
        // It is no yes at all.
        for words in [
            "Gracias.",
            "Great, thanks.",
            "No, gracias.",
            "Vale, gracias, y borra la nota.",
        ] {
            assert!(!approves_with_thanks(words), "{words}");
        }
    }

    #[test]
    fn a_no_is_one_in_every_language() {
        for words in [
            "Non. | Non merci. | Pas encore. | Attends un peu. | Non, arrête !",
            "Nein. | Nein, danke. | Noch nicht. | Moment mal, bitte. | Ja, gleich.",
            "No, grazie. | Non ancora. | Aspetta un attimo. | Basta!",
            "Não. | Não, obrigada. | Ainda não. | Espera aí. | Para, por favor.",
            "Nee. | Nee, dank u wel. | Nog niet. | Wacht even. | Laat maar.",
            "Nie. | Nie, dziękuję. | Jeszcze nie. | Poczekaj chwilę. | Nieważne.",
            "Όχι. | Όχι, ευχαριστώ. | Όχι ακόμα. | Μια στιγμή.",
            "لا | لا، شكرًا. | ليس بعد. | انتظر لحظة.",
            "いいえ。 | いいえ、結構です。 | まだです。 | ちょっと待って。 | だめ！ | 止めて。",
            "아니요. | 아니, 괜찮아요. | 아직 아니야. | 잠깐만요.",
            "不。 | 不用了，谢谢。 | 还没有。 | 等一下。 | 别。",
            "Không. | Không, cảm ơn. | Chưa. | Đợi một chút. | Đừng!",
            // The same sounds, written in other words.
            "ダメだ。 | 今はダメ。 | Zometeen. | Nehor. | 실어.",
        ] {
            for words in words.split(" | ") {
                assert!(says_no(words) && is_no(words), "{words}");
                assert!(!lets_go(words) && !approves(words) && !is_neither(words), "{words}");
                // And what they asked for before has to wait.
                let asked = AskedFor::in_words(&format!("send it\n{words}"));
                assert!(asked.objects(Some(&[Sends].into())).is_some(), "{words}");
            }
        }
    }

    #[test]
    fn a_yes_to_money_says_so_in_every_language() {
        for words in [
            "Oui, paie. | Paie-le. | Vas-y, achète. | Confirme le paiement, s’il te plaît.",
            "Ja, bezahl. | Jetzt bezahlen. | Kauf das, danke. | Sì, paga. | Conferma l’acquisto.",
            "Sim, paga. | Sim, comprar. | Pode pagar. | Faz o pagamento. | Ja, betaal maar. | Koop het. | Tak, zapłać.",
            "Potwierdź płatność.",
            "Ναι, πλήρωσέ το. | نعم، ادفع. | はい、払って。 | 購入してください。 | 네, 결제해 줘. | 결제해주세요.",
            "好的，付款。 | 确认支付。 | 買吧。 | Vâng, thanh toán đi. | Trả tiền.",
        ] {
            for words in words.split(" | ") {
                assert!(says_to_pay(words) && !approves(words), "{words}");
            }
        }
        for words in [
            "Oui. | Ja, bitte. | Sì, certo. | Sim. | Tak. | Ναι. | نعم | はい、お願いします。 | 네. | 好的。 | Vâng.",
            // It says something else, or is said to somebody else.
            "Paie Anna. | Non, paie Anna. | Anna bezahlt. | Nein, bezahl das nicht. | Paga Anna. | Não paga.",
            "Betaal Anna. | Zapłać Annie. | 不付款。 | 払わないで。 | Đừng thanh toán.",
            // They ask.
            "Paie ? | Bezahlen? | Paga? | 付款？ | 付款吗 | 결제해? | 払って？",
            // A number, and "they paid".
            "Ja, Zahl. | Ja, Zahlen. | Πλήρωσε.",
            // "Can you pay?" is for whoever stands there, and nobody hears its question mark.
            "Tu peux payer. | Puoi pagare. | Kannst du zahlen. | Kun je betalen.",
        ] {
            for words in words.split(" | ") {
                assert!(!says_to_pay(words), "{words}");
            }
        }
    }

    #[test]
    fn what_is_not_sure_is_no_yes() {
        for words in [
            // "Pardon?"
            "はい？ | 네? | Ναι; | نعم؟ | Oui ? | Ja, bitte? | 好？",
            // More of it is to come, in English and in Spanish too.
            "Oui, et | Ja, und | Sì, e | Sim, então | Ja, maar | Tak, ale | Ναι, και | はい、では | 好，那 | Vâng, thì",
            "OK, so… | OK, to… | Ok, este… | Ok, la… | Ok, es… | Ok, el…",
            "Ok, maintenant… | Ok, tu peux… | Ok, jetzt… | Ok, das… | Ok, het… | Ok, puoi… | Ok, questo…",
            "Ok, bom… | Ok, você pode… | Ok, możesz… | Οκ, μπορείς… | はい、それを… | 네, 이거… | 好，那个…",
            // Laughs.
            "Ja. | Ja, ja, ja. | Ja, ja, claro. | Ay, ja, ja. | Jajaja.",
            // Their marks are missing, and they are something else.
            "Co. | Dung. | Dừng. | Đừng.",
            // One letter of it is a word.
            "好不好 | 是不是 | 不错 | 对不起",
            "いいですね。 | Na ja. | Pas mal. | Nicht schlecht. | Va bene così. | 可以了 | 그럼",
            // "Fine", and "no, thanks".
            "いいよ。 | はい、大丈夫です。 | はい、結構です。 | 네, 괜찮아요.",
            // They choose one of several.
            "Quello giusto. | 这个好。 | 이거 좋아.",
        ] {
            for words in words.split(" | ") {
                assert!(!lets_go(words) && !approves(words) && !says_to_pay(words), "{words}");
            }
        }
        // Nor are these a no.
        for words in [
            "好不好",
            "不错",
            "いいですね",
            "Pas mal",
            "Nicht schlecht",
            "Kein Problem",
        ] {
            assert!(!says_no(words), "{words}");
        }
    }
}

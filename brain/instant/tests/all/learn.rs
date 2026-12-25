//! What the windows tell people to say, in "What you can say" and in "What's new": Dardo
//! understands all of it. Nobody finds out there that it does not.

use dardo_gate::is_yes_or_no;
use dardo_instant::{Last, Situation, recognize, taught};
use dardo_language::learn::{How, Thing};
use dardo_language::{Language, Texts, WRITTEN};
use dardo_speech::{is_mute, is_stop};

use crate::spoken::LIVE;

/// They pressed "Try it" in a window of Dardo.
const TYPED: Situation = Situation {
    app: Some("Dardo"),
    overheard: false,
    ..LIVE
};

fn things(texts: &Texts) -> impl Iterator<Item = &'static Thing> + Clone {
    let learn = texts.learn.groups.iter().flat_map(|group| group.things);
    learn.chain(texts.news.versions.iter().flat_map(|version| version.new))
}

/// On a page, in the terminal, or right after what they are about.
fn is_an_order_somewhere(says: &str) -> bool {
    let in_app = |app| Situation {
        app: Some(app),
        ..TYPED
    };
    let after = |last: fn(f64) -> Last| Situation {
        last: Some(last(LIVE.now - 3.0)),
        ..TYPED
    };
    let there = [
        in_app("Google Chrome"),
        in_app("Terminal"),
        after(Last::scrolled),
        after(Last::wrote),
        after(Last::stays),
        crate::spoken::after("press cmd+2"),
    ];
    let needs_nothing = is_stop(says) || is_mute(says) || is_yes_or_no(says) || taught(says).is_some();
    needs_nothing || there.iter().any(|there| recognize(says, there).is_some())
}

#[test]
fn what_they_can_try_is_an_order_or_one_that_a_model_knows() {
    for (language, texts) in WRITTEN {
        let tried = things(texts).filter(|thing| thing.how == How::Tried);
        let mut others: Vec<_> = tried.map(|thing| thing.says).collect();
        others.retain(|says| recognize(says, &TYPED).is_none());
        others.sort_unstable();
        others.dedup();
        let known: &[&str] = match language {
            Language::Spanish => &[
                "Activa Night Shift",
                "Apunta comprar leche",
                "Enséñame dónde está el reloj",
                "¿Cuánto has gastado hoy?",
                "¿Qué hay en mi pantalla?",
                "¿Qué recuerdas de mí?",
            ],
            _ => &[
                "How much have you used today?",
                "Put milk on my list",
                "Show me where the clock is",
                "Turn on Night Shift",
                "What do you remember about me?",
                "What’s on my screen?",
            ],
        };
        assert_eq!(others, known, "{language:?}");
    }
}

/// "“Quieter”, or “mute the sound”".
#[test]
fn what_stands_in_quotation_marks_beside_it_is_an_order_too() {
    let quoted = |text: &'static str| text.split(['“', '”', '«', '»']).skip(1).step_by(2);
    for (_, texts) in WRITTEN {
        let said = things(texts).filter(|thing| thing.how != How::Always);
        for says in said.flat_map(|thing| quoted(thing.does)) {
            assert!(is_an_order_somewhere(says), "{says}");
        }
    }
}

/// Nobody has to speak another language to be understood at once.
#[test]
fn what_needs_no_model_in_one_language_needs_none_in_the_others() {
    let is_said = |thing: &&Thing| matches!(thing.how, How::Tried | How::Needs(_));
    let [english, others @ ..] = WRITTEN.map(|(_, texts)| things(texts).filter(is_said));
    for other in others {
        for (one, other) in english.clone().zip(other) {
            let [one, other] = [one.says, other.says];
            assert_eq!(
                is_an_order_somewhere(one),
                is_an_order_somewhere(other),
                "{one}, {other}"
            );
        }
    }
}

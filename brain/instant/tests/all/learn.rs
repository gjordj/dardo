//! What the windows tell people to say, in "What you can say", in "What's new" and where they
//! need it: Dardo understands all of it. Nobody finds out there that it does not.

use dardo_gate::is_yes_or_no;
use dardo_instant::{Intent, Last, Situation, recognize, taught};
use dardo_language::learn::{How, Thing};
use dardo_language::writing::in_quotes;
use dardo_language::{Texts, Written};
use dardo_speech::{is_mute, is_stop};
use dardo_text::tongue::Tongue;

use crate::spoken::LIVE;

/// They pressed "Try it" in a window of Dardo.
const TYPED: Situation = Situation {
    app: Some("Dardo"),
    overheard: false,
    ..LIVE
};

/// In these two Dardo knows by itself nearly all that one can say to it. In others a model
/// has to.
const KNOWN: [&str; 2] = ["en", "es"];

fn texts(code: &str) -> &'static Texts {
    Written::of(code).unwrap().texts()
}

fn things(texts: &Texts) -> impl Iterator<Item = &'static Thing> {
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
    let needs_nothing = is_stop(says) || is_mute(says) || is_yes_or_no(says) || taught(says, Tongue::UNKNOWN).is_some();
    needs_nothing || there.iter().any(|there| recognize(says, there).is_some())
}

#[test]
fn what_they_can_try_is_an_order_or_one_that_a_model_knows() {
    for language in KNOWN {
        let tried = things(texts(language)).filter(|thing| thing.how == How::Tried);
        let mut others: Vec<_> = tried.map(|thing| thing.says).collect();
        others.retain(|says| recognize(says, &TYPED).is_none());
        others.sort_unstable();
        others.dedup();
        let known: &[&str] = match language {
            "es" => &[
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
        assert_eq!(others, known, "{language}");
    }
}

/// "“Quieter”, or “mute the sound”".
#[test]
fn what_stands_in_quotation_marks_beside_it_is_an_order_too() {
    let quoted = |text: &'static str| text.split(['“', '”', '«', '»']).skip(1).step_by(2);
    for language in KNOWN {
        let said = things(texts(language)).filter(|thing| thing.how != How::Always);
        for says in said.flat_map(|thing| quoted(thing.does)) {
            assert!(is_an_order_somewhere(says), "{says}");
        }
    }
}

/// Where they need it now, in all languages. Whoever speaks one that Dardo does not hear is told
/// to say it in another.
#[test]
fn what_a_text_tells_them_to_say_is_an_order_in_every_language() {
    type IsIt = fn(&Intent) -> bool;
    let after_something_failed = Situation {
        last: Some(Last::stays(LIVE.now - 3.0)),
        ..TYPED
    };
    let does = |text: &str, there: &Situation| {
        let letters: Vec<char> = text.chars().collect();
        let quoted = in_quotes(text).remove(0);
        let says: String = letters[quoted.start + 1..quoted.end - 1].iter().collect();
        recognize(says.trim(), there)
    };
    let mut wrong = vec![];
    for language in Written::all() {
        let texts = language.texts();
        let told: [(&str, &Situation, IsIt); 5] = [
            (texts.welcome.open, &TYPED, |does| matches!(does, Intent::Open(_))),
            (texts.menu_box.say_something, &TYPED, |does| {
                matches!(does, Intent::Open(_))
            }),
            (texts.welcome.report, &after_something_failed, |does| {
                *does == Intent::Report
            }),
            (texts.unseen.something_asks, &TYPED, |does| {
                *does == Intent::Press("escape".into())
            }),
            (texts.not_done.no_pointer, &TYPED, |does| *does == Intent::Click),
        ];
        for (text, there, is_it) in told {
            let does = does(text, there);
            if !does.as_ref().is_some_and(is_it) {
                wrong.push(format!("{}: {text}: {does:?}", language.code()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What somebody may have said of a text when they take a breath.
fn beginnings(text: &str) -> impl Iterator<Item = &str> {
    // Where there is no space between words, each letter may be the end of one.
    let ends: Vec<usize> = match text.contains(' ') {
        true => text.match_indices(' ').map(|(at, _)| at).collect(),
        false => text.char_indices().map(|(at, _)| at).skip(1).collect(),
    };
    ends.into_iter().chain([text.len()]).map(move |end| &text[..end])
}

/// Some say the question again, and take a breath: what they said until then must not stop what
/// they were asked about.
#[test]
fn no_question_begins_with_a_word_that_stops_dardo() {
    let mut wrong = vec![];
    for language in Written::all() {
        let asks = &language.texts().asks;
        for text in [
            asks.close_tab,
            asks.close_window,
            asks.close_windows,
            asks.quit_this,
            asks.delete_it,
            asks.delete_selected,
            asks.delete_text,
            asks.remove_it,
            asks.empty_trash,
            asks.pay_it,
            asks.buy_it,
            asks.order_it,
            asks.send_it,
            asks.send_mail,
            asks.send_message,
            asks.send_money,
            asks.publish,
            asks.run_written,
            asks.sign_in,
            asks.leave,
            asks.confirm,
            asks.forget_all,
        ] {
            if beginnings(text).any(is_stop) {
                wrong.push(format!("{}: {text}", language.code()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Nor may it answer for them: "Có" is a yes in Vietnamese, and all the messages would go out.
#[test]
fn no_question_about_messages_begins_with_an_answer() {
    let mut wrong = vec![];
    for language in Written::all() {
        let messages = &language.texts().messages;
        let counted = [1, 2, 5].map(|count| {
            [
                messages.send(count),
                messages.left(count),
                messages.left_to(count, "Ada"),
            ]
        });
        let waiting = [messages.still_waits, messages.still_wait].map(String::from);
        for text in counted.into_iter().flatten().chain(waiting) {
            if beginnings(&text).any(|words| is_stop(words) || is_yes_or_no(words)) {
                wrong.push(format!("{}: {text}", language.code()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Nobody has to speak another language to be understood at once.
#[test]
fn what_needs_no_model_in_one_language_needs_none_in_the_others() {
    let is_said = |thing: &&Thing| matches!(thing.how, How::Tried | How::Needs(_));
    let [english, spanish] = KNOWN.map(|language| things(texts(language)).filter(is_said));
    for (one, other) in english.zip(spanish) {
        let [one, other] = [one.says, other.says];
        assert_eq!(
            is_an_order_somewhere(one),
            is_an_order_somewhere(other),
            "{one}, {other}"
        );
    }
}

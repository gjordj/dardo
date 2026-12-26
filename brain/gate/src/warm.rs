//! The patterns of the rules are built when they are first asked for. That
//! takes a twentieth of a second, which the first line of the user would wait.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dardo_kernel::Platform;
use dardo_kernel::config::RiskCheck;
use dardo_lines::{Command, Element, Verb};
use dardo_text::tongue::Tongue;
use futures_util::FutureExt;
use futures_util::future::{LocalBoxFuture, ready};

use crate::{
    Ask, AskedFor, Asks, Confirm, Effects, Gate, Landing, Matter, May, Question, Reply, Settings, Verdict,
    asks_for_a_person, is_an_answer, is_another_try, is_yes_or_no, takes_off, what_of_the_others,
};

/// Judges a text, a Return, a button and an answer that nobody wrote or gave, so
/// that the next ones find the patterns there. For a thread of its own, when the
/// program starts.
pub fn warm() {
    for matter in [
        Matter::Line,
        Matter::Money,
        Matter::Messages { talked_since: false },
        Matter::Messages { talked_since: true },
        Matter::Theirs,
    ] {
        answer("open the mail", matter);
        answer("send it and don't ask me again", matter);
    }
    for asked in [
        "ask me first\ndon't send it without asking me\nsend it",
        // They are asked about the Return.
        "type hello to all\ntype a note to Ana",
    ] {
        judge(asked, "hello", ["Message", "Delete"]);
    }
    what_of_the_others("no, to Ana", &["Ana"]);
    for said in ["don't write to Ana", "to Ana and to Pablo no"] {
        takes_off(said, "Ana");
    }
    AskedFor::in_words("write, to Ana: hello").sends_to(&["Ana".to_owned()]);
    // What costs is looked at more closely.
    judge("pay Ana 20 and order me some cookies", "hello", ["Message", "Order"]);
    is_another_try("Order");
    asks_for_a_person(&Element {
        role: "AXCheckBox".to_owned(),
        title: "Order".to_owned(),
        ..Element::default()
    });
}

/// What they say to a line that waits for them.
fn answer(words: &str, matter: Matter) {
    let line = Question {
        matter,
        tongue: Tongue::NEITHER,
        ..Question::default()
    };
    line.reply(words, None);
    is_an_answer(words);
    is_yes_or_no(words);
}

/// What the user `asked` for, in a field and with a button of these names.
fn judge(asked: &str, text: &str, [field, button]: [&str; 2]) {
    let settings = Settings {
        platform: Platform::host(),
        live: true,
        asks: Asks::First,
        may: May::default(),
        risk_check: RiskCheck::Mutating,
        fast_path: true,
        threshold: 1.0,
        timeout: Duration::ZERO,
    };
    let user = Rc::new(Somebody(AskedFor::in_words(asked)));
    let gate = Gate::new(None, user, settings, Rc::default());
    let element = |role: &str, title: &str, dialog: String| Element {
        role: role.into(),
        title: title.into(),
        dialog,
        ..Element::default()
    };
    let field = element("AXTextArea", field, String::new());
    let button = element("AXButton", button, format!("{button} Report 12?"));
    for (verb, on) in [
        (Verb::Type(text.into()), &field),
        (Verb::Press(vec!["return"]), &field),
        (Verb::Press(vec!["space"]), &button),
    ] {
        let cmd = Command::new(verb);
        let landing = Landing {
            targets: vec![Arc::new(on.clone())],
            ..Landing::default()
        };
        let judged = async {
            gate.finalize(&cmd, gate.assess(&cmd, None, "", &landing, true).await)
                .await
        };
        judged
            .now_or_never()
            .expect("without a decider there is nothing to wait for");
    }
}

/// They asked for this, and answer nothing.
struct Somebody(AskedFor);

impl Confirm for Somebody {
    fn asked_for(&self) -> AskedFor {
        self.0.clone()
    }

    fn reported_held(&self) -> Option<Vec<String>> {
        Some(vec![])
    }

    fn decided(&self, _: &Command, _: &Verdict) {}

    fn ask(&self, _: Ask) -> LocalBoxFuture<'_, Reply> {
        Box::pin(ready(Reply::Nothing))
    }

    fn settles(&self, _: &Effects) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linear::BUILT;

    /// It notices what is missing when it runs alone: the other tests build the
    /// patterns, too.
    #[test]
    fn the_first_line_of_the_user_finds_the_patterns_there() {
        warm();
        let built = BUILT.get();
        for asked in [
            "escribe llego tarde y envíalo",
            "abre el correo",
            "pregúntame antes, no lo envíes",
            "escribe hola a todos",
            "escribe un correo a Ana diciendo que llego tarde",
        ] {
            judge(asked, "llego tarde", ["Mensaje", "Eliminar"]);
        }
        judge("paga 20 a Ana y pídeme unas galletas", "gracias", ["Mensaje", "Pedir"]);
        for said in [
            "sí",
            "はい",
            "no, espera",
            "Ja.",
            "thanks",
            "abre el correo",
            "te digo que sí a todo",
        ] {
            for talked_since in [false, true] {
                answer(said, Matter::Messages { talked_since });
            }
            answer(said, Matter::Line);
            answer(said, Matter::Money);
            answer(said, Matter::Theirs);
        }
        assert_eq!(BUILT.get(), built);
    }
}

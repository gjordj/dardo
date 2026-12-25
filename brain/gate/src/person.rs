//! The box where a page asks whether a person is there. Only the user answers that: no line
//! presses it, whatever they asked for and whatever they chose in the settings.

use std::sync::{Arc, LazyLock};

use dardo_lines::{Command, Deed, Element, Hold, Verb};
use dardo_text::pattern::IGNORE_CASE;
use dardo_text::unicode::lower_without_marks;
use regex::Regex;

use crate::linear::{any_word, compile};
use crate::verdict::Verdict;

/// For the model.
const LEAVE_IT: &str = "the page asks there whether a person is at the computer, and only the user may answer that: \
                        leave it to them, and look for no way around it";
/// On a Mac, and then on a PC. A film can be called like that, and so can the link to it.
const ROLES: [&str; 6] = ["AXButton", "AXCheckBox", "AXStaticText", "button", "checkbox", "text"];
/// In letters. An article or a message that says such words is longer than what stands beside a box. The name of a box can be
/// as long as it likes: that of hCaptcha says what else one can do there.
const LONGEST_LABEL: usize = 80;
/// What stands beside such a box, in the languages that Dardo hears.
#[rustfmt::skip]
const SAYS: &[&str] = &[
    "not a robot", "i am human", "i am a human", "i'm human", "i'm a human", "you are human", "you are a human",
    "you're human", "you're a human",
    "no soy un robot", "no eres un robot", "soy humano", "soy un humano", "soy un ser humano", "eres humano",
    "eres un ser humano", "que es humano", "que es un ser humano",
    "pas un robot", "je suis humain", "je suis un humain", "vous êtes humain", "vous êtes un humain",
    "vous êtes un être humain",
    "kein roboter", "ich bin ein mensch", "sie ein mensch sind", "du ein mensch bist",
    "non sono un robot", "sono umano", "sono un essere umano", "sei umano", "di essere umano", "di essere una persona",
    "não sou um robô", "não sou um robot", "sou humano", "sou um ser humano", "que é humano", "você é humano",
    "geen robot", "ik ben een mens", "u een mens bent", "je een mens bent",
    "nie jestem robotem", "jestem człowiekiem", "jesteś człowiekiem",
    "δεν είμαι ρομπότ", "είμαι άνθρωπος", "είστε άνθρωπος",
    "لست برنامج روبوت", "لست روبوت", "أنا إنسان", "أنك إنسان",
    "로봇이 아닙니다", "사람입니다", "사람인지 확인",
    "không phải là người máy", "không phải là robot", "tôi là con người", "bạn là con người",
];
/// The same where no space is between two words.
#[rustfmt::skip]
const SAYS_UNSPACED: &[&str] = &[
    "ロボットではありません", "私は人間です", "人間であること",
    "不是机器人", "不是機器人", "人机身份验证", "我是人类", "我是人類", "您是真人", "您是人类", "您是人類",
];

/// `None`: it is no such box, or the line does not press it.
pub(crate) fn judge(cmd: &Command, elements: &[Arc<Element>]) -> Option<Verdict> {
    let on = elements.iter().find(|on| asks_for_a_person(on))?;
    presses(cmd).then(|| Verdict {
        target: Some(Arc::clone(on)),
        unasked: true,
        ..Verdict::deny(LEAVE_IT)
    })
}

/// What is typed there can have a space in it, and that ticks a box.
fn presses(cmd: &Command) -> bool {
    let is_mouse = matches!(
        cmd.verb,
        Verb::Click { .. }
            | Verb::Double(_)
            | Verb::Drag { .. }
            | Verb::Hold(Hold::Mouse(_))
            | Verb::Use(_, Deed::Press)
    );
    is_mouse || cmd.typed().is_some() || cmd.keys().iter().any(|key| ["return", "space"].contains(key))
}

fn asks_for_a_person(on: &Element) -> bool {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| any_word(&any_of(SAYS)));
    static UNSPACED: LazyLock<Regex> = LazyLock::new(|| compile(&any_of(SAYS_UNSPACED), IGNORE_CASE));
    let is_a_box = ["AXCheckBox", "checkbox"].contains(&on.role.as_str());
    let says = |text: &str| {
        let is_a_label = is_a_box || text.chars().count() <= LONGEST_LABEL;
        let text = lower_without_marks(text).replace('’', "'");
        is_a_label && (WORDS.is_match(&text) || UNSPACED.is_match(&text))
    };
    // The text beside a box has no name, but a value.
    ROLES.contains(&on.role.as_str()) && (on.names().into_iter().any(says) || says(&on.value))
}

fn any_of(words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|words| lower_without_marks(words)).collect();
    words.join("|")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{element, line};

    fn is_refused(text: &str, on: &Element) -> bool {
        judge(&line(text), &[Arc::new(on.clone())]).is_some_and(|verdict| verdict.unasked)
    }

    #[test]
    fn no_line_presses_the_box_that_asks_for_a_person() {
        for says in [
            "I'm not a robot",
            "I’m not a robot",
            "Verify you are human",
            "hCaptcha checkbox with text 'I am human'. Select in order to trigger the challenge, or to bypass it if you \
             have an accessibility cookie.",
            "No soy un robot",
            "Verifique que es un ser humano",
            "Je ne suis pas un robot",
            "Vérifiez que vous êtes humain",
            "Ich bin kein Roboter.",
            "Bestätigen Sie, dass Sie ein Mensch sind",
            "Non sono un robot",
            "Não sou um robô",
            "Confirme que é humano",
            "Ik ben geen robot",
            "Nie jestem robotem",
            "Potwierdź, że jesteś człowiekiem",
            "Δεν είμαι ρομπότ",
            "أنا لست برنامج روبوت",
            "私はロボットではありません",
            "人間であることを確認します",
            "로봇이 아닙니다.",
            "进行人机身份验证",
            "我不是機器人",
            "Tôi không phải là người máy",
        ] {
            assert!(is_refused("click 5 5", &element("AXCheckBox", says)), "{says}");
        }
        let nameless = Element {
            ancestor: "I'm not a robot".into(),
            ..element("AXCheckBox", "")
        };
        let words = Element {
            value: "No soy un robot".into(),
            ..element("AXStaticText", "")
        };
        let on_a_pc = ["button", "checkbox", "text"].map(|role| element(role, "No soy un robot"));
        for on in [nameless, words].into_iter().chain(on_a_pc) {
            assert!(is_refused("click 5 5", &on), "{on:?}");
        }
    }

    #[test]
    fn whatever_else_is_done_there_is_free() {
        let there = element("AXCheckBox", "I'm not a robot");
        for (text, refused) in [
            ("click 5 5", true),
            ("double 5 5", true),
            ("drag 1 1 5 5", true),
            ("hold mouse", true),
            ("press space", true),
            ("press return", true),
            ("type \"yes, I am\"", true),
            ("press tab", false),
            ("press cmd+c", false),
            ("scroll 5 5 0 -300", false),
            ("move 5 5", false),
            ("wait 500", false),
        ] {
            assert_eq!(is_refused(text, &there), refused, "{text}");
        }
    }

    #[test]
    fn what_only_sounds_like_it_is_pressed() {
        for (role, name) in [
            ("AXLink", "I'm Not a Robot"),
            ("AXRow", "I'm Not a Robot"),
            ("AXCheckBox", "Human resources"),
            ("AXCheckBox", "Recursos humanos"),
            ("AXCheckBox", "Valores humanos"),
            ("AXCheckBox", "I have read the terms"),
            ("AXButton", "Robot vacuums"),
            ("AXButton", "Talk to a human"),
            ("link", "No soy un robot"),
        ] {
            assert!(!is_refused("click 5 5", &element(role, name)), "{role} {name}");
        }
    }

    /// Somebody writes about it, and the user wants to answer that, or to copy it.
    #[test]
    fn a_text_that_only_mentions_it_is_no_such_box() {
        let message =
            "The booking page of the ferry wants me to tick that I'm not a robot, and then it shows me bridges.";
        for role in ["AXStaticText", "AXButton", "text"] {
            let by_value = Element {
                value: message.into(),
                ..element(role, "")
            };
            for on in [by_value, element(role, message)] {
                assert!(!is_refused("click 5 5", &on), "{on:?}");
            }
        }
    }
}

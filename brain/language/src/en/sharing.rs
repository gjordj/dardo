use super::and;
use crate::sharing::{Sent, Texts};

pub const TEXTS: Texts = Texts {
    nobody: "Your screen and your voice stay on this Mac.",
    claude_alone,
    sends,
    updates: "About once an hour Dardo asks GitHub for a newer version, and takes only one that its author signed.",
};

const TOLD: &str = "what you told it to remember";

fn claude_alone(has_memory: bool) -> String {
    let mut what = vec!["the words it hears".to_owned()];
    if has_memory {
        what.push(TOLD.into());
    }
    what.push("pictures of your screen".into());
    format!(
        "Dardo listens until you mute it. It sends {} to Claude, on your plan. Your voice stays on this Mac.",
        and(&what)
    )
}

fn sends(sent: &Sent) -> String {
    let when = match sent.is_live {
        true => "While Live is on",
        false => "When you ask for something",
    };
    let mut what = match sent.only_app {
        Some(app) => vec![format!("the windows of {app}"), "the text in them".into()],
        None => vec!["your screen".into(), "the text in it".into()],
    };
    if sent.has_voice {
        what.push("your voice".into());
    }
    if sent.has_memory {
        what.extend([TOLD, "what you asked before"].map(String::from));
    }
    let sends = format!("{when}, Dardo sends {} to {}.", and(&what), and(sent.to));
    match sent.has_voice {
        true => sends,
        false => format!("{sends} Your voice stays on this Mac."),
    }
}

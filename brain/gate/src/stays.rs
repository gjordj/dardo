//! What a field hides stays in it: no line copies it, cuts it or drags it out. A page can tell the agent to do that, and
//! nobody would see it happen.

use std::sync::Arc;

use dardo_kernel::Platform;
use dardo_lines::keys::{combo, take_out};
use dardo_lines::way::titles;
use dardo_lines::{Button, Command, Deed, Element, Hold, Verb, buttons};
use dardo_protocol::NotDone;

use crate::fields::hides;
use crate::keys::Held;
use crate::verdict::Verdict;

/// For the model, which else would look for another way, or ask them for a yes that changes nothing.
const STAYS: &str = "what is in a field for a password, a card or a code is not taken out of it: leave it there, ask \
                     nothing, try no other way, and tell them in one sentence that they can copy it themselves";

/// Whether a line takes out what is selected where the keys are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    Nothing,
    /// If what it presses is a command of a menu that copies.
    MayBe,
    Something,
}

/// `held`: what is down while it runs.
pub fn takes(cmd: &Command, held: &Held, platform: Platform) -> Takes {
    let is_copy = |way: &str| titles(way).last().is_some_and(|title| buttons::copies(title));
    let mut chords = held.chords(cmd);
    match &cmd.verb {
        Verb::Choose(way) if is_copy(way) => Takes::Something,
        Verb::Choose(_) | Verb::Click { .. } | Verb::Use(_, Deed::Press) => Takes::MayBe,
        _ if chords.any(|keys| take_out(keys.iter().map(String::as_str), platform == Platform::Macos)) => {
            Takes::Something
        }
        _ => Takes::Nothing,
    }
}

/// Whether it is a command of a menu that takes out what is selected, by its name or by the keys that do the same.
pub fn copies(on: &Element) -> bool {
    let is_command = matches!(on.role.as_str(), "AXMenuItem" | "menuitem");
    // Only a Mac tells the keys.
    let by_keys = || combo(&on.keys, false).is_some_and(|keys| take_out(keys, true));
    is_command && (on.names().into_iter().any(buttons::copies) || !on.keys.is_empty() && by_keys())
}

/// `on`: what it acts on, and what has the keys when it takes something out of that. `None`: it takes nothing out.
pub(crate) fn judge(cmd: &Command, on: &[Arc<Element>], held: &Held, platform: Platform) -> Option<Verdict> {
    let robbed = on.iter().find(|on| hides(on))?;
    let is_taken = match (&cmd.verb, takes(cmd, held, platform)) {
        // Its menu shows what is selected in it.
        (Verb::Click { button, .. }, _) if *button == Button::Right => true,
        (Verb::Drag { .. } | Verb::Hold(Hold::Mouse(_)), _) => true,
        (_, Takes::MayBe) => on.iter().any(|on| copies(on)),
        (_, takes) => takes == Takes::Something,
    };
    is_taken.then(|| Verdict {
        target: Some(Arc::clone(robbed)),
        ..Verdict::deny(NotDone::OnlyTheirs.saying(STAYS))
    })
}

#[cfg(test)]
mod tests {
    use std::slice;

    use super::*;
    use crate::testing::{element, line, typed};

    fn password() -> Arc<Element> {
        Arc::new(element("AXSecureTextField", "Password"))
    }

    fn is_denied(cmd: &Command, on: &[Arc<Element>], held: &[&str], platform: Platform) -> bool {
        let is_theirs = |verdict: Verdict| NotDone::of(&verdict.reason) == Some(NotDone::OnlyTheirs);
        judge(cmd, on, &held.iter().collect(), platform).is_some_and(is_theirs)
    }

    #[test]
    fn nothing_leaves_a_field_that_hides_it() {
        use Platform::{Linux, Macos, Windows};
        let shown = Arc::new(element("AXTextField", "Your password"));
        let plain = Arc::new(element("AXTextField", "Notes"));
        for (platform, held, text) in [
            (Macos, &[][..], "press cmd+c"),
            (Macos, &[], "press cmd+x"),
            (Macos, &["cmd"], "press c"),
            (Macos, &["cmd"], "hold x"),
            (Macos, &["rightcmd"], "type \"abc\""),
            (Macos, &[], "press control+k"),
            (Macos, &[], "drag 10 10 300 300"),
            (Macos, &[], "hold mouse"),
            (Macos, &[], "rightclick 10 10"),
            (Macos, &[], "choose \"Edit > Copy\""),
            (Macos, &[], "choose \"Edición > Cortar\""),
            (Windows, &[], "press ctrl+c"),
            (Linux, &["control"], "press x"),
            (Windows, &[], "press shift+forwarddelete"),
        ] {
            let cmd = line(text);
            for hides in [password(), shown.clone()] {
                assert!(is_denied(&cmd, &[hides], held, platform), "{text} {held:?}");
            }
            assert!(!is_denied(&cmd, slice::from_ref(&plain), held, platform), "{text}");
            assert!(!is_denied(&cmd, &[], held, platform), "{text}");
        }
    }

    #[test]
    fn all_else_goes_on_there() {
        for text in [
            "click 10 10",
            "double 10 10",
            "press cmd+a",
            "press cmd+v",
            "press delete",
            "press return",
            "press tab",
            "move 10 10",
            "choose \"Edit > Paste\"",
        ] {
            assert!(!is_denied(&line(text), &[password()], &[], Platform::Macos), "{text}");
        }
        assert!(!is_denied(&typed("cxk"), &[password()], &[], Platform::Macos));
    }

    #[test]
    fn a_command_that_copies_is_known_by_its_name_or_by_its_keys() {
        let command = |title: &str, keys: &str| {
            Arc::new(Element {
                keys: keys.into(),
                ..element("AXMenuItem", title)
            })
        };
        for (what, is_it) in [
            (command("Copy", ""), true),
            (command("Ausschneiden", ""), true),
            (command("Auswahl für Suche verwenden", "cmd+e"), true),
            (command("Paste", "cmd+v"), false),
            (command("Copy Link", ""), false),
            // Of a page, and nobody knows of what.
            (Arc::new(element("AXButton", "Copy")), false),
        ] {
            assert_eq!(copies(&what), is_it, "{}", what.title);
            for text in ["click 10 10", "choose \"Edit > Something\""] {
                assert_eq!(
                    is_denied(&line(text), &[what.clone(), password()], &[], Platform::Macos),
                    is_it,
                    "{text} {}",
                    what.title
                );
            }
        }
    }
}

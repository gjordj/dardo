//! A line in a window of Dardo itself: there its checks are turned off and
//! what it has recorded is deleted.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use dardo_language::Written;
use dardo_lines::keys::is_modifier;
use dardo_lines::{Command, Deed, Element, Hold, Verb, clean, itself};

use crate::effect::Effect;
use crate::fields::{is_plain_line, takes_text};
use crate::keys::{Held, is_safe, makes_chords};
use crate::verdict::Verdict;

/// A click on one of these shows a task of the history or a menu, or it is on the
/// window where nothing is.
const SHOWS: &[&str] = &["AXCell", "AXMenuBarItem", "AXRow", "AXTable", "AXWindow"];
/// What is on a button that leaves things as they were or opens the settings, in every
/// language of our windows and as its element is read.
static HARMLESS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let says = |language: Written| {
        let texts = language.texts();
        [
            texts.window.cancel,
            texts.keys.cancel,
            texts.menu_box.open_the_settings,
            texts.first_steps.open_system_settings,
        ]
    };
    Written::all().flat_map(says).map(clean).collect()
});

/// To look at something and to write in a field is free. All else is for what
/// they asked for in their own words, or it waits for their yes: a page can tell
/// the agent to turn a check off. `None`: it is no such line, or not only one.
pub(crate) fn judge(cmd: &Command, elements: &[Arc<Element>], held: &Held) -> Option<Verdict> {
    let own: Vec<_> = elements.iter().filter(|element| element.is_own()).collect();
    let (target, verdict) = match own.iter().find(|on| changes(cmd, on, held)) {
        Some(on) => {
            let asks = Verdict::confirm("changes something in Dardo itself");
            (on, asks.doing([Effect::Itself]).needing_yes())
        }
        None => {
            let on = own.first().filter(|_| own.len() == elements.len())?;
            (on, Verdict::allow(""))
        }
    };
    Some(Verdict {
        target: Some(Arc::clone(target)),
        ..verdict
    })
}

fn changes(cmd: &Command, on: &Element, held: &Held) -> bool {
    let is_field = takes_text(on);
    let only_shows = is_field
        || on.id == itself::ONLY_SHOWS
        // A switch of that name changes something.
        || on.role == "AXButton" && HARMLESS.contains(on.name())
        || SHOWS.contains(&on.role.as_str());
    let is_free = match &cmd.verb {
        // Its menu opens. What they choose there is another line.
        Verb::Click { times: 1, .. } | Verb::Use(_, Deed::Press) if on.role == "AXPopUpButton" => true,
        Verb::Type(text) | Verb::Use(_, Deed::Type(text)) => is_field && is_plain_line(text),
        Verb::Press(_) | Verb::Hold(Hold::Key(_)) => {
            let keys = cmd.keys();
            let is_shortcut = held.makes_chords() || keys.iter().any(|key| makes_chords(key));
            keys.iter().all(|&key| match key {
                "return" => false,
                // They count up and down, too.
                "up" | "down" | "left" | "right" => only_shows,
                _ => is_field || is_shortcut || is_modifier(key) || is_safe(key),
            })
        }
        _ => only_shows,
    };
    !is_free
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{element, line, typed};
    use crate::verdict::Action;

    fn own(role: &str, name: &str) -> Arc<Element> {
        Arc::new(Element {
            app: itself::BUNDLE.into(),
            ..element(role, name)
        })
    }

    fn asks(cmd: &Command, on: Arc<Element>, held: &[&str]) -> bool {
        let verdict = judge(cmd, std::slice::from_ref(&on), &held.iter().collect()).unwrap();
        assert_eq!(verdict.target, Some(on));
        assert_eq!(verdict.needs_yes, verdict.action == Action::Confirm);
        verdict.needs_yes
    }

    #[test]
    fn to_look_and_to_write_in_a_field_is_free_and_nothing_else() {
        let (search, task) = (("AXTextField", "Search"), ("AXRow", ""));
        let (switch, stepper) = (
            ("AXCheckBox", "Ask me before it sends"),
            ("AXIncrementor", "Seconds to cancel"),
        );
        let (ground, unknown) = (("AXWindow", "Settings"), ("AXUnknown", ""));
        for ((role, name), free, not_free) in [
            (
                search,
                &[
                    "click 5 5",
                    "double 5 5",
                    "drag 1 1 5 5",
                    "type \"invoice 12\"",
                    "press delete",
                    "press left",
                    "press shift+a",
                ][..],
                &["press return", "press shift+return", "type \"invoice\\n\""][..],
            ),
            (
                task,
                &["click 5 5", "right_click 5 5", "press down"],
                &["press return", "press space", "press delete"],
            ),
            (ground, &["click 5 5", "drag 1 1 5 5", "press down"], &["press space"]),
            (("AXMenuBarItem", ""), &["click 5 5"], &["press space"]),
            (
                switch,
                &[
                    "press tab",
                    "press escape",
                    "press pagedown",
                    "press cmd+c",
                    "press cmd+space",
                ],
                &[
                    "click 5 5",
                    "double 5 5",
                    "drag 1 1 5 5",
                    "hold mouse",
                    "release mouse",
                    "press space",
                    "press control+return",
                    "press d",
                    "type \"hello\"",
                ],
            ),
            (stepper, &["press home"], &["click 5 5", "press up", "press cmd+down"]),
            (
                ("AXPopUpButton", "Microphone"),
                &["click 5 5"],
                // With the button down all the way, it also chooses.
                &["drag 5 5 5 30", "double 5 5", "hold mouse", "press down", "press space"],
            ),
            (("AXMenuItem", "Large"), &[], &["click 5 5"]),
            (("AXButton", "Delete all"), &[], &["click 5 5"]),
            (("AXButton", "Open the settings"), &["click 5 5"], &["press return"]),
            // No window has it.
            (("AXButton", "Open my words"), &[], &["click 5 5"]),
            (("AXButton", "Abrir los ajustes"), &["click 5 5"], &["press return"]),
            (("AXButton", "Cancel"), &["click 5 5"], &["press return"]),
            (("AXButton", "Cancelar"), &["click 5 5"], &["press return"]),
            (("AXCheckBox", "Cancel"), &[], &["click 5 5"]),
            (("AXCheckBox", "Open at login"), &[], &["click 5 5"]),
            (("AXCheckBox", "Abrir al iniciar sesión"), &[], &["click 5 5"]),
            // Nobody knows what is there.
            (unknown, &[], &["click 5 5", "press down"]),
        ] {
            for (lines, want) in [(free, false), (not_free, true)] {
                for text in lines {
                    assert_eq!(asks(&line(text), own(role, name), &[]), want, "{text} on {role}");
                }
            }
        }
        let switch = || own("AXCheckBox", "Live");
        assert!(!asks(&line("press a"), switch(), &["cmd"]), "a shortcut over two lines");
        assert!(
            asks(&typed("a\tb"), own("AXTextField", "Search"), &[]),
            "it leaves the field"
        );
    }

    /// "Abbrechen" was a question, and so were "Cancel" and "Open the settings" in most of the languages.
    #[test]
    fn to_leave_things_as_they_are_needs_no_yes_in_any_language_of_the_windows() {
        let needs_yes = |role: &str, name: &str| asks(&line("click 5 5"), own(role, name), &[]);
        for name in ["Abbrechen", "Annuler", "キャンセル", "Einstellungen öffnen"] {
            assert!(!needs_yes("AXButton", name), "{name}");
            assert!(needs_yes("AXCheckBox", name), "a switch called {name}");
        }
        for language in Written::all() {
            let texts = language.texts();
            for name in [
                texts.window.cancel,
                texts.keys.cancel,
                texts.menu_box.open_the_settings,
                texts.first_steps.open_system_settings,
            ] {
                // As its element is read: some have a letter in them that nobody sees.
                assert!(!needs_yes("AXButton", &clean(name)), "{language:?}: {name}");
            }
            for name in [
                texts.window.delete,
                texts.window.delete_all,
                texts.window.delete_recorded,
            ] {
                assert!(needs_yes("AXButton", &clean(name)), "{language:?}: {name}");
            }
        }
        for name in [
            "Alles löschen",
            "Tout supprimer",
            "Open",
            "Cancel all",
            "Cancel my plan",
        ] {
            assert!(needs_yes("AXButton", name), "{name}");
        }
    }

    /// Both are one of a few, side by side or in a list.
    #[test]
    fn to_go_from_page_to_page_is_free_and_to_choose_how_it_acts_is_not() {
        let one_of = |id: &str, name: &str| {
            Arc::new(Element {
                app: itself::BUNDLE.into(),
                id: id.into(),
                ..element("AXRadioButton", name)
            })
        };
        for (text, is_free) in [("click 5 5", true), ("press down", true), ("press space", false)] {
            let page = one_of(itself::ONLY_SHOWS, "Antes de actuar");
            assert_eq!(!asks(&line(text), page, &[]), is_free, "{text}");
            assert!(asks(&line(text), one_of("", "Al momento"), &[]), "{text}");
        }
    }

    #[test]
    fn elsewhere_it_has_nothing_to_say() {
        let (field, theirs) = (own("AXTextField", "Search"), Arc::new(element("AXButton", "Delete")));
        let judged = |text: &str, on: &[Arc<Element>]| judge(&line(text), on, &Held::default());
        assert_eq!(judged("click 5 5", &[]), None);
        assert_eq!(judged("click 5 5", std::slice::from_ref(&theirs)), None);
        // They may have gone to another app since.
        let both = [field, theirs];
        assert_eq!(judged("press space", &both), None, "the other one says whether it asks");
        assert!(judged("press return", &both).is_some_and(|verdict| verdict.needs_yes));
    }
}

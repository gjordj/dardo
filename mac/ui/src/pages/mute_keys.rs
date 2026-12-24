//! The keys that mute it and unmute it: which they are, and others in their
//! place.

use freefall_app::{Settings, TalkKey};

use crate::own::Own;
use crate::page::{Control, Item, ToPress, button, choice};

/// To choose them. While they press others they can go back.
pub fn keys(settings: &Settings, own: &Own) -> Control {
    if own.is_recording {
        return button("Cancel", |own| own.record(false));
    }
    let now = settings.talk_key();
    let mut keys = vec![TalkKey::ControlTwice, now.clone()];
    keys.dedup();
    let keys = keys.into_iter().map(|key| (Some(key.clone()), to_press(&key, own)));
    let others = (None, "Other keys…".to_owned().into());
    let keys = choice(keys.chain([others]).collect(), &Some(now), |key, own| {
        match key.clone() {
            Some(TalkKey::ControlTwice) => own.change(|settings| settings.talk = None),
            Some(TalkKey::Keys(keys)) => own.change(|settings| settings.talk = Some(keys)),
            None => own.record(true),
        }
    });
    keys.named("Mute and unmute")
}

/// Why they do not work, or why the last ones that they pressed cannot be
/// them.
pub fn trouble(settings: &Settings, own: &Own) -> Option<String> {
    match own.is_recording {
        true => own.refusal.clone(),
        false => own.keyboard.trouble(&settings.talk_key()),
    }
}

/// Nobody would guess the last of it. Nothing when the keys do not do that
/// now.
pub fn how_to_mute(settings: &Settings, own: &Own) -> String {
    let now = settings.talk_key();
    if own.is_recording || own.keyboard.trouble(&now).is_some() {
        return String::new();
    }
    match now {
        TalkKey::ControlTwice => {
            "Press Control twice to mute, and twice again to unmute. To say one thing while muted, \
                                  keep it down the second time."
                .into()
        }
        TalkKey::Keys(keys) => {
            format!("Press {keys} to mute, and once more to unmute. To say one thing while muted, hold them down.")
        }
    }
}

fn to_press(key: &TalkKey, own: &Own) -> Item {
    Item {
        words: key.words(),
        keys: Some(ToPress {
            keys: key.keys(),
            short: key.to_string(),
            has_light: *key == TalkKey::ControlTwice && own.keyboard.trouble(key).is_none(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use freefall_app::Shortcut;
    use freefall_stage::keys::{Cap, Keys};

    use super::*;
    use crate::page::{Page, bare};
    use crate::testing::samples::with_keys;

    const MUTE: &str = "Mute and unmute";
    const OTHERS: &str = "Other keys…";

    fn shown(settings: &Settings, own: &Own) -> Page {
        Page::from([bare(keys(settings, own))])
    }

    fn usual(own: &Own) -> Page {
        shown(&Settings::default(), own)
    }

    fn shortcut(text: &str) -> Shortcut {
        text.parse().unwrap()
    }

    #[test]
    fn the_next_keys_they_press_are_the_ones_to_talk() {
        let mut own = Own::default();
        assert_eq!(
            usual(&own).options(MUTE),
            (vec!["Control twice", OTHERS], Some("Control twice"))
        );
        usual(&own).choose(MUTE, OTHERS, &mut own);
        own.pressed(shortcut("option+cmd+k"), &Settings::default());
        let settings = own.changed(&Settings::default());
        assert_eq!(settings.talk, Some(shortcut("option+cmd+k")));
        // Nobody asked for these.
        own.pressed(shortcut("option+cmd+j"), &Settings::default());
        assert!(own.todo.is_empty());

        let page = shown(&settings, &own);
        let theirs = "Option, Command and K";
        assert_eq!(
            page.options(MUTE),
            (vec!["Control twice", theirs, OTHERS], Some(theirs))
        );
        assert!(how_to_mute(&settings, &own).starts_with("Press ⌥⌘K to mute"));
        page.choose(MUTE, theirs, &mut own);
        assert_eq!(own.changed(&settings).talk, settings.talk);
        page.choose(MUTE, "Control twice", &mut own);
        assert_eq!(own.changed(&settings).talk, None);
    }

    #[test]
    fn they_look_as_on_the_keyboard() {
        let cap = |sign, name: &str| Cap {
            sign,
            name: name.into(),
        };
        let twice = |has_light| ToPress {
            keys: Keys::Twice(cap(Some('⌃'), "control")),
            short: "Control twice".into(),
            has_light,
        };
        let mut own = Own::default();
        assert_eq!(usual(&own).keys(MUTE), [Some(&twice(true)), None]);
        let theirs = ToPress {
            keys: Keys::Together(vec![cap(Some('⌥'), "option"), cap(None, "space")]),
            short: "⌥Space".into(),
            has_light: false,
        };
        own.keyboard.dictates = true;
        let page = shown(&with_keys("option+space").settings, &own);
        assert_eq!(page.keys(MUTE), [Some(&twice(false)), Some(&theirs), None]);
    }

    #[test]
    fn esc_or_cancel_leaves_them_as_they_were() {
        let mut own = Own::default();
        usual(&own).choose(MUTE, OTHERS, &mut own);
        own.pressed(shortcut("escape"), &Settings::default());
        assert!(usual(&own).has(MUTE));
        usual(&own).choose(MUTE, OTHERS, &mut own);
        assert!(!usual(&own).has(MUTE));
        usual(&own).press("Cancel", &mut own);
        assert!(usual(&own).has(MUTE));
        assert!(own.todo.is_empty());
    }

    #[test]
    fn keys_they_cannot_have_are_refused_and_it_waits_for_others() {
        let usual = Settings::default();
        let mut own = Own::default();
        shown(&usual, &own).choose(MUTE, OTHERS, &mut own);
        assert_eq!(trouble(&usual, &own), None);
        for (refused, why) in [
            ("cmd+space", "Spotlight"),
            ("shift+cmd+space", "already a Freefall shortcut"),
        ] {
            own.pressed(shortcut(refused), &usual);
            let says = trouble(&usual, &own).unwrap();
            assert!(says.contains(why) && own.is_recording, "{says}");
        }
        own.pressed(shortcut("option+cmd+k"), &usual);
        assert_eq!(own.changed(&usual).talk, Some(shortcut("option+cmd+k")));
        assert_eq!(trouble(&usual, &own), None);
    }

    #[test]
    fn modifiers_alone_are_told_to_come_with_another_key() {
        let usual = Settings::default();
        let mut own = Own::default();
        shown(&usual, &own).choose(MUTE, OTHERS, &mut own);
        own.modifiers(true);
        own.modifiers(true);
        assert_eq!(trouble(&usual, &own), None, "the other key may still come");
        own.modifiers(false);
        let says = trouble(&usual, &own).unwrap();
        assert!(
            says.starts_with("Press another key with them") && own.is_recording,
            "{says}"
        );

        // The last of them goes up after the other key.
        own.modifiers(true);
        own.pressed(shortcut("cmd+space"), &usual);
        own.modifiers(true);
        own.modifiers(false);
        assert!(trouble(&usual, &own).unwrap().contains("Spotlight"));

        own.modifiers(true);
        own.pressed(shortcut("option+cmd+k"), &usual);
        own.modifiers(false);
        assert_eq!(own.changed(&usual).talk, Some(shortcut("option+cmd+k")));
        assert_eq!(trouble(&usual, &own), None);
    }

    #[test]
    fn it_says_when_somebody_else_has_them() {
        let (usual, mut own) = (Settings::default(), Own::default());
        assert_eq!(trouble(&usual, &own), None);
        assert!(how_to_mute(&usual, &own).starts_with("Press Control twice to mute, and twice again"));
        own.keyboard.dictates = true;
        let says = trouble(&usual, &own).unwrap();
        assert!(says.starts_with("macOS starts its own dictation"), "{says}");
        assert_eq!(how_to_mute(&usual, &own), "");
        own.keyboard.taken = vec![shortcut("option+cmd+k")];
        let theirs = with_keys("option+cmd+k").settings;
        let says = trouble(&theirs, &own);
        assert_eq!(says.as_deref(), Some("Another app uses ⌥⌘K. Pick other keys."));
    }
}

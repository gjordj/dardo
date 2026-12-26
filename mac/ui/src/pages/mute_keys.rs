//! The keys that mute it and unmute it: which they are, and others in their
//! place.

use dardo_app::{Settings, TalkKey};
use dardo_language::keys::Texts;

use crate::own::Own;
use crate::page::{Control, Item, ToPress, button, choice};

/// To choose them. While they press others they can go back.
pub fn keys(settings: &Settings, own: &Own, all: &dardo_language::Texts) -> Control {
    let texts = &all.keys;
    if own.is_recording {
        return button(texts.cancel, |own| own.record(false));
    }
    let now = settings.talk_key();
    let mut keys = vec![TalkKey::ControlTwice, now.clone()];
    keys.dedup();
    let keys = keys
        .into_iter()
        .map(|key| (Some(key.clone()), to_press(&key, own, all)));
    let others = (None, texts.others.to_owned().into());
    let keys = choice(keys.chain([others]).collect(), &Some(now), |key, own| match key {
        Some(TalkKey::ControlTwice) => own.change(|settings| settings.talk = None),
        Some(TalkKey::Keys(keys)) => own.change(|settings| settings.talk = Some(keys)),
        None => own.record(true),
    });
    keys.named(texts.mutes)
}

/// Why they do not work, or why the last ones that they pressed cannot be
/// them.
pub fn trouble(settings: &Settings, own: &Own, texts: &Texts) -> Option<String> {
    match own.is_recording {
        true => own.refusal.as_ref().map(|why| why.words(texts)),
        false => own.keyboard.trouble(&settings.talk_key(), texts),
    }
}

/// Nobody would guess the last of it. Nothing when the keys do not do that
/// now.
pub fn how_to_mute(settings: &Settings, own: &Own, texts: &Texts) -> String {
    let now = settings.talk_key();
    if own.is_recording || own.keyboard.trouble(&now, texts).is_some() {
        return String::new();
    }
    match now {
        TalkKey::ControlTwice => texts.how_with_control.into(),
        TalkKey::Keys(keys) => texts.how(&keys.shown(&texts.names)),
    }
}

fn to_press(key: &TalkKey, own: &Own, all: &dardo_language::Texts) -> Item {
    let texts = &all.keys;
    Item {
        words: key.words(all),
        keys: Some(ToPress {
            keys: key.keys(all),
            how: texts.press,
            short: key.shown(texts),
            has_light: *key == TalkKey::ControlTwice && own.keyboard.trouble(key, texts).is_none(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use dardo_app::{Modifier, Shortcut};
    use dardo_language::{Written, texts};
    use dardo_stage::keys::{Cap, Keys};

    use super::*;
    use crate::page::{Page, bare};
    use crate::testing::samples::with_keys;

    const MUTE: &str = "Mute and unmute";
    const OTHERS: &str = "Other keys…";

    fn shown(settings: &Settings, own: &Own) -> Page {
        Page::from([bare(keys(settings, own, texts(None)))])
    }

    fn trouble(settings: &Settings, own: &Own) -> Option<String> {
        super::trouble(settings, own, &texts(None).keys)
    }

    fn how_to_mute(settings: &Settings, own: &Own) -> String {
        super::how_to_mute(settings, own, &texts(None).keys)
    }

    fn usual(own: &Own) -> Page {
        shown(&Settings::default(), own)
    }

    fn shortcut(text: &str) -> Shortcut {
        text.parse().unwrap()
    }

    fn cap(sign: Option<char>, name: &str) -> Cap {
        Cap {
            sign,
            name: name.into(),
        }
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
        let how = texts(None).keys.press;
        let twice = |has_light| ToPress {
            keys: Keys::Twice(cap(Some('⌃'), "control")),
            how,
            short: "Control twice".into(),
            has_light,
        };
        let mut own = Own::default();
        assert_eq!(usual(&own).keys(MUTE), [Some(&twice(true)), None]);
        let theirs = ToPress {
            keys: Keys::Together(vec![cap(Some('⌥'), "option"), cap(None, "space")]),
            how,
            short: "⌥Space".into(),
            has_light: false,
        };
        own.keyboard.dictates = true;
        let page = shown(&with_keys("option+space").settings, &own);
        assert_eq!(page.keys(MUTE), [Some(&twice(false)), Some(&theirs), None]);
    }

    #[test]
    fn they_are_called_as_the_keyboard_of_who_reads_it_calls_them() {
        let all = texts(Written::of("es"));
        let spanish = &all.keys;
        let settings = with_keys("shift+cmd+space").settings;
        let mut own = Own::default();
        let page = |own: &Own| Page::from([bare(keys(&settings, own, all))]);
        let (twice, theirs) = ("Control dos veces", "Mayúsculas, Comando y Espacio");
        assert_eq!(
            page(&own).options("Silenciar y volver a oír"),
            (vec![twice, theirs, "Otras teclas…"], Some(theirs))
        );
        let how = super::how_to_mute(&settings, &own, spanish);
        assert!(how.starts_with("Pulsa ⇧⌘Espacio para"), "{how}");
        // What was wrong with the last ones is not said in the language of then.
        own.record(true);
        own.pressed(shortcut("cmd+space"), &settings);
        let says = [&texts(None).keys, spanish].map(|texts| super::trouble(&settings, &own, texts).unwrap());
        assert!(
            says[0].contains("used by macOS") && says[1].contains("macOS usa"),
            "{says:?}"
        );
        assert!(page(&own).has("Cancelar"));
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
            ("shift+cmd+space", "already a Dardo shortcut"),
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
    fn modifiers_that_they_press_and_let_go_are_the_ones_too() {
        let usual = Settings::default();
        let mut own = Own::default();
        shown(&usual, &own).choose(MUTE, OTHERS, &mut own);
        let all = [Modifier::Option, Modifier::Shift, Modifier::Command];
        for down in [&all[2..], &all[1..], &all, &all[..2], &all[..1]] {
            own.hold(down.iter().copied().collect());
            assert!(own.is_recording && own.todo.is_empty(), "another key may still come");
        }
        own.let_go(&usual);
        let settings = own.changed(&usual);
        assert_eq!(settings.talk, Some(shortcut("option+shift+cmd")));

        assert_eq!(trouble(&settings, &own), None);
        assert!(how_to_mute(&settings, &own).starts_with("Press ⌥⇧⌘ to mute, and once more"));
        let (page, theirs) = (shown(&settings, &own), "Option, Shift and Command");
        assert_eq!(page.options(MUTE).1, Some(theirs));
        let caps = [
            cap(Some('⌥'), "option"),
            cap(Some('⇧'), "shift"),
            cap(Some('⌘'), "command"),
        ];
        let theirs = ToPress {
            keys: Keys::Together(caps.into()),
            how: texts(None).keys.press,
            short: "⌥⇧⌘".into(),
            has_light: false,
        };
        assert_eq!(page.keys(MUTE)[1], Some(&theirs));
    }

    #[test]
    fn one_modifier_alone_is_told_to_come_with_another_key() {
        let usual = Settings::default();
        let mut own = Own::default();
        shown(&usual, &own).choose(MUTE, OTHERS, &mut own);
        let down = |modifiers: &[Modifier]| modifiers.iter().copied().collect();
        // The fn key is none of ours.
        for one in [&[Modifier::Command][..], &[]] {
            own.refusal = None;
            own.hold(down(one));
            own.hold(down(one));
            assert_eq!(trouble(&usual, &own), None, "the other key may still come");
            own.let_go(&usual);
            let why = trouble(&usual, &own).unwrap();
            assert!(
                why.starts_with("Press another key with them") && own.is_recording,
                "{why}"
            );
        }

        // The last of them goes up after the other key.
        own.hold(down(&[Modifier::Command]));
        own.pressed(shortcut("cmd+space"), &usual);
        own.hold(down(&[Modifier::Option, Modifier::Command]));
        own.let_go(&usual);
        assert!(trouble(&usual, &own).unwrap().contains("Spotlight"));

        own.hold(down(&[Modifier::Option, Modifier::Command]));
        own.pressed(shortcut("option+cmd+k"), &usual);
        own.let_go(&usual);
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

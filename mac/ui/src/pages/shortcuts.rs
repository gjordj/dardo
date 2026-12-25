//! What they say in place of something longer: "correo" for "abre Gmail". They
//! say so out loud, or write the same sentence here.

use dardo_app::{View, of_a_reader};
use dardo_instant::{already_means, is_taken, named, put, sentence, why_taken, written};
use dardo_kernel::config::SpokenShortcut;
use dardo_language::window::Texts;
use dardo_language::{Language, texts};
use dardo_text::tongue::Tongue;

use super::capital;
use crate::own::{Draft, Own};
use crate::page::{Mark, Page, Row, bare, button, field, label, line, sets, switch};

pub fn page(view: &View, own: &Own) -> Page {
    let quoted = texts(view.shown_in).learn.quoted;
    let texts = &texts(view.shown_in).window;
    let (all, draft) = (&view.settings.shortcuts, &own.shortcut);
    let typed = |text: String, own: &mut Own| {
        // Who empties it writes a new one.
        let of = own.shortcut.of.take().filter(|_| !text.is_empty());
        own.shortcut = Draft {
            text,
            of,
            is_entered: false,
        };
    };
    let there = all.clone();
    let tongue = view.tongue;
    let new = field(&draft.text, texts.shortcut_like, typed, move |own| {
        match read(&own.shortcut, &there, tongue) {
            Ok(new) => keep(new, own),
            Err(_) => own.shortcut.is_entered = true,
        }
    });
    let mut rows = vec![bare(new.named(texts.add_a_shortcut)).loose()];
    if draft.is_entered {
        let wrong = read(draft, all, tongue).err();
        rows.extend(wrong.map(|wrong| what_is_wrong(wrong, view.shown_in)));
    }
    // Nobody has to teach it these.
    let numbers = switch(view.settings.numbers, sets(|settings, on| settings.numbers = on));
    rows.push(line(texts.numbers).noted(texts.that_tab).with(numbers));
    // They see the new one come.
    rows.extend(all.iter().rev().map(|one| row(one, quoted(&capital(&one.says)), texts)));
    Page(rows)
}

/// A click on it puts its sentence where they can write it another way.
fn row(one: &SpokenShortcut, says: String, texts: &Texts) -> Row {
    let (before, gone) = (one.clone(), one.clone());
    let remove = button("✕", move |own| {
        let gone = gone.clone();
        own.change(move |settings| settings.shortcuts.retain(|one| *one != gone));
    });
    let remove = remove.named((texts.remove)(&says));
    let change = move |own: &mut Own| {
        own.shortcut = Draft {
            text: sentence(&before),
            of: Some(before.says.clone()),
            is_entered: false,
        };
    };
    line(says).noted(capital(&one.means)).opens(change).with(remove)
}

/// Why what they wrote is no shortcut yet.
enum Wrong {
    Unclear,
    /// The words do something of their own.
    Taken(String),
    /// They mean this one, and can mean the new one.
    There(SpokenShortcut, SpokenShortcut),
}

fn read(draft: &Draft, all: &[SpokenShortcut], tongue: Tongue) -> Result<SpokenShortcut, Wrong> {
    let new = written(&draft.text).ok_or(Wrong::Unclear)?;
    if is_taken(&new.says, tongue) {
        return Err(Wrong::Taken(new.says));
    }
    let is_other = |there: &&SpokenShortcut| there.means != new.means && draft.of.as_ref() != Some(&there.says);
    match named(&new.says, all).filter(is_other) {
        Some(there) => Err(Wrong::There(there.clone(), new)),
        None => Ok(new),
    }
}

fn what_is_wrong(wrong: Wrong, shown_in: Option<Language>) -> Row {
    let texts = &texts(shown_in).window;
    let tongue = of_a_reader(shown_in);
    let row = |why: String| label(why).marked(Mark::Failed).loose();
    match wrong {
        Wrong::Unclear => row((texts.write_like)(texts.shortcut_like)),
        Wrong::Taken(says) => row(why_taken(&says, tongue)),
        Wrong::There(there, new) => {
            let change = button(texts.change_it, move |own| keep(new.clone(), own));
            row(already_means(&there, tongue)).with(change)
        }
    }
}

/// In place of the one that means these words, and of the one that they clicked.
fn keep(new: SpokenShortcut, own: &mut Own) {
    let before = std::mem::take(&mut own.shortcut).of;
    own.change(move |settings| {
        let all = &mut settings.shortcuts;
        put(all, new.clone());
        all.retain(|one| *one == new || Some(&one.says) != before.as_ref());
    });
}

#[cfg(test)]
mod tests {
    use dardo_app::Settings;

    use super::*;
    use crate::testing::samples::with_shortcuts;

    const ADD: &str = "Add a shortcut";
    const NUMBERS: &str = "“One”, “two”, “three” …";
    const MINE: [(&str, &str); 2] = [("agenda", "abre Calendar"), ("mi dirección", "escribe «Calle Mayor 1»")];

    /// The page after each thing that they do.
    struct Seen {
        view: View,
        own: Own,
    }

    impl Seen {
        fn with(mine: &[(&str, &str)]) -> Seen {
            let (view, own) = (with_shortcuts(mine), Own::default());
            Seen { view, own }
        }

        fn does(&mut self, what: impl FnOnce(&Page, &mut Own)) {
            what(&page(&self.view, &self.own), &mut self.own);
            let settings: Settings = self.own.changed(&self.view.settings);
            self.view.settings = settings.into();
        }

        fn enters(&mut self, text: &str) {
            self.does(|page, own| page.write(ADD, text, own));
            self.does(|page, own| page.enter(ADD, own));
        }

        /// What they have, the newest first.
        fn rows(&self) -> Vec<String> {
            let page = page(&self.view, &self.own);
            let rows = page.0.iter().filter(|row| row.press.is_some());
            rows.map(|row| format!("{} {}", row.words, row.note)).collect()
        }

        /// What the page says below the field.
        fn wrong(&self) -> Option<String> {
            let page = page(&self.view, &self.own);
            let wrong = page.0.iter().find(|row| row.mark == Some(Mark::Failed));
            wrong.map(|row| row.words.clone())
        }
    }

    #[test]
    fn a_shortcut_comes_and_goes() {
        let mut seen = Seen::with(&MINE);
        assert_eq!(
            page(&seen.view, &seen.own).words(),
            [
                NUMBERS,
                "That tab of the terminal",
                "“Mi dirección”",
                "Escribe «Calle Mayor 1»",
                "“Agenda”",
                "Abre Calendar",
            ]
        );
        seen.enters("Cuando diga correo, abre Gmail");
        assert_eq!(seen.rows()[0], "“Correo” Abre Gmail");
        assert_eq!(
            (&*seen.own.shortcut.text, seen.wrong()),
            ("", None),
            "the next one can come"
        );
        seen.does(|page, own| page.press("Remove “Agenda”", own));
        assert_eq!(
            seen.rows(),
            ["“Correo” Abre Gmail", "“Mi dirección” Escribe «Calle Mayor 1»"]
        );
    }

    #[test]
    fn a_click_puts_one_in_the_field_to_change_it() {
        let mut seen = Seen::with(&MINE);
        seen.does(|page, own| page.open("“Agenda”", own));
        assert_eq!(seen.own.shortcut.text, "Cuando diga «agenda», abre Calendar");
        seen.enters("Cuando diga «agenda», abre Notas");
        assert_eq!(seen.wrong(), None, "it is the one that they change");
        assert_eq!(seen.rows()[1], "“Agenda” Abre Notas", "in its old place");
        seen.does(|page, own| page.open("“Agenda”", own));
        seen.enters("Cuando diga «citas», abre Notas");
        assert_eq!(
            seen.rows(),
            ["“Citas” Abre Notas", "“Mi dirección” Escribe «Calle Mayor 1»"]
        );
    }

    #[test]
    fn what_a_word_means_changes_when_they_say_so() {
        let mut seen = Seen::with(&MINE);
        seen.does(|page, own| page.write(ADD, "Cuando diga agenda, abre Notas", own));
        assert_eq!(seen.wrong(), None, "not before they press Return");
        seen.does(|page, own| page.enter(ADD, own));
        assert_eq!(seen.wrong().unwrap(), "“Agenda” already means “abre Calendar”");
        assert_eq!(seen.rows()[1], "“Agenda” Abre Calendar");
        seen.does(|page, own| page.press("Change it", own));
        assert_eq!((&*seen.rows()[1], seen.wrong()), ("“Agenda” Abre Notas", None));
    }

    #[test]
    fn who_does_not_say_so_keeps_both() {
        let mut seen = Seen::with(&MINE);
        let new = "Cuando diga agenda, abre Notas";
        seen.enters(new);
        assert!(seen.own.turn_away(), "it waited for them");
        assert_eq!((&*seen.own.shortcut.text, seen.wrong()), (new, None));
        assert_eq!(seen.rows()[1], "“Agenda” Abre Calendar");
        assert!(!seen.own.turn_away(), "once");
    }

    #[test]
    fn it_says_what_is_wrong_until_they_go_on() {
        let mut seen = Seen::with(&[]);
        for (text, why) in [
            ("correo", "Write it like this: When I say “mail”, open Gmail"),
            (
                "Cuando diga para, abre Gmail",
                "“Para” already does something else, so pick another word",
            ),
        ] {
            seen.enters(text);
            assert_eq!(seen.wrong().unwrap(), why);
            assert_eq!(seen.rows(), [""; 0]);
            seen.does(|page, own| page.write(ADD, "cuando", own));
            assert_eq!(seen.wrong(), None);
        }
    }

    #[test]
    fn an_order_in_a_language_that_they_do_not_speak_can_be_one() {
        let mut seen = Seen::with(&[]);
        seen.view.tongue = Tongue::Other(Language::German);
        seen.enters("Cuando diga lauter, abre Gmail");
        let taken = "“Lauter” already does something else, so pick another word";
        assert_eq!(seen.wrong().unwrap(), taken);
        seen.view.tongue = Tongue::Spanish;
        seen.does(|page, own| page.enter(ADD, own));
        assert_eq!(seen.rows(), ["“Lauter” Abre Gmail"]);
    }

    #[test]
    fn who_reads_spanish_is_told_in_spanish_what_is_wrong() {
        let mut seen = Seen::with(&MINE);
        seen.view.shown_in = Some(Language::Spanish);
        for (text, why) in [
            ("correo", "Escríbelo así: Cuando diga «correo», abre Gmail"),
            (
                "Cuando diga agenda, abre Notas",
                "«Agenda» ya significa «abre Calendar»",
            ),
        ] {
            seen.own.shortcut = Draft {
                text: text.into(),
                of: None,
                is_entered: true,
            };
            assert_eq!(seen.wrong().unwrap(), why);
        }
    }

    #[test]
    fn the_numbers_can_be_turned_off() {
        let mut seen = Seen::with(&[]);
        assert!(page(&seen.view, &seen.own).is_on(NUMBERS));
        seen.does(|page, own| page.turn(NUMBERS, false, own));
        assert!(!page(&seen.view, &seen.own).is_on(NUMBERS));
        assert!(!seen.view.settings.numbers);
    }
}

//! The user's own shortcuts: which one they say, and what can be none and why.

use dardo_gate::is_yes_or_no;
use dardo_kernel::Platform;
use dardo_kernel::config::SpokenShortcut;
use dardo_language::Texts;
use dardo_lines::Tab;
use dardo_lines::itself::NAME;
use dardo_speech::{is_mute, is_stop};
use dardo_text::Language;
use dardo_text::text::{capital, strip};
use dardo_text::tongue::Tongue;
use dardo_text::unicode::lower_without_marks;

use crate::phrase::{Situation, in_english_or_spanish, recognize_in};
use crate::said::words;
use crate::words::{without_courtesies, without_stutter};
use crate::{Intent, Last};

/// More than that is not short, and could be a sentence to somebody.
pub const MOST_WORDS: usize = 4;

/// For what words mean by themselves: with a page in front, after nothing, and
/// said to the agent.
pub const ANYWHERE: Situation = Situation {
    platform: Platform::Macos,
    app: Some("Safari"),
    now: 0.0,
    last: None,
    overheard: false,
    speaks: None,
    numbers: true,
    open: &[],
    apps: &[],
};

/// What that stands for, when all of it is one of the shortcuts.
pub fn meaning(said: &str, shortcuts: &[SpokenShortcut]) -> Option<String> {
    let one = named(said, shortcuts)?;
    // Whoever wrote the settings by hand can still say "para" and "no". A word that is an order only in another
    // language was theirs before that.
    let is_an_order = does_something(said, None, |said, situation| {
        in_english_or_spanish(said, situation).filter(|intent| !came_later(intent))
    });
    (!is_an_order).then(|| one.means.clone())
}

/// Shortcuts are older than these orders. Somebody may have given "clic" or "escape" a meaning before it had one here,
/// and the page of the shortcuts still shows theirs.
fn came_later(intent: &Intent) -> bool {
    match intent {
        Intent::Click | Intent::DoubleClick | Intent::RightClick => true,
        Intent::Press(keys) => keys == "escape",
        _ => false,
    }
}

/// The one for these words. Case, accents, marks and courtesies do not count.
pub fn named<'a>(says: &str, shortcuts: &'a [SpokenShortcut]) -> Option<&'a SpokenShortcut> {
    let said = key(says)?;
    shortcuts.iter().find(|one| key(&one.says).as_ref() == Some(&said))
}

/// It takes the place of the one for the same words.
pub fn put(shortcuts: &mut Vec<SpokenShortcut>, new: SpokenShortcut) {
    let is_same = |one: &SpokenShortcut| key(&one.says) == key(&new.says);
    match shortcuts.iter().position(is_same) {
        Some(at) => shortcuts[at] = new,
        None => shortcuts.push(new),
    }
}

/// Whether the words do something of their own, or say yes or no. They cannot be
/// a shortcut, but another "open the mail" can, and so can an order in a language
/// that is neither English nor Spanish nor the one of their computer.
pub fn is_taken(says: &str, tongue: Tongue) -> bool {
    let speaks = tongue.other();
    does_something(says, speaks, |says, situation| match speaks {
        Some(language) => recognize_in(language, says, situation),
        None => in_english_or_spanish(says, situation),
    })
}

fn does_something(says: &str, speaks: Option<Language>, read: impl Fn(&str, &Situation) -> Option<Intent>) -> bool {
    let does = |last| {
        let there = Situation {
            last,
            speaks,
            ..ANYWHERE
        };
        let intent = read(says, &there);
        intent.is_some_and(|intent| !matches!(intent, Intent::Open(_) | Intent::Tab(Tab::Named(_)) | Intent::Type(_)))
    };
    // "Más", "envíalo" and "reporta esto" are about what was done before them.
    let before = [Last::scrolled, Last::wrote, Last::stays].map(|last| Some(last(ANYWHERE.now)));
    is_stop(says) || is_mute(says) || is_yes_or_no(says) || does(None) || before.into_iter().any(does)
}

/// One for all the ways to write the same words, "e-mail" and "email" too.
/// `None`: there are none, or more than a shortcut has.
fn key(said: &str) -> Option<String> {
    let said = without_stutter(without_courtesies(strip(said)).words);
    let letters = |word: &str| lower_without_marks(word).replace(|c: char| !c.is_alphanumeric(), "");
    let mut keys: Vec<String> = words(said).iter().map(|word| letters(word.bare)).collect();
    // "Buenos días, Dardo."
    if keys.len() > 1 {
        keys.pop_if(|last| last == NAME);
    }
    (1..=MOST_WORDS).contains(&keys.len()).then(|| keys.concat())
}

/// Why they cannot be one, for the user.
pub fn why_taken(says: &str, texts: &Texts) -> String {
    texts
        .shortcuts
        .does_something_else(&texts.writing.quoted(&capital(says)))
}

/// Why nobody has changed that one, for the user.
pub fn already_means(there: &SpokenShortcut, texts: &Texts) -> String {
    let [says, means] = [&capital(&there.says), &there.means].map(|words| texts.writing.quoted(words));
    texts.shortcuts.already_means(&means, &says)
}

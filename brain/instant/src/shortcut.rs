//! The user's own shortcuts: which one they say, and what can be none and why.

use freefall_gate::is_yes_or_no;
use freefall_kernel::Platform;
use freefall_kernel::config::SpokenShortcut;
use freefall_lines::Tab;
use freefall_lines::itself::NAME;
use freefall_speech::{is_mute, is_stop};
use freefall_text::text::{capital, lower, strip};
use freefall_text::tongue::Tongue;
use freefall_text::unicode::without_marks;

use crate::phrase::{Situation, recognize};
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
    numbers: true,
    open: &[],
    apps: &[],
};

/// What that stands for, when all of it is one of the shortcuts.
pub fn meaning(said: &str, shortcuts: &[SpokenShortcut]) -> Option<String> {
    let one = named(said, shortcuts)?;
    // Whoever wrote the settings by hand can still say "para" and "no".
    (!is_taken(said)).then(|| one.means.clone())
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
/// a shortcut, but another "open the mail" can.
pub fn is_taken(says: &str) -> bool {
    let does = |last| {
        let intent = recognize(says, &Situation { last, ..ANYWHERE });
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
    let letters = |word: &str| without_marks(&lower(word)).replace(|c: char| !c.is_alphanumeric(), "");
    let mut keys: Vec<String> = words(said).iter().map(|word| letters(word.bare)).collect();
    // "Buenos días, Freefall."
    if keys.len() > 1 {
        keys.pop_if(|last| last == NAME);
    }
    (1..=MOST_WORDS).contains(&keys.len()).then(|| keys.concat())
}

/// Why they cannot be one, for the user.
pub fn why_taken(says: &str, tongue: Tongue) -> String {
    let says = tongue.quote(&capital(says));
    match tongue {
        Tongue::English => format!("{says} already does something else, so pick another word"),
        Tongue::Spanish => format!("{says} ya hace otra cosa: elige otra palabra"),
    }
}

/// Why nobody has changed that one, for the user.
pub fn already_means(there: &SpokenShortcut, tongue: Tongue) -> String {
    let (says, means) = (tongue.quote(&capital(&there.says)), tongue.quote(&there.means));
    format!("{says} {} {means}", tongue.pick(["already means", "ya significa"]))
}

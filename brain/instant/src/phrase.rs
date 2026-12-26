//! The phrases themselves.

use std::iter;

use dardo_kernel::Platform;
use dardo_lines::keys::{combo, joined};
use dardo_lines::{MAX_TYPED, Nth, Tab};
use dardo_text::Language;
use dardo_text::text::{len, split, strip};
use dardo_text::unicode::lower_without_marks;

use crate::Intent;
use crate::cards;
use crate::dictation;
use crate::in_english::{in_english, in_english_from};
use crate::last::Last;
use crate::link::link;
use crate::name::name_to_open;
use crate::news;
use crate::orders;
use crate::path::path;
use crate::report;
use crate::scroll::{is_to_read, scroll};
use crate::tab::{number_alone, numbered, numbered_as_heard, numbered_there, place_to_go_to, tab_to_go_to};
use crate::to_do;
use crate::words::{
    as_order, split_first, without_a_bit, without_courtesies, without_courtesies_before, without_first, without_last,
    without_stutter,
};

const MAX_KEYS: usize = 5;
/// Around a text to type.
const ROOM_FOR_THE_VERB: usize = 16;
const QUOTATION_MARKS: [char; 7] = ['"', '\'', '“', '”', '‘', '«', '»'];
/// Return sends nothing there.
const MAIL: [&str; 5] = ["Mail", "Microsoft Outlook", "Outlook", "Spark", "Thunderbird"];

/// What the words alone do not say.
#[derive(Debug, Clone)]
pub struct Situation<'a> {
    pub platform: Platform,
    /// The app that input goes to, when it is known.
    pub app: Option<&'a str>,
    /// In seconds.
    pub now: f64,
    pub last: Option<Last>,
    /// The microphone is always open: some words are for somebody else.
    pub overheard: bool,
    /// What they speak beside English and Spanish, of those that Dardo hears.
    pub speaks: Option<Language>,
    /// "Dos" goes to the second tab of the terminal.
    pub numbers: bool,
    /// The names of the tabs and windows that are open.
    pub open: &'a [String],
    /// And of the apps on this computer.
    pub apps: &'a [String],
}

/// Whether that begins a text to write, however it goes on: "escribe …", "can
/// you type …". Nothing else that people ask for takes minutes to say.
pub fn is_dictation(begins: &str) -> bool {
    let asked = without_courtesies_before(strip(begins));
    let words = asked.words.replace('’', "'");
    dictation::Order::read(&words, asked.asks, true).is_some()
}

/// The tab of the terminal that is meant by who says nothing but its number, in any of the languages. `speaks`: what
/// they speak beside English and Spanish.
pub fn tab_alone(text: &str, speaks: Option<Language>) -> Option<u8> {
    number(text, speaks).or_else(|| in_english(text).iter().find_map(|said| number(said, None)))
}

fn number(text: &str, speaks: Option<Language>) -> Option<u8> {
    number_alone(without_stutter(without_courtesies(strip(text)).words), speaks)
}

/// The command that `text` asks for, in any of the languages that Dardo hears. `None`: it is a task for the model.
pub fn recognize(text: &str, situation: &Situation) -> Option<Intent> {
    first_that_fits(&in_english(text), text, situation)
}

/// The same, for who speaks this one beside English and Spanish.
pub fn recognize_in(language: Language, text: &str, situation: &Situation) -> Option<Intent> {
    first_that_fits(&in_english_from(language, text), text, situation)
}

/// The same, for who speaks one of these two.
pub fn in_english_or_spanish(text: &str, situation: &Situation) -> Option<Intent> {
    let text = strip(text);
    if text.contains('\n') || len(text) > MAX_TYPED + ROOM_FOR_THE_VERB {
        return None;
    }
    let bare = without_courtesies(text);
    let last = situation.last.as_ref().filter(|last| last.is_fresh(situation.now));
    // The programs for the other systems show no cards and know no tabs.
    let is_mac = situation.platform == Platform::Macos;
    if let Some(nth) = number(text, situation.speaks) {
        // It may be the rest of a text that waits.
        let is_a_tab = is_mac && situation.numbers && !last.is_some_and(Last::waits);
        return is_a_tab.then_some(Intent::Tab(Tab::OfTheTerminal(Nth::At(nth))));
    }
    // "Okay, pause" is, and so is "okay, send it" unless a text waits for that.
    let is_for_anybody = situation.overheard && bare.is_for_anybody();
    if is_for_anybody && (bare.asks || !last.is_some_and(Last::waits)) {
        return None;
    }
    // Before anything else: "gracias" and "por favor" may be what to type.
    let asked = without_courtesies_before(text).words.replace('’', "'");
    if let Some(order) = dictation::Order::read(&asked, bare.asks, situation.overheard) {
        let is_mail = situation.app.is_some_and(|app| MAIL.contains(&app));
        return order.text(is_mail).map(Intent::Type);
    }
    let whole = without_stutter(bare.words.trim_start_matches(['¡', '¿']));
    let whole = if bare.asks { whole.trim_end_matches('?') } else { whole };
    let request = whole.replace('’', "'");
    let request = strip(request.trim_end_matches([' ', '.', '!']));
    // Dictation and keyboards leave accents out, or write them apart.
    let low = lower_without_marks(request);
    // No other question is an order.
    let question = split(low.trim_end_matches('?'));
    if is_mac && news::are_wanted(&question) {
        return Some(Intent::Open(news::PLACE.into()));
    }
    if is_mac && to_do::is_wanted(&question) {
        return Some(Intent::Open(to_do::PLACE.into()));
    }
    let words = split(&low);
    let (verb, taken) = as_order(&words);
    let after_the_verb = |text| (0..taken).fold(text, |text, _| split_first(text).1);
    let rest = after_the_verb(request);
    match verb {
        // "Para la música" is also "for the music", and "para abajo" is a way.
        "para" if situation.overheard && !matches!(words[1..], ["abajo" | "arriba", ..]) => return None,
        // Of all keys, people say only Return to an open microphone.
        "press" if !situation.overheard => return chord(rest, situation.platform).map(Intent::Press),
        _ => {}
    }
    let words: Vec<&str> = iter::once(verb).chain(words.iter().skip(taken).copied()).collect();
    // Words in quotation marks are something to act on.
    if !request.contains(QUOTATION_MARKS) {
        let (words, little) = without_a_bit(&words);
        if is_mac && cards::are_to_go(&words, last.is_some_and(Last::shows)) {
            return Some(Intent::Clear);
        }
        if is_mac && last.is_some_and(Last::is_open) && report::is_wanted(&words) {
            return Some(Intent::Report);
        }
        if let Some(last) = last {
            let more = last.more(&words, little);
            if more.is_some() || is_for_anybody || last.is_unclear(&words) {
                return more;
            }
        }
        if let Some(order) = orders::named(&words, little) {
            return order.press(situation.platform, situation.app, little);
        }
        let click = || click(&words).filter(|_| !situation.overheard);
        let is_read = !situation.overheard || situation.app.is_some_and(is_to_read);
        if let Some(intent) = scroll(&words, little, is_read).map(Intent::Scroll).or_else(click) {
            return Some(intent);
        }
    }
    let goes = || {
        let said = split(request);
        let by_its_number = numbered(&words, situation.app)
            .or_else(|| numbered_there(&words, situation.app).filter(|_| situation.numbers));
        by_its_number
            .or_else(|| tab_to_go_to(&words, &said, situation.overheard).map(|name| Intent::Tab(Tab::Named(name))))
            .or_else(|| place_to_go_to(&words, &said, situation))
            .or_else(|| numbered_as_heard(&words, situation.app))
    };
    if let Some(intent) = is_mac.then(goes).flatten() {
        return Some(intent);
    }
    match verb {
        "open" | "abre" => to_open(after_the_verb(whole), rest, situation).map(Intent::Open),
        _ => None,
    }
}

/// `said`: the `text` in English, when it is an order in another language.
fn first_that_fits(said: &[String], text: &str, situation: &Situation) -> Option<Intent> {
    if said.is_empty() {
        return in_english_or_spanish(text, situation);
    }
    // These words are never the name of something to open: "abre uma nova aba" is no app.
    said.iter().find_map(|said| in_english_or_spanish(said, situation))
}

/// An address, a path, an app or a folder. `said`: with the end of the sentence,
/// which may belong to an address.
fn to_open(said: &str, name: &str, situation: &Situation) -> Option<String> {
    path(said)
        .or_else(|| link(said))
        .or_else(|| name_to_open(name, situation.overheard))
}

/// "cmd+shift+t", "command shift t", "the return key".
fn chord(said: &str, platform: Platform) -> Option<String> {
    let keys = without_last(without_first(said, &["the"]), &["key", "keys"]);
    let keys = keys.replace('+', " ");
    let keys = split(&keys);
    if keys.len() > MAX_KEYS {
        return None;
    }
    let keys = combo(&keys.join("+"), platform == Platform::Windows)?;
    Some(joined(&keys))
}

fn click(words: &[&str]) -> Option<Intent> {
    // Not "ahí" or "allí": those point at what they talk about.
    let ([how @ .., "here" | "there" | "it" | "that" | "aqui"] | how) = words;
    let (["haz" | "da" | "dale", "un", how @ ..] | ["haz" | "da" | "dale", how @ ..] | how) = how;
    match how {
        ["click" | "clic" | "clica" | "pincha"] => Some(Intent::Click),
        ["double", "click"] | ["double-click"] | ["doble", "clic" | "click"] => Some(Intent::DoubleClick),
        ["right", "click"] | ["right-click"] | ["clic" | "click", "derecho"] => Some(Intent::RightClick),
        _ => None,
    }
}

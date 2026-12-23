//! "Cuando diga correo, abre Gmail": from then on "correo" is enough.
//!
//! In the same words people say what to wait for ("cuando diga que sí, envía el
//! correo", "when I say go, send it") and what goes wrong ("when I say mail, you
//! open the wrong one"). That is for the model, and so is what could be either: a
//! shortcut that nobody wanted takes a word away from them.

use freefall_kernel::config::SpokenShortcut;
use freefall_text::text::strip;
use freefall_text::tongue::Tongue;

use crate::dictation::GOES_ON;
use crate::first::is_an_order;
use crate::pattern::fits;
use crate::phrase::{is_dictation, recognize};
use crate::said::{Ends, Word, is, is_any, words};
use crate::shortcut::{ANYWHERE, MOST_WORDS};
use crate::words::{Bare, QUOTES, quoted, without_courtesies_after, without_courtesies_before};

const FROM_NOW_ON: [&str; 4] = [
    "a partir de ahora",
    "de ahora en adelante",
    "desde ahora",
    "from now on",
];
/// "Cuando dije correo" is about what happened.
const WHEN_I_SAY: [&str; 7] = [
    "cuando [yo] [te] diga|digo [la palabra]",
    "cada vez que [yo] [te] diga|digo [la palabra]",
    "siempre que [yo] [te] diga|digo [la palabra]",
    "si [yo] [te] digo [la palabra]",
    "when|whenever|if i say [the word]",
    "every|each|any time i say [the word]",
    "anytime i say [the word]",
];
/// The longest of these ways, in words.
const LONGEST: usize = 8;

/// They will say something else than these words: "cuando diga que sí", "when I
/// say something wrong", "si digo correo o mail".
const NOT_THESE: &str = "que|qué|algo|alguien|o|that|something|anything|somebody|someone|or";
/// They will say it once, for what they do now.
const ONCE: &str = "ya|ahora|listo|lista|esto|eso|now|go|ready|this|it|so";
/// They go with the verb after them: "cuando digo correo no abre Gmail", "when I
/// say mail you open Outlook".
const OF_THE_VERB: &str = "no|not|nunca|never|siempre|always|me|lo|it|you|he|she|they|we|i|solo|only|just|also|tambien|\
                           ahora|now|luego|entonces|then";
/// But all that they will say can be one of them.
const ALONE: &str = "para|si|no";
const AND: &str = "y|e|and";

/// The shortcut that they want to have. `None`: they do not ask for one, or not
/// surely.
pub fn taught(said: &str) -> Option<SpokenShortcut> {
    let (says, means) = surely(after_when_i_say(said)?)?;
    shortcut(says, means)
}

/// The same, where nobody writes anything else: whatever comes after the comma is
/// what it stands for.
pub fn written(text: &str) -> Option<SpokenShortcut> {
    taught(text).or_else(|| {
        let (says, means) = up_to_a_mark(after_when_i_say(text)?)?;
        shortcut(says, means)
    })
}

/// The sentence that asks for it.
pub fn sentence(SpokenShortcut { says, means }: &SpokenShortcut) -> String {
    let mut tongue = Tongue::of(says);
    tongue.hears(means);
    let when_i_say = tongue.pick(["When I say", "Cuando diga"]);
    format!("{when_i_say} {}, {means}", tongue.quote(says))
}

/// "Cuando diga correo": what it stands for comes next.
pub fn is_begun(said: &str) -> bool {
    let is_half = |rest| {
        let words = words(rest);
        let has_more = words.iter().rev().skip(1).any(is_marked);
        words.len() <= MOST_WORDS && !has_more && surely(rest).is_none()
    };
    after_when_i_say(said).is_some_and(is_half)
}

/// "Correo, abre Gmail" of "cuando diga correo, abre Gmail".
fn after_when_i_say(said: &str) -> Option<&str> {
    let Bare {
        words: request, asks, ..
    } = without_courtesies_before(strip(said));
    // "Can you, when I say mail, open Gmail?"
    let request = if asks { request.trim_end_matches('?') } else { request };
    let words = words(request);
    let keys: Vec<&str> = words.iter().map(|word| word.key.as_str()).collect();
    let after = |from: usize, ways: &[&str]| {
        let mut ends = (from + 1..=keys.len().min(from + LONGEST)).rev();
        ends.find(|&to| ways.iter().any(|way| fits(way, &keys[from..to])))
    };
    let from = after(0, &FROM_NOW_ON).unwrap_or(0);
    let from = after(from, &WHEN_I_SAY)?;
    Some(words.get(from).map_or("", |word| &request[word.at..]))
}

/// What they will say, and what it stands for.
fn surely(rest: &str) -> Option<(&str, &str)> {
    if let Some((says, means)) = in_quotes(rest) {
        return (may_be_said(&words(says)) && is_to_do(means)).then_some((says, means));
    }
    let words = words(rest);
    let is_between = |at: &usize| may_end(&words, *at) && is_to_do(&rest[words[*at].at..]);
    let mut ends = (1..words.len().min(MOST_WORDS + 1)).filter(is_between);
    let at = ends.next()?;
    // "Cuando diga nota copia esto abre Notas": who knows. "Pulsa enter" is one.
    let begins_later = |later: usize| later + 1 < words.len() && is_an_order(&words[later..]);
    let is_clear = is_marked(&words[at - 1]) || !ends.any(begins_later);
    (is_clear && may_be_said(&words[..at])).then(|| rest.split_at(words[at].at))
}

fn up_to_a_mark(rest: &str) -> Option<(&str, &str)> {
    in_quotes(rest).or_else(|| {
        let words = words(rest);
        let means = words.get(words.iter().position(is_marked)? + 1)?;
        Some(rest.split_at(means.at))
    })
}

fn in_quotes(rest: &str) -> Option<(&str, &str)> {
    QUOTES.iter().find_map(|&(open, close)| {
        let (says, means) = rest.strip_prefix(open)?.split_once(close)?;
        Some((says, means.trim_start_matches([',', '.', ':', ' '])))
    })
}

fn is_marked(word: &Word) -> bool {
    word.ends != Ends::Nothing
}

/// Whether what they will say can end before the word `at` that place.
fn may_end(words: &[Word], at: usize) -> bool {
    let (says, last) = (&words[..at], &words[at - 1]);
    let is_alone = at == 1 && is(last, ALONE);
    let goes_on = is_any(last, &GOES_ON) || is(last, OF_THE_VERB);
    // "Correo, abre Gmail. Ahora busca a Ana" and "ahora pulsa enter".
    let is_in_the_order = (1..at).any(|from| {
        let before = &words[from - 1];
        (is_marked(before) || is(before, OF_THE_VERB)) && is_an_order(&words[from..])
    });
    // "Hola, buenos días, abre el calendario": the end has a mark, too.
    let has_a_mark = is_marked(last) || !says.iter().any(is_marked);
    has_a_mark && (is_alone || !goes_on) && !is_in_the_order && !is(&words[at], AND)
}

/// As one tells somebody to do it, and that is all: neither "abres Gmail" nor
/// "abre Gmail. Y ahora busca a Ana". A second shortcut is more, too.
fn is_to_do(order: &str) -> bool {
    let order = without_courtesies_before(order).words;
    let words = words(order);
    let is_more = words.iter().rev().skip(1).any(|word| word.ends == Ends::Sentence)
        || (1..words.len()).any(|at| after_when_i_say(&order[words[at].at..]).is_some());
    // "Abre" alone waits for a name, and "pausa" for nothing.
    let has_all = words.len() > 1 && !is_marked(&words[0]);
    !is_more && (has_all && is_an_order(&words) || recognize(order, &ANYWHERE).is_some())
}

fn may_be_said(words: &[Word]) -> bool {
    let is_once = words.len() == 1 && is(&words[0], ONCE);
    !is_once && !words.iter().any(|word| is(word, NOT_THESE))
}

/// `None`: one of the two is nothing, or they would have to say more than anybody
/// calls short.
pub fn shortcut(says: &str, means: &str) -> Option<SpokenShortcut> {
    let says: Vec<&str> = words(says).iter().map(|word| word.bare).collect();
    let means = without_courtesies_before(strip(means)).words;
    let means = match is_dictation(means) {
        // They may end with "gracias".
        true => means,
        false => without_courtesies_after(means),
    };
    let means = strip(strip(means).trim_end_matches('.'));
    let means = strip(quoted(means).unwrap_or(means));
    let is_short = (1..=MOST_WORDS).contains(&says.len());
    (is_short && !means.is_empty()).then(|| SpokenShortcut {
        says: says.join(" "),
        means: means.into(),
    })
}

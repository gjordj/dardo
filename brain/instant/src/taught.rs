//! "Cuando diga correo, abre Gmail": from then on "correo" is enough.
//!
//! In the same words people say what to wait for ("cuando diga que sí, envía el
//! correo", "when I say go, send it") and what goes wrong ("when I say mail, you
//! open the wrong one"). That is for the model, and so is what could be either: a
//! shortcut that nobody wanted takes a word away from them.

use std::ops::Range;

use dardo_kernel::config::SpokenShortcut;
use dardo_language::writing::as_typed;
use dardo_language::{Texts, Written};
use dardo_text::Language;
use dardo_text::text::strip;
use dardo_text::tongue::Tongue;
use dardo_text::unicode::lower_without_marks;

use crate::dictation::GOES_ON;
use crate::first::is_an_order;
use crate::pattern::fits_any;
use crate::phrase::{is_dictation, recognize};
use crate::said::{Ends, Word, is, is_any, words};
use crate::shortcut::{ANYWHERE, MOST_WORDS};
use crate::words::{Bare, quoted, quotes, without_courtesies_after, without_courtesies_before};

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
/// The same in the other languages that Dardo hears, and only in a sentence of theirs: the Italian for "ready" is the
/// Spanish for "soon".
const ONCE_THERE: &str = "maintenant|pret|jetzt|los|fertig|ora|adesso|pronto|agora|nu|klaar|teraz|gotowe|τωρα|ετοιμο|\
                          الان|جاهز|今|지금|现在|現在|好了|xong";
/// They go with the verb after them: "cuando digo correo no abre Gmail", "when I
/// say mail you open Outlook".
const OF_THE_VERB: &str = "no|not|nunca|never|siempre|always|me|lo|it|you|he|she|they|we|i|solo|only|just|also|tambien|\
                           ahora|now|luego|entonces|then";
/// But all that they will say can be one of them.
const ALONE: &str = "para|si|no";
const AND: &str = "y|e|and";
/// Between what they say and what it stands for.
const BESIDE: [char; 10] = [',', '.', ':', ' ', '،', '，', '、', '：', '\u{a0}', '\u{202f}'];

/// The shortcut that they want to have. `None`: they do not ask for one, or not
/// surely. In a language that is neither English nor Spanish there is one way to
/// ask: the sentence that the windows show.
pub fn taught(said: &str, tongue: Tongue) -> Option<SpokenShortcut> {
    let (says, means) = match after_when_i_say(said) {
        Some(rest) => surely(rest)?,
        None => {
            tongue.other()?;
            let request = without_courtesies_before(strip(said)).words;
            let is_sure =
                |(says, means): &(&str, &str)| may_be_said(&words(says), &[ONCE, ONCE_THERE]) && is_to_do(means);
            as_shown(request, tongue.texts()).filter(is_sure)?
        }
    };
    shortcut(says, means)
}

/// The same, where nobody writes anything else, in any language that the windows can
/// have: whatever comes after the comma is what it stands for.
pub fn written(text: &str) -> Option<SpokenShortcut> {
    let text = as_typed(text);
    let rest = after_when_i_say(&text);
    let (says, means) = rest
        .and_then(|rest| surely(rest).or_else(|| up_to_a_mark(rest)))
        .or_else(|| Written::all().find_map(|language| as_shown(&text, language.texts())))?;
    shortcut(says, means)
}

/// The sentence that asks for it, for whoever writes it here again: [`written`] reads
/// it. `texts`: those of the windows. Who has them in English can speak Spanish to
/// Dardo, and the other way round: then all of it is in the language of their words.
pub fn sentence(SpokenShortcut { says, means }: &SpokenShortcut, texts: &Texts) -> String {
    let mut tongue = Tongue::of(says);
    tongue.hears(means);
    let texts = match Language::of(texts.writing.code) {
        Some(Language::English) if tongue == Tongue::SPANISH => tongue.texts(),
        Some(Language::Spanish) if tongue == Tongue::ENGLISH => tongue.texts(),
        _ => texts,
    };
    as_typed(&texts.window.when_i_say(means, &texts.writing.quoted(says)))
}

/// One that shows how to write them.
pub fn example(texts: &Texts) -> String {
    let (says, means) = (texts.window.like_says.into(), texts.window.like_means.into());
    sentence(&SpokenShortcut { says, means }, texts)
}

/// What they will say and what it stands for, in the sentence of this language.
fn as_shown<'t>(text: &'t str, texts: &Texts) -> Option<(&'t str, &'t str)> {
    const SAYS: &str = "\u{1}";
    const MEANS: &str = "\u{2}";
    let shown = as_typed(&texts.window.when_i_say(MEANS, SAYS));
    let (before, after) = shown.split_once(SAYS)?;
    let between = after.strip_suffix(MEANS)?;
    let rest = match has_letters(before) {
        true => {
            let place = place_of(before, text).filter(|place| !has_letters(&text[..place.start]))?;
            text[place.end..].trim_start_matches(BESIDE)
        }
        false => text,
    };
    if !has_letters(between) {
        return up_to_a_mark(rest);
    }
    // In quotes the same words are of what they will say.
    let quoted = in_quotes(rest).and_then(|(says, _)| Some(rest.find(says)? + says.len()));
    let from = quoted.unwrap_or(0);
    let place = place_of(between, &rest[from..])?;
    let means = rest[from + place.end..].trim_start_matches(BESIDE);
    Some((&rest[..from + place.start], means))
}

/// Where these words stand in a text, whatever its accents, capitals and marks. A space
/// beside them ends a word there, too: "sage" is none of "Passage".
fn place_of(words: &str, text: &str) -> Option<Range<usize>> {
    let sought: Vec<char> = letters(words).map(|(_, letter)| letter).collect();
    let sought = sought.strip_suffix(&[' ']).unwrap_or(&sought);
    let (places, there): (Vec<usize>, Vec<char>) = letters(text).unzip();
    let is_apart = |at: Option<usize>| at.and_then(|at| there.get(at)).is_none_or(|letter| *letter == ' ');
    let is_whole = |from: usize| {
        (!words.starts_with(' ') || is_apart(from.checked_sub(1)))
            && (!words.ends_with(' ') || is_apart(from.checked_add(sought.len())))
    };
    let from = (0..there.len()).find(|&from| there[from..].starts_with(sought) && is_whole(from))?;
    let place = |at: usize| places.get(at).copied().unwrap_or(text.len());
    Some(place(from)..place(from + sought.len()))
}

/// The letters of a text, small and without accents, and one space for all that is between
/// two words. Each with the place where it begins.
fn letters(text: &str) -> impl Iterator<Item = (usize, char)> {
    let mut last = ' ';
    text.char_indices().filter_map(move |(at, sign)| {
        // An accent that stands alone is nothing.
        let bare = lower_without_marks(&sign.to_string()).chars().next()?;
        let letter = if bare.is_alphanumeric() { bare } else { ' ' };
        let is_more = (last, letter) == (' ', ' ');
        last = letter;
        (!is_more).then_some((at, letter))
    })
}

fn has_letters(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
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
        ends.find(|&to| fits_any(ways, &keys[from..to]))
    };
    let from = after(0, &FROM_NOW_ON).unwrap_or(0);
    let from = after(from, &WHEN_I_SAY)?;
    Some(words.get(from).map_or("", |word| &request[word.at..]))
}

/// What they will say, and what it stands for.
fn surely(rest: &str) -> Option<(&str, &str)> {
    if let Some((says, means)) = in_quotes(rest) {
        return (may_be_said(&words(says), &[ONCE]) && is_to_do(means)).then_some((says, means));
    }
    let words = words(rest);
    let is_between = |at: &usize| may_end(&words, *at) && is_to_do(&rest[words[*at].at..]);
    let mut ends = (1..words.len().min(MOST_WORDS + 1)).filter(is_between);
    let at = ends.next()?;
    // "Cuando diga nota copia esto abre Notas": who knows. "Pulsa enter" is one.
    let begins_later = |later: usize| later + 1 < words.len() && is_an_order(&words[later..]);
    let is_clear = is_marked(&words[at - 1]) || !ends.any(begins_later);
    (is_clear && may_be_said(&words[..at], &[ONCE])).then(|| rest.split_at(words[at].at))
}

fn up_to_a_mark(rest: &str) -> Option<(&str, &str)> {
    in_quotes(rest).or_else(|| {
        let words = words(rest);
        let means = words.get(words.iter().position(is_marked)? + 1)?;
        Some(rest.split_at(means.at))
    })
}

fn in_quotes(rest: &str) -> Option<(&str, &str)> {
    let closed = quotes().filter_map(|[open, close]| rest.strip_prefix(open)?.split_once(close));
    // "“" closes them for a German, and opens the next ones for an American.
    let (says, means) = closed.min_by_key(|(says, _)| says.len())?;
    Some((says, means.trim_start_matches(BESIDE)))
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

/// `once`: what they would say only once, in the languages that their sentence may be in.
fn may_be_said(words: &[Word], once: &[&str]) -> bool {
    let is_once = words.len() == 1 && is_any(&words[0], once);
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
    let means = strip(strip(means).trim_end_matches(['.', '。']));
    let means = strip(quoted(means).unwrap_or(means));
    let is_short = (1..=MOST_WORDS).contains(&says.len());
    (is_short && !means.is_empty()).then(|| SpokenShortcut {
        says: says.join(" "),
        means: means.into(),
    })
}

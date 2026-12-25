//! Which element on the screen a description means: "the search field",
//! "second result", "el botón Guardar". No model, about a millisecond.
//!
//! A name fits when it has all the words of the description, and the one with
//! the fewest others is meant. One with fewer words may do when nothing better
//! comes, but not one with others in their place: "Turn off" is not "Turn on",
//! and "New Tab" no "New issue".

use std::cmp::Reverse;

use dardo_lines::{Element, TEXT_FIELDS};
use dardo_text::unicode::{lower_without_marks, without_marks};

/// Of 100. Below this share of its words a name is not what the user means.
const ENOUGH: usize = 50;
/// Names this close to the best one are the rows of the same list.
const SAME_LIST: usize = 15;

/// The roles of each kind, on a Mac and then on a PC.
pub const TEXT: &[&str] = &TEXT_FIELDS;
#[rustfmt::skip]
pub const BUTTON: &[&str] = &[
    "AXButton", "AXMenuButton", "AXPopUpButton", "AXLink", "AXCheckBox", "AXRadioButton", "AXTab", "AXMenuItem",
    "button", "link", "checkbox", "radio", "tab", "menuitem",
];
pub const LINK: &[&str] = &["AXLink", "link"];
pub const CHECKBOX: &[&str] = &["AXCheckBox", "checkbox"];
pub const TAB: &[&str] = &["AXTab", "AXRadioButton", "tab"];
#[rustfmt::skip]
pub const MENU: &[&str] = &["AXMenuItem", "AXMenuButton", "AXPopUpButton", "AXMenuBarItem", "menuitem"];
const ICON: &[&str] = &["AXMenuBarItem", "AXImage", "AXButton", "image", "button"];
/// Named like a control, and worth a click too.
#[rustfmt::skip]
const OTHER: &[&str] = &[
    "AXCell", "AXRow", "AXMenuBarItem", "AXDisclosureTriangle", "AXImage", "AXSlider",
    "cell", "row", "image", "slider",
];
const PLAIN_TEXT: &[&str] = &["AXStaticText", "text"];

/// Behind a name each of these says that it is a chat of several people, or of something that
/// one of them has. In small letters and without marks.
#[rustfmt::skip]
const OF_MORE: &[&str] = &[
    "and", "with", "y", "e", "con", "i", "et", "avec", "und", "mit", "en", "met", "och", "og", "oraz", "και", "و", "と",
    "和", "va", "family", "familia", "friends", "amigos", "amigas", "parents", "padres", "madres", "class", "clase",
    "group", "grupo", "team", "equipo", "crew", "club", "band", "birthday", "bday", "cumple", "cumpleanos", "party",
    "fiesta", "trip", "viaje", "wedding", "boda",
];
/// These are part of a surname, and mostly have small letters.
#[rustfmt::skip]
const OF_A_SURNAME: &[&str] = &[
    "de", "la", "del", "las", "los", "da", "do", "dos", "das", "di", "van", "von", "der", "den", "ten", "ter", "el",
    "al", "bin", "ibn", "le", "du",
];

/// Signs that can be part of a name: "Ann-Marie O'Neil", "@nora_blum", "J. Blum".
const OF_A_NAME: &[char] = &['.', '_', '-', '\'', '’', '@', '\u{2010}', '\u{2011}'];

/// Where a name ends, and how the thing is begins.
const ENDS: &[char] = &[',', ';', ':', '(', '[', '|', '·', '•', '–', '—', '\n'];

/// Words that name a kind of element, in English and Spanish.
const KINDS: &[(&[&str], &[&str])] = &[
    (
        &[
            "field",
            "box",
            "input",
            "textbox",
            "searchbox",
            "bar",
            "campo",
            "cuadro",
            "barra",
            "buscador",
        ],
        TEXT,
    ),
    (&["button", "boton"], BUTTON),
    (&["link", "enlace"], LINK),
    (&["checkbox", "casilla", "switch", "toggle", "interruptor"], CHECKBOX),
    (&["tab", "pestana"], TAB),
    (&["menu"], MENU),
    (&["icon", "icono"], ICON),
];

const ORDINALS: &[(usize, &[&str])] = &[
    (1, &["first", "1st", "primer", "primero", "primera"]),
    (2, &["second", "2nd", "segundo", "segunda"]),
    (3, &["third", "3rd", "tercer", "tercero", "tercera"]),
    (4, &["fourth", "4th", "cuarto", "cuarta"]),
    (5, &["fifth", "5th", "quinto", "quinta"]),
    (6, &["sixth", "6th", "sexto", "sexta"]),
    (7, &["seventh", "septimo", "septima"]),
    (8, &["eighth", "octavo", "octava"]),
    (9, &["ninth", "noveno", "novena"]),
    (10, &["tenth", "decimo", "decima"]),
];
const LAST: &[&str] = &["last", "ultimo", "ultima"];

/// Words around a name that are not part of it.
#[rustfmt::skip]
const FILLERS: &[&str] = &[
    "the", "a", "an", "of", "at", "for", "please", "that", "this", "it", "one", "element", "named", "called",
    "labeled", "with", "click", "press", "tap",
    "el", "la", "lo", "los", "las", "un", "una", "de", "del", "en", "al", "que", "pone", "dice", "llamado", "llamada",
    "elemento",
];
/// These are part of it in "Turn on" and "New Window", and not in "the last
/// result on the page".
#[rustfmt::skip]
const VAGUE: &[&str] = &[
    "on", "in", "to", "item", "list", "page", "screen", "window", "lista", "pagina", "pantalla", "ventana",
];

#[derive(Clone, Copy)]
enum Place {
    Nth(usize),
    Last,
}

/// What a description says.
#[derive(Default)]
struct Wanted {
    /// All of it, but the kind.
    words: Vec<String>,
    /// What the name cannot do without.
    name: Vec<String>,
    kinds: Vec<String>,
    /// The roles that they can have. Empty: the description names no kind.
    roles: Vec<&'static str>,
    place: Option<Place>,
}

/// An element, and the words of each of its names and of all of them together.
struct Named<'a> {
    element: &'a Element,
    names: Vec<Vec<String>>,
}

/// How far a name is from a description. What comes first counts most.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Distance {
    /// How well its words and its kind fit, of 100.
    score: Reverse<usize>,
    /// An open menu or dialog is on top of it.
    is_covered: bool,
    /// What speaks against it: "Playlists" only begins like "Play", and
    /// "Search Tabs" on a button is about something else than "Search".
    unlike: usize,
    /// Words that only the name has.
    others: usize,
    /// Words that it does not have, needed or not.
    missing: usize,
    y: i64,
}

/// How much of a description a name has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fit {
    /// Not all of it, or of something else.
    Part,
    /// All of it, and other words.
    More,
    Exact,
}

/// The element `target` means. It can have several names, as in
/// `Appearance|Apariencia`: whoever wrote it did not know the language of the
/// screen. `None`: no name comes close enough.
pub fn best<'a>(target: &str, elements: &'a [Element]) -> Option<(&'a Element, Fit)> {
    best_of(target, elements, |_, _| true)
}

/// The same, of those that `may_be` it when their name fits so well. A row
/// keeps its place among all of the list.
pub fn best_of<'a>(
    target: &str,
    elements: &'a [Element],
    may_be: impl Fn(&Element, Fit) -> bool,
) -> Option<(&'a Element, Fit)> {
    let elements: Vec<Named> = elements.iter().filter_map(Named::read).collect();
    let names = target.split('|').map(Wanted::read);
    let nearest = names.filter_map(|wanted| wanted.nearest(&elements, &may_be));
    let (distance, element) = nearest.min_by_key(|(distance, _)| *distance)?;
    Some((element, distance.fit()))
}

/// Whether `target` is its very name, and not a word that it has by chance. A
/// field says what goes there: "Type a message to Ana". Other things say how they
/// are after their name: "Inbox, 12 unread". A text has words about anything.
pub fn is_called(target: &str, element: &Element, fit: Fit) -> bool {
    match element.role.as_str() {
        _ if fit == Fit::Exact => true,
        role if TEXT.contains(&role) => fit == Fit::More,
        role if PLAIN_TEXT.contains(&role) => false,
        _ => {
            let names = names(element).filter_map(|name| name.split(ENDS).next());
            let named = Named {
                element,
                names: names.map(words).collect(),
            };
            let is_it = |distance: Distance| distance.fit() == Fit::Exact;
            let mut wanted = target.split('|').map(Wanted::read);
            wanted.any(|wanted| wanted.distance(&named, false).is_some_and(is_it))
        }
    }
}

impl Distance {
    fn fit(&self) -> Fit {
        match (self.unlike, self.others) {
            (0, 0) => Fit::Exact,
            (0, _) => Fit::More,
            _ => Fit::Part,
        }
    }
}

impl<'a> Named<'a> {
    /// `None`: it cannot be seen.
    fn read(element: &'a Element) -> Option<Named<'a>> {
        if element.area.w <= 0 || element.area.h <= 0 {
            return None;
        }
        let mut read: Vec<_> = names(element).map(words).filter(|name| !name.is_empty()).collect();
        read.push(read.concat());
        read.extend(names(element).filter_map(in_parts).map(|name| words(&name)));
        Some(Named { element, names: read })
    }
}

impl Wanted {
    fn read(target: &str) -> Wanted {
        let mut wanted = Wanted::default();
        for word in words(target) {
            if let Some((_, roles)) = KINDS.iter().find(|(names, _)| names.contains(&&*word)) {
                wanted.roles.extend_from_slice(roles);
                wanted.kinds.push(word);
                continue;
            }
            if let Some(place) = Place::read(&word) {
                wanted.place.get_or_insert(place);
            } else if !is_vague(&word) {
                wanted.name.push(word.clone());
            }
            wanted.words.push(word);
        }
        // "To" is a name, and "the first box on the page" has none.
        if wanted.name.is_empty() && wanted.place.is_none() {
            wanted.name = wanted.words.clone();
        }
        wanted
    }

    fn nearest<'a>(
        &self,
        elements: &[Named<'a>],
        may_be: impl Fn(&Element, Fit) -> bool,
    ) -> Option<(Distance, &'a Element)> {
        let may_be = |(distance, element): &(Distance, &Element)| may_be(element, distance.fit());
        let near = |is_row: bool| {
            let distance = move |it: &Named<'a>| Some((self.distance(it, is_row)?, it.element));
            elements.iter().filter_map(distance)
        };
        let by_name = near(false).filter(may_be).min_by_key(|(distance, _)| *distance);
        // "Last name" is no place in a list.
        let by_place = self
            .place
            .and_then(|place| nth(place, near(true).collect()))
            .filter(may_be);
        by_name
            .into_iter()
            .chain(by_place)
            .min_by_key(|(distance, _)| *distance)
    }

    /// `is_row`: of a list, whose names have other words, too. `None`: it is
    /// something else.
    fn distance(&self, named: &Named<'_>, is_row: bool) -> Option<Distance> {
        let element = named.element;
        let by_name = named
            .names
            .iter()
            .filter_map(|name| self.compare(name, element, is_row));
        by_name.min().or_else(|| {
            // "The button": any of that kind will do.
            let is_meant = self.name.is_empty() && self.roles.contains(&&*element.role) && !is_icon(element);
            (is_meant && is_row == self.place.is_some()).then_some(Distance {
                score: Reverse(90),
                is_covered: element.layer.is_empty(),
                unlike: 0,
                others: 0,
                missing: self.words.len(),
                y: element.area.y,
            })
        })
    }

    fn compare(&self, name: &[String], element: &Element, is_row: bool) -> Option<Distance> {
        let role = element.role.as_str();
        let is_kind = self.roles.contains(&role);
        let says_kind = self.kinds.iter().all(|kind| name.contains(kind));
        // A link is as good as a button, but not as a field.
        let is_far = !is_kind && !says_kind && TEXT.contains(&role) != self.roles.contains(&TEXT[0]);
        let lacks = |words: &[String]| words.iter().filter(|word| !name.contains(word)).count();
        let missing = lacks(&self.words) + usize::from(is_far);
        let is_wanted = |it: &&String| self.words.iter().chain(&self.kinds).any(|word| is_like(it, word));
        let others: Vec<_> = name.iter().filter(|it| !is_wanted(it)).collect();

        let is_exact = !name.is_empty() && others.is_empty() && missing == 0;
        let is_told = !self.name.iter().all(|word| is_vague(word));
        let may_lack = is_row || others.is_empty() && self.place.is_none();
        if !(is_exact || is_told && (missing == 0 || may_lack)) {
            return None;
        }

        let has_like = |word: &&String| name.iter().any(|it| is_like(it, word));
        let share = match self.name.len() {
            0 => 100,
            all => 100 * self.name.iter().filter(has_like).count() / all,
        };
        let score = match share {
            share if is_kind => share + 30,
            share if says_kind => share,
            share => share / 2,
        };
        let score = (score * weight(element) / 100).min(100);
        let is_other_kind = |(names, roles): &(&[&str], &[&str])| {
            !roles.contains(&role) && others.iter().any(|it| names.contains(&it.as_str()))
        };
        (score >= ENOUGH).then(|| Distance {
            score: Reverse(score),
            is_covered: element.layer.is_empty(),
            unlike: lacks(&self.name) + usize::from(is_far || KINDS.iter().any(is_other_kind)),
            others: others.len(),
            missing,
            y: element.area.y,
        })
    }
}

impl Place {
    fn read(word: &str) -> Option<Place> {
        if LAST.contains(&word) {
            return Some(Place::Last);
        }
        let (n, _) = ORDINALS.iter().find(|(_, names)| names.contains(&word))?;
        Some(Place::Nth(*n))
    }
}

/// One of the rows of a list, in reading order. The heading above it may have
/// the same words, so only the most common role counts.
fn nth(place: Place, mut rows: Vec<(Distance, &Element)>) -> Option<(Distance, &Element)> {
    let best = rows.iter().map(|(distance, _)| distance.score.0).max()?;
    rows.retain(|(distance, _)| distance.score.0 + SAME_LIST >= best);
    let count = |role: &str| rows.iter().filter(|(_, e)| e.role == role).count();
    let role = rows
        .iter()
        .min_by_key(|(_, e)| (Reverse(count(&e.role)), !is_control(&e.role)))
        .map(|(_, e)| e.role.clone())?;
    rows.retain(|(_, e)| e.role == role);
    rows.sort_by_key(|(_, e)| reading_order(e));
    match place {
        Place::Nth(n) => rows.get(n - 1).copied(),
        Place::Last => rows.last().copied(),
    }
}

/// Whether these words are about somebody or something of that name: "tell Ana"
/// is about Ana López.
pub fn names_it(said: &str, name: &str) -> bool {
    let said = words(said);
    words(name).iter().any(|word| said.iter().any(|it| is_like(it, word)))
}

/// They are about the same, in other words perhaps: more than half of those of the shorter
/// one are in the other. "Open Mail" and "Open Settings" are not.
pub fn share_most(one: &str, other: &str) -> bool {
    let (one, other) = (words(one), words(other));
    let [few, many] = if one.len() < other.len() {
        [one, other]
    } else {
        [other, one]
    };
    2 * few.iter().filter(|word| many.contains(word)).count() > few.len()
}

/// One of them has all the words of the other: "Pay it" and "Pay it with the blue
/// card".
pub fn are_alike(one: &str, other: &str) -> bool {
    has_all(one, other) || has_all(other, one)
}

/// Both are one name, whatever the letters, the marks and the signs: "@nora_blum" and "Nora
/// Blum".
pub fn is_same_name(one: &str, other: &str) -> bool {
    let words = parts(one);
    words == parts(other) && (!words.is_empty() || one.trim() == other.trim())
}

/// Whose chat that is, of `all` on a list. It can have more of a name than the list, or less:
/// "Nora" is Nora Blum. `None`: nobody's, or it can be that of either of two.
pub fn who_is<'a>(chat: &str, all: &[&'a str]) -> Option<&'a str> {
    let just_so = all.iter().find(|name| is_same_name(name, chat));
    // "Nora Theo Ada" is no surname when Theo is on the list, too.
    let has_others = |name: &str| {
        let more = parts(chat).split_off(parts(name).len());
        let mut firsts = all.iter().filter_map(|other| parts(other).into_iter().next());
        firsts.any(|first| more.contains(&first))
    };
    let is_theirs = |name: &str| has_more_of(name, chat) || has_more_of(chat, name) && !has_others(name);
    let mut theirs = all.iter().filter(|name| is_theirs(name));
    let only_one = || theirs.next().filter(|_| theirs.next().is_none());
    just_so.or_else(only_one).copied()
}

/// One person can be called both: "Nora", and "Nora Blum" or "Nora (work)". She is not "Nora
/// and Theo", "Nora's birthday", "Nora family" or "Nora 2".
fn has_more_of(long: &str, short: &str) -> bool {
    // A remark stands in brackets, and nothing behind it.
    let (name, remark) = long.split_once(['(', '[']).unwrap_or((long, ""));
    let goes_on = |remark: &str| remark.split([')', ']']).nth(1).is_some_and(has_words);
    let known = parts(short);
    let has_something = |word: &str| word.ends_with("'s") || word.ends_with("’s");
    let has_capitals = name.contains(char::is_uppercase);
    let more = name.split(|c: char| !c.is_alphanumeric());
    let more: Vec<&str> = more.filter(|word| !word.is_empty()).skip(known.len()).collect();
    let small: Vec<String> = more.iter().map(|word| lower_without_marks(word)).collect();
    let is_known = |words: &[&str], word: &String| words.contains(&word.as_str());
    // "And" is a letter in front of the word there.
    let has_an_and = |word: &String| word.starts_with('و') && word.chars().nth(1).is_some();
    let is_of_more = |word: &String| is_known(OF_MORE, word) || has_an_and(word) || word.contains(char::is_numeric);
    let is_surname = |(word, small): (&&str, &String)| {
        is_known(OF_A_SURNAME, small) || !has_capitals || !word.starts_with(char::is_lowercase)
    };
    !known.is_empty()
        && parts(name).starts_with(&known)
        && !has_a_sign_between(name)
        && !goes_on(remark)
        && !name.split_whitespace().any(has_something)
        && more.len() <= 4
        && !small.iter().any(is_of_more)
        && more.iter().zip(&small).all(is_surname)
}

fn has_words(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
}

/// It stands between two names: "Nora & Bob", "Nora ❤️ Bob", "Nora - Bob". Behind the last one it
/// says nothing: "Nora ❤️". Apps put signs that nobody sees around a name.
fn has_a_sign_between(name: &str) -> bool {
    let name = without_marks(name);
    let is_unseen =
        |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let is_of_a_name = |c: char| c.is_alphanumeric() || c.is_whitespace() || OF_A_NAME.contains(&c) || is_unseen(c);
    let mut signs = name.char_indices().filter(|(_, c)| !is_of_a_name(*c));
    name.contains(" - ") || signs.any(|(at, _)| has_words(&name[..at]) && has_words(&name[at..]))
}

/// Whether they speak of this one, and not of somebody else of `all` who has that name, too:
/// "not to Nora Blum" is not about Nora Gil.
pub fn speaks_of(said: &str, who: &str, all: &[&str]) -> bool {
    let (words, name) = (parts(said), parts(who));
    let said_of_it: Vec<&String> = name.iter().filter(|part| words.contains(part)).collect();
    let is_of_another = |other: &&str| {
        let other = parts(other);
        let is_said = other != name && other.iter().all(|part| words.contains(part));
        is_said && !said_of_it.is_empty() && said_of_it.iter().all(|part| other.contains(part))
    };
    names_it(said, who) && !all.iter().any(is_of_another)
}

/// What a name is made of, in small letters and without marks.
pub fn parts(name: &str) -> Vec<String> {
    let name = lower_without_marks(name);
    let parts = name.split(|c: char| !c.is_alphanumeric());
    parts.filter(|part| !part.is_empty()).map(str::to_owned).collect()
}

/// The first one has all the words of the other: "Theo Lind" has those of "Theo".
pub fn has_all(many: &str, few: &str) -> bool {
    let (many, few) = (words(many), words(few));
    !few.is_empty() && few.iter().all(|word| many.contains(word))
}

/// Top to bottom, then left to right: a few pixels up or down are one row.
pub fn reading_order(element: &Element) -> (i64, i64) {
    (element.area.y.saturating_add(4).div_euclid(8), element.area.x)
}

/// Of 100: what most often is not what somebody means weighs less.
fn weight(element: &Element) -> usize {
    match element.role.as_str() {
        // What the windows have of that name is meant first.
        _ if is_icon(element) => 75,
        role if PLAIN_TEXT.contains(&role) => 80,
        role if !is_control(role) => 60,
        _ => 100,
    }
}

/// One in the menu bar of the Mac, which is there whatever the user works in.
pub fn is_icon(element: &Element) -> bool {
    element.role == "AXMenuBarItem" && element.layer.is_empty()
}

fn is_control(role: &str) -> bool {
    [TEXT, BUTTON, OTHER].iter().any(|roles| roles.contains(&role))
}

fn is_vague(word: &str) -> bool {
    VAGUE.contains(&word)
}

/// A word of a name is this one, or one of them begins with the other.
fn is_like(it: &str, word: &str) -> bool {
    it == word || it.chars().count() > 2 && (it.starts_with(word) || word.starts_with(it))
}

fn names(element: &Element) -> impl Iterator<Item = &str> {
    let names = [
        &element.title,
        &element.label,
        &element.placeholder,
        &element.id,
        &element.value,
    ];
    names.into_iter().map(String::as_str)
}

/// "iMessage" is a message, too: whoever reads it off a picture may miss the i.
fn in_parts(name: &str) -> Option<String> {
    let mut parts = String::with_capacity(name.len() + 4);
    let mut was_small = false;
    for letter in name.chars() {
        if was_small && letter.is_uppercase() {
            parts.push(' ');
        }
        was_small = letter.is_lowercase();
        parts.push(letter);
    }
    (parts.len() > name.len()).then_some(parts)
}

/// Small letters without accents, and without the s of a plural. The fillers
/// count when there is nothing else: "Press" can be a link.
fn words(text: &str) -> Vec<String> {
    let text = lower_without_marks(text);
    let words = || {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
    };
    let has_others = words().any(|word| !FILLERS.contains(&word));
    words()
        .filter(|word| !has_others || !FILLERS.contains(word))
        .map(|word| match word.strip_suffix('s') {
            Some(one) if one.chars().count() > 2 && !one.ends_with('s') => one.to_owned(),
            _ => word.to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dardo_protocol::brain::AxElement;
    use serde_json::{Value, json};

    fn screen(elements: Value) -> Vec<Element> {
        let told: Vec<AxElement> = serde_json::from_value(elements).unwrap();
        told.into_iter().filter_map(Element::read).collect()
    }

    fn results() -> Vec<Element> {
        screen(json!([
            {"role": "AXStaticText", "value": "Fixture", "x": 907, "y": 526, "w": 54, "h": 20},
            {"role": "AXTextField", "placeholder": "Search", "id": "search-field", "x": 907, "y": 558, "w": 259, "h": 20},
            {"role": "AXButton", "label": "Search", "id": "search-button", "x": 1172, "y": 558, "w": 57, "h": 20},
            {"role": "AXStaticText", "id": "result-label", "value": "Results for Jev", "x": 907, "y": 590, "w": 120, "h": 15},
            {"role": "AXButton", "title": "Jev result 1", "id": "result-1", "x": 907, "y": 612, "w": 90, "h": 16},
            {"role": "AXButton", "title": "Jev result 3", "id": "result-3", "x": 907, "y": 652, "w": 90, "h": 16},
            {"role": "AXButton", "title": "Jev result 2", "id": "result-2", "x": 907, "y": 632, "w": 90, "h": 16},
        ]))
    }

    fn found<'a>(target: &str, elements: &'a [Element]) -> Option<&'a str> {
        best(target, elements).map(|(element, _)| element.id.as_str())
    }

    #[test]
    fn finds_an_element_by_its_words_and_its_kind() {
        let screen = results();
        for (target, id) in [
            ("search field", Some("search-field")),
            ("the Search button", Some("search-button")),
            ("Jev result 2", Some("result-2")),
            ("send button", None),
            ("", None),
        ] {
            assert_eq!(found(target, &screen), id, "{target}");
        }
    }

    #[test]
    fn a_pc_has_other_names_for_the_kinds() {
        let screen = screen(json!([
            {"role": "field", "placeholder": "Search", "id": "w1", "x": 9, "y": 8, "w": 259, "h": 20},
            {"role": "button", "label": "Search", "id": "w2", "x": 300, "y": 8, "w": 57, "h": 20},
        ]));
        for (target, id) in [("search field", "w1"), ("the Search button", "w2")] {
            assert_eq!(found(target, &screen), Some(id), "{target}");
        }
    }

    #[test]
    fn counts_the_rows_of_a_list_in_reading_order() {
        let screen = results();
        for (target, id) in [
            ("first result", Some("result-1")),
            ("second result", Some("result-2")),
            ("the second result in the list", Some("result-2")),
            ("last result", Some("result-3")),
            ("fifth result", None),
        ] {
            assert_eq!(found(target, &screen), id, "{target}");
        }
    }

    /// The third row is not the second one because that was there before.
    #[test]
    fn one_that_may_not_be_it_keeps_its_place_in_the_list() {
        let screen = results();
        let of = |target, new: &[&str]| {
            let found = best_of(target, &screen, |element, _| new.contains(&element.id.as_str()));
            found.map(|(element, _)| element.id.clone())
        };
        assert_eq!(of("second result", &["result-1", "result-3"]), None);
        assert_eq!(of("second result", &["result-2"]).as_deref(), Some("result-2"));
        assert_eq!(of("result", &["result-3"]).as_deref(), Some("result-3"));
        assert_eq!(of("result", &[]), None);
    }

    #[test]
    fn reads_spanish_and_does_not_mind_accents() {
        let screen = screen(json!([
            {"role": "AXButton", "title": "Guardar", "id": "save", "x": 10, "y": 10, "w": 80, "h": 20},
            {"role": "AXTextField", "placeholder": "Buscar", "id": "search", "x": 10, "y": 40, "w": 80, "h": 20},
            {"role": "AXButton", "title": "Página siguiente", "id": "next", "x": 10, "y": 70, "w": 80, "h": 20},
            {"role": "AXRadioButton", "title": "Diseño", "id": "design", "x": 10, "y": 99, "w": 80, "h": 20},
            {"role": "AXLink", "title": "Pedido", "id": "order-1", "x": 10, "y": 130, "w": 80, "h": 20},
            {"role": "AXLink", "title": "Pedido", "id": "order-2", "x": 10, "y": 160, "w": 80, "h": 20},
        ]));
        for (target, id) in [
            ("el botón Guardar", "save"),
            ("campo de buscar", "search"),
            ("pagina siguiente", "next"),
            ("la pestaña de diseño", "design"),
            ("el segundo pedido", "order-2"),
            ("el último pedido", "order-2"),
        ] {
            assert_eq!(found(target, &screen), Some(id), "{target}");
        }
    }

    #[test]
    fn takes_the_name_in_the_language_of_the_screen() {
        let screen = screen(json!([
            {"role": "AXRow", "title": "Appearance", "id": "look", "x": 0, "y": 0, "w": 10, "h": 10},
            {"role": "AXRow", "title": "Accessibility", "id": "access", "x": 0, "y": 20, "w": 10, "h": 10},
        ]));
        for target in ["Appearance|Apariencia", "Apariencia|Appearance", "Aspecto | Appearance"] {
            assert_eq!(found(target, &screen), Some("look"), "{target}");
        }
        assert_eq!(found("Apariencia|Aspecto", &screen), None);
        // The better fit wins, whichever comes first.
        assert_eq!(found("Accessibility settings|Appearance", &screen), Some("look"));
    }

    #[test]
    fn an_icon_in_the_menu_bar_is_meant_when_nothing_else_is_called_so() {
        let mut screen = screen(json!([
            {"role": "AXMenuBarItem", "title": "Wi\u{2011}Fi, connected, 3 bars", "id": "wifi", "x": 900, "y": 0, "w": 20, "h": 12},
            {"role": "AXMenuBarItem", "title": "Control Center", "id": "controlcenter", "x": 930, "y": 0, "w": 20, "h": 12},
            {"role": "AXStaticText", "value": "Wi-Fi", "id": "row", "x": 0, "y": 90, "w": 40, "h": 20},
        ]));
        for (target, id) in [
            ("Wi-Fi", Some("row")),
            ("the Wi-Fi icon", Some("wifi")),
            ("Control Center", Some("controlcenter")),
            ("el icono de Control Center", Some("controlcenter")),
            ("the menu", None),
            ("the first icon", None),
        ] {
            assert_eq!(found(target, &screen), id, "{target}");
        }
        screen[0].layer = "menu".into();
        assert_eq!(found("Wi-Fi", &screen), Some("wifi"), "it is in an open menu");
        screen.truncate(2);
        screen[0].layer.clear();
        assert_eq!(found("Wi-Fi", &screen), Some("wifi"));
    }

    /// One below the other, each with its title as its id.
    fn list(role: &str, titles: &[&str]) -> Vec<Element> {
        let row = |(i, title): (usize, &&str)| json!({"role": role, "title": title, "id": title, "x": 10, "y": 30 + 22 * i, "w": 200, "h": 20});
        screen(titles.iter().enumerate().map(row).collect())
    }

    #[test]
    fn the_name_as_it_is_written_wins() {
        for (target, titles, id) in [
            (
                "New Window",
                &["New Tab", "New Window", "New Incognito Window"][..],
                "New Window",
            ),
            ("New Tab", &["New Window", "New Private Window", "New Tab"], "New Tab"),
            (
                "Close Tab",
                &["Reopen Closed Tab", "Close Window", "Close Tab"],
                "Close Tab",
            ),
            ("Search|Buscar", &["Search Tabs", "Buscar"], "Buscar"),
            ("Play", &["Playlists", "Play"], "Play"),
            ("Reply", &["Reply All", "Reply"], "Reply"),
            ("Ana", &["Anabel", "Ana López"], "Ana López"),
            // The one with the fewest other words.
            ("Save", &["Save Page As…", "Save As…"], "Save As…"),
            ("Search", &["Search Tabs", "Search or jump to…"], "Search or jump to…"),
        ] {
            assert_eq!(found(target, &list("AXMenuItem", titles)), Some(id), "{target}");
        }
        let form = list("AXTextField", &["First name", "Last name", "Company name", "To:"]);
        for (target, id) in [
            ("Last name", "Last name"),
            ("the last name field", "Last name"),
            ("the last field", "To:"),
            ("To field", "To:"),
        ] {
            assert_eq!(found(target, &form), Some(id), "{target}");
        }
    }

    #[test]
    fn a_name_in_one_word_has_the_words_it_is_made_of() {
        let screen = screen(json!([
            {"role": "AXStaticText", "value": "Messages", "id": "title", "x": 90, "y": 20, "w": 60, "h": 16},
            {"role": "AXTextArea", "placeholder": "iMessage", "id": "field", "x": 270, "y": 588, "w": 650, "h": 28},
            {"role": "AXLink", "title": "GitHub", "id": "hub", "x": 270, "y": 700, "w": 60, "h": 20},
        ]));
        for (target, id) in [
            ("Message", "field"),
            ("the message field", "field"),
            ("iMessage", "field"),
            ("GitHub", "hub"),
        ] {
            assert_eq!(found(target, &screen), Some(id), "{target}");
        }
    }

    #[test]
    fn a_name_with_another_word_in_its_place_is_something_else() {
        for (target, title) in [
            ("New Window", "New Tab"),
            ("New issue", "New Tab"),
            ("Turn on", "Turn off"),
            ("Start recording", "Stop recording"),
            ("Iniciar sesión", "Cerrar sesión"),
            ("the window", "Close Window"),
            ("To", "Add to cart"),
        ] {
            assert_eq!(found(target, &list("AXButton", &[title])), None, "{target}");
        }
    }

    #[test]
    fn small_words_count_when_there_are_no_others() {
        let screen = list("AXButton", &["Cancel", "Press", "On", "Open File…", "EN"]);
        for (target, id) in [
            ("Press", Some("Press")),
            ("the On button", Some("On")),
            ("Open", Some("Open File…")),
            ("en", Some("EN")),
            ("In", None),
            ("the second button on the page", Some("Press")),
        ] {
            assert_eq!(found(target, &screen), id, "{target}");
        }
    }

    #[test]
    fn says_how_much_of_the_description_a_name_has() {
        for (target, title, fit) in [
            ("the Displays page", "Displays", Fit::Exact),
            ("Inbox", "Inbox, 12 unread", Fit::More),
            ("Compose email", "Compose", Fit::Part),
            ("Play", "Playlists", Fit::Part),
            ("the Email field", "Email", Fit::Part),
            ("Search", "Search Tabs", Fit::Part),
        ] {
            let screen = list("AXButton", &[title]);
            assert_eq!(best(target, &screen).map(|(_, fit)| fit), Some(fit), "{target}");
        }
    }

    #[test]
    fn a_word_that_it_has_by_chance_is_not_its_name() {
        for (role, name, target, is_it) in [
            ("AXButton", "Send (⌘Enter)", "Send|Enviar", true),
            ("AXButton", "Inbox, 12 unread", "Inbox", true),
            ("AXMenuBarItem", "Wi-Fi, connected, 3 bars", "the Wi-Fi icon", true),
            ("AXRow", "Ana, yesterday: see you at the station", "Ana", true),
            ("AXTextField", "Search or start a new chat", "Buscar|Search", true),
            ("AXTextArea", "Type a message to Ana", "Type a message", true),
            ("AXStaticText", "Edit", "Edit|Editar", true),
            (
                "AXStaticText",
                "Can you edit the video by Friday?",
                "Edit|Editar",
                false,
            ),
            ("AXStaticText", "Edit: then send it", "Edit|Editar", false),
            ("AXRow", "Bob, yesterday: I will edit it", "Edit|Editar", false),
            ("AXButton", "Edit profile", "Edit|Editar", false),
            ("AXButton", "New Message", "Message", false),
            ("AXButton", "Send", "Send later", false),
        ] {
            let screen = screen(json!([
                {"role": role, "title": name, "x": 0, "y": 0, "w": 9, "h": 9},
            ]));
            let (element, fit) = best(target, &screen).unwrap();
            assert_eq!(is_called(target, element, fit), is_it, "{target}: {role} {name}");
        }
    }

    #[test]
    fn whoever_says_one_of_its_words_names_it() {
        for (said, name, names) in [
            ("dile a Ana que llego tarde", "Ana López", true),
            ("write to ana", "ANA", true),
            ("escríbele a Dani", "Daniel Ruiz", true),
            ("mándalo al grupo de la casa", "La casa", true),
            ("mándalo a la de siempre", "Grupo de la casa", false),
            ("change my last message", "Ana López", false),
            ("change it", "❤️", false),
        ] {
            assert_eq!(names_it(said, name), names, "{said}: {name}");
        }
    }

    #[test]
    fn the_same_can_be_said_with_more_words() {
        for (one, other, are) in [
            ("Pay it", "Pay it with the blue card", true),
            ("Escribir el total a Ana", "escribir a ana", true),
            ("Pay Ana", "Pay Ben", false),
            ("Copy it", "Ask for it", false),
            ("❤️", "Pay it", false),
        ] {
            assert_eq!(are_alike(one, other), are, "{one}: {other}");
            assert_eq!(are_alike(other, one), are, "{other}: {one}");
        }
    }

    #[test]
    fn a_name_is_of_one_person_and_no_group() {
        for (name, chat, is_theirs) in [
            ("Nora", "Nora Blum", true),
            ("Nora", "nora ❤️", true),
            ("Nora", "Nora de la Cruz Gil", true),
            ("nora", "nora blum", true),
            ("Inés", "ines gil (trabajo)", true),
            ("@nora_blum", "Nora Blum", true),
            ("Sean", "Sean O'Shea", true),
            ("Nora y Theo", "nora y theo", true),
            ("小明", "小明 (学校)", true),
            ("❤️", "❤️", true),
            ("Ana", "Cumple Ana", false),
            ("Ana", "Cumple de Ana", false),
            ("Carlo", "Carlos", false),
            ("Theo Lind", "Theo Park", false),
            ("Nora", "Nora and Bob", false),
            ("Nora", "nora y bob", false),
            ("Nora", "Nora och Bob", false),
            ("Nora", "Nora i Bob", false),
            ("Nora", "Nora, Bob", false),
            ("Nora", "Nora & Bob", false),
            ("Nora", "Nora’s birthday", false),
            ("Nora", "Nora Birthday", false),
            ("Nora", "Nora cumple 30", false),
            ("Nora", "Nora family", false),
            ("Nora", "Nora - parents of class 3", false),
            ("Nora", "Nora 2", false),
            ("Nora", "Nora gimnasio", false),
            ("Nora", "Nora ❤️", true),
            ("Nora", "Nora Ann-Marie O’Neil 🌊", true),
            ("Nora", "\u{200e}Nora\u{200e} Blum", true),
            ("Nora", "Nora ❤️ Bob", false),
            ("Nora", "Nora | Bob", false),
            ("Nora", "Nora · Bob", false),
            ("Nora", "Nora — Bob", false),
            ("Nora", "Nora (work) + Bob", false),
            ("نورا", "نورا وليلى", false),
            ("Nora", "Nora Bob Zoe Gil Ana Lind", false),
            ("小明", "小明 和 小红", false),
            ("❤️", "Ana", false),
            ("", "Ana", false),
        ] {
            for (one, other) in [(name, chat), (chat, name)] {
                assert_eq!(who_is(other, &[one, "Ada"]), is_theirs.then_some(one), "{one}: {other}");
            }
        }
        assert_eq!(who_is("Nora Theo Ada", &["Nora"]), Some("Nora"), "nobody knows better");
        for all in [&["Nora", "Theo", "Ada"][..], &["Nora", "Ada Gil"]] {
            assert_eq!(who_is("Nora Theo Ada", all), None, "{all:?}");
        }
    }

    #[test]
    fn of_two_who_share_a_name_it_is_whoever_is_called_just_so() {
        let all = ["Nora", "Nora Blum", "Theo Lind", "Theo Park"];
        for (chat, who) in [
            ("nora", Some("Nora")),
            ("Nora Blum", Some("Nora Blum")),
            ("Theo Park", Some("Theo Park")),
            ("Theo Park (work)", Some("Theo Park")),
            ("Theo", None),
        ] {
            assert_eq!(who_is(chat, &all), who, "{chat}");
        }
        for (said, of) in [
            ("not to Nora", &["Nora"][..]),
            ("not to Nora Blum", &["Nora Blum"]),
            ("a Theo Lind no", &["Theo Lind"]),
            ("a Theo no", &["Theo Lind", "Theo Park"]),
            ("ni a Theo Lind ni a Theo Park", &["Theo Lind", "Theo Park"]),
            ("menos a Park", &["Theo Park"]),
            ("go on", &[]),
        ] {
            let who = all.iter().filter(|who| speaks_of(said, who, &all));
            assert_eq!(who.copied().collect::<Vec<_>>(), of, "{said}");
        }
    }

    #[test]
    fn what_is_on_top_wins_over_what_it_covers() {
        let mut screen = screen(json!([
            {"role": "AXButton", "title": "Delete", "id": "lower", "x": 0, "y": 90, "w": 40, "h": 20},
            {"role": "AXButton", "title": "Delete", "id": "higher", "x": 0, "y": 10, "w": 40, "h": 20},
            {"role": "AXButton", "title": "Delete", "id": "dialog", "layer": "dialog", "x": 0, "y": 50, "w": 40, "h": 20},
            {"role": "AXButton", "title": "Delete", "id": "gone", "x": 0, "y": 0, "w": 0, "h": 0},
        ]));
        assert_eq!(found("delete button", &screen), Some("dialog"));
        screen.remove(2);
        assert_eq!(found("delete button", &screen), Some("higher"));
    }
}

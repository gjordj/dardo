//! The tab, the window or the app that somebody wants to go to.

use dardo_lines::apps::{is_browser, is_terminal_by_name};
use dardo_lines::called::{Fit, fit};
use dardo_lines::itself::{NAME, part_of};
use dardo_lines::{Nth, Tab};
use dardo_text::Language;
use dardo_text::text::{len, lower, split};
use dardo_text::unicode::{is_letter, lower_without_marks};

use crate::Intent;
use crate::name::JOINING;
use crate::pattern::{fits, fits_any};
use crate::phrase::Situation;
use crate::words::{is_task, quoted, without_first};

/// Longer names are for the model.
const MAX_NAME: usize = 60;
const MAX_WORDS: usize = 5;
/// Without a verb. "La pestaña de Ana ya está abierta" only talks of one.
const MAX_WORDS_ALONE: usize = 3;

/// A speech model writes "tap" for the Spanish "tab".
const KINDS: [&str; 5] = ["pestana", "tab", "tap", "ventana", "window"];

/// What people say before a place, in Spanish and in English.
const TO_IN_SPANISH: [&str; 2] = [
    "ve|cambia|cambiame|pasa|pasame|vuelve|salta|llevame [de nuevo] [otra vez] a|al",
    "quiero ir|volver a|al",
];
const TO: [&str; 2] = ["go|switch|jump|change|move|get [back] to", "take|bring me [back] to"];
/// Before "la pestaña de Ana", they can also say one of these. Whoever closes or
/// drags one needs the model.
const SHOW_IN_SPANISH: [&str; 4] = [
    "abre|ensena|ensename|muestra|muestrame|trae|traeme|dame|busca|selecciona",
    "pon [en]",
    "me ensenas|muestras|traes",
    "quiero [ver]",
];
/// And before "the Ana tab" or "the tab called Ana".
const SHOW: [&str; 2] = ["open|show|find|select [me]", "bring|pull up"];

const ARTICLES: [&str; 8] = ["the", "my", "la", "el", "los", "las", "mi", "mis"];

/// They say which one by where it is or what it is like, or say something of it.
const NO_NAME: [&str; 9] = [
    "nueva|nuevo|otra|otro|misma|mismo|new|other|another|same",
    "siguiente|proxima|proximo|anterior|primera|primer|primero|segunda|segundo|tercera|tercer|tercero|ultima|ultimo",
    "next|previous|prev|last|first|second|third",
    "un|una|uno|dos|tres|cuatro|cinco|seis|siete|ocho|nueve|diez",
    "one|two|three|four|five|six|seven|eight|nine|ten",
    "izquierda|derecha|arriba|abajo|lado|atras|delante|fondo|casa|left|right",
    "esta|este|esa|ese|aquella|actual|antes|current",
    "abierta|cerrada|incognito|privada|emergente|dialogo|open|closed|private",
    "no|ya|es|se|me|ha|hay|tiene|donde|it|i|you|we|is|not|then|which",
];

/// Not "una": that is also what the clock says.
const NUMBERS: [&str; 12] = [
    "uno|one",
    "dos|two",
    "tres|three",
    "cuatro|four",
    "cinco|five",
    "seis|six",
    "siete|seven",
    "ocho|eight",
    "nueve|nine",
    "diez|ten",
    "once|eleven",
    "doce|twelve",
];
const PLACES: [&str; 9] = [
    "primer|primera|primero|first",
    "segundo|segunda|second",
    "tercer|tercera|tercero|third",
    "cuarto|cuarta|fourth",
    "quinto|quinta|fifth",
    "sexto|sexta|sixth",
    "septimo|septima|seventh",
    "octavo|octava|eighth",
    "noveno|novena|ninth",
];
/// One to nine, as those who speak the others that Dardo hears say them. Only for them: "um" is one in Portuguese, and in
/// English a pause. What is a number to everybody, "drei" or "numero tre", is read by `in_english`. Left out is what is
/// also a sigh or a small word, such as the Korean "이" and the Japanese "に".
#[rustfmt::skip]
const NUMBERS_OF: [(Language, [&str; 9]); 12] = [
    (Language::French, ["un|une", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf"]),
    (Language::German, ["eins", "zwei|zwo", "drei", "vier", "fünf", "sechs", "sieben", "acht", "neun"]),
    (Language::Italian, ["uno|una", "due", "tre", "quattro", "cinque", "sei", "sette", "otto", "nove"]),
    (Language::Portuguese, ["um|uma", "dois|duas", "três", "quatro", "cinco", "seis", "sete", "oito", "nove"]),
    (Language::Dutch, ["een|één|eén", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen"]),
    (Language::Polish, ["jeden|jedna|jedno", "dwa|dwie", "trzy", "cztery", "pięć", "sześć", "siedem", "osiem",
        "dziewięć"]),
    (Language::Greek, ["ένα|μία|μια", "δύο|δυο", "τρία|τρεις", "τέσσερα|τέσσερις", "πέντε", "έξι", "επτά|εφτά",
        "οκτώ|οχτώ", "εννέα|εννιά"]),
    (Language::Arabic, ["واحد|واحدة|١", "اثنان|اثنين|إثنان|إثنين|٢", "ثلاثة|ثلاث|٣", "أربعة|أربع|اربعة|٤", "خمسة|خمس|٥",
        "ستة|ست|٦", "سبعة|سبع|٧", "ثمانية|ثماني|ثمان|٨", "تسعة|تسع|٩"]),
    (Language::Japanese, ["一|いち", "二", "三|さん", "四|よん", "五", "六|ろく", "七|なな", "八|はち", "九|きゅう"]),
    (Language::Korean, ["하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉"]),
    (Language::Chinese, ["一", "二|两|兩", "三", "四", "五", "六", "七", "八", "九"]),
    (Language::Vietnamese, ["một", "hai", "ba", "bốn", "năm", "sáu", "bảy|bẩy", "tám", "chín"]),
];
/// More tabs than that nobody counts.
const MOST: u8 = 40;
/// In a browser the key for the ninth goes to the last one.
const WITH_A_KEY: u8 = 8;
const LAST: &str = "ultimo|ultima|last";

/// Of a sentence, in all the languages that Dardo hears.
const ENDS: [char; 8] = ['.', '!', '?', ';', '؟', '。', '！', '？'];

/// Most often a part of the page or of the app in front.
const SELDOM_MEANT: [&str; 8] = [
    "home",
    "inicio",
    "settings",
    "preferences",
    "ajustes",
    "configuracion",
    "preferencias",
    "general",
];

/// `words`: as an order says them, in small letters and without accents.
/// `said`: as the user said them, where a verb can be two. `overheard`: it may
/// be for somebody else.
pub fn tab_to_go_to(words: &[&str], said: &[&str], overheard: bool) -> Option<String> {
    let place = find(words)?;
    let more = said.len().checked_sub(words.len())?;
    let name = said.get(more + place.from..more + place.to)?.join(" ");
    let name = name.strip_suffix("'s").unwrap_or(&name);
    let name = quoted(name).unwrap_or(name);
    let bare = without_first(name, &ARTICLES);
    let low = match words.get(place.from..place.to)? {
        [first, rest @ ..] if ARTICLES.contains(first) => rest,
        all => all,
    };

    let is_short = low.len() <= MAX_WORDS && len(bare) <= MAX_NAME;
    let is_no_name = |word: &str| JOINING.contains(&word) || fits_any(&NO_NAME, &[word]);
    let is_task = is_task(bare)
        || low.iter().any(|word| is_no_name(word))
        // Another sentence begins.
        || low.iter().rev().skip(1).any(|word| word.ends_with('.'));
    let says_which = !low.is_empty() && bare.contains(is_letter) && !SELDOM_MEANT.contains(&&*low.join(" "));
    let is_unclear = place.is_described || overheard && (place.is_in_a_room || bare != name);
    let is_proper = bare.contains(char::is_uppercase);
    (is_short && !is_task && says_which && (is_proper || !is_unclear)).then(|| bare.to_owned())
}

/// "Vete a Dardo": what is there of that name, and nothing else is needed to
/// know that it is an order. An app opens by its name, whether it runs or not,
/// unless that is all of the name of a tab: they may have been there last. Dardo
/// alone has nothing to go to but its settings, so any tab about it comes first.
pub fn place_to_go_to(words: &[&str], said: &[&str], situation: &Situation) -> Option<Intent> {
    let is_to = |from: &usize| fits_any(&[TO_IN_SPANISH, TO].concat(), &words[..*from]);
    let from = (1..words.len()).find(is_to)?;
    // "A la terminal", and "a la de Ana".
    let is_article = |word: &&&str| ARTICLES.contains(*word);
    let articles = words[from..].iter().take(1).filter(is_article).count();
    let of = usize::from(articles > 0 && matches!(words[from + articles..], ["de" | "del", ..]));
    let from = from + articles + of;

    let low = &words[from..];
    let name = said.get(said.len().checked_sub(low.len())?..)?.join(" ");
    let is_no_name = |word: &&str| fits_any(&NO_NAME, &[word]);
    let says_which =
        name.contains(is_letter) && !low.iter().all(is_no_name) && !SELDOM_MEANT.contains(&&*low.join(" "));
    let best = |names: &[String]| names.iter().filter_map(|there| fit(&name, there)).min();
    let (open, app) = (best(situation.open), best(situation.apps));
    let is_dardo = low == [NAME];
    let goes_to_a_tab = open == Some(Fit::BEST) || open.is_some() && (app.is_none() || is_dardo);
    match says_which {
        true if goes_to_a_tab => Some(Intent::Tab(Tab::Named(name))),
        true if app.is_some() || part_of(&name).is_some() => Some(Intent::Open(name)),
        _ => None,
    }
}

/// "Dos", "la tres", "number four": each tab of the terminal has its number,
/// whatever is in front. Said in passing it is heard as a question: "¿Tres?".
/// `speaks`: what they speak beside English and Spanish.
pub fn number_alone(said: &str, speaks: Option<Language>) -> Option<u8> {
    let said = said.trim_start_matches('¿').trim_end_matches(ENDS);
    let low = lower_without_marks(said);
    let words = split(&low);
    let (number, before) = words.split_last()?;
    let ways = ["[el|la|al] [numero]", "a la [numero]", "[the] [number]"];
    let in_theirs = || {
        let (_, numbers) = NUMBERS_OF.iter().find(|(language, _)| Some(*language) == speaks)?;
        which(numbers, &lower(said))
    };
    counted(number).filter(|_| fits_any(&ways, before)).or_else(in_theirs)
}

/// "Vete al tap dos", "go to the second tab", "the last tab": of the window in
/// front. "Terminal dos" is one of the terminal, whatever is in front.
pub fn numbered(words: &[&str], app: Option<&str>) -> Option<Intent> {
    let (number, before) = words.split_last()?;
    let of_the_terminal = [
        "terminal [numero|number]",
        "ve|cambia|pasa|salta|vuelve a [la] terminal [numero]",
        "go|switch|jump|change [back] to [the] terminal [number]",
    ];
    if fits_any(&of_the_terminal, before) {
        return counted(number).map(Nth::At).map(in_the_terminal);
    }
    let by_number = [
        "tab|tap|pestana [numero|number]",
        "ve|cambia|pasa|salta|vuelve a|al [la|el] tab|tap|tapo|pestana [numero]",
        "go|switch|jump|change [back] to [the] tab [number]",
    ];
    // Not without a verb: "la segunda pestaña" can be the end of more.
    let by_place = [
        "ve|cambia|pasa|salta|vuelve [alla|ahi] a|al [la|el]",
        "go|switch|jump|change [back] to [the]",
    ];
    let nth = match words {
        _ if fits_any(&by_number, before) => counted(number).map(Nth::At),
        [before @ .., place, "tab" | "tap" | "pestana"] if fits_any(&by_place, before) => placed(place),
        _ if fits_any(&["[the] last tab", "[la|el] ultima|ultimo tab|tap|pestana"], words) => Some(Nth::Last),
        _ => None,
    }?;
    match app? {
        app if is_terminal_by_name(app) => Some(in_the_terminal(nth)),
        app => in_a_browser(nth).filter(|_| is_browser(app)),
    }
}

/// "Go to top two", "switch to the second top": a speech model also writes "top" or
/// "tap" for the English "tab". Only with a verb, and with which one it is: "go to the
/// top" is a place of the page, "go to the top two" are the best ones, and "top five" is
/// a list. What is open by that name comes before this.
pub fn numbered_as_heard(words: &[&str], app: Option<&str>) -> Option<Intent> {
    let (at, is_meant) = match words {
        [before @ .., "top" | "tap", _] | [before @ .., "top" | "tap", "number", _] => {
            (before.len(), fits("go|switch|jump|change [back] to", before))
        }
        [before @ .., _, "top" | "tap"] => (words.len() - 1, fits("go|switch|jump|change [back] to [the]", before)),
        _ => return None,
    };
    let mut meant = words.to_vec();
    meant[at] = "tab";
    numbered(&meant, app).filter(|_| is_meant)
}

/// "Vete a la tres", "go to the fourth": enough where the terminal is in front,
/// whose tabs are called by their number. The ear also writes "vete la tres".
pub fn numbered_there(words: &[&str], app: Option<&str>) -> Option<Intent> {
    let by_number = [
        "ve a|al|la|el [la|el] [numero]",
        "cambia|pasa|salta|vuelve a|al [la|el] [numero]",
        "go|switch|jump|change [back] to [number]",
    ];
    // Not "vuelve a la última": that may be the one where they were last.
    let by_place = [
        "ve a|al|la|el [la|el]",
        "cambia|pasa|salta a|al [la|el]",
        "go|switch|jump|change to the",
    ];
    let words = match words {
        [bare @ .., "one"] if bare.last().is_some_and(|place| placed(place).is_some()) => bare,
        _ => words,
    };
    let (nth, before) = words.split_last()?;
    // "Go to seis" was said in another language, where it can be the time.
    let is_spanish = NUMBERS.iter().any(|way| way.split('|').next() == Some(*nth));
    let is_meant = !(is_spanish && matches!(before, ["go" | "switch" | "jump" | "change", ..]));
    let number = counted(nth)
        .map(Nth::At)
        .filter(|_| is_meant && fits_any(&by_number, before));
    let nth = number.or_else(|| placed(nth).filter(|_| fits_any(&by_place, before)))?;
    app.is_some_and(is_terminal_by_name).then(|| in_the_terminal(nth))
}

/// "A la segunda", right after they went to another one, which was one of the
/// terminal or of a browser.
pub fn numbered_again(words: &[&str], of_the_terminal: bool) -> Option<Intent> {
    let place = match words {
        [before @ .., place, "one"] if fits("[go to] the", before) => place,
        [before @ .., place] if fits("[ve] a|al [la|el]", before) || fits("[go to] the", before) => place,
        // All others by their place may be of something else.
        [.., last] if fits("[la|el] ultima|ultimo", words) => last,
        _ => return None,
    };
    let nth = placed(place)?;
    match of_the_terminal {
        true => Some(in_the_terminal(nth)),
        false => in_a_browser(nth),
    }
}

fn counted(word: &str) -> Option<u8> {
    let nth = word.parse().ok().or_else(|| which(&NUMBERS, word));
    nth.filter(|nth| (1..=MOST).contains(nth))
}

fn placed(word: &str) -> Option<Nth> {
    let last = fits(LAST, &[word]).then_some(Nth::Last);
    which(&PLACES, word).map(Nth::At).or(last)
}

fn which(ways: &[&str], word: &str) -> Option<u8> {
    let at = ways.iter().position(|way| fits(way, &[word]))?;
    u8::try_from(at + 1).ok()
}

fn in_the_terminal(nth: Nth) -> Intent {
    Intent::Tab(Tab::OfTheTerminal(nth))
}

fn in_a_browser(nth: Nth) -> Option<Intent> {
    let key = match nth {
        Nth::At(nth) => Some(nth).filter(|nth| *nth <= WITH_A_KEY)?,
        Nth::Last => WITH_A_KEY + 1,
    };
    Some(Intent::Press(format!("cmd+{key}")))
}

/// Where the name stands in the words. A name has a capital letter where these
/// words can mean something else.
#[derive(Default)]
struct Place {
    from: usize,
    to: usize,
    /// "Pon la ventana grande".
    is_described: bool,
    /// "La ventana del salón".
    is_in_a_room: bool,
}

fn find(words: &[&str]) -> Option<Place> {
    let (in_spanish, in_english) = ([&TO_IN_SPANISH[..], &SHOW_IN_SPANISH].concat(), [TO, SHOW].concat());
    // "Go to the Ana tab", and "abre Ana tab".
    if let [before @ .., "tab" | "window"] = words {
        let goes = |from: &usize| {
            [&in_english, &in_spanish]
                .iter()
                .any(|ways| fits_any(ways, &before[..*from]))
        };
        if let Some(from) = (1..before.len()).rev().find(goes) {
            return Some(Place {
                from: from + usize::from(ARTICLES.contains(&before[from])),
                to: before.len(),
                ..Place::default()
            });
        }
    }
    // "Ve a la pestaña de Ana".
    let kind = words.iter().position(|word| KINDS.contains(word))?;
    let before = match &words[..kind] {
        [before @ .., last] if ARTICLES.contains(last) => before,
        before => before,
    };
    let after = &words[kind + 1..];
    let is_of = matches!(after, ["de" | "del", ..]);
    let is_called = matches!(after, ["llamada" | "llamado" | "called" | "named" | "of" | "for", ..]);
    let (is_alone, is_spanish) = (before.is_empty(), fits_any(&in_spanish, before));
    let is_one = match is_alone {
        true => is_of && after.len() <= 1 + MAX_WORDS_ALONE,
        // Not "show tab bar".
        false => is_spanish || is_called && fits_any(&in_english, before),
    };
    let is_window = words[kind] == "ventana";
    is_one.then_some(Place {
        from: kind + 1 + usize::from(is_of || is_called),
        to: words.len(),
        is_described: is_window && !is_of && !is_called,
        is_in_a_room: is_window && is_alone || after.first() == Some(&"del"),
    })
}

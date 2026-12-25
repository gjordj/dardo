//! What people say, as patterns: whole words, in small letters and without accents.

use std::sync::LazyLock;

use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use dardo_text::unicode::without_marks;
use regex::Regex;

use crate::linear::build;
use crate::reading::normalize;
use crate::word_tables as tables;

/// What stands for a name in braces.
const NAMES: [(&str, &str); 15] = [
    // "envíaselo", "bórralas"
    ("{it}", "(?:me|te|se|nos|os)?(?:l[aoe]s?)?"),
    // The same, but not for who talks: "respóndele", no "respóndeme".
    ("{them}", "(?:se|nos|os)?(?:l[aoe]s?)?"),
    ("{to_them}", "(?:les?|sel[oa]s?)"),
    ("{me}", "(?:me|te|se|nos|os)?"),
    ("{someone}", r"\w+"),
    (
        "{first}",
        "(?:^|(?:and|then|please|to|you|just|now|y|luego|entonces|favor|oye|dardo) )",
    ),
    (
        "{now}",
        r"(?:$| (?:nada|todavia|aun|de momento|por ahora|hoy|anything|yet|now|for now|today|back)\b)",
    ),
    (
        "{digas}",
        "(?:digas|escribas|respondas|contestes|avises|preguntes|pidas)",
    ),
    (
        "{envio}",
        "(?:envio|enviare|mando|mandare|doy|publico|paso|digo|contesto)",
    ),
    ("{them_or_me}", "(?:me|us|him|her|them)"),
    // Any but "and": more is asked for behind it.
    ("{word}", "(?:[^a ][^ ]*|a(?:[^n ][^ ]*)?|an(?:[^d ][^ ]*)?|and[^ ]+)"),
    ("{taxi}", "(?:taxi|cab|uber|cabify|lyft|ride)"),
    // Whoever books or gets one of these pays for it. A table, an appointment and a room to
    // meet in cost nothing.
    (
        "{trip}",
        "(?:taxis?|cabs?|ubers?|cabify|lyft|rides?|tickets?|flights?|trains?|hotels?|hostels?|rooms?|suites?|cars?|\
         billetes?|entradas?|vuelos?|tren|hoteles|hostal|habitacion(?:es)?|coches?|viajes?)",
    ),
    (
        "{meal}",
        "(?:food|breakfast|lunch|dinner|pizzas?|burgers?|sushi|tacos?|sandwich(?:es)?|coffees?|teas?|beers?|latte|\
         cappuccino|flat white|cookies?|comida|desayuno|almuerzo|cena|hamburguesas?|bocadillos?|kebabs?|cafes?|\
         cervezas?|galletas?)",
    ),
    // Not "a flight status" nor "a pizza recipe".
    (
        "{and_so}",
        "(?:$| (?:to|from|for|in|at|on|with|near|and|now|please|today|tonight|tomorrow|\
         al?|de|del|desde|hasta|para|en|con|por|y|ahora|hoy|manana))",
    ),
];

pub fn pattern(pattern: &str) -> Regex {
    let named = |text: String, (name, stands_for): &(&str, &str)| text.replace(name, stands_for);
    build(&NAMES.iter().fold(pattern.to_owned(), named))
}

/// Any of these, as words of their own.
pub fn word(words: &[&str]) -> Regex {
    pattern(&format!(r"\b(?:{})\b", words.join("|")))
}

/// A clause that begins with any of these: "please don't text her".
pub fn begins(words: &[&str]) -> Regex {
    let polite = [&COURTESIES[..], &MURMURS, &OPENINGS, &HESITATIONS].concat().join("|");
    let before = tables::BEFORE_A_NO;
    pattern(&format!("^(?:(?:{before}|{polite}) )*(?:{})", words.join("|")))
}

pub fn whole(text: &str) -> Regex {
    pattern(&format!("^{text}$"))
}

/// Small letters without accents.
pub fn plain(words: &str) -> String {
    without_marks(&normalize(words)).replace('’', "'")
}

/// The words of a line, with one space where there were signs.
pub fn without_signs(line: &str) -> String {
    static SIGNS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[^\w'-]+"));
    SIGNS.replace_all(line, " ").trim().to_owned()
}

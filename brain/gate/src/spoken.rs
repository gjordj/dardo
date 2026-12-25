//! What people say, as patterns: whole words, in small letters and without accents.

use std::sync::LazyLock;

use dardo_text::courtesies::{COURTESIES, HESITATIONS, MURMURS, OPENINGS};
use dardo_text::unicode::without_marks;
use regex::Regex;

use crate::dictated;
use crate::linear::build;
use crate::reading::normalize;
use crate::word_tables as tables;

/// What stands for a name in braces.
const NAMES: [(&str, &str); 20] = [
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
    // In English what follows is what they do not want. A "no" is not that: "there is no order".
    ("{dont}", "(?:don't|dont|do not|never|without)"),
    // What costs, and what somebody writes down to do later.
    (
        "{buy}",
        "(?:buy(?:ing)?|pay(?:ing)?|purchase|order(?:ing)?|book|reserve|rent|renew|transfer|withdraw)",
    ),
    (
        "{comprar}",
        "(?:comprar|pagar|pedir|reservar|alquilar|renovar|transferir|contratar|sacar|coger|\
         compre|pague|pida|reserve|alquile|renueve|transfiera)",
    ),
    // Before a noun: "all of my last 3".
    (
        "{which}",
        "(?:all|both|some|of|the|an?|my|his|her|our|their|your|this|that|these|those|last|latest|first|new|old|\\d+|\
         el|la|los|las|un|una|mis?|sus?|este|esta|estos|estas|ese|esa|esos|esas|tod[ao]s?|ultim[ao]s?|dos|tres)",
    ),
    // What is moved from one place to another, and is no money.
    (
        "{file}",
        "(?:files?|folders?|documents?|docs?|pdfs?|photos?|pictures?|images?|screenshots?|videos?|recordings?|movies?|\
         songs?|music|albums?|playlists?|notes?|e-?mails?|messages?|contacts?|calendars?|bookmarks?|tabs?|apps?|\
         settings|data|calls?|chats?|domains?|repos?|repository|projects?|code|versions?|slides?|\
         presentations?|spreadsheets?|sheets?|reports?|tasks?|issues?|books?|ownership|\
         archivos?|ficheros?|carpetas?|documentos?|fotos?|imagen(?:es)?|capturas?|grabacion(?:es)?|peliculas?|\
         cancion(?:es)?|musica|notas?|correos?|mensajes?|contactos?|calendarios?|aplicacion(?:es)?|datos|copias?|\
         ajustes|llamadas?|dominios?|repositorios?|proyectos?|codigo|version(?:es)?|diapositivas?|\
         presentacion(?:es)?|hojas?|informes?|tareas?|libros?)",
    ),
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
    // Not "a flight status", "a pizza recipe" nor "the project budget".
    (
        "{and_so}",
        "(?:$| (?:to|from|for|in|into|of|at|on|onto|over|with|near|and|that|which|now|please|today|tonight|tomorrow|\
         \\d+|al?|de|del|desde|hasta|para|en|con|por|y|que|ahora|hoy|manana))",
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

/// Any of the words of a name that tell them from others: "Theo" or "Lind", and only "Cena" of
/// "Cena de viernes".
pub fn any_name_of(who: &str) -> Option<String> {
    let who = without_marks(who);
    let all: Vec<&str> = dictated::words(&who).collect();
    let is_long = |name: &&str| name.chars().count() > 2 && !tables::IN_ANY_NAME.contains(&plain(name).as_str());
    let long: Vec<&str> = all.iter().copied().filter(is_long).collect();
    let is_a_name = |name: &&str| !name.starts_with(char::is_lowercase);
    let names: Vec<&str> = long.iter().copied().filter(is_a_name).collect();
    let said = [names, long, all].into_iter().find(|names| !names.is_empty())?;
    let said: Vec<String> = said.into_iter().map(plain).collect();
    Some(format!("(?:{})", said.join("|")))
}

/// The words of a line, with one space where there were signs.
pub fn without_signs(line: &str) -> String {
    static SIGNS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[^\w'-]+"));
    SIGNS.replace_all(line, " ").trim().to_owned()
}

//! The name of an app, a folder, a page of the settings or a window of
//! Dardo itself, in what follows "open".

use dardo_lines::folders::folder_of;
use dardo_lines::itself::part_of;
use dardo_lines::settings::page_of;
use dardo_text::text::{len, lower, split};
use dardo_text::unicode::lower_without_marks;

use crate::first::is_an_order;
use crate::said;
use crate::words::{is_task, is_word, split_first, without_first, without_last};

/// Longer names are for the model.
const MAX_NAME: usize = 60;
const MAX_WORDS: usize = 4;
/// Of a page of the settings: "ajustes de ítems de inicio y extensiones".
const MAX_WORDS_OF_A_PAGE: usize = 7;

/// What makes a task of a name in Spanish: "Slack y dime…".
pub const JOINING: [&str; 15] = [
    "y", "e", "en", "con", "para", "por", "que", "a", "al", "desde", "hasta", "sobre", "luego", "si", "como",
];
/// Between the halves of what one page is about: "fecha y hora".
const AND: [&str; 4] = ["y", "e", "and", "&"];
/// No page is about a day: "los ajustes de la reunión de ayer".
const DAYS: [&str; 6] = ["ayer", "hoy", "manana", "yesterday", "today", "tomorrow"];
/// What people do with a setting, beside the verbs that `is_an_order` knows. They stand apart from those, by which
/// `first_step` opens an app before a model has read the rest.
const CHANGES_IT: &str = "allow|adjust|block|disable|enable|increase|reduce|remove|reset|test|try|update|actualiza|\
                          aumenta|bloquea|configura|deshabilita|elimina|habilita|permite|prueba|reinicia|restablece";
/// No name begins with one of these.
const NOT_A_NAME: [&str; 21] = [
    "it", "un", "una", "unos", "unas", "otro", "otra", "otros", "otras", "este", "esta", "ese", "esa", "esto", "eso",
    "mas", "nuevo", "nueva", "todo", "todos", "todas",
];
/// Most often not the app or the folder of that name: the settings or the
/// preview of what is in front.
const SELDOM_MEANT: [&str; 10] = [
    "home",
    "preview",
    "vista previa",
    "console",
    "consola",
    "settings",
    "ajustes",
    "configuracion",
    "buscar",
    "up",
];
/// "the Mail" is one that came.
const NOT_WITH_AN_ARTICLE: [&str; 2] = ["mail", "calendar"];

/// `overheard`: it may be for somebody else, or about something else. An app
/// that is called "the" something has a capital letter then: "el Spotify", and
/// not "la puerta".
pub fn name_to_open(said: &str, overheard: bool) -> Option<String> {
    let whole = without_first(said, &["the", "my", "el", "la", "los", "las", "mi", "mis"]);
    let has_article = whole != said;
    if part_of(whole).is_some() {
        return Some(whole.to_owned());
    }
    let name = without_kind(whole, has_article);
    let says_what = name != whole || page_of(name).is_some();
    let is_page = is_one_page(name);

    let is_name = name.chars().all(|c| is_word(c) || " .'&+~/-".contains(c));
    let most = if is_page { MAX_WORDS_OF_A_PAGE } else { MAX_WORDS };
    let fits = len(name) <= MAX_NAME && split(name).len() <= most;
    // What joins the halves of a page joins no two orders.
    let bare = if is_page { without_and(name) } else { name.to_owned() };
    let low = lower_without_marks(&bare);
    let words = split(&low);
    let is_unclear = !says_what && SELDOM_MEANT.contains(&low.as_str());
    let is_task = is_task(&bare)
        || words.first().is_none_or(|first| NOT_A_NAME.contains(first))
        || words.iter().any(|word| JOINING.contains(word))
        // "Private window", "pestaña de ajustes".
        || matches!(words[..], [.., "tab" | "window"] | ["pestana" | "ventana", ..])
        // "Monitor de Actividad" is an app, and "el correo de Ana" a mail.
        || has_article && !says_what && words.iter().any(|word| ["de", "del"].contains(word));
    if !is_name || !fits || is_unclear || is_task {
        return None;
    }
    let is_proper = name.chars().any(char::is_uppercase) && !NOT_WITH_AN_ARTICLE.contains(&low.as_str());
    // An app may have the name of a folder.
    let opened = || match folder_of(whole) {
        Some(_) => split(whole).join(" "),
        None => name.to_owned(),
    };
    (says_what || !has_article || is_proper || !overheard).then(opened)
}

/// Whether all of it is one page of the settings, which may be about two things: "fecha y hora". "Ajustes y Correo" are
/// two places, and in "Slack y busca a Ana" another order begins.
fn is_one_page(name: &str) -> bool {
    let low = lower_without_marks(name);
    let words = split(&low);
    let halves: Vec<String> = words
        .split(|word| AND.contains(word))
        .map(|half| half.join(" "))
        .collect();
    // Only one of them has the word for the settings beside it.
    let is_about_something = |half: &String| page_of(&format!("settings {half}")).is_some();
    let begins_an_order = |half: &String| {
        let words = said::words(half);
        is_an_order(&words) || words.first().is_some_and(|word| said::is(word, CHANGES_IT))
    };
    page_of(name).is_some()
        && halves.iter().all(is_about_something)
        && !halves[1..].iter().any(begins_an_order)
        && !words.iter().any(|word| DAYS.contains(word))
}

/// "Ajustes de fecha hora" of "ajustes de fecha y hora".
fn without_and(name: &str) -> String {
    let words = split(name).into_iter();
    let words = words.filter(|word| !AND.contains(&lower(word).as_str()));
    words.collect::<Vec<_>>().join(" ")
}

/// "Downloads" for "Downloads folder" and "carpeta de Downloads".
fn without_kind(name: &str, has_article: bool) -> &str {
    let (kind, rest) = split_first(name);
    let of_it = without_first(rest, &["de"]);
    match lower_without_marks(kind).as_str() {
        "aplicacion" | "carpeta" if !rest.is_empty() => of_it,
        // "La app Notas", and not "App Cleaner" or "the App Store".
        "app" if of_it != rest || has_article && !rest.is_empty() && lower(rest) != "store" => of_it,
        _ => without_last(without_last(name, &["app", "application"]), &["folder"]),
    }
}

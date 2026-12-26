//! What people say to the agent alone, in a word or two.
//!
//! A model learned from whole sentences. A word alone it takes for one that
//! begins many of them, or for letters: "envíalo" comes out as "MBL" or
//! "Yeah". And the name of an app sounds English, so that the rest becomes
//! English, too: "every website" for "abre WhatsApp". So these are expected.
//!
//! Only those that it hears badly are here: "no" and "stop" it knows, and one that
//! is expected is also heard where nobody said it. "Sí" it hears badly of some
//! voices, and that only counts while a line waits for it.

use std::collections::BTreeMap;

use super::Hints;
use crate::on_device::spelling::letters;

pub(super) struct Order {
    pub words: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Kind {
    /// People say it alone, and much else is like it: "espero" is not "espera".
    Alone,
    /// Nothing else that people say is like it: nobody says "con música" alone.
    Unique,
    /// Nor "tierra WhatsApp", nor "Betal Top 5" for "vete al tab 5". But there are
    /// hundreds of apps, and some are called like something else that people open and
    /// close: "Notes".
    App,
    /// Much of what people say all day is near to it: "siento" to "siete", and "pasa un
    /// poquito" to "baja un poquito". So it takes the place only of what is hardly
    /// likelier, or of one of these, which nobody says and it is known to be taken for.
    /// A number is that tab of the terminal, when it is all they say.
    Near(&'static [&'static str]),
    /// They made it up, for something else that they want: "correo" for "abre Gmail".
    /// It can be anything, also what people say all day.
    Theirs,
    /// It begins one, and what follows can be anything: "cierra la ventana".
    Begins,
    /// So does this. But a model learned from what people tell each other, and that
    /// begins with what sounds like it: "con" for "pon", and "has" for "haz".
    Unexpected,
    /// It lets a line go that waits for them. So it only takes the place of one of these,
    /// which nobody would say to that.
    Yes(&'static [&'static str]),
}

impl Kind {
    /// What follows can be anything.
    pub fn only_begins(self) -> bool {
        matches!(self, Kind::Begins | Kind::Unexpected)
    }
}

impl Order {
    pub fn new(words: impl Into<String>, kind: Kind) -> Order {
        let words = words.into();
        Order { words, kind }
    }
}

/// Most people have some of these, and some are in a browser. Whoever opens or
/// closes one that is not here could be heard as if they had said one that is.
/// So those that it knows are here, too.
#[rustfmt::skip]
const APPS: [&str; 34] = [
    "Ajustes", "Calendario", "ChatGPT", "Chrome", "Claude", "Claude Code", "Cursor", "Discord", "Drive", "Excel",
    "Figma", "Finder", "Fotos", "GitHub", "Gmail", "Google Chrome", "Instagram", "Linear", "Mail", "Mensajes", "Notas",
    "Notion", "Outlook", "Safari", "Slack", "Spotify", "Teams", "Telegram", "Terminal", "WhatsApp", "Word", "Xcode",
    "YouTube", "Zoom",
];

/// What people say in one language.
struct Said {
    alone: &'static [&'static str],
    unique: &'static [&'static str],
    near: &'static [&'static str],
    /// Each with what it is taken for when headphones begin too late and its first
    /// sound is missing. Some of that people do say, and it is not here: "ese", "vete".
    numbers: &'static [(&'static str, &'static [&'static str])],
    /// They say these of an app, and also of anything else.
    of_apps: &'static [&'static str],
    unexpected: &'static [&'static str],
    /// They go with this to an app, or to a tab or a window by its name.
    go_to: &'static [&'static str],
    /// And with this to a tab by its number.
    go_to_tab: &'static [&'static str],
    yes: &'static [&'static str],
}

#[rustfmt::skip]
const SPANISH: Said = Said {
    alone: &[
        "envíalo", "envía", "enviar", "mándalo", "dale a enviar", "pulsa enter", "pulsa intro", "intro", "borra eso",
        "cancela", "para", "espera",
    ],
    unique: &["pon música"],
    near: &["sube un poquito", "baja un poquito"],
    numbers: &[
        ("uno", &[]), ("dos", &[]), ("tres", &[]), ("cuatro", &[]),
        ("cinco", &["pinco", "enco", "inco", "menco", "minko"]), ("seis", &[]), ("siete", &["tete"]), ("ocho", &[]),
        ("nueve", &["dueve"]),
    ],
    of_apps: &["abre", "cierra"],
    unexpected: &["pon", "haz"],
    go_to: &["vete a"],
    go_to_tab: &["vete al tab"],
    yes: &["sí"],
};

const ENGLISH: Said = Said {
    alone: &["send it"],
    unique: &[],
    near: &[],
    numbers: &[],
    of_apps: &["open", "close"],
    unexpected: &[],
    go_to: &[],
    go_to_tab: &[],
    yes: &[],
};

/// Some voices stop hard after "sí", and that is English for a model. What they may say
/// to somebody else is not here, however near it is: "stop", "stay", "speak", "Steve".
/// Nor is what another English word or a noise is taken for (measured).
const TAKEN_FOR_YES: [&str; 2] = ["stick", "step"];

/// To a line that waits each of these is a yes. And a cough, a knock or half a word is one
/// of them for a model, though not one that it is sure of (measured in English and Spanish).
#[rustfmt::skip]
pub(super) const OFTEN_A_NOISE: [&str; 24] = [
    "si", "yeah", "okay", "claro", "yes", "sure", "right", "yep", "vale",
    // The shortest yes of the others, without its marks.
    "oui", "ja", "sim", "tak", "ναι", "نعم", "はい", "ええ", "네", "예", "是", "好", "对", "vang", "co",
];

/// What a model writes for a silence or a short sound besides those, without the space. It
/// answers nothing, so to a line that waits it stays what it was.
pub(super) const OFTEN_A_SILENCE: [&str; 3] = ["thankyou", "thanks", "thanksforwatching"];

/// They say one of these to nobody, and then what they want: "vale, abre WhatsApp".
pub(super) const SAID_FIRST: [&str; 5] = ["vale", "no", "sí", "oye", "bueno"];

/// In the language with this code.
pub(super) fn orders(language: &str, hints: &Hints) -> Vec<Order> {
    // They have those in their own words, whatever they speak.
    let theirs = hints.shortcuts.iter().map(|says| Order::new(says, Kind::Theirs));
    let said = match language {
        "es" => SPANISH,
        "en" => ENGLISH,
        _ => return theirs.collect(),
    };
    // Each once, however it is written.
    let apps = APPS.into_iter().chain(hints.apps.iter().map(|app| &**app));
    let mut apps: BTreeMap<String, &str> = apps.map(|app| (letters(app), app)).collect();
    apps.remove("");
    let mut orders: Vec<Order> = theirs.collect();
    let mut add = |words: &[&str], kind| orders.extend(words.iter().map(|words| Order::new(*words, kind)));
    add(said.alone, Kind::Alone);
    add(said.unique, Kind::Unique);
    add(said.unexpected, Kind::Unexpected);
    add(said.of_apps, Kind::Begins);
    add(said.yes, Kind::Yes(&TAKEN_FOR_YES));
    add(said.near, Kind::Near(&[]));
    let numbers = said.numbers.iter().filter(|_| hints.numbers);
    orders.extend(numbers.map(|(words, taken_for)| Order::new(*words, Kind::Near(taken_for))));
    for verb in said.of_apps.iter().chain(said.go_to) {
        orders.extend(apps.values().map(|app| Order::new(format!("{verb} {app}"), Kind::App)));
    }
    for verb in said.go_to {
        // How rare an order is, is kept on the disk, as their shortcuts are. These names are
        // in memory only.
        orders.extend(
            hints
                .open
                .iter()
                .map(|name| Order::new(format!("{verb} {name}"), Kind::Unique)),
        );
    }
    for verb in said.go_to_tab {
        orders.extend((1..=9).map(|number| Order::new(format!("{verb} {number}"), Kind::App)));
    }
    orders
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hints(apps: &[&str]) -> Hints {
        Hints {
            apps: apps.iter().map(|app| (*app).into()).collect(),
            numbers: true,
            ..Hints::default()
        }
    }

    fn expected(language: &str, hints: &Hints) -> Vec<String> {
        let orders = orders(language, hints).into_iter();
        orders.map(|order| order.words).collect()
    }

    #[test]
    fn one_can_open_and_close_every_app_of_this_computer_and_go_to_it() {
        for (language, verbs) in [("es", &["abre", "cierra", "vete a"][..]), ("en", &["open", "close"])] {
            let orders = orders(language, &hints(&["Kiosk"]));
            for app in ["Kiosk", "WhatsApp"] {
                for verb in verbs {
                    let order = format!("{verb} {app}");
                    let is_expected = |other: &Order| other.words == order && other.kind == Kind::App;
                    assert!(orders.iter().any(is_expected), "{order}");
                }
            }
        }
        assert!(
            expected("fr", &hints(&["Kiosk"])).is_empty(),
            "nobody knows what they say"
        );
    }

    #[test]
    fn their_own_are_expected_in_every_language() {
        let hints = Hints {
            shortcuts: vec!["mi día".into()],
            ..hints(&[])
        };
        for language in ["es", "en", "fr"] {
            assert!(expected(language, &hints).contains(&"mi día".into()), "{language}");
        }
    }

    #[test]
    fn nobody_says_a_number_who_has_turned_that_off() {
        let off = Hints {
            numbers: false,
            ..hints(&[])
        };
        let says = |hints: &Hints, order: &str| expected("es", hints).contains(&order.into());
        assert!(says(&hints(&[]), "dos") && !says(&off, "dos"));
        for order in ["sube un poquito", "vete al tab 2"] {
            assert!(says(&off, order), "{order}");
        }
    }

    #[test]
    fn one_can_go_to_what_is_open_by_its_name_or_number() {
        let hints = Hints {
            open: vec!["Invoices".into()],
            ..hints(&[])
        };
        let orders = orders("es", &hints);
        for (order, kind) in [
            ("vete a Invoices", Kind::Unique),
            ("vete al tab 1", Kind::App),
            ("vete al tab 9", Kind::App),
            ("nueve", Kind::Near(&["dueve"])),
        ] {
            let is_expected = |other: &&Order| other.words == order && other.kind == kind;
            assert_eq!(orders.iter().filter(is_expected).count(), 1, "{order}");
        }
    }

    #[test]
    fn an_app_is_expected_once_however_it_is_written() {
        let known = |apps: &[&str]| expected("es", &hints(apps)).len();
        assert_eq!(known(&["Whats App", "SLACK", "—"]), known(&[]));
        assert_eq!(known(&["Kiosk", "kiosk"]), known(&[]) + 3);
    }
}

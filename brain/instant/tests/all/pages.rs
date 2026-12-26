//! Pages of the settings by their names, which are longer than those of an app.

use dardo_instant::{Intent, Situation, first_step, recognize};

use crate::spoken::{LIVE, assert_for_the_model, assert_orders};

/// Typed, or said with the talk keys.
const ASKED: Situation = Situation {
    overheard: false,
    ..LIVE
};

#[test]
fn a_page_opens_by_all_of_its_name() {
    for situation in [LIVE, ASKED] {
        assert_orders(
            situation,
            &[
                (
                    "open \"ajustes de fecha y hora\"",
                    &[
                        "Abre los ajustes de fecha y hora.",
                        "Ábreme los ajustes de fecha y hora, por favor.",
                    ],
                ),
                (
                    "open \"ajustes de privacidad y seguridad\"",
                    &["Abre los ajustes de privacidad y seguridad"],
                ),
                (
                    "open \"Privacy and Security settings\"",
                    &[
                        "Open Privacy and Security settings",
                        "Open the Privacy and Security settings.",
                    ],
                ),
                (
                    "open \"Privacy & Security settings\"",
                    &["Open Privacy & Security settings"],
                ),
                // No name of an app has as many words.
                (
                    "open \"ajustes de ítems de inicio y extensiones\"",
                    &["Abre los ajustes de ítems de inicio y extensiones."],
                ),
                (
                    "open \"Login Items & Extensions settings\"",
                    &["Open the Login Items & Extensions settings."],
                ),
                (
                    "open \"ajustes de la pantalla de bloqueo\"",
                    &["Abre los ajustes de la pantalla de bloqueo."],
                ),
                (
                    "open \"ajustes de teclado e idioma\"",
                    &["Abre los ajustes de teclado e idioma."],
                ),
                // "Date" is also "give yourself", and with this sign it was a name before.
                ("open \"Time & Date settings\"", &["Open Time & Date settings."]),
            ],
        );
    }
}

/// Those of a Mac that have more than one word, as people say them: with an "and".
#[test]
fn the_pages_of_a_mac_need_no_model() {
    for (spanish, english) in [
        ("actualización de software", "Software Update"),
        ("AirDrop y Handoff", "AirDrop and Handoff"),
        ("Apple Intelligence y Siri", "Apple Intelligence and Siri"),
        ("autorrelleno y contraseñas", "AutoFill and Passwords"),
        ("barra de menús", "Menu Bar"),
        ("centro de control", "Control Center"),
        ("cuentas de internet", "Internet Accounts"),
        ("disco de arranque", "Startup Disk"),
        ("escritorio y Dock", "Desktop and Dock"),
        ("fecha y hora", "Date and Time"),
        ("fondo de pantalla", "Wallpaper"),
        ("gestión del dispositivo", "Device Management"),
        ("idioma y región", "Language and Region"),
        ("impresoras y escáneres", "Printers and Scanners"),
        ("ítems de inicio y extensiones", "Login Items and Extensions"),
        ("pantalla bloqueada", "Lock Screen"),
        ("privacidad y seguridad", "Privacy and Security"),
        ("tiempo de uso", "Screen Time"),
        ("Touch ID y contraseña", "Touch ID and Password"),
        ("usuarios y grupos", "Users and Groups"),
        ("Wallet y Apple Pay", "Wallet and Apple Pay"),
    ] {
        let (spanish, english) = (format!("ajustes de {spanish}"), format!("{english} settings"));
        for (said, page) in [
            (format!("Abre los {spanish}."), spanish),
            (format!("Open {english}."), english),
        ] {
            assert_eq!(recognize(&said, &LIVE), Some(Intent::Open(page)), "{said}");
        }
    }
}

/// What comes after it runs once a model has read it.
#[test]
fn a_longer_request_begins_with_the_whole_page() {
    let first = first_step("Abre los ajustes de fecha y hora y dime qué hora es.", &LIVE);
    assert_eq!(first, Some(Intent::Open("ajustes de fecha y hora".into())));
}

#[test]
fn more_than_a_page_is_for_the_model() {
    for situation in [LIVE, ASKED] {
        assert_for_the_model(
            situation,
            &[
                // Another order begins.
                "Abre los ajustes de Slack y dime qué versión es",
                "Abre los ajustes de Slack y busca a Ana",
                "Abre los ajustes de Slack y busca trenes.",
                "Abre los ajustes de Slack & busca trenes.",
                "Abre los ajustes de correo e inicia sesión.",
                "Open settings and turn on dark mode",
                "Open the settings of Slack and enable notifications",
                "Abre los ajustes de sonido y prueba el micro",
                "Abre los ajustes de privacidad y bloquea Slack.",
                // Two places.
                "Abre Notas y Correo",
                "Abre Ajustes y Correo.",
                "Open Mail and Settings.",
                "Abre los ajustes del sistema y Correo.",
                // They look for the other half.
                "Abre los ajustes de fecha y",
                // It is about something of theirs.
                "Abre los ajustes de la reunión de ayer.",
                "Abre los ajustes de Nora y Theo de hoy.",
                // Where it is, and longer than any page.
                "Abre fecha y hora en los ajustes.",
                "Open Privacy and Security in the settings.",
                "Abre los ajustes de trenes de cercanías de Madrid y Toledo.",
            ],
        );
    }
}

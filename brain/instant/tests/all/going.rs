//! Going to what is there by its name alone, or to a tab by its number.

use dardo_instant::{Intent, Situation, first_step, recognize, tab_alone};
use dardo_kernel::Platform;
use dardo_language::Written;
use dardo_language::writing::in_quotes;
use dardo_lines::Tab;
use dardo_text::Language;
use dardo_text::tongue::Tongue;

use crate::spoken::{LIVE, after, assert_for_the_model, assert_orders};

/// The names of what is open, and of the apps.
struct There {
    open: Vec<String>,
    apps: Vec<String>,
}

impl There {
    fn with(open: &[&str], apps: &[&str]) -> There {
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        There {
            open: names(open),
            apps: names(apps),
        }
    }

    fn now(&self) -> Situation<'_> {
        Situation {
            open: &self.open,
            apps: &self.apps,
            ..LIVE
        }
    }
}

/// They turned that off in the settings.
#[test]
fn a_number_alone_can_be_for_the_model() {
    let off = Situation { numbers: false, ..LIVE };
    assert_for_the_model(off.clone(), &["Dos.", "3", "la tres", "Number four"]);
    assert_orders(off.clone(), &[("press cmd+2", &["Tab dos.", "Go to tab two."])]);
    let app = Some("Terminal");
    assert_for_the_model(Situation { app, ..off }, &["Vete a la dos.", "Go to the fourth."]);
}

fn there() -> There {
    let open = [
        "✳ audio",
        "◑ river bank",
        "Budget – Figma - Part of group Work",
        "✳ correo de Ana",
        "Meeting notes",
        "goal 216",
        "Siguiente parada",
        "Home",
    ];
    There::with(&open, &["Google Chrome", "Home", "Notes", "Slack", "Terminal"])
}

#[test]
fn what_is_open_is_gone_to_by_its_name() {
    assert_orders(
        there().now(),
        &[
            (
                "tab \"Audio\"",
                &[
                    "Vete a Audio.",
                    "Ve a Audio",
                    "Vale, vete a Audio.",
                    "Y vete a Audio.",
                    "Luego vete a Audio.",
                    "Vamos a Audio.",
                    "Vuelve a Audio.",
                    "Cambia a Audio.",
                    "Pasa a Audio.",
                    "Llévame a Audio.",
                    "Quiero ir a Audio.",
                    "Vete otra vez a Audio.",
                    "Vete de nuevo a Audio.",
                    "Vete al Audio.",
                    "Vete a la de Audio.",
                    "Vete, vete a Audio.",
                    "Vete vete a Audio.",
                    "Go to Audio.",
                    "Go back to Audio.",
                    "Okay, switch to Audio.",
                    "Take me to Audio.",
                ],
            ),
            ("tab \"Figma\"", &["Vete al Figma.", "Vete de nuevo al Figma."]),
            ("tab \"correo de Ana\"", &["Vete al correo de Ana."]),
            ("tab \"river bank\"", &["Go to the river bank.", "Vete a river bank"]),
            ("tab \"goal 216\"", &["Vete al goal 216."]),
        ],
    );
}

#[test]
fn an_app_is_gone_to_by_its_name() {
    assert_orders(
        there().now(),
        &[
            (
                "open \"terminal\"",
                &[
                    "Vete a la terminal.",
                    "Vale, vete vete a la terminal.",
                    "Go back to the terminal.",
                ],
            ),
            (
                "open \"Chrome\"",
                &["Vete a Chrome.", "Vuelve a Chrome.", "Switch to Chrome."],
            ),
            // Only a part of what is open is called so.
            ("open \"Notes\"", &["Vete a Notes.", "Go to Notes."]),
            // It knows its own windows without being told.
            ("open \"ajustes de Dardo\"", &["Ve a los ajustes de Dardo."]),
            ("open \"Dardo's history\"", &["Go to Dardo's history."]),
        ],
    );
    // All of a tab is, and that may be the one they have in front.
    let both = There::with(&["✳ slack"], &["Slack"]);
    assert_orders(both.now(), &[("tab \"Slack\"", &["Vete a Slack."])]);
}

/// Who works on it has tabs that begin with its name.
#[test]
fn dardo_is_a_tab_about_it_before_it_is_its_settings() {
    let works_on_it = There::with(&["✳ Dardo: a list", "Mail"], &["Dardo", "Mail"]);
    assert_orders(
        works_on_it.now(),
        &[
            ("tab \"dardo\"", &["Vete a dardo."]),
            ("tab \"Dardo\"", &["Vuelve a Dardo.", "Go back to Dardo."]),
            ("open \"ajustes de Dardo\"", &["Vete a los ajustes de Dardo."]),
        ],
    );
    let nothing = There::with(&["✳ a list"], &["Dardo"]);
    assert_orders(nothing.now(), &[("open \"Dardo\"", &["Vete a Dardo."])]);
}

/// People say it to each other, too.
#[test]
fn what_is_not_there_is_for_the_model() {
    assert_for_the_model(
        there().now(),
        &[
            "Vete a casa.",
            "Vete a dormir.",
            "Vamos a ver.",
            "Vamos a comer.",
            "Go to sleep.",
            "Go to lunch.",
            "Vete a Berlín.",
            "Vete a goal 215.",
            "Vete a la siguiente.",
            "Go to the next one.",
            "Vete a home.",
            "Vete a.",
            "Vete a la.",
            "Vete a la de.",
            "Vete a 216.",
            // The sentence goes on.
            "Vete a Audio y dile que pare.",
            "Vete a Audio, luego ciérralo.",
            "Go to Audio and stop it.",
            // Or it is another one.
            "Cierra Audio.",
            "Cambia Audio.",
            "Audio.",
        ],
    );
    let nothing = There::with(&[], &[]);
    assert_for_the_model(nothing.now(), &["Vete a Audio.", "Go to Slack."]);
    let elsewhere = there();
    let windows = Situation {
        platform: Platform::Windows,
        ..elsewhere.now()
    };
    assert_for_the_model(windows, &["Vete a Audio.", "Go to Slack."]);
}

#[test]
fn a_longer_request_begins_with_going_there() {
    let there = there();
    let first = |text| first_step(text, &there.now());
    let tab = |name: &str| Some(Intent::Tab(Tab::Named(name.into())));
    assert_eq!(first("Vete a Audio y dile que pare."), tab("Audio"));
    assert_eq!(first("Vale, vete a la pestaña de Audio y dile que pare."), tab("Audio"));
    assert_eq!(
        first("Go to the river bank and tell Ana it is done."),
        tab("river bank")
    );
    assert_eq!(
        first("Vete a Chrome y busca vuelos a Roma."),
        Some(Intent::Open("Chrome".into()))
    );
    assert_eq!(first("Vete a Berlín y busca un hotel."), None);
    assert_eq!(first("Vete a Audio y copia esto."), None, "that is here");
}

#[test]
fn a_tab_is_gone_to_by_its_number() {
    let first: &[&str] = &[
        "Vete al tap uno.",
        "Vale, vete al tapo uno.",
        "Vete al tab número uno.",
        "Vete a la primera tab.",
        "Ve a la primera pestaña.",
        "Go to the first tab.",
    ];
    let second: &[&str] = &[
        "Vete al tap dos.",
        "Tab dos.",
        "Ve a la pestaña 2.",
        "Ve a la pestaña dos.",
        "Cambia al segundo tab.",
        "Pasa a la segunda pestaña.",
        "Go to tab 2.",
        "Go to tab two.",
        "Switch to the second tab, please.",
    ];
    let eighth: &[&str] = &["Vete al tab ocho.", "Go to the eighth tab."];
    for app in ["Google Chrome", "Safari"] {
        let table = [("press cmd+1", first), ("press cmd+2", second), ("press cmd+8", eighth)];
        assert_orders(Situation { app: Some(app), ..LIVE }, &table);
    }
    for app in ["Terminal", "Ghostty", "iTerm2", "kitty"] {
        let table = [
            ("tab 1", first),
            ("tab 2", second),
            ("tab 8", eighth),
            ("tab 9", &["Vete al tab nueve.", "Go to the ninth tab."]),
            ("tab 12", &["Vete al tab 12.", "Tab doce."]),
        ];
        assert_orders(Situation { app: Some(app), ..LIVE }, &table);
    }
    assert_for_the_model(
        LIVE,
        &[
            // In a browser that is the last one, whatever its number.
            "Vete al tab nueve.",
            "Vete al tab 12.",
            "Una pestaña.",
            // The end of what they said before.
            "La segunda pestaña.",
            "The second tab.",
            "Cierra la segunda pestaña.",
            "Mueve la pestaña dos.",
        ],
    );
    // There the keys do something else.
    for app in ["Notes", "Figma"] {
        let app = Some(app);
        assert_for_the_model(Situation { app, ..LIVE }, &["Vete al tap dos.", "Go to tab 2."]);
    }
}

/// The ear writes "top" and "tap" for the English "tab", too.
#[test]
fn a_tab_that_was_heard_as_top_is_gone_to_by_its_number() {
    let second: &[&str] = &[
        "Go to top two.",
        "Go to top 2.",
        "Go to top number two.",
        "Go back to top two.",
        "Okay, switch to top 2, please.",
        "Go to the second top.",
        "Switch to the second top.",
        "Go to tap two.",
        "Jump to tap number 2.",
        "Go to the second tap.",
    ];
    let last: &[&str] = &["Go to the last top.", "Switch to the last tap."];
    for (app, goes) in [
        ("Google Chrome", ["press cmd+2", "press cmd+9"]),
        ("Terminal", ["tab 2", "tab last"]),
        ("iTerm2", ["tab 2", "tab last"]),
    ] {
        let app = Some(app);
        assert_orders(Situation { app, ..LIVE }, &[(goes[0], second), (goes[1], last)]);
        assert_for_the_model(
            Situation { app, ..LIVE },
            &[
                "Top.",
                "Top two.",
                "Top 5.",
                "The top two.",
                "The second top.",
                "The last top.",
                // The best ones, or the one above.
                "Go to the top two.",
                "Go to the top 3.",
                "Go to the top one.",
                "Switch to the top five.",
                // It goes on.
                "Go to top two of them.",
                "Go to the second top story.",
                "Go to the top right.",
                // Something else is done to it.
                "Show me top 5.",
                "Close the second top.",
                "Tap the second top.",
            ],
        );
    }
    let app = Some("Notes");
    assert_for_the_model(Situation { app, ..LIVE }, second);
}

/// Whatever else is written like it.
#[test]
fn the_top_of_a_page_is_no_tab() {
    let to_the_top: &[&str] = &[
        "Go to top.",
        "Go to the top.",
        "Go back to the top.",
        "Go to the top of the page.",
        "Jump to the top.",
        "Back to top.",
        "Scroll to top.",
        "Scroll to the top.",
    ];
    for app in ["Google Chrome", "Terminal"] {
        let there = Situation { app: Some(app), ..LIVE };
        assert_orders(there, &[("scroll 640 400 top", to_the_top)]);
    }
    for line in ["press cmd+1", "tab 1"] {
        assert_orders(after(line), &[("scroll 640 400 top", to_the_top)]);
    }
    let list = There::with(&["Top 5 laptops", "Second Top"], &[]);
    assert_orders(
        list.now(),
        &[
            ("tab \"top 5\"", &["Go to top 5."]),
            ("tab \"second top\"", &["Go to the second top."]),
            ("press cmd+4", &["Go to top 4."]),
        ],
    );
}

/// Nobody says "tab" there each time, and the ear leaves out the "a" of "a la".
#[test]
fn in_a_terminal_a_number_is_enough() {
    let table: &[(&str, &[&str])] = &[
        (
            "tab 3",
            &[
                "Vete a la tres.",
                "Vete la tres.",
                "Vete al tres.",
                "Vale, vete, vete a la tres.",
                "Vete a la 3.",
                "Vamos a la número tres.",
                "Cambia a la tres.",
                "Pasa a la tres.",
                "Vuelve a la tres.",
                "Vete a la tercera.",
                "Go to three.",
                "Switch to number three.",
                "Go back to 3.",
                "Go to the third.",
                "Go to the third one.",
            ],
        ),
        ("tab 4", &["Go to the fourth.", "Vete a la cuarta."]),
        ("tab 1", &["Go to one.", "Vete a la primera."]),
        (
            "tab last",
            &["Vete a la última.", "Vete la última.", "Go to the last one."],
        ),
    ];
    for app in ["Terminal", "Ghostty"] {
        assert_orders(Situation { app: Some(app), ..LIVE }, table);
    }
    // Elsewhere it may be one of a list, or a tab of the terminal.
    for app in ["Google Chrome", "Notes"] {
        let app = Some(app);
        let texts = [
            "Vete a la tres.",
            "Vete a la tercera.",
            "Go to three.",
            "Go to the fourth.",
        ];
        assert_for_the_model(Situation { app, ..LIVE }, &texts);
    }
    let app = Some("Terminal");
    assert_for_the_model(
        Situation { app, ..LIVE },
        &[
            // Of the clock.
            "Vete a las tres.",
            "Vamos a la una.",
            // Something is done to it, or it is part of something.
            "Cambia la tres.",
            "Salta la tres.",
            "Mete la tres.",
            "Cierra la tres.",
            "Vete a la tres y dile que pare.",
            "Vete a la tercera línea.",
            "Go to three of them.",
            "Vamos tres.",
            "Vamos primero.",
            "Go first.",
            // It may be the one where they were last.
            "Vuelve a la última.",
            "Go back to the last one.",
            "Go to the one.",
            "Go to the next one.",
            "Vete a la 216.",
        ],
    );
}

/// The only place that nobody has to count.
#[test]
fn the_last_tab_is_gone_to_as_the_last() {
    let last: &[&str] = &[
        "Vete al último tab.",
        "Vete al último tap.",
        "Vete allá al último tap.",
        "Vale, vete a la última pestaña.",
        "Go to the last tab.",
        "La última pestaña.",
        "Último tab.",
        "The last tab.",
    ];
    for (app, goes) in [
        ("Google Chrome", "press cmd+9"),
        ("Terminal", "tab last"),
        ("Ghostty", "tab last"),
    ] {
        assert_orders(Situation { app: Some(app), ..LIVE }, &[(goes, last)]);
    }
    for (line, goes) in [("press cmd+1", "press cmd+9"), ("tab 1", "tab last")] {
        assert_orders(
            after(line),
            &[(
                goes,
                &[
                    "A la última.",
                    "Vete a la última.",
                    "La última.",
                    "Última.",
                    "The last one.",
                ],
            )],
        );
    }
    let in_notes = Situation {
        app: Some("Notes"),
        ..LIVE
    };
    assert_for_the_model(in_notes, last);
    assert_for_the_model(
        LIVE,
        &[
            "Vete al último mensaje.",
            "Cierra la última pestaña.",
            "Close the last tab.",
            "The last tab I had open.",
            "Vete a la última.",
            "La última.",
        ],
    );
}

/// Whatever is in front.
#[test]
fn a_number_alone_is_a_tab_of_the_terminal() {
    let table: &[(&str, &[&str])] = &[
        (
            "tab 1",
            &[
                "Uno.",
                "Uno",
                "uno",
                "1",
                "1.",
                "One.",
                "El uno.",
                "Vale, uno.",
                "Okay, one.",
                "Uno, uno.",
            ],
        ),
        (
            "tab 2",
            &[
                "Dos.",
                "La dos.",
                "Al dos.",
                "Número dos.",
                "Two!",
                "Number two.",
                "A la dos.",
                "Y dos.",
            ],
        ),
        (
            "tab 3",
            &[
                "Tres.",
                "Three.",
                "¿Tres?",
                "Vale, ¿tres?",
                "Oye, tres.",
                "Dardo, tres.",
                "Vete a la terminal tres.",
                "Terminal 3.",
            ],
        ),
        ("tab 10", &["Diez.", "Ten.", "10."]),
        ("tab 14", &["14."]),
    ];
    let apps = [Some("Google Chrome"), Some("Terminal"), Some("Notes"), None];
    for app in apps {
        for overheard in [true, false] {
            assert_orders(Situation { app, overheard, ..LIVE }, table);
        }
    }
    assert_orders(after("press cmd+2"), table);
    assert_for_the_model(
        LIVE,
        &[
            "Uno de los dos.",
            "Uno, dos, tres.",
            "¿Me das dos?",
            "¿Uno de los dos?",
            "Dos cosas.",
            "Two of them.",
            "A las tres.",
            "La una.",
            "Cero.",
            "100.",
            "2.5",
            "2026",
            "Uno: arregla eso",
            "Dos puntos.",
            "One more.",
            "A dos.",
        ],
    );
    let windows = Situation {
        platform: Platform::Windows,
        ..LIVE
    };
    assert_for_the_model(windows, &["Uno.", "Two."]);
}

/// One to nine. What is a number in one language is a word or a pause in another.
#[test]
fn a_number_alone_is_read_for_who_speaks_its_language() {
    let table = [
        (
            Language::French,
            "Un. Deux. Trois. Quatre. Cinq. Six. Sept. Huit. Neuf.",
        ),
        (
            Language::German,
            "Eins. Zwei. Drei. Vier. Fünf. Sechs. Sieben. Acht. Neun.",
        ),
        (
            Language::Italian,
            "Uno. Due. Tre. Quattro. Cinque. Sei. Sette. Otto. Nove.",
        ),
        (
            Language::Portuguese,
            "Um. Dois. Três. Quatro. Cinco. Seis. Sete. Oito. Nove.",
        ),
        (Language::Dutch, "Eén. Twee. Drie. Vier. Vijf. Zes. Zeven. Acht. Negen."),
        (
            Language::Polish,
            "Jeden. Dwa. Trzy. Cztery. Pięć. Sześć. Siedem. Osiem. Dziewięć.",
        ),
        (
            Language::Greek,
            "Ένα. Δύο. Τρία. Τέσσερα. Πέντε. Έξι. Επτά. Οκτώ. Εννέα.",
        ),
        (Language::Arabic, "واحد. اثنان. ثلاثة؟ أربعة. خمسة. ستة. ٧ ثمانية. تسعة."),
        (Language::Japanese, "いち。 二。 三？ 四。 五。 六。 なな。 八。 九。"),
        (Language::Korean, "하나. 둘. 셋? 넷. 다섯. 여섯. 일곱. 여덟. 아홉."),
        (Language::Chinese, "一。 两。 三？ 四。 五。 六。 七。 八。 九。"),
        (Language::Vietnamese, "Một. Hai. Ba? Bốn. Năm. Sáu. Bảy. Tám. Chín."),
    ];
    for (language, said) in table {
        for (nth, one) in (1..).zip(said.split(' ')) {
            assert_eq!(tab_alone(one, Some(language)), Some(nth), "{language:?}: {one}");
        }
    }
    for said in ["Um.", "Sei.", "Hai.", "Ba.", "Due."] {
        assert_eq!(tab_alone(said, None), None, "{said}");
    }
    let speaks = Some(Language::German);
    assert_orders(Situation { speaks, ..LIVE }, &[("tab 2", &["Zwei.", "Two.", "2."])]);
}

/// A window tells them to say these.
#[test]
fn the_numbers_that_it_shows_in_a_language_are_read_in_it() {
    for language in Written::all() {
        let shown = language.texts().window.numbers;
        let letters: Vec<char> = shown.chars().collect();
        let speaks = Tongue::first_of(&[language.code().into()]).other();
        let numbers = in_quotes(shown).into_iter().map(|part| {
            let said: String = letters[part.start + 1..part.end - 1].iter().collect();
            tab_alone(&said, speaks)
        });
        assert_eq!(numbers.collect::<Vec<_>>(), [Some(1), Some(2), Some(3)], "{shown}");
    }
}

/// They may still be saying what the text needs.
#[test]
fn after_a_text_that_waits_a_number_is_for_the_model() {
    assert_for_the_model(after("type \"the code is\""), &["Cuatro.", "Four.", "Y dos."]);
    assert_eq!(
        ["Cuatro. Mm-hmm.", "Y dos.", "Dos cosas."].map(|said| tab_alone(said, None)),
        [Some(4), Some(2), None]
    );
}

#[test]
fn after_a_tab_the_next_one_is_a_tab() {
    let second = &["A la segunda.", "Vete a la segunda.", "Al segundo.", "The second one."];
    for (line, goes) in [
        ("press cmd+1", "press cmd+2"),
        ("press control+tab", "press cmd+2"),
        ("press control+shift+tab", "press cmd+2"),
        ("tab 1", "tab 2"),
    ] {
        assert_orders(
            after(line),
            &[
                (goes, second),
                (
                    "press control+tab",
                    &[
                        "Siguiente.",
                        "La siguiente.",
                        "Vete a la siguiente.",
                        "Pasa a la siguiente.",
                        "The next one.",
                        "Go to the next one.",
                    ],
                ),
                (
                    "press control+shift+tab",
                    &[
                        "La anterior.",
                        "Vete al anterior.",
                        "Vuelve a la anterior.",
                        "The previous one.",
                        "Go back to the previous one.",
                    ],
                ),
            ],
        );
    }
    assert_for_the_model(
        after("press cmd+b"),
        &["A la segunda.", "Siguiente.", "Vete a la siguiente."],
    );
    assert_eq!(recognize("A la segunda.", &LIVE), None);
}

/// Down a page, as far as before.
#[test]
fn after_a_piece_of_a_page_the_next_one_is_a_piece() {
    let next = &[
        "Siguiente.",
        "La siguiente.",
        "Vete a la siguiente.",
        "The next one.",
        "Next.",
    ];
    for line in ["scroll 640 400 down", "scroll 640 400 down 0.5", "scroll 640 400 0 360"] {
        assert_orders(after(line), &[(line, next)]);
    }
    assert_orders(after("press nexttrack"), &[("press nexttrack", next)]);
    // Upwards, at the end and at a word that they looked for there is no next piece.
    for line in [
        "scroll 640 400 up",
        "scroll 640 400 bottom",
        "scroll 640 400 \"Installation\"",
    ] {
        assert_for_the_model(after(line), next);
    }
    assert_for_the_model(
        after("scroll 640 400 down"),
        &["La anterior.", "Siguiente página.", "Abre la siguiente.", "Next week."],
    );
}

/// As people say it while they look at a page: in pieces, and twice.
#[test]
fn a_bit_more_is_said_in_many_ways() {
    let up = &[
        "Sube para arriba un poquito.",
        "Sube, sube un poco.",
        "Un poquito para arriba.",
        "Vale, sube un poquito.",
    ];
    let down = &[
        "Un poquito para abajo.",
        "Un poquito.",
        "Un poco más abajo.",
        "Un poco hacia abajo.",
        "Luego baja, baja un poco.",
        "Baja, baja un poco.",
        "Baja un poco más.",
        "And a bit more.",
    ];
    assert_orders(
        after("scroll 640 400 down"),
        &[
            ("scroll 640 400 up 0.33", up),
            ("scroll 640 400 down 0.33", down),
            (
                "scroll 640 400 down",
                &["Vete para abajo.", "Baja, baja.", "Y baja más.", "Baja, a ver."],
            ),
        ],
    );
    assert_for_the_model(LIVE, &["Un poquito."]);
    // It may be about the place: "move the title", "click there".
    for line in ["drag 10 10 90 90", "click 10 10"] {
        assert_for_the_model(after(line), &["Un poquito.", "Un poquito para abajo.", "Más arriba."]);
    }
    assert_orders(
        after("press volumeup"),
        &[("press volumeup", &["Un poquito.", "Un poco más."])],
    );
}

/// Without a verb, too, and after nothing at all: there is a page to read, or
/// what an agent wrote in a terminal.
#[test]
fn what_is_read_goes_up_and_down_in_a_few_words() {
    let table: &[(&str, &[&str])] = &[
        (
            "scroll 640 400 down",
            &[
                "Baja.",
                "Bajamos.",
                "Vete para abajo.",
                "Vamos para abajo.",
                "Más para abajo.",
                "Para abajo.",
            ],
        ),
        (
            "scroll 640 400 up",
            &["Sube.", "Subimos.", "Vete para arriba.", "Hacia arriba."],
        ),
        (
            "scroll 640 400 down 0.33",
            &[
                "Un poquito para abajo",
                "Un poco más abajo.",
                "Más para abajo un poquito un poquito",
                "Para abajo un poco.",
                "Baja para abajo un poquito.",
                "Vete un poco para abajo.",
                "A bit further down.",
                "Down a bit.",
            ],
        ),
        (
            "scroll 640 400 up 0.33",
            &["Un poquito para arriba.", "Sube para arriba un poquito.", "Up a bit."],
        ),
    ];
    for app in ["Terminal", "Google Chrome", "Preview"] {
        assert_orders(Situation { app: Some(app), ..LIVE }, table);
    }
    assert_orders(after("open \"Terminal\""), table);
    let in_a_chat = Situation {
        app: Some("Slack"),
        ..LIVE
    };
    assert_for_the_model(
        in_a_chat,
        &["Un poquito para abajo.", "Más abajo.", "Baja.", "Vete para abajo."],
    );
    assert_for_the_model(
        LIVE,
        &[
            // They may go on: "arriba a la derecha".
            "Arriba.",
            "Abajo.",
            "Más abajo.",
            "Further down.",
            "Para abajo del todo no.",
            "Más abajo pone el precio.",
            "Para la música.",
        ],
    );
}

#[test]
fn a_tab_closes_and_opens_where_there_are_tabs() {
    let closes: &[&str] = &[
        "Vale, eh cierra este tab.",
        "Cierra esta pestaña.",
        "Cierra este tap.",
        "Close this tab.",
    ];
    for app in ["Google Chrome", "Terminal", "iTerm2"] {
        let table = [("press cmd+w", closes), ("press cmd+t", &["Abre una pestaña nueva."])];
        assert_orders(Situation { app: Some(app), ..LIVE }, &table);
    }
    // There it may close something else, or do nothing.
    for (app, platform) in [("Notes", Platform::Macos), ("Terminal", Platform::Linux)] {
        let app = Some(app);
        assert_for_the_model(Situation { app, platform, ..LIVE }, closes);
    }
}

#[test]
fn what_was_pasted_waits_to_be_sent() {
    for line in ["press cmd+v", "press control+v", "type \"Hola\""] {
        let sent = &["Envía.", "Vale, envía.", "Y envía.", "Envíalo.", "Send it."];
        assert_orders(after(line), &[("press return", sent)]);
    }
    assert_for_the_model(after("press cmd+c"), &["Envía.", "Envíalo."]);
}

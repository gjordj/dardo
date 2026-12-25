//! Shortcuts of the user's own: how they ask for one, what is none, and which one
//! they say.

use dardo_instant::{is_taken, is_unfinished, meaning, named, put, sentence, taught, written};
use dardo_kernel::config::SpokenShortcut;
use dardo_text::tongue::Tongue;

fn shortcut(says: &str, means: &str) -> SpokenShortcut {
    SpokenShortcut {
        says: says.into(),
        means: means.into(),
    }
}

/// What they will say, what it stands for, and all the ways to ask for that.
fn assert_taught(table: &[(&str, &str, &[&str])]) {
    let mut wrong = vec![];
    for (says, means, texts) in table {
        for text in *texts {
            let is = taught(text);
            if is.as_ref() != Some(&shortcut(says, means)) {
                wrong.push(format!("{text}: {is:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn they_say_what_a_word_stands_for() {
    assert_taught(&[
        (
            "correo",
            "abre Gmail",
            &[
                "Cuando diga correo, abre Gmail.",
                "Cuando diga correo abre Gmail",
                "cuando diga correo abre Gmail",
                "Cuando diga: correo, abre Gmail.",
                "Cuando diga, correo, abre Gmail.",
                "Cuando diga «correo», abre Gmail.",
                "Cuando diga “correo” abre Gmail.",
                "Cuando diga \"correo\", «abre Gmail».",
                "Cuando yo diga correo, abre Gmail.",
                "Cuando te diga correo, abre Gmail.",
                "Cuando digo correo, abre Gmail.",
                "Cuando diga la palabra correo, abre Gmail.",
                "Cada vez que diga correo, abre Gmail.",
                "Cada vez que te diga correo abre Gmail",
                "Siempre que diga correo, abre Gmail.",
                "Si digo correo, abre Gmail.",
                "Si te digo correo abre Gmail",
                "A partir de ahora, cuando diga correo, abre Gmail.",
                "Desde ahora cuando diga correo abre Gmail.",
                "Oye, Dardo, cuando diga correo, abre Gmail, por favor.",
                "Vale, y cuando diga correo, abre Gmail, gracias.",
            ],
        ),
        (
            "mail",
            "open Gmail",
            &[
                "When I say mail, open Gmail.",
                "When I say mail open Gmail",
                "when i say mail open Gmail",
                "When I say “mail”, open Gmail",
                "When I say “mail,” open Gmail.",
                "When I say 'mail', open Gmail",
                "When I say the word mail, open Gmail.",
                "Whenever I say mail, open Gmail.",
                "Every time I say mail, open Gmail.",
                "Anytime I say mail, open Gmail.",
                "If I say mail, open Gmail.",
                "From now on, when I say mail, open Gmail.",
                "Hey Dardo, when I say mail, open Gmail, please.",
                "When I say mail, then open Gmail.",
                "Can you, when I say mail, open Gmail?",
            ],
        ),
        // It can stand for all that one can ask for, several things too.
        (
            "buenos días",
            "abre Gmail, Calendar y Notas",
            &[
                "Cuando diga buenos días, abre Gmail, Calendar y Notas.",
                "Cuando diga buenos días abre Gmail, Calendar y Notas.",
            ],
        ),
        (
            "reunión",
            "abre Zoom, silencia el Mac y cierra Slack",
            &["Cuando diga reunión, abre Zoom, silencia el Mac y cierra Slack."],
        ),
        (
            "mi dirección",
            "escribe Calle Mayor 1, Madrid",
            &["Cuando diga mi dirección, escribe Calle Mayor 1, Madrid."],
        ),
        (
            "firma",
            "escribe muchas gracias",
            &["Cuando diga firma, escribe muchas gracias."],
        ),
        (
            "mi dirección",
            "escribe «Calle Mayor 1, Madrid»",
            &["Cuando diga mi dirección, escribe «Calle Mayor 1, Madrid»."],
        ),
        (
            "guarda",
            "pulsa enter",
            &["Cuando diga guarda, pulsa enter.", "Cuando diga guarda pulsa enter"],
        ),
        (
            "abre el correo",
            "abre Gmail",
            &[
                "Cuando diga abre el correo, abre Gmail.",
                "Cuando diga abre el correo abre Gmail",
            ],
        ),
        (
            "nota",
            "copia esto y abre Notas",
            &["Cuando diga nota copia esto y abre Notas"],
        ),
        (
            "la compra",
            "ábreme la lista de la compra",
            &["Cuando diga la compra, ábreme la lista de la compra."],
        ),
        (
            "hola buenos días",
            "abre el calendario",
            &["Cuando diga hola, buenos días, abre el calendario."],
        ),
        (
            "música",
            "pon Spotify y sube el volumen",
            &["Cuando diga música pon Spotify y sube el volumen."],
        ),
        (
            "descanso",
            "pausa la música",
            &["Cuando diga descanso, pausa la música."],
        ),
        (
            "me voy",
            "apaga la música",
            &[
                "Cuando diga me voy, apaga la música.",
                "Cuando diga me voy apaga la música.",
            ],
        ),
        (
            "work call",
            "open Zoom and mute Slack",
            &["When I say work call, open Zoom and mute Slack."],
        ),
        (
            "I'm leaving",
            "close everything and turn off the wifi",
            &["When I say I'm leaving, close everything and turn off the wifi."],
        ),
        // These are for whoever keeps it to refuse.
        ("para", "cierra Safari", &["Cuando diga para, cierra Safari."]),
        ("sí", "envía el correo", &["Cuando diga sí, envía el correo."]),
    ]);
}

/// They wait for something, tell what went wrong, or want more than one.
#[test]
fn what_could_be_something_else_is_for_the_model() {
    for text in [
        "Cuando diga que sí, envía el correo.",
        "Cuando diga Ana que sí, envía el correo.",
        "Cuando lo diga Ana, envía el correo.",
        "Cuando diga algo Ana, avísame.",
        "Cuando diga ya, envía el correo.",
        "Cuando te diga ahora, pulsa enter.",
        "Cuando te diga ahora pulsa enter",
        "Cuando diga “ya”, envía el correo.",
        "Cuando diga eso, abre Gmail.",
        "Cuando digo correo, abres Outlook.",
        "Cuando digo música, buscas otra cosa.",
        "Cuando digo correo se abre Outlook.",
        "Cuando digo correo no abre Gmail.",
        "Cuando digo correo siempre abre Outlook",
        "Cuando dije correo, abriste Outlook.",
        "Cuando diga correo o mail, abre Gmail.",
        "Cuando diga correo, quiero que abras Gmail.",
        "Cuando diga correo, ¿abres Gmail?",
        "Cuando diga correo, no abras Outlook.",
        "Cuando diga correo, abre Gmail. Ahora busca a Ana.",
        "Cuando diga correo, abre Gmail, y cuando diga agenda, abre Calendar.",
        "Cuando diga correo, abre",
        "Cuando diga correo",
        "Cuando diga",
        "Cuando diga la verdad de lo que pienso, abre Notas.",
        "¿Qué pasa cuando digo correo?",
        "Abre Gmail cuando diga correo.",
        "La próxima vez que diga correo, abre Gmail.",
        "Cuando acabe la reunión, abre Gmail.",
        "Escribe cuando diga correo, abre Gmail.",
        "Si digo que no, cierra la ventana.",
        "Sí, digo correo, abre Gmail.",
        "Haz un atajo para abrir Gmail.",
        "When I say go, send it.",
        "When I say so, send it.",
        "When I say something wrong, tell me.",
        "When I say that I'm late, write to Ana.",
        "When I say mail, you open Outlook.",
        "When I say mail you open Outlook",
        "When I say mail, it opens Outlook.",
        "When I say mail, I mean Gmail.",
        "When I say “mail”, you open the wrong one.",
        "When I say mail or post, open Gmail.",
        "When I say stop, I mean it.",
        "When I said mail, you opened Outlook.",
        "When I say mail, don't open Outlook.",
        "When I say mail",
        "Open Gmail when I say mail.",
        "What happens when I say mail?",
        // Which of the verbs begins it?
        "Cuando diga nota copia esto abre Notas",
        "",
    ] {
        assert_eq!(taught(text), None, "{text}");
    }
}

/// In the window nobody asks for anything else.
#[test]
fn what_is_written_may_be_any_order() {
    for (text, says, means) in [
        ("When I say “deploy”, launch the build", "deploy", "launch the build"),
        ("When I say deploy, launch the build", "deploy", "launch the build"),
        ("cuando diga ya, envíalo", "ya", "envíalo"),
        ("Cuando diga correo, Gmail.", "correo", "Gmail"),
        ("When I say “mail”, open Gmail", "mail", "open Gmail"),
    ] {
        assert_eq!(written(text), Some(shortcut(says, means)), "{text}");
    }
    for text in [
        "",
        "correo",
        "abre Gmail",
        "When I say mail",
        "When I say “mail”",
        "When I say “”, open Gmail",
        "When I say all of these five words, open Gmail",
    ] {
        assert_eq!(written(text), None, "{text}");
    }
}

#[test]
fn a_shortcut_is_written_as_the_sentence_that_asks_for_it() {
    for (one, text) in [
        (shortcut("correo", "abre Gmail"), "Cuando diga «correo», abre Gmail"),
        (shortcut("mail", "open Gmail"), "When I say “mail”, open Gmail"),
        (
            shortcut("ficha", "escribe «Calle Mayor 1, Madrid»"),
            "Cuando diga «ficha», escribe «Calle Mayor 1, Madrid»",
        ),
    ] {
        assert_eq!(sentence(&one), text);
        assert_eq!(written(text), Some(one));
    }
}

/// People stop there to think of the rest.
#[test]
fn half_of_the_sentence_goes_on() {
    for half in [
        "Cuando diga",
        "Cuando diga correo",
        "Cuando diga correo.",
        "A partir de ahora, cuando diga buenos días",
        "When I say mail",
        "Whenever I say",
    ] {
        assert!(is_unfinished(half), "{half}");
    }
    for whole in [
        "Cuando diga correo, abre Gmail.",
        "When I say mail open Gmail",
        "Cuando digo correo, abres Outlook.",
        "Correo.",
        "Abre Gmail",
    ] {
        assert!(!is_unfinished(whole), "{whole}");
    }
}

fn theirs() -> Vec<SpokenShortcut> {
    vec![
        shortcut("Buenos días", "abre Gmail y Notas"),
        shortcut("correo", "abre Gmail"),
        shortcut("e-mail", "open Gmail"),
        shortcut("abre Gmail", "abre otra cosa"),
        shortcut("para", "abre Safari"),
        shortcut("sí", "abre Safari"),
        shortcut("dos", "abre Safari"),
    ]
}

#[test]
fn all_of_what_they_say_is_the_shortcut() {
    let means = |said: &str| meaning(said, &theirs());
    for said in [
        "Correo.",
        "correo",
        "¡Correo!",
        "CORREO",
        "Correo, por favor.",
        "Oye, Dardo, correo.",
        "Correo, correo.",
        "«Correo»",
    ] {
        assert_eq!(
            means(said).as_deref(),
            Some("abre Gmail"),
            "{said}: and that is no other one"
        );
    }
    for said in ["Buenos dias", "Buenos días, Dardo.", "¡Buenos días!"] {
        assert_eq!(means(said).as_deref(), Some("abre Gmail y Notas"), "{said}");
    }
    assert_eq!(means("Email").as_deref(), Some("open Gmail"));
    for said in [
        "El correo.",
        "Correo de Ana.",
        "Correos",
        "Lee el correo",
        "Buenos días a todos",
        "Buenos",
        "Dardo",
        "",
        "…",
    ] {
        assert_eq!(means(said), None, "{said}");
    }
}

/// Nobody can lose the word that stops everything.
#[test]
fn an_order_of_its_own_is_never_a_shortcut() {
    for says in [
        "para",
        "Para.",
        "stop",
        "cancela",
        "cancel",
        "basta",
        "silencio",
        "mute",
        "sí",
        "si",
        "no",
        "vale",
        "ok",
        "yes",
        "espera",
        "gracias",
        "uno",
        "dos",
        "3",
        "la tres",
        "number four",
        "baja",
        "sube",
        "más abajo",
        "más",
        "otra vez",
        "again",
        "nueva pestaña",
        "press enter",
        // Of a text that waits, and of what did not work.
        "envíalo",
        "send it",
        "reporta esto",
        "report this",
    ] {
        assert!(is_taken(says, Tongue::Unknown), "{says}");
        assert_eq!(meaning(says, &theirs()), None, "{says}");
    }
    for says in [
        "correo",
        "mail",
        "agenda",
        "buenos días",
        "mi dirección",
        "guarda",
        "me voy",
        "I'm leaving",
        "abre el correo",
        "open mail",
        "STAGE",
        // They only go on with what was done, and are of use for slides.
        "siguiente",
        "next",
    ] {
        assert!(!is_taken(says, Tongue::Unknown), "{says}");
    }
}

#[test]
fn there_is_one_for_each_word() {
    let mut shortcuts = vec![shortcut("Agenda", "abre Calendar"), shortcut("correo", "abre Gmail")];
    put(&mut shortcuts, shortcut("agenda", "abre Notas"));
    put(&mut shortcuts, shortcut("música", "pon Spotify"));
    assert_eq!(
        shortcuts,
        [
            shortcut("agenda", "abre Notas"),
            shortcut("correo", "abre Gmail"),
            shortcut("música", "pon Spotify"),
        ]
    );
    assert_eq!(named("¡Agenda!", &shortcuts), Some(&shortcuts[0]));
    assert_eq!(named("la agenda", &shortcuts), None);
}

//! Shortcuts of the user's own: how they ask for one, what is none, and which one
//! they say.

use dardo_instant::{example, is_taken, is_unfinished, meaning, named, put, sentence, taught, written};
use dardo_kernel::config::SpokenShortcut;
use dardo_language::writing::as_typed;
use dardo_language::{ENGLISH, Written};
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
            let is = taught(text, Tongue::UNKNOWN);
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
        // An Italian says it once, when something is ready. Here it is "soon".
        (
            "pronto",
            "abre el correo",
            &[
                "Cuando diga pronto, abre el correo.",
                "Cuando diga pronto abre el correo",
                "Cuando diga «pronto», abre el correo.",
            ],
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
        "Cuando diga ya, abre el correo.",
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
        assert_eq!(taught(text, Tongue::UNKNOWN), None, "{text}");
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
        assert_eq!(sentence(&one, ENGLISH), text);
        assert_eq!(written(text), Some(one));
    }
}

/// Whoever translates it can put its words in another order, so each language is read as it is
/// written.
#[test]
fn each_language_reads_the_sentence_that_it_shows() {
    for language in Written::all() {
        let window = &language.texts().window;
        let means = as_typed(window.like_means);
        let like = shortcut(window.like_says, &means);
        let shown = example(language.texts());
        assert_eq!(written(&shown), Some(like.clone()), "{}: {shown}", language.code());
        // Who speaks it reads it aloud, and the word in it is still free.
        let tongue = Tongue::first_of(&[language.code().into()]);
        if tongue.other().is_some() {
            assert!(!is_taken(&like.says, tongue), "{like:?}");
            assert_eq!(taught(&shown, tongue), Some(like), "{shown}");
        }
        // As people type: plain quotes, a plain apostrophe and no capitals.
        let quoted = as_typed(&language.texts().writing.quoted(window.like_says));
        let typed = shown.replace(&quoted, &format!("\"{}\"", window.like_says));
        let plain = |text: &str| text.to_lowercase().replace('’', "'");
        let like = shortcut(&plain(window.like_says), &plain(&means));
        assert_eq!(written(&plain(&typed)), Some(like), "{}: {typed}", language.code());
    }
}

/// As their ears write it down.
#[test]
fn who_speaks_another_language_asks_for_one_in_it() {
    let taught = |code: &str, said: &str| taught(said, Tongue::chosen(code, &[]));
    for (code, said, says, means) in [
        ("fr", "Quand je dis mail, ouvre Gmail.", "mail", "ouvre Gmail"),
        ("de", "Wenn ich Mail sage, öffne Gmail.", "Mail", "öffne Gmail"),
        ("it", "Quando dico posta, apri Gmail.", "posta", "apri Gmail"),
        ("pt", "Quando eu disser e-mail, abra o Gmail.", "e-mail", "abra o Gmail"),
        ("nl", "Als ik mail zeg, open Gmail.", "mail", "open Gmail"),
        ("pl", "Gdy powiem poczta, otwórz Gmail.", "poczta", "otwórz Gmail"),
        ("el", "Όταν λέω μέιλ, άνοιξε το Gmail.", "μέιλ", "άνοιξε το Gmail"),
        ("ar", "عندما أقول البريد، افتح Gmail.", "البريد", "افتح Gmail"),
        ("ja", "メールと言ったら、Gmailを開いて。", "メール", "Gmailを開いて"),
        ("ko", "메일 하고 말하면 Gmail 열어 줘.", "메일", "Gmail 열어 줘"),
        ("zh", "当我说邮件时，打开Gmail。", "邮件", "打开Gmail"),
        ("vi", "Khi tôi nói thư, mở Gmail.", "thư", "mở Gmail"),
        // And in the one that everybody can speak to it.
        ("de", "When I say mail, open Gmail.", "mail", "open Gmail"),
    ] {
        assert_eq!(taught(code, said), Some(shortcut(says, means)), "{said}");
    }
    for (code, said) in [
        ("de", "Öffne Gmail."),
        ("de", "Wenn ich Mail sage."),
        // They will say it once, for what they do now.
        ("de", "Wenn ich jetzt sage, öffne Gmail."),
        // That is what goes wrong.
        ("de", "Wenn ich Mail sage, öffnet sich Outlook."),
        ("fr", "Quand je dis mail, ça ouvre Outlook."),
        ("en", "Quand je dis mail, ouvre Gmail."),
    ] {
        assert_eq!(taught(code, said), None, "{said}");
    }
}

/// Nobody has to write it as neatly as Dardo.
#[test]
fn a_sentence_is_read_without_its_accents_and_with_its_own_words_in_it() {
    for (text, says, means) in [
        ("όταν λεω μέιλ, Gmail", "μέιλ", "Gmail"),
        ("Wenn ich „sage mal“ sage, öffne Notizen", "sage mal", "öffne Notizen"),
        ("Wenn ich Passage sage, öffne Karten", "Passage", "öffne Karten"),
        ("Quand je dis « mail » : ouvre Gmail", "mail", "ouvre Gmail"),
        ("「メール」と言ったらGmailを開いて", "メール", "Gmailを開いて"),
    ] {
        assert_eq!(written(text), Some(shortcut(says, means)), "{text}");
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
        assert!(is_unfinished(half, None), "{half}");
    }
    for whole in [
        "Cuando diga correo, abre Gmail.",
        "When I say mail open Gmail",
        "Cuando digo correo, abres Outlook.",
        "Correo.",
        "Abre Gmail",
    ] {
        assert!(!is_unfinished(whole, None), "{whole}");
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
        assert!(is_taken(says, Tongue::UNKNOWN), "{says}");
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
        assert!(!is_taken(says, Tongue::UNKNOWN), "{says}");
    }
}

/// Somebody may have given them a meaning before they had one here, and the page goes on showing it.
#[test]
fn words_that_became_an_order_later_stay_the_shortcut_that_they_were() {
    for says in [
        "clic",
        "clica",
        "pincha",
        "haz clic",
        "doble clic",
        "clic derecho",
        "escape",
        "esc",
        "pulsa escape",
    ] {
        let theirs = [shortcut(says, "abre Notas")];
        assert_eq!(meaning(says, &theirs).as_deref(), Some("abre Notas"), "{says}");
        assert_eq!(meaning(says, &[]), None, "{says}");
        assert!(is_taken(says, Tongue::UNKNOWN), "{says}: nobody makes a new one of it");
    }
    let theirs = [shortcut("clic", "press cmd+shift+4"), shortcut("pincha", "abre Gmail")];
    for (said, means) in [("Clic.", "press cmd+shift+4"), ("Pincha, por favor.", "abre Gmail")] {
        assert_eq!(meaning(said, &theirs).as_deref(), Some(means), "{said}");
    }
    // These were orders before there was any shortcut.
    for says in ["para", "sí", "dos", "baja", "pulsa enter"] {
        assert_eq!(meaning(says, &[shortcut(says, "abre Notas")]), None, "{says}");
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

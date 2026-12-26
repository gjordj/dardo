//! What comes by itself is in the language of their Mac or in the one that they
//! chose, and what answers them in the one that they speak.

use super::updating::{pass, words};
use super::whats_new::pauses;
use super::*;

const ENGLISH: Option<Written> = Some(Written::ENGLISH);

fn spanish() -> Option<Written> {
    Written::of("es")
}

/// The language of the card of what is new. What they can say stands on it in quotation
/// marks, and each of the two has its own.
fn on_the_card(world: &World) -> Option<Written> {
    let first = world.scene().whats_new.unwrap().remove(0).0;
    match (first.contains('“'), first.contains('«')) {
        (true, false) => ENGLISH,
        (false, true) => spanish(),
        _ => panic!("neither of them: {first}"),
    }
}

/// Their Mac is in English, and they speak Spanish.
async fn speaks_spanish() -> World {
    let mut world = World::live();
    world.mac.languages.replace(vec!["en-ES".into(), "es-ES".into()]);
    world.settings.language = "es".into();
    world.hears().await
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_english_mac_shows_english_and_answers_in_the_language_that_it_hears() {
    let world = speaks_spanish().await;
    pauses(&world).await;
    assert_eq!(world.view().shown_in, ENGLISH);
    assert_eq!(on_the_card(&world), ENGLISH);
    // Nor does it change while they speak.
    words(&world, "user", "Abre las notas de la reunión").await;
    assert_eq!(on_the_card(&world), ENGLISH);

    announce(&world, "q1").await;
    assert_eq!(world.scene().notice.unwrap().1, "Di «cancela» para cancelar");

    let world = speaks_spanish().await;
    let error = json!({"code": "failed", "message": "", "tried": []});
    world.say("error", error).await;
    assert_eq!(world.failure().await, "Eso no ha funcionado");

    let world = speaks_spanish().await;
    world.label("Working").await;
    world.escape(Some(Takeover::Interrupt)).await;
    world.label("Paused").await;
    world.escape(Some(Takeover::StopAll)).await;
    assert_eq!(world.scene().pill, "Parado");

    let world = speaks_spanish().await;
    world.wish(Wish::Live(false)).await;
    let says = world.scene().bubble;
    assert_eq!(says.as_deref(), Some("Muted. Press Control twice to unmute."));
}

/// They said it with the keys held, so the brain alone has heard the words.
#[tokio::test(flavor = "local", start_paused = true)]
async fn an_order_says_what_they_speak_too() {
    let world = World::ready().await;
    let buttons = async || {
        let theirs = json!({"confirm_id": "q1", "summary": "Tick the box", "countdown_s": 180.0, "theirs": true});
        world.say("confirm.request", theirs).await;
        let say = world.scene().answers;
        world.touch(Touch::No).await;
        say
    };
    let begins = async |who: Value, said: &str| {
        let order = json!({"at": 10.0, "said": said, "who": who});
        world.say("order.began", order).await;
    };
    assert_eq!(buttons().await, Some(["Leave it", "Done"]), "nobody knows it yet");
    begins(json!("Claude Code"), "Abre las notas de la reunión").await;
    assert_eq!(buttons().await, Some(["Leave it", "Done"]), "these are not their words");
    begins(Value::Null, "Abre las notas de la reunión").await;
    assert_eq!(buttons().await, Some(["Déjalo", "Ya está"]));
}

/// Another program has asked for it in its own, or they have gone on in another one since.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_stands_beside_a_question_is_in_the_language_of_that() {
    let world = World::ready().await;
    let asks = async |said: &str, language: Option<&str>, kind: Option<&str>| {
        words(&world, "user", said).await;
        let mut question = json!({"confirm_id": "q1", "summary": "Safari", "language": language, "countdown_s": 60.0});
        kind.into_iter().for_each(|kind| question[kind] = json!(true));
        world.say("confirm.request", question).await;
        world.scene()
    };
    let (english, spanish) = ("Open the notes of the meeting", "Abre las notas de la reunión");
    for (said, language, kind, buttons) in [
        (spanish, Some("en"), None, ["No", "Yes"]),
        (english, Some("es"), None, ["No", "Sí"]),
        // Nobody says it.
        (spanish, None, None, ["No", "Sí"]),
        (english, None, None, ["No", "Yes"]),
        (spanish, Some("en"), Some("theirs"), ["Leave it", "Done"]),
        (spanish, Some("en"), Some("pays"), ["cancel", "yes, pay"]),
        (english, Some("es"), Some("pays"), ["cancela", "sí, paga"]),
    ] {
        let scene = asks(said, language, kind).await;
        assert_eq!(scene.answers, Some(buttons), "{said}: {language:?}, {kind:?}");
        world.touch(Touch::No).await;
    }
    for (said, language, how) in [
        (spanish, "en", "Press Esc to cancel"),
        (english, "es", "Pulsa Esc para cancelar"),
    ] {
        let scene = asks(said, Some(language), Some("by_itself")).await;
        assert_eq!(scene.notice.unwrap().1, how);
    }
}

/// They have gone on in the other one by then.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_comes_of_a_payment_is_in_the_language_of_its_card() {
    for (language, said, why, says) in [
        (
            "en",
            "Abre las notas de la reunión",
            "The card was declined.",
            "It was not paid. The card was declined.",
        ),
        (
            "es",
            "Open the notes of the meeting",
            "La tarjeta no tiene saldo.",
            "No se ha pagado. La tarjeta no tiene saldo.",
        ),
    ] {
        let world = World::ready().await;
        let question =
            json!({"confirm_id": "q1", "summary": "41,20 €", "language": language, "countdown_s": 60.0, "pays": true});
        world.say("confirm.request", question).await;
        world.touch(Touch::Yes).await;
        world.say("payment.began", json!({"confirm_id": "q1"})).await;
        words(&world, "user", said).await;
        let ended = json!({"confirm_id": "q1", "ended": "not paid", "why": why});
        world.say("payment.ended", ended).await;
        assert_eq!(world.scene().pill, says);
    }
}

/// Nobody knows whether it was paid. That stands on its card, and before the notice, which is in the
/// language of their windows. The hands let go in a thread of their own, so the clock goes on.
#[tokio::test(flavor = "local")]
async fn who_loses_the_brain_while_it_pays_reads_that_in_the_language_of_each() {
    for said in ["Abre las notas de la reunión", "Open the notes of the meeting"] {
        let world = World::ready().await;
        world.change(|settings| settings.speaks = true).await;
        let question =
            json!({"confirm_id": "q1", "summary": "41,20 €", "language": "es", "countdown_s": 60.0, "pays": true});
        world.say("confirm.request", question).await;
        world.touch(Touch::Yes).await;
        world.say("payment.began", json!({"confirm_id": "q1"})).await;
        words(&world, "user", said).await;
        world.sound.read.take();
        world.brain().refuse("It ran out of memory.");
        world.until(|view| view.problem.is_some()).await;
        assert_eq!(world.sound.read.take(), ["No sé si se ha pagado."], "{said}");
        let notice = world.scene().bubble.unwrap();
        assert!(
            notice.starts_with("I can't tell whether it was paid. Dardo stopped."),
            "{notice}"
        );
    }
}

/// They chose a speech model that has never learned theirs.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_is_told_to_say_what_it_cannot_write_down() {
    let told = async |hears: &[Language]| {
        let world = World::live();
        world.mac.languages.replace(vec!["ja-JP".into(), "en-US".into()]);
        let mut model = speech_model(EAR, true);
        model.hears = hears.into();
        world.brains.speech_models.replace(vec![model]);
        let world = world.hears().await;
        announce(&world, "q1").await;
        world.scene().notice.unwrap().1
    };
    let texts = Tongue::chosen("ja", &[]).texts();
    let [before, after] = texts.meanwhile.say_to_cancel;
    let says = |word: &str| format!("{before}{}{after}", texts.writing.quoted(word));
    assert_eq!(told(&Language::ALL).await, says("キャンセル"));
    assert_eq!(told(&[Language::English, Language::Greek]).await, says("cancel"));
}

/// Many a Mac of somebody who speaks German has its windows in English. They read the card in
/// that, and say what it tells them in German.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_reads_english_and_speaks_german_is_told_german_words_to_say() {
    let mut world = World::live();
    world.mac.languages.replace(vec!["de-DE".into(), "en-DE".into()]);
    world.settings.shown_in = Some("en".into());
    let world = world.hears().await;
    words(&world, "user", "Öffne den Kalender").await;
    announce(&world, "q1").await;
    assert_eq!(world.scene().notice.unwrap().1, "Say “stopp” to cancel");
    assert_eq!(world.view().tongue.other(), Some(Language::German));
}

/// They chose it the last time, and have said nothing since Dardo started again.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_first_card_is_in_the_language_that_they_chose() {
    let mut world = World::live();
    world.mac.languages.replace(vec!["en-US".into()]);
    world.settings.shown_in = Some("es".into());
    let world = world.hears().await;
    announce(&world, "q1").await;
    assert_eq!(world.scene().notice.unwrap().1, "Di «cancela» para cancelar");
}

/// It goes on with what it does, and asks in the new one from then on.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_brain_that_runs_knows_the_language_that_they_choose() {
    let world = World::ready().await;
    for code in ["de", "es", "en"] {
        world
            .change(move |settings| settings.shown_in = Some(code.into()))
            .await;
        let started = world.brains.started();
        let tongue = *started[0].tongue.lock();
        assert_eq!((tongue, started.len()), (world.view().tongue, 1), "{code}");
        assert_eq!(tongue.texts().writing.code, code);
    }
    assert_eq!(world.brain().sessions(), 1);
}

/// It calls a switch as it stands in their menu, whatever they speak.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_brain_that_runs_knows_what_the_windows_are_in() {
    let world = speaks_spanish().await;
    let started = world.brains.started();
    let shown = || *started[0].shown.lock();
    assert_eq!(
        (shown(), started[0].tongue.lock().texts().writing.code),
        (ENGLISH, "es")
    );
    for code in ["es", "de", "en"] {
        world
            .change(move |settings| settings.shown_in = Some(code.into()))
            .await;
        assert_eq!(shown(), Written::of(code), "{code}");
    }
    assert_eq!(world.brains.started().len(), 1);
}

/// They refuse a shortcut that is an order in the language that they speak.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_windows_know_what_they_speak() {
    let world = World::live();
    world.mac.languages.replace(vec!["de-DE".into()]);
    let view = world.hears().await.view();
    assert_eq!(
        (view.shown_in, view.tongue),
        (Written::of("de"), Tongue::chosen("de", &[]))
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn another_language_is_seen_at_once() {
    let world = speaks_spanish().await;
    pauses(&world).await;
    world.lack(Permission::Accessibility, Access::SomeApps);
    world.wish(Wish::SeePermissions).await;
    let problem = || world.view().problem.unwrap().notice.full;
    let shows = async |code: Option<&str>| {
        let chosen = code.map(String::from);
        world.change(move |settings| settings.shown_in = chosen).await;
        world.view().shown_in
    };
    assert!(problem().starts_with("macOS lets Dardo use only the apps you chose"));

    assert_eq!(shows(Some("es")).await, spanish());
    assert!(problem().starts_with("macOS solo deja"), "{}", problem());
    assert_eq!(on_the_card(&world), spanish());

    assert_eq!(shows(None).await, ENGLISH, "as their Mac is");
    assert!(problem().starts_with("macOS lets Dardo"));
    assert_eq!(on_the_card(&world), ENGLISH);
}

/// Before the first word that they say.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_chose_holds_from_the_start() {
    let mut world = World::live();
    (world.settings.welcomed, world.settings.shown_in) = (false, Some("es".into()));
    world.mac.languages.replace(vec!["en-GB".into()]);
    let world = world.hears().await;
    assert_eq!(world.view().shown_in, spanish());
    let steps = || world.scene().first_steps.unwrap().remove(0).0;
    assert_eq!(steps(), "Di «abre Notas»");
    words(&world, "user", "Open the notes of the meeting").await;
    pass(&world, 2).await;
    assert_eq!(steps(), "Di «abre Notas»");
}

/// Of a microphone that is gone, for example.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_waits_for_is_said_in_the_new_one_too() {
    let world = speaks_spanish().await;
    world.sound.tell(Heard::Lost(Lost::NoMicrophone));
    settle().await;
    let waits = || world.view().live_waits.unwrap().short;
    assert_eq!(waits(), "This Mac has no microphone: connect one");
    world.change(|settings| settings.shown_in = Some("es".into())).await;
    assert_eq!(waits(), "Este Mac no tiene micrófono: conecta uno");
}

//! What comes by itself is in the language of their Mac or in the one that they
//! chose, and what answers them in the one that they speak.

use super::updating::{pass, words};
use super::whats_new::pauses;
use super::*;

const ENGLISH: Option<Language> = Some(Language::English);
const SPANISH: Option<Language> = Some(Language::Spanish);

/// The first thing on the card of what is new.
fn first_new(world: &World) -> String {
    world.scene().whats_new.unwrap().remove(0).0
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
    assert_eq!(
        first_new(&world),
        "Hide the arrow beside your mouse: say “open Dardo’s settings”"
    );
    // Nor does it change while they speak.
    words(&world, "user", "Abre las notas de la reunión").await;
    assert_eq!(
        first_new(&world),
        "Hide the arrow beside your mouse: say “open Dardo’s settings”"
    );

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
    assert_eq!(told(&Language::ALL).await, "Say “キャンセル” to cancel");
    assert_eq!(
        told(&[Language::English, Language::Greek]).await,
        "Say “cancel” to cancel"
    );
}

/// They are written in two languages only, and refuse a shortcut that is an order in the
/// one that they speak.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_windows_know_what_they_speak() {
    let world = World::live();
    world.mac.languages.replace(vec!["de-DE".into()]);
    let view = world.hears().await.view();
    assert_eq!((view.shown_in, view.tongue), (ENGLISH, Tongue::Other(Language::German)));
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

    assert_eq!(shows(Some("es")).await, SPANISH);
    assert!(problem().starts_with("macOS solo deja"), "{}", problem());
    assert_eq!(
        first_new(&world),
        "Oculta la flecha junto a tu ratón: di «abre los ajustes de Dardo»"
    );

    assert_eq!(shows(None).await, ENGLISH, "as their Mac is");
    assert!(problem().starts_with("macOS lets Dardo"));
    assert_eq!(
        first_new(&world),
        "Hide the arrow beside your mouse: say “open Dardo’s settings”"
    );
}

/// Before the first word that they say.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_chose_holds_from_the_start() {
    let mut world = World::live();
    (world.settings.welcomed, world.settings.shown_in) = (false, Some("es".into()));
    world.mac.languages.replace(vec!["en-GB".into()]);
    let world = world.hears().await;
    assert_eq!(world.view().shown_in, SPANISH);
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
    world.sound.tell(Heard::Lost(NO_MICROPHONE.into()));
    settle().await;
    let waits = || world.view().live_waits.unwrap().short;
    assert_eq!(waits(), "This Mac has no microphone: connect one");
    world.change(|settings| settings.shown_in = Some("es".into())).await;
    assert_eq!(waits(), "Este Mac no tiene micrófono: conecta uno");
}

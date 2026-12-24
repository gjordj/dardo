//! The user talks, and it is done.

use std::time::Duration;

use freefall_app::Settings;
use freefall_protocol::brain::End;
use tokio::time::Instant;

use super::live::{NOTE, World, lines};

#[tokio::test(flavor = "local", start_paused = true)]
async fn an_order_that_needs_no_model_is_done_once_from_the_words_alone() {
    for (words, does) in [("Baja.", &["scroll"][..]), ("Siguiente pestaña.", &["control", "tab"])] {
        let world = World::new(Settings::default(), "New note", []).await;
        world.reads_notes().await;
        world.says(words).await;
        world.pass(5.0).await;
        assert_eq!(world.did(), does, "{words}");
        assert_eq!(world.orders(), [(words.into(), End::Done)]);
        assert_eq!(world.claude.turns(), 0, "{words}");
    }
}

/// The words are heard while they still come, and are others in the end.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_is_done_as_it_was_heard_in_the_end() {
    for (first, all, does) in [
        ("Baja", "Baja el volumen.", &["volumedown", "volumedown"][..]),
        // Claude has an answer to the first words.
        ("Siguiente pez", "Siguiente pestaña.", &["control", "tab"]),
        ("Baja", "Bájalo a la papelera.", &["click"]),
    ] {
        let clicks = lines(0.1, 0.0, ["click 40 20", "DONE It is there."]);
        let world = World::new(Settings::default(), "New note", [clicks.clone(), clicks]).await;
        world.reads_notes().await;
        world.voice.says(first);
        world.voice.goes_on(all);
        assert_eq!(world.does().await, does, "{all}");
        world.pass(5.0).await;
        assert!(world.did().is_empty(), "{all}: once");
        assert_eq!(world.orders(), [(all.into(), End::Done)]);
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_first_line_is_done_while_claude_writes_the_others() {
    let writes = lines(0.6, 2.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes]).await;
    world.says(NOTE).await;
    let said = Instant::now();
    assert_eq!(world.does().await, ["click"]);
    assert!(said.elapsed() < Duration::from_secs(1), "{:?}", said.elapsed());
    assert_eq!(world.does().await, ["escape"]);
    assert!(!world.says_to_them("It is there."));
    world.comes(|| world.says_to_them("It is there.")).await;
    assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_while_it_works_goes_into_the_same_conversation() {
    const MORE: &str = "Y luego pasa al siguiente campo.";
    let replies = [
        lines(0.6, 2.0, ["click 40 20", "press escape", "DONE It is there."]),
        lines(0.6, 0.1, ["press tab", "DONE Both."]),
    ];
    let world = World::new(Settings::default(), "New note", replies).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.says(MORE).await;
    assert_eq!(
        world.does().await,
        ["tab"],
        "Claude knows what was left, and says it again"
    );
    world.pass(5.0).await;
    assert!(world.did().is_empty(), "nothing twice");
    let told = world.claude.prompt(1);
    assert!(
        told.contains("click 40 20 on \"New note\" (ok)") && told.contains(MORE),
        "{told}"
    );
    assert!(!told.contains("Earlier in this conversation"), "it remembers: {told}");
    assert_eq!(world.orders(), [(MORE.into(), End::Done), (NOTE.into(), End::WentOn)]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn after_a_line_that_fails_claude_looks_again_and_nobody_says_that_it_is_done() {
    let replies = [
        lines(0.6, 0.3, ["open \"Nowhere\"", "press escape", "DONE Abierto."]),
        lines(0.6, 0.3, ["DONE No está en este Mac."]),
    ];
    let world = World::new(Settings::default(), "New note", replies).await;
    world.says("Necesito el programa de las facturas.").await;
    world
        .comes(|| {
            assert!(!world.says_to_them("Abierto."));
            world.says_to_them("No está en este Mac.")
        })
        .await;
    assert!(world.did().is_empty(), "the lines after it are not done");
    let told = world.claude.prompt(1);
    assert!(
        told.contains("open \"Nowhere\" (error") && told.contains("A screenshot"),
        "{told}"
    );
}

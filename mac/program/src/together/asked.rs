//! What cannot be undone waits for a moment, or for a yes, and they say one word.

use std::time::Duration;

use freefall_app::Settings;
use freefall_protocol::brain::End;
use tokio::time::Instant;

use super::world::{World, lines};

const BUTTON: &str = "Delete account";
const SAID: &str = "Pulsa ese botón de ahí.";

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_counts_down_goes_by_itself_and_a_word_stops_or_hurries_it() {
    let countdown = Duration::from_secs(Settings::default().countdown.into());
    for word in [None, Some("Sí."), Some("Cancela.")] {
        let reply = lines(0.6, 0.0, ["click 40 20", "DONE It is gone."]);
        let world = World::new(Settings::default(), BUTTON, [reply]).await;
        world.says(SAID).await;
        world.is_told().await;
        let told = Instant::now();
        if let Some(word) = word {
            world.says(word).await;
        }
        if word == Some("Cancela.") {
            world.ends(1).await;
        } else {
            assert_eq!(world.does().await, ["click"], "{word:?}");
            assert_eq!(
                told.elapsed() < countdown,
                word.is_some(),
                "{word:?}: {:?}",
                told.elapsed()
            );
        }
        world.pass(10.0).await;
        assert!(world.did().is_empty(), "{word:?}");
        let ended = if word == Some("Cancela.") {
            End::ByVoice
        } else {
            End::Done
        };
        assert_eq!(world.orders(), [(SAID.into(), ended)]);
    }
}

fn asks_first() -> Settings {
    Settings {
        ask_first: true,
        ..Settings::default()
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_counts_for_one_line_only() {
    let reply = lines(0.6, 0.0, ["click 40 20", "click 40 20", "DONE It is gone."]);
    let world = World::new(asks_first(), BUTTON, [reply]).await;
    world.says(SAID).await;
    world.is_asked().await;
    world.says("Sí.").await;
    assert_eq!(world.does().await, ["click"]);
    world.is_asked().await;
    world.pass(10.0).await;
    assert!(world.did().is_empty(), "that is the next question");
    world.says("No.").await;
    world.ends(1).await;
    world.pass(10.0).await;
    assert!(world.did().is_empty());
}

/// It may be for somebody else in the room.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_before_there_is_a_question_answers_nothing() {
    let reply = lines(1.0, 0.0, ["click 40 20", "DONE It is gone."]);
    let world = World::new(asks_first(), BUTTON, [reply.clone(), reply]).await;
    world.says(SAID).await;
    world.pass(0.65).await;
    world.says("Sí.").await;
    world.is_asked().await;
    world.pass(5.0).await;
    assert!(world.did().is_empty());
    world.says("Sí.").await;
    assert_eq!(world.does().await, ["click"]);
}

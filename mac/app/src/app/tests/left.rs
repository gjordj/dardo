//! What it heard and left, as they see it beside the arrow.

use super::orders::over;
use super::*;

const SAID: &str = "open the in voice for Ana";
const LEFT: &str = "open the in voice for Ana\nIt was for somebody else";

/// They say it, and it ends so.
async fn is_over(world: &World, said: &str, ended: &str) {
    world.say("live.activity", talks(true)).await;
    world.say("live.activity", talks(false)).await;
    let heard = json!({"role": "user", "text": said, "final": true});
    world.say("live.transcript", heard).await;
    world.say("order.ended", over(20.0, said, ended)).await;
}

fn seen(world: &World) -> Option<String> {
    world.scene().bubble
}

#[tokio::test(flavor = "local")]
async fn they_see_what_it_heard_and_left_and_it_goes_by_itself() {
    let world = World::ready().await;
    world.change(|settings| settings.speaks = true).await;
    is_over(&world, SAID, "silent").await;
    assert_eq!(seen(&world).as_deref(), Some(LEFT));
    assert!(world.sound.read.borrow().is_empty(), "nobody says it aloud");
    after(7.0).await;
    assert_eq!(seen(&world), None);
}

#[tokio::test(flavor = "local")]
async fn what_is_short_or_was_done_is_not_said_to_be_left() {
    let world = World::ready().await;
    for (said, ended) in [("and then she", "silent"), (SAID, "done"), (SAID, "went on")] {
        is_over(&world, said, ended).await;
        assert_eq!(seen(&world).as_deref(), Some(said), "{ended}: their words and no more");
    }
    is_over(&world, SAID, "silent").await;
    assert_eq!(seen(&world).as_deref(), Some(LEFT), "none of those counts as one");
}

#[tokio::test(flavor = "local")]
async fn whoever_talks_with_somebody_else_sees_it_once() {
    const MORE: &str = "and then she said no";
    let world = World::ready().await;
    is_over(&world, SAID, "silent").await;
    assert_eq!(seen(&world).as_deref(), Some(LEFT));
    // Longer than the pause that it takes, and never so long without a word.
    for _ in 0..3 {
        after(200.0).await;
        is_over(&world, MORE, "silent").await;
        assert_eq!(seen(&world).as_deref(), Some(MORE));
    }
    after(301.0).await;
    is_over(&world, SAID, "silent").await;
    assert_eq!(seen(&world).as_deref(), Some(LEFT), "that is about something else");
}

#[tokio::test(flavor = "local")]
async fn what_it_left_takes_the_place_of_nothing_newer() {
    let world = World::ready().await;
    world.say("live.activity", talks(true)).await;
    let more = json!({"role": "user", "text": "scroll down"});
    world.say("live.transcript", more).await;
    world.say("order.ended", over(20.0, SAID, "silent")).await;
    assert_eq!(seen(&world).as_deref(), Some("scroll down"), "they say more");
    world.say("live.activity", talks(false)).await;
    world.say("say", json!({"text": "It is Tuesday."})).await;
    world.say("order.ended", over(21.0, SAID, "silent")).await;
    assert_eq!(seen(&world).as_deref(), Some("It is Tuesday."), "they read that");
    is_over(&world, SAID, "silent").await;
    assert_eq!(seen(&world).as_deref(), Some(LEFT), "they have not seen it yet");
}

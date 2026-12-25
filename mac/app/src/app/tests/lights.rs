//! What its light means, the first time that they see it.

use super::internet::after;
use super::updating::pass;
use super::*;

/// Live hears them, and they know of no light but these.
async fn who_knows(lights: &[Light]) -> World {
    let mut world = World::live();
    world.settings.known_lights = lights.iter().copied().collect();
    world.hears().await
}

/// What it says after so long.
async fn says(world: &World, ms: u64) -> Option<String> {
    sleep(Duration::from_millis(ms)).await;
    settle().await;
    world.scene().bubble
}

/// What the settings file has of it, for the next start.
fn known(world: &World) -> Vec<Light> {
    let settings = Settings::load(&settings_file(&world.places()));
    settings.known_lights.into_iter().collect()
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn lit_means_that_it_hears_them() {
    let world = who_knows(&[]).await;
    assert_eq!(says(&world, 800).await, None);
    assert_eq!(says(&world, 200).await.as_deref(), Some("Lit: I hear you"));
    assert!(known(&world).is_empty(), "they have not read it yet");
    assert_eq!(says(&world, 1500).await.as_deref(), Some("Lit: I hear you"));
    assert_eq!(known(&world), [Light::Hears]);
    for _ in 0..3 {
        assert_eq!(says(&world, 5000).await, None, "once is enough");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_and_what_they_read_come_first() {
    let world = who_knows(&[]).await;
    world.say("say", json!({"text": "It is Tuesday."})).await;
    assert_eq!(says(&world, 3000).await.as_deref(), Some("It is Tuesday."));
    assert_eq!(says(&world, 2500).await.as_deref(), Some("Lit: I hear you"));
    let talks = |is_talking: bool| world.say("live.activity", json!({"who": "user", "active": is_talking}));
    talks(true).await;
    let heard = json!({"role": "user", "text": "Open Notes", "final": false});
    world.say("live.transcript", heard).await;
    assert_eq!(says(&world, 2000).await.as_deref(), Some("Open Notes"));
    assert!(known(&world).is_empty(), "they had no time to read it");
    talks(false).await;
    assert_eq!(says(&world, 2500).await.as_deref(), Some("Lit: I hear you"));
    assert_eq!(known(&world), [Light::Hears]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_says_that_it_thinks_when_that_takes_a_while() {
    let world = who_knows(&[Light::Hears]).await;
    world.label("Thinking").await;
    assert_eq!(says(&world, 800).await, None);
    world.label("Working").await;
    assert_eq!(says(&world, 5000).await, None, "it was over at once");
    world.label("Thinking").await;
    assert_eq!(says(&world, 1000).await.as_deref(), Some("This light: I'm thinking"));
    world.say("say", json!({"text": "Four."})).await;
    assert_eq!(says(&world, 2000).await.as_deref(), Some("Four."));
    world.label("Listening").await;
    assert_eq!(known(&world), [Light::Hears], "nobody could read it");

    world.label("Thinking").await;
    assert_eq!(says(&world, 4000).await.as_deref(), Some("This light: I'm thinking"));
    assert_eq!(known(&world), [Light::Hears, Light::Thinks]);
    world.label("Listening").await;
    world.label("Thinking").await;
    assert_eq!(says(&world, 5000).await, None);
}

/// In a conversation the label rests all the while.
#[tokio::test(flavor = "local", start_paused = true)]
async fn it_says_so_too_when_it_thinks_about_what_they_said() {
    let world = who_knows(&[Light::Hears]).await;
    world.thinks(true).await;
    assert_eq!(says(&world, 800).await, None);
    world.thinks(false).await;
    assert_eq!(says(&world, 5000).await, None, "it was over at once");
    world.say("say", json!({"text": "Four."})).await;
    world.thinks(true).await;
    assert_eq!(
        says(&world, 2000).await.as_deref(),
        Some("Four."),
        "they read that first"
    );
    assert_eq!(says(&world, 5000).await.as_deref(), Some("This light: I'm thinking"));
    assert_eq!(known(&world), [Light::Hears, Light::Thinks]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn muted_and_without_internet_it_says_so_with_its_light() {
    let world = who_knows(&[Light::Hears, Light::Thinks]).await;
    for says in [
        "Dim: I'm muted. Press Control twice to talk.",
        "Muted. Press Control twice to unmute.",
    ] {
        world.wish(Wish::Live(false)).await;
        assert_eq!(world.scene().bubble.as_deref(), Some(says));
        world.wish(Wish::Live(true)).await;
        world.speak(&[1]).await;
    }
    for says in [
        "Red wifi: no internet. I'll go on when it's back.",
        "No internet. I'll go on when it's back.",
    ] {
        world.internet(false).await;
        after(&world, 2100).await;
        assert_eq!(world.scene().pill, says);
        world.internet(true).await;
    }
    assert_eq!(known(&world).len(), 4);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_speaks_of_its_light_as_their_mac_does_whatever_they_speak() {
    let world = who_knows(&[Light::Hears]).await;
    let heard = json!({"role": "user", "text": "¿Qué hora es?", "final": true});
    world.say("live.transcript", heard).await;
    world.label("Thinking").await;
    assert_eq!(says(&world, 1000).await.as_deref(), Some("This light: I'm thinking"));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_has_the_arrow_only_when_it_is_called_hears_of_no_light_at_rest() {
    let mut world = World::live();
    (world.settings.companion, world.settings.known_lights) = (false, BTreeSet::new());
    let world = world.hears().await;
    pass(&world, 5).await;
    assert!(world.scene().is_hidden, "there is nothing to explain");
    world.label("Thinking").await;
    assert_eq!(says(&world, 4000).await.as_deref(), Some("This light: I'm thinking"));
    assert_eq!(known(&world), [Light::Thinks], "they may want to see the other one day");
}

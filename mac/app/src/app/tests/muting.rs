//! They mute it while it does something for them, or in the middle of what they
//! say.

use dardo_protocol::Label;

use super::diary::control_twice;
use super::updating::{talks, words};
use super::*;

/// They asked for something, and it is at it.
async fn at_work() -> World {
    let world = World::hearing().await;
    talks(&world, true).await;
    talks(&world, false).await;
    words(&world, "user", "Open Notes and write to Ana").await;
    world.label("Working").await;
    world.brain().voice();
    world
}

fn is_silence(sound: &[i16]) -> bool {
    !sound.is_empty() && sound.iter().all(|sample| *sample == 0)
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_said_before_a_mute_is_still_done() {
    for is_said in [true, false] {
        let world = World::hearing().await;
        talks(&world, true).await;
        if is_said {
            talks(&world, false).await;
        }
        world.brain().voice();
        control_twice(&world).await;
        assert!(!world.sound.is_open(), "nobody hears them from that moment on");
        assert!(is_silence(&world.brain().voice()), "and what they said has an end");
        if !is_said {
            talks(&world, false).await;
        }
        words(&world, "user", "Open Notes").await;
        world.label("Working").await;
        let view = world.view();
        assert_eq!((view.talk, view.settings.live), (Talk::Off, false), "it is muted");
        world.label("Listening").await;
        assert!(world.brain().heard().is_empty(), "it thinks between two steps");
        words(&world, "agent", "").await;
        assert!(
            matches!(world.brain().heard()[..], [ClientEvent::LiveStop]),
            "it is through"
        );
    }
}

/// They see that they have muted it. What they asked for goes on, and that they see once it acts.
#[tokio::test(flavor = "local", start_paused = true)]
async fn it_shows_that_it_thinks_until_they_mute_it() {
    let world = World::hearing().await;
    let shows = |status: Status, pill: &str| {
        assert_eq!((world.view().status(), &*world.scene().pill), (status, pill));
    };
    talks(&world, true).await;
    talks(&world, false).await;
    words(&world, "user", "Open Notes").await;
    shows(Status::Listening, "Listening");
    world.thinks(true).await;
    shows(Status::Thinking, "Thinking");
    assert_eq!(world.view().doing, Some(Label::Listening), "nothing acts");
    control_twice(&world).await;
    shows(Status::Ready, "");
    world.label("Working").await;
    shows(Status::Working, "Working");
    world.thinks(true).await;
    shows(Status::Ready, "");
    control_twice(&world).await;
    world.speak(&[7]).await;
    shows(Status::Thinking, "Thinking");
}

/// However long that takes, as long as it goes on with it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_long_work_goes_on_unheard_to_its_end() {
    let world = at_work().await;
    control_twice(&world).await;
    for _ in 0..5 {
        sleep(Duration::from_secs(40)).await;
        world.label("Listening").await;
        sleep(Duration::from_secs(5)).await;
        world.label("Working").await;
    }
    world.label("Listening").await;
    assert!(world.brain().heard().is_empty(), "it thinks of the next step");
    words(&world, "agent", "").await;
    assert!(matches!(world.brain().heard()[..], [ClientEvent::LiveStop]));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_unmutes_it_meanwhile_can_say_more_of_that() {
    let world = at_work().await;
    control_twice(&world).await;
    world.brain().voice();
    control_twice(&world).await;
    world.speak(&[7]).await;
    assert_eq!(world.brain().voice(), [7]);
    assert!(world.brain().heard().is_empty(), "it is the same conversation");
    assert!(world.sound.is_open() && matches!(world.view().talk, Talk::Live { .. }));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_holds_the_keys_meanwhile_is_heard_for_so_long() {
    let world = at_work().await;
    control_twice(&world).await;
    world.brain().voice();
    world.wish(Wish::Talk(true)).await;
    world.speak(&[7]).await;
    assert_eq!((world.brain().voice(), world.view().talk), (vec![7], Talk::Held));
    world.let_go().await;
    assert!(!world.sound.is_open() && is_silence(&world.brain().voice()));
    assert_eq!((world.view().talk, world.view().settings.live), (Talk::Off, false));
    assert!(
        world.brain().heard().is_empty(),
        "it is the same conversation, and goes on"
    );
}

/// The one ends what it does, and the other what they were saying.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_word_itself_and_esc_end_it_at_once() {
    for by_esc in [false, true] {
        let world = World::hearing().await;
        talks(&world, true).await;
        world.brain().voice();
        if by_esc {
            world.mac.touch(Takeover::Escape);
            world.mac.touch(Takeover::StopAll);
            settle().await;
        } else {
            talks(&world, false).await;
            let muted = json!({"on": false, "muted": true});
            world.say("live.state", muted).await;
        }
        let heard = world.brain().heard();
        assert!(matches!(heard.last(), Some(ClientEvent::LiveStop)), "{heard:?}");
        assert!(world.brain().voice().is_empty(), "by Esc: {by_esc}");
        assert_eq!((world.view().talk, world.sound.is_open()), (Talk::Off, false));
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_is_not_heard_is_told_of_a_key() {
    for is_muted in [false, true] {
        let world = at_work().await;
        if is_muted {
            control_twice(&world).await;
        }
        let about = json!({"confirm_id": "q1", "summary": "Press Send", "countdown_s": 60.0, "by_itself": true});
        world.say("confirm.request", about).await;
        let (_, how) = world.scene().notice.unwrap();
        let expected = ["Say “cancel” to cancel", "Press Esc to cancel"][usize::from(is_muted)];
        assert_eq!(how, expected);
    }
}

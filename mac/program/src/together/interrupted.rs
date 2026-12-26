//! Something breaks off what is under way, or comes in between: the user, the microphone, a call, Claude, the connection
//! or the internet. Whatever was done is not done again.

use dardo_app::{Settings, Talk, Wish};
use dardo_hands::Input;
use dardo_kernel::ModelError;
use dardo_kernel::testing::Reply;
use dardo_language::Written;
use dardo_protocol::Mode;
use dardo_protocol::brain::End;
use dardo_update::Update;
use dardo_update::testing::release;

use super::world::{NOTE, World, lines};

const NEXT: &str = "Pasa al siguiente campo.";

fn next() -> Reply {
    lines(0.6, 0.1, ["press tab", "DONE Again."])
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_word_stops_whatever_it_does() {
    for (what, button, ask_first) in [
        ("it works", "New note", false),
        ("it counts down", "Delete account", false),
        ("it asks", "Delete account", true),
    ] {
        let settings = Settings {
            ask_first,
            ..Settings::default()
        };
        let writes = lines(
            0.6,
            1.5,
            ["click 40 20", "press escape", "press enter", "DONE It is there."],
        );
        let world = World::new(settings, button, [writes, next()]).await;
        world.says(NOTE).await;
        world.pass(1.4).await;
        world.did();
        world.says("Para.").await;
        world.pass(0.6).await;
        let seen = world.scene.borrow().read(super::now());
        assert_eq!((seen.asks, seen.notice), (None, None), "{what}");
        assert_eq!(world.orders(), [(NOTE.into(), End::ByVoice)], "{what}");
        world.pass(10.0).await;
        assert!(world.did().is_empty(), "{what}");
        assert_eq!(world.model.turns(), 1, "{what}");
        // It listens on.
        world.says(NEXT).await;
        assert_eq!(world.does().await, ["tab"], "{what}");
    }
}

/// It goes on while they talk of something else, so nothing but a stop ends it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_word_stops_a_job_beside_the_conversation() {
    let hands_over = lines(0.6, 0.0, ["delegate \"write a new note\"", "DONE Voy."]);
    let writes = lines(0.6, 4.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [hands_over, writes, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.says("Para.").await;
    world.pass(10.0).await;
    assert!(world.did().is_empty());
    assert_eq!(world.orders(), [(NOTE.into(), End::ByVoice)]);
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_word_stops_the_hands_in_the_middle_of_a_drag() {
    let drags = lines(0.6, 0.0, ["drag 20 50 180 55", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [drags]).await;
    let go_on = world.stands_still_in_a_drag(NOTE).await;
    world.says("Para.").await;
    world.ends(1).await;
    drop(go_on);
    world.hands_are_through().await;
    let sent = world.mac.sent.sent();
    let last = sent.last().map(|(input, _)| input);
    // From 40 to 360.
    assert!(
        matches!(last, Some(Input::Up { at, .. }) if at.x < 300.0),
        "the button is up again, on the way: {last:?}"
    );
    assert_eq!(world.orders(), [(NOTE.into(), End::ByVoice)]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_said_before_a_mute_is_done_and_afterwards_it_hears_again() {
    // Before they have said it all, right after it, and while it works.
    for muted_at in [1.4, 1.52, 3.0] {
        let writes = lines(0.6, 1.0, ["click 40 20", "press escape", "DONE It is there."]);
        let world = World::new(Settings::default(), "New note", [writes, next()]).await;
        world.voice.says(NOTE);
        world.pass(muted_at).await;
        world.control_twice();
        world.ends(1).await;
        assert_eq!(world.did(), ["click", "escape"], "muted at {muted_at}");
        assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
        world.says("Baja.").await;
        world.pass(5.0).await;
        assert!(world.did().is_empty(), "nobody hears them");
        world.control_twice();
        world.hears_them().await;
        world.says(NEXT).await;
        assert_eq!(world.does().await, ["tab"], "muted at {muted_at}");
        let told = world.model.prompt(1);
        let is_told = |what: &str| told.contains(what);
        assert!(
            is_told(NOTE) && is_told("press escape") && is_told(NEXT),
            "it knows what went before: {told}"
        );
        world.pass(5.0).await;
        assert!(world.did().is_empty());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_delete_while_it_is_muted_it_does_not_know_afterwards() {
    let writes = lines(0.6, 0.1, ["click 40 20", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes, next()]).await;
    world.says(NOTE).await;
    world.ends(1).await;
    world.control_twice();
    world.until(|view| view.talk == Talk::Off).await;
    world.wishes.send(Wish::Forget).unwrap();
    world.pass(1.0).await;
    world.control_twice();
    world.hears_them().await;
    world.did();
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
    assert!(!world.model.prompt(1).contains(NOTE));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_said_counts_when_the_microphone_goes_away() {
    let reply = lines(0.6, 0.1, ["click 40 20", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [reply]).await;
    world.voice.says(NOTE);
    world.pass(1.4).await;
    world.voice.is_lost.set(true);
    assert_eq!(world.does().await, ["click"]);
    world.ends(1).await;
    // Nobody waits for the end of what they said any more, or an update would.
    world.updates.tell(Update::Coming(release("1.2.4")));
    world.comes(|| world.updates.installs.get() == 1).await;
    assert!(world.did().is_empty());
}

/// What they asked for may have begun the call.
#[tokio::test(flavor = "local", start_paused = true)]
async fn on_a_call_it_goes_on_with_what_they_asked_for_and_hears_nothing_of_the_call() {
    let writes = lines(0.6, 2.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.sound.others_are(&["Zoom"]);
    world.until(|view| matches!(view.talk, Talk::Waits(_))).await;
    assert!(!world.sound.is_open());
    assert_eq!(world.does().await, ["escape"]);
    world.ends(1).await;
    world.says("Baja el volumen.").await;
    world.pass(5.0).await;
    assert!(world.did().is_empty(), "they said it to somebody else");
    assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
    world.sound.others_are(&[]);
    world.hears_them().await;
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
    world.pass(5.0).await;
    assert!(world.did().is_empty());
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn without_internet_it_stops_and_goes_on_from_there_once_it_is_back() {
    let writes = lines(0.6, 4.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.mac.online(false);
    world.sees(|read| read.is_offline).await;
    world.pass(60.0).await;
    assert!(world.did().is_empty());
    assert_eq!(world.model.turns(), 1, "nobody asks it meanwhile");
    world.mac.online(true);
    world.sees(|read| !read.is_offline).await;
    assert_eq!(world.does().await, ["tab"]);
    world.pass(5.0).await;
    assert!(world.did().is_empty());
    let told = world.model.prompt(1);
    assert!(
        told.contains("click 40 20 on \"New note\" (ok)") && told.contains("your reply broke off"),
        "{told}"
    );
    assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
}

/// They hear that it waits. What needs no model does not.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_ask_for_without_internet_is_done_once_it_is_back() {
    let reply = lines(0.6, 0.1, ["click 40 20", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [reply]).await;
    world.mac.online(false);
    world.says(NOTE).await;
    let waits = ["en", "es"].map(|code| Written::of(code).unwrap().texts().meanwhile.offline);
    world.comes(|| waits.iter().any(|says| world.says_to_them(says))).await;
    world.says("Baja el volumen.").await;
    assert_eq!(world.does().await, ["volumedown", "volumedown"]);
    world.pass(60.0).await;
    assert!(world.did().is_empty());
    assert_eq!(world.model.turns(), 0);
    world.mac.online(true);
    assert_eq!(world.does().await, ["click"]);
    world.comes(|| world.says_to_them("It is there.")).await;
    world.pass(5.0).await;
    assert!(world.did().is_empty());
    let told = world.model.prompt(0);
    assert!(told.contains(NOTE), "{told}");
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_the_network_broke_off_goes_on_and_nothing_is_done_twice() {
    let broken = Reply {
        error: Some(ModelError::network("the connection was lost")),
        ..lines(0.6, 0.1, ["click 40 20"])
    };
    let world = World::new(Settings::default(), "New note", [broken, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    assert_eq!(world.does().await, ["tab"]);
    world.pass(5.0).await;
    assert!(world.did().is_empty());
    let told = world.model.prompt(1);
    assert!(
        told.contains("click 40 20 on \"New note\" (ok)") && told.contains("your reply broke off"),
        "{told}"
    );
    assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn when_claude_code_ends_the_next_one_knows_what_was_before() {
    let ends = Reply {
        error: Some(ModelError::other("Claude Code ended without an answer")),
        ..lines(0.6, 0.1, ["click 40 20"])
    };
    let world = World::new(Settings::default(), "New note", [ends, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.ends(1).await;
    assert_eq!(world.orders(), [(NOTE.into(), End::Failed)]);
    // A new process remembers nothing.
    world.model.forgot.set(true);
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
    world.pass(5.0).await;
    assert!(world.did().is_empty());
    let told = world.model.prompt(1);
    assert!(
        told.contains("Earlier in this conversation") && told.contains("click 40 20 on \"New note\" (ok)"),
        "{told}"
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn when_the_brain_ends_there_is_another_and_nothing_is_done_twice() {
    let writes = lines(0.6, 2.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    world.breaks.notify_waiters();
    world.sees(|read| read.pill.ends_with("stopped")).await;
    world.hears_them().await;
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
    world.pass(60.0).await;
    assert!(world.did().is_empty(), "what the first one was at ends with it");
    assert_eq!(world.model.turns(), 2);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_under_way_goes_on_behind_their_windows_once_they_want_that() {
    let writes = lines(
        0.6,
        2.0,
        ["click 40 20", "press escape", "press tab", "DONE It is there."],
    );
    let world = World::new(Settings::default(), "New note", [writes]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    let change = Wish::Change(Box::new(|settings| settings.mode = Mode::Background));
    world.wishes.send(change).unwrap();
    assert_eq!(world.does().await, ["escape"]);
    assert_eq!(world.does().await, ["tab"]);
    world.ends(1).await;
    assert_eq!(world.orders(), [(NOTE.into(), End::Done)]);
    assert_eq!(world.model.turns(), 1);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn after_a_change_that_takes_another_session_it_does_the_next_thing_and_nothing_of_before() {
    let writes = lines(0.6, 2.0, ["click 40 20", "press escape", "DONE It is there."]);
    let world = World::new(Settings::default(), "New note", [writes, next()]).await;
    world.says(NOTE).await;
    assert_eq!(world.does().await, ["click"]);
    let change = Wish::Change(Box::new(|settings| settings.drawings_seen = false));
    world.wishes.send(change).unwrap();
    world.pass(0.1).await;
    world.hears_them().await;
    world.says(NEXT).await;
    assert_eq!(world.does().await, ["tab"]);
    world.pass(60.0).await;
    assert!(world.did().is_empty());
    assert_eq!(world.model.turns(), 2);
}

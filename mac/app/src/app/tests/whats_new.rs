//! What a newer version brings, for who was here before it.

use dardo_system::Desk;

use super::orders::{over, record};
use super::updating::{pass, words};
use super::*;
use crate::app::whats_new::ALL_OF_IT;

const SAYS: [&str; 5] = [
    "Say “what’s new?” to see this again",
    "Let Claude Code use Dardo: say “open Dardo’s settings”",
    "Say “put milk on my list”, and later “what’s on my list?”",
    "Hide the arrow beside your mouse: say “open Dardo’s settings”",
    "Say “press Save”: the button is pressed at once",
];

type Tries = Option<Vec<(String, bool)>>;

/// What they can do, and whether they have. `None`: they see nothing of it.
fn tries(world: &World) -> Tries {
    world.scene().whats_new
}

fn all(tried: [bool; 5]) -> Tries {
    Some(SAYS.map(String::from).into_iter().zip(tried).collect())
}

/// How much of all that was ever new is nothing new to them the next time.
fn known(world: &World) -> usize {
    Settings::load(&settings_file(&world.places())).known_news
}

/// They asked for something, and these lines were run for it.
fn pressed(lines: &[&str], how: &str) -> Value {
    let did: Vec<Value> = lines
        .iter()
        .map(|line| json!({"line": line, "how": how, "after_ms": 400}))
        .collect();
    merged(over(20.0, "press Save", "done"), &json!({"did": did}))
}

fn merged(mut one: Value, more: &Value) -> Value {
    for (key, value) in more.as_object().unwrap() {
        one[key] = value.clone();
    }
    one
}

/// They look around, and press nothing for so long that they are not in the
/// middle of anything.
async fn pauses(world: &World) {
    pass(world, 2).await;
    let pointer = world.mac.desk.pointer();
    world.mac.desk.point(pointer.moved(1.0, 0.0));
    pass(world, 5).await;
}

/// They pause, and there it is.
async fn there() -> World {
    let world = World::hearing().await;
    pauses(&world).await;
    assert_eq!(tries(&world), all([false; 5]));
    world
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_comes_when_they_pause_and_stays_for_as_long_as_it_takes_to_read_it() {
    let world = World::hearing().await;
    pass(&world, 100).await;
    assert_eq!(tries(&world), None, "nobody is there");
    for _ in 0..10 {
        world.mac.desk.touch();
        pass(&world, 2).await;
        assert_eq!(tries(&world), None, "they type");
    }
    pass(&world, 2).await;
    assert_eq!((tries(&world), known(&world)), (all([false; 5]), 0));
    pass(&world, 50).await;
    assert_eq!((tries(&world), known(&world)), (all([false; 5]), 0));
    pass(&world, 15).await;
    assert_eq!((tries(&world), known(&world)), (None, ALL_OF_IT));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_try_is_crossed_off_and_with_all_of_it_the_card_goes() {
    let world = there().await;
    assert!(world.line("open \"Dardo news\"").await);
    assert_eq!(tries(&world), all([true, false, false, false, false]));
    world.change(|settings| settings.programs_ask = true).await;
    assert_eq!(tries(&world), all([true, true, false, false, false]));
    world.brains.started()[0].to_do.change(|all| all.push("Milk".into()));
    world.say("say", json!({"text": "It is on your list."})).await;
    assert_eq!(tries(&world), all([true, true, true, false, false]));
    world.change(|settings| settings.companion = false).await;
    assert_eq!(tries(&world), all([true, true, true, true, false]));
    world.say("order.ended", pressed(&["click 812 440"], "ok")).await;
    assert_eq!((tries(&world), known(&world)), (all([true; 5]), 0));
    pass(&world, 6).await;
    assert_eq!((tries(&world), known(&world)), (None, ALL_OF_IT));
}

/// A model may click for much else that they ask for.
#[tokio::test(flavor = "local", start_paused = true)]
async fn only_one_click_that_was_all_of_it_is_a_button_that_they_named() {
    let world = there().await;
    let another = json!({"who": "Claude Code"});
    for (over, why) in [
        (pressed(&["click 812 440", "answer"], "ok"), "it said something too"),
        (pressed(&["press cmd+s"], "ok"), "a key is no button"),
        (pressed(&["click 812 440"], "nothing changed"), "it did nothing"),
        (
            merged(pressed(&["click 812 440"], "ok"), &another),
            "a program wanted it",
        ),
    ] {
        world.say("order.ended", over).await;
        assert_eq!(tries(&world), all([false; 5]), "{why}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_knew_before_it_came_is_not_on_it() {
    let world = World::hearing().await;
    world.say("order.ended", pressed(&["click 812 440"], "ok")).await;
    pass(&world, 20).await;
    pauses(&world).await;
    let [one, two, three, four, _] = SAYS.map(|says| (says.to_owned(), false));
    assert_eq!(tries(&world), Some(vec![one, two, three, four]));

    // They have seen all but the last one.
    let mut world = World::live();
    world.settings.known_news = ALL_OF_IT - 1;
    let world = world.hears().await;
    pauses(&world).await;
    assert_eq!(tries(&world), Some(vec![(SAYS[4].to_owned(), false)]));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_breaks_into_nothing() {
    type Way = fn(&World);
    const ALL: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);
    let ways: [(&str, Way, Way); 4] = [
        (
            "they are not there",
            |world| world.mac.locked.set(true),
            |world| world.mac.locked.set(false),
        ),
        (
            "they watch a film",
            |world| world.mac.desk.open_window(1, EDITOR, ALL),
            |world| world.mac.desk.close_window(1),
        ),
        (
            "it works for them",
            |world| {
                world.brain().say("computer.label.updated", json!({"label": "Working"}));
            },
            |world| {
                world
                    .brain()
                    .say("computer.label.updated", json!({"label": "Listening"}));
            },
        ),
        (
            "they read something",
            |world| world.brain().say("say", json!({"text": "It is Tuesday. ".repeat(20)})),
            |world| world.brain().say("computer.commands", clear()),
        ),
    ];
    for (why, begins, ends) in ways {
        let world = World::hearing().await;
        begins(&world);
        settle().await;
        pauses(&world).await;
        assert_eq!(tries(&world), None, "{why}");
        ends(&world);
        settle().await;
        pauses(&world).await;
        assert_eq!(tries(&world), all([false; 5]), "{why}: it is over");
    }
}

fn clear() -> Value {
    json!({"cmds": [{"cmd_id": "c1", "line": "clear", "frame_seq": 1}]})
}

/// It would be of no use before somebody hears them.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_has_muted_it_sees_which_keys_they_need() {
    let mut world = World::live();
    world.start();
    world.until(|view| view.doing.is_some()).await;
    settle().await;
    assert!(!world.scene().is_offline);
    world.mac.desk.point(Point::new(5.0, 5.0));
    sleep(Duration::from_secs(5)).await;
    assert_eq!(tries(&world), None, "nobody hears them yet");

    let world = there().await;
    assert_eq!(world.scene().talk, None);
    world.wish(Wish::Live(false)).await;
    assert_eq!(world.scene().talk.as_deref(), Some("Press Control twice to talk"));
    world.wish(Wish::Live(true)).await;
    world.speak(&[1]).await;
    lives(&world).await;
    assert_eq!((world.scene().talk, tries(&world)), (None, all([false; 5])));

    let mut world = World::new();
    world.start();
    world.until(|view| view.doing.is_some()).await;
    let theirs = TalkKey::Keys("option+cmd+k".parse().unwrap());
    world.wish(Wish::TalkKeys(Ok(theirs))).await;
    pauses(&world).await;
    assert_eq!(world.scene().talk.as_deref(), Some("Press ⌥⌘K to talk"));
}

/// Also with nothing on it that they do not know.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_can_ask_for_it() {
    let mut world = World::live();
    world.settings.known_news = ALL_OF_IT;
    let world = world.hears().await;
    assert!(world.line("open \"Dardo news\"").await);
    assert_eq!(
        tries(&world),
        all([true, false, false, false, false]),
        "it waits for nothing"
    );
    pass(&world, 30).await;
    assert!(world.line("open \"Dardo news\"").await);
    assert_eq!(
        tries(&world),
        all([true, false, false, false, false]),
        "it is the same one"
    );
    world.touch(Touch::DismissWhatsNew).await;
    assert!(world.line("open \"Dardo news\"").await);
    assert_eq!(
        tries(&world),
        all([true, false, false, false, false]),
        "they want to see it once more"
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_has_closed_it_does_not_see_it_again() {
    let world = there().await;
    world.touch(Touch::DismissWhatsNew).await;
    assert_eq!((tries(&world), known(&world)), (None, ALL_OF_IT));
    let world = there().await;
    world.say("computer.commands", clear()).await;
    assert_eq!((tries(&world), known(&world)), (None, ALL_OF_IT), "they said so");
    // It may have been for something else.
    let world = there().await;
    world.escape(None).await;
    assert_eq!((tries(&world), known(&world)), (None, 0));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_knows_all_of_it_sees_nothing() {
    for (welcomed, known_news) in [(true, ALL_OF_IT), (true, 900), (false, 0)] {
        let mut world = World::live();
        (world.settings.welcomed, world.settings.known_news) = (welcomed, known_news);
        let world = world.hears().await;
        pauses(&world).await;
        assert_eq!(tries(&world), None, "{welcomed} {known_news}");
    }
}

/// All the same what an app of that name would do.
#[tokio::test(flavor = "local", start_paused = true)]
async fn it_is_in_the_language_that_they_usually_talk() {
    let asked = ["Abre las notas de la reunión", "Envía esto a Ana", "Close this tab"];
    for has_a_record in [false, true] {
        let mut world = World::new();
        if has_a_record {
            world.settings.record = true;
            record(&world, None, &asked);
            // The words of a program are not theirs.
            record(
                &world,
                Some("Claude Code"),
                &["Open the notes of the meeting and send them to the team"; 5],
            );
        } else {
            world.start();
            world.until(|view| view.doing.is_some()).await;
            for (id, title) in (1..).zip(asked) {
                world.task(id, "active", title).await;
                world.task(id, "done", title).await;
            }
            world.running = None;
        }
        world.settings.live = true;
        world.start();
        world.until(|view| view.doing.is_some()).await;
        world.until(|view| view.orders.is_empty() != has_a_record).await;
        settle().await;
        world.speak(&[1]).await;
        lives(&world).await;
        pauses(&world).await;
        let first = tries(&world).unwrap().remove(0);
        let in_spanish = "Di «¿qué hay de nuevo?» para volver a ver esto";
        assert_eq!(first, (in_spanish.into(), false));
        words(&world, "user", "What is the time in the office?").await;
        assert_eq!(tries(&world).unwrap().remove(0), first, "it is one card to its end");
    }
}

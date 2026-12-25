//! What only the user can do: nobody asks a model until they have, and the rest goes on by
//! itself.

use super::*;
use crate::desk::Desk;

const TICK_IT: &str = "theirs 110 60 \"Tick the box\"\nclick 205 105\nDONE Sent.";
/// The tick in the box, a panel elsewhere, and one over the button that comes next.
const TICK: Area = area(106, 56, 8);
const PANEL: Area = area(20, 150, 40);
const OVER_THE_BUTTON: Area = area(195, 95, 40);

const fn area(x: i64, y: i64, side: i64) -> Area {
    Area { x, y, w: side, h: side }
}

fn robot(is_on: bool) -> Element {
    Element {
        role: "AXCheckBox".into(),
        title: "I'm not a robot".into(),
        value: i32::from(is_on).to_string(),
        area: area(100, 50, 20),
        ..Element::default()
    }
}

/// A form whose box the app lists, or one that it says nothing of.
fn form(is_listed: bool) -> World {
    let world = World::new();
    if is_listed {
        world.desk.shows([robot(false)]);
    }
    world
}

/// What becomes of these replies when the screen shows these marks after three seconds, with
/// the box ticked where the app lists it.
async fn done(world: &World, replies: &[&str], marks: &[Area]) -> Rc<ScriptedModel> {
    let model = ScriptedModel::new(replies.iter().copied());
    let is_listed = world.desk.elements().await.is_some();
    let ticks = async {
        sleep(Duration::from_secs(3)).await;
        if is_listed {
            world.desk.shows([robot(true)]);
        }
        world.ring.push(marked(world.clock.now(), marks));
    };
    join(answer(world, &model, "fill it in and send it", true), ticks).await;
    model
}

fn theirs(world: &World) -> Vec<(String, Option<Point>)> {
    world.desk.theirs.borrow().clone()
}

#[tokio::test(start_paused = true)]
async fn it_goes_on_by_itself_once_they_have_ticked_it() {
    let (world, start) = (form(true), Instant::now());
    let model = done(&world, &[TICK_IT], &[TICK]).await;
    assert_eq!(theirs(&world), [("Tick the box".into(), Some((110, 60)))]);
    assert_eq!(*world.desk.lines.borrow(), ["click 205 105"], "it never clicks the box");
    assert_eq!(*world.desk.news.borrow(), [says("Sent.")]);
    assert_eq!(model.turns(), 1, "nobody has to ask it again");
    assert!(
        (3700..4000).contains(&start.elapsed().as_millis()),
        "{:?}",
        start.elapsed()
    );
}

/// By its words, or by a word of theirs alone.
#[tokio::test(start_paused = true)]
async fn its_place_is_told_as_in_any_line() {
    let world = form(true);
    let named = TICK_IT.replace("110 60", "@\"I'm not a robot\"");
    done(&world, &[&named], &[TICK]).await;
    assert_eq!(theirs(&world), [("Tick the box".into(), Some((110, 60)))]);
    assert_eq!(*world.desk.lines.borrow(), ["click 205 105"]);
    let world = form(true);
    let model = done(
        &world,
        &["theirs @\"Captcha\" \"Tick the box\"\nclick 205 105", "DONE"],
        &[],
    )
    .await;
    assert!(theirs(&world).is_empty() && world.desk.lines.borrow().is_empty());
    let told = model.prompt(1);
    assert!(
        told.contains("\nclick 205 105 (not run: the one before it did not finish)\n"),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn nobody_waits_longer_than_three_minutes() {
    let (world, start) = (form(true), Instant::now());
    let model = ScriptedModel::new([TICK_IT, "DONE Say “done” when it is ticked."]);
    answer(&world, &model, "fill it in and send it", true).await;
    let told = model.prompt(1);
    let came = "[what came of your commands]\n\
                theirs 110 60 \"Tick the box\" (not yet: nobody has done it)\n\
                click 205 105 (not run: the one before it did not finish)\n";
    assert!(told.starts_with(came), "{told}");
    assert!((180..185).contains(&start.elapsed().as_secs()), "{:?}", start.elapsed());
    assert!(world.desk.lines.borrow().is_empty(), "nothing is sent");
    assert!(world.desk.question().is_none(), "the card is gone");
    assert_eq!(*world.desk.news.borrow(), [says("Say “done” when it is ticked.")]);
}

/// The app lists no box. What stands there now can be a tick, or an error.
#[tokio::test(start_paused = true)]
async fn what_nobody_can_read_is_looked_at_before_anything_is_sent() {
    let world = form(false);
    let model = done(&world, &[TICK_IT, "click 205 106\nDONE Sent."], &[TICK]).await;
    let told = model.prompt(1);
    let came = "theirs 110 60 \"Tick the box\" (ok, that place shows something else now: look whether they did it)\n";
    assert!(told.contains(came) && told.ends_with(LOOK), "{told}");
    assert_eq!(*world.desk.lines.borrow(), ["click 205 106"]);
}

/// It was their screen for a while.
#[tokio::test(start_paused = true)]
async fn what_comes_next_is_looked_at_again_when_it_shows_something_else() {
    let world = form(true);
    let model = done(&world, &[TICK_IT, "click 9 9\nDONE"], &[TICK, OVER_THE_BUTTON]).await;
    let told = model.prompt(1);
    assert!(
        told.contains("theirs 110 60 \"Tick the box\" (ok, they did it)\n"),
        "{told}"
    );
    assert!(told.contains("the screen changed after that screenshot"), "{told}");
    assert_eq!(*world.desk.lines.borrow(), ["click 9 9"]);
    let world = form(true);
    done(&world, &[TICK_IT], &[TICK, PANEL]).await;
    assert_eq!(*world.desk.lines.borrow(), ["click 205 105"], "it is elsewhere");
}

/// They would be shown something else there.
#[tokio::test(start_paused = true)]
async fn its_place_is_looked_at_again_before_they_see_it() {
    let world = form(true);
    let slow = Script {
        before_first: Duration::from_millis(30),
        ..Script::from(TICK_IT)
    };
    let model = ScriptedModel::new([slow, "DONE".into()]);
    let changes = async {
        sleep(Duration::from_millis(10)).await;
        world.push_screen(1.0, Some((90, 40)));
    };
    join(answer(&world, &model, "fill it in", true), changes).await;
    assert!(theirs(&world).is_empty(), "nobody is asked for anything");
    assert!(model.prompt(1).contains("the screen changed after that screenshot"));
}

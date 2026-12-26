//! A page to sign in: the button comes first, and they are to type their password only when the
//! page misses it.

use super::*;
use crate::testing::painted;

const CLICK: &str = "click 205 105";
/// The field for the password, the button, and over that the line of a page that misses it.
const FIELD: (Area, u8) = (area(60, 50, 100, 20), 0);
const BUTTON: (Area, u8) = (area(185, 95, 40, 20), 255);
const MISSES_IT: (Area, u8) = (area(150, 80, 110, 8), 255);
/// The page that comes once they are in.
const INSIDE: (Area, u8) = (area(20, 20, 200, 30), 255);
/// So long a page takes to answer.
const ANSWERS: Duration = Duration::from_millis(200);

const fn area(x: i64, y: i64, w: i64, h: i64) -> Area {
    Area { x, y, w, h }
}

/// As on a Mac: the field is black in the picture, and the app lists none.
fn page_to_sign_in() -> World {
    let world = World::new();
    world.desk.shows([]);
    shows(&world, &[FIELD, BUTTON]);
    world
}

fn shows(world: &World, page: &[(Area, u8)]) -> Rc<Frame> {
    world.ring.push(painted(world.clock.now(), page))
}

#[tokio::test(start_paused = true)]
async fn a_page_that_lets_them_in_asks_them_nothing() {
    let world = page_to_sign_in();
    let model = ScriptedModel::new([CLICK, "DONE You are in."]);
    let lets_them_in = async {
        sleep(ANSWERS).await;
        shows(&world, &[INSIDE])
    };
    let (_, inside) = join(answer(&world, &model, "sign in to the trains", true), lets_them_in).await;
    assert!(world.desk.theirs.borrow().is_empty(), "there is nothing to type");
    assert_eq!(*world.desk.lines.borrow(), [CLICK]);
    assert_eq!(*world.desk.news.borrow(), [says("You are in.")]);
    let told = format!("[what came of your commands]\n{CLICK} (ok)\n\n{LOOK}");
    assert_eq!(model.prompt(1), told);
    assert!(
        Rc::ptr_eq(&model.pictures.borrow()[1], &inside),
        "it sees what the page says to that"
    );
}

/// They say no word: the page that comes next tells that they have done it.
#[tokio::test(start_paused = true)]
async fn a_page_that_misses_the_password_asks_them_once() {
    let world = page_to_sign_in();
    let asks = "theirs 110 60 \"Type your password and press enter\"";
    let model = ScriptedModel::new([CLICK, asks, "DONE You are in."]);
    let types = async {
        sleep(ANSWERS).await;
        shows(&world, &[FIELD, BUTTON, MISSES_IT]);
        sleep(Duration::from_secs(4)).await;
        // The field is as black while they type.
        shows(&world, &[FIELD, BUTTON, MISSES_IT]);
        sleep(Duration::from_secs(4)).await;
        assert_eq!(model.turns(), 2, "nobody asks it meanwhile");
        shows(&world, &[INSIDE]);
        Instant::now()
    };
    let (_, came) = join(answer(&world, &model, "sign in to the trains", true), types).await;
    let waited = came.elapsed().as_millis();
    assert!((2000..2100).contains(&waited), "{waited}");
    assert_eq!(
        *world.desk.theirs.borrow(),
        [("Type your password and press enter".into(), Some((110, 60)))]
    );
    let told = model.prompt(2);
    let became = format!("\n{asks} (ok, that place shows something else now: look whether they did it)\n");
    assert!(told.contains(&became) && told.ends_with(LOOK), "{told}");
    assert_eq!(*world.desk.lines.borrow(), [CLICK], "nobody clicks it again");
    assert_eq!(*world.desk.news.borrow(), [says("You are in.")]);
}

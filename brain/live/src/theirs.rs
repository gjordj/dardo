//! What only the user can do, such as to tick the box that asks whether they are a person, and
//! how anybody can see that they have. No model is asked meanwhile, and nothing disturbs them:
//! such a box often brings up a puzzle first.

use std::fmt::{self, Display, Formatter};
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::{is_password, takes_text};
use dardo_kernel::Frame;
use dardo_lines::{Area, Element, Point};
use tokio::time::timeout;

use crate::desk::Desk;
use crate::eyes::{Eyes, Spot, View};
use crate::still::A_CURSOR;

/// Nobody waits for them any longer than that.
pub const THEIRS_LASTS: Duration = Duration::from_secs(180);
/// What they changed is asked about once it rests for so long: a box turns before its tick is
/// there.
const RESTS: Duration = Duration::from_millis(700);
/// The same, when nobody can say what stands there now.
const RESTS_FOR_GOOD: Duration = Duration::from_secs(2);
/// In pixels. A tick in a small box has more.
const LESS_THAN_A_TICK: usize = 8;
/// In pixels. Whoever points at the words of a box, to either side of it, means the box.
const ITS_WORDS: i64 = 160;
/// And so far above or below it at most: there can be another one.
const ITS_ROW: i64 = 8;

/// What became of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Became {
    /// They said so, or the box is ticked.
    Done,
    /// The place shows something else for good, and nobody can tell what that says.
    Changed,
    /// They do not want to do it.
    Left,
    /// They have not done it in all that time.
    Open,
}

/// For the model.
impl Display for Became {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Became::Done => "ok, they did it",
            Became::Changed => "ok, that place shows something else now: look whether they did it",
            Became::Left => "not done: they want to leave it",
            Became::Open => "not yet: nobody has done it",
        })
    }
}

/// Once the place shows that they did it: [`Became::Done`] or [`Became::Changed`]. `shown`: the
/// screenshot in which the model pointed `at` it.
pub async fn shows(desk: &dyn Desk, eyes: &Eyes, at: Point, shown: Option<Rc<Frame>>) -> Became {
    let mut it = there(desk, at, None).await;
    if it.as_ref().and_then(is_done) == Some(true) {
        return Became::Done;
    }
    // While they type a password there is no newer one.
    let first = match eyes.look().or(shown) {
        Some(frame) => frame,
        None => eyes.newer_than(f64::MIN).await,
    };
    let mut open = View::of(&first).await;
    let mut seen = open.clone();
    loop {
        let spot = spot(it.as_ref(), at);
        seen = eyes.rests_in(spot, &seen, RESTS).await;
        if !open.differs(&seen, spot) {
            // The pointer was over it, or another window.
            continue;
        }
        let now = there(desk, at, it.as_ref()).await;
        match now.as_ref().and_then(is_done) {
            Some(true) => return Became::Done,
            Some(false) => (it, open) = (now, seen.clone()),
            None => {
                let goes_on = eyes.changes_in(spot, &seen);
                if timeout(RESTS_FOR_GOOD - RESTS, goes_on).await.is_err() {
                    return Became::Changed;
                }
            }
        }
    }
}

/// The box or the field that is meant, as it is now.
async fn there(desk: &dyn Desk, at: Point, was: Option<&Element>) -> Option<Element> {
    let listed = desk.elements().await.unwrap_or_default();
    meant(&listed, at, was).cloned()
}

/// `was`: how it was the last time. Its page may have moved since, and it still has its name.
fn meant<'a>(listed: &'a [Element], at: Point, was: Option<&Element>) -> Option<&'a Element> {
    let was = was.filter(|was| !was.name().is_empty());
    let is_it = |it: &&Element| match was {
        Some(was) => (&it.role, it.name()) == (&was.role, was.name()),
        None => {
            let (aside, above) = apart(it.area, at);
            let is_its_box = it.is_on().is_some() && aside <= ITS_WORDS && above <= ITS_ROW;
            is_its_box || takes_text(it) && it.area.contains(at)
        }
    };
    listed.iter().filter(is_it).min_by_key(|it| {
        let (aside, above) = apart(it.area, at);
        aside + above
    })
}

/// How far to the side of it that is, and how far above or below: nothing when it is in there.
fn apart(area: Area, (x, y): Point) -> (i64, i64) {
    let apart = |start: i64, length: i64, at: i64| (start - at).max(at - start - length).max(0);
    (apart(area.x, area.w, x), apart(area.y, area.h, y))
}

/// Whether they have, as its app says it. What stands in a field can be a part of it, and
/// nobody reads a password.
fn is_done(it: &Element) -> Option<bool> {
    let is_empty = takes_text(it) && !is_password(it) && it.value.is_empty();
    it.is_on().or(is_empty.then_some(false))
}

/// What of the screen shows it. A text cursor can blink in all but a box.
fn spot(it: Option<&Element>, at: Point) -> Spot {
    match it {
        Some(it) => Spot {
            area: it.area,
            but_for: if it.is_on().is_some() {
                LESS_THAN_A_TICK
            } else {
                A_CURSOR
            },
        },
        None => Spot::around(at, A_CURSOR),
    }
}

#[cfg(test)]
mod tests {
    use futures_util::future::join;
    use tokio::time::{Instant, sleep};

    use super::*;
    use crate::testing::{World, marked};

    const AT: Point = (110, 60);

    fn area(x: i64, y: i64, side: i64) -> Area {
        Area { x, y, w: side, h: side }
    }

    /// The box, right around that place. `y`: where its page is now.
    fn robot(is_on: bool, y: i64) -> Element {
        Element {
            role: "AXCheckBox".into(),
            title: "I'm not a robot".into(),
            value: i32::from(is_on).to_string(),
            area: area(100, y, 20),
            ..Element::default()
        }
    }

    fn field(role: &str, value: &str) -> Element {
        Element {
            role: role.into(),
            title: "Code".into(),
            value: value.into(),
            area: Area {
                x: 60,
                y: 50,
                w: 100,
                h: 20,
            },
            ..Element::default()
        }
    }

    /// So many milliseconds after the one before, the screen shows these marks, and the app
    /// lists that.
    type Change = (u64, Vec<Area>, Option<Vec<Element>>);

    /// What became of it, and after how many milliseconds. After an hour nobody has done it.
    async fn after(first: Option<Vec<Element>>, changes: Vec<Change>) -> (Became, u64, usize) {
        let world = World::new();
        let shows = |elements: Option<Vec<Element>>| elements.into_iter().for_each(|all| world.desk.shows(all));
        shows(first);
        let start = Instant::now();
        let (desk, eyes) = (world.desk.clone(), world.eyes());
        let changing = async {
            for (ms, marks, elements) in changes {
                sleep(Duration::from_millis(ms)).await;
                shows(elements);
                world.ring.push(marked(world.clock.now(), &marks));
            }
        };
        let watching = async {
            let became = timeout(Duration::from_secs(3600), shows_it(&desk, &eyes)).await;
            (became.unwrap_or(Became::Open), start.elapsed().as_millis() as u64)
        };
        let ((became, ms), ()) = join(watching, changing).await;
        (became, ms, world.desk.asked.get())
    }

    async fn shows_it(desk: &Rc<crate::testing::FakeDesk>, eyes: &Eyes) -> Became {
        super::shows(&**desk, eyes, AT, None).await
    }

    /// It turns for a moment before its tick is there.
    #[tokio::test(start_paused = true)]
    async fn a_box_is_done_when_it_is_ticked_and_rests() {
        let (off, on) = (|| Some(vec![robot(false, 50)]), || Some(vec![robot(true, 50)]));
        let tick = || vec![area(106, 56, 8)];
        let came = after(off(), vec![(3000, vec![area(102, 52, 6)], None), (400, tick(), on())]).await;
        assert_eq!(
            came,
            (Became::Done, 4100, 2),
            "the app is asked at the start, and once it rests"
        );
        assert_eq!(after(on(), vec![]).await, (Became::Done, 0, 1), "they were quicker");
    }

    /// Such a box often brings up a puzzle, and they work on it for as long as they need.
    #[tokio::test(start_paused = true)]
    async fn a_box_that_is_still_off_is_waited_for() {
        let (off, on) = (|| Some(vec![robot(false, 50)]), || Some(vec![robot(true, 50)]));
        let puzzle = |n: i64| vec![area(100 + n, 40, 60)];
        let changes = vec![
            (1000, puzzle(0), off()),
            (9000, puzzle(5), None),
            (9000, puzzle(9), None),
            (1000, vec![area(106, 56, 8)], on()),
        ];
        assert_eq!(after(off(), changes).await, (Became::Done, 20_700, 5));
        // They only looked at it, and then nobody did it.
        let came = after(off(), vec![(1000, puzzle(0), off()), (5000, vec![], None)]).await;
        assert_eq!(came, (Became::Open, 3_600_000, 3));
    }

    /// Something else moves on the same page.
    #[tokio::test(start_paused = true)]
    async fn nobody_is_asked_about_what_changes_elsewhere() {
        let elsewhere = (0..20).map(|n| (300, vec![area(200 + n, 180, 30)], None)).collect();
        let came = after(Some(vec![robot(false, 50)]), elsewhere).await;
        assert_eq!(came, (Became::Open, 3_600_000, 1));
    }

    /// The page moved, or an error came above it: the box is where its name is.
    #[tokio::test(start_paused = true)]
    async fn a_box_that_moved_is_the_same_one() {
        let policy = Element {
            title: "I agree".into(),
            ..robot(true, 50)
        };
        let there = |on| Some(vec![policy.clone(), robot(on, 90)]);
        let first = || Some(vec![robot(false, 50)]);
        let moved = || (1000, vec![area(100, 50, 20), area(100, 90, 20)], there(false));
        let came = after(first(), vec![moved()]).await;
        assert_eq!(came.0, Became::Open, "another one stands there now, and it is on");
        let ticked = (5000, vec![area(100, 50, 20), area(104, 94, 9)], there(true));
        let came = after(first(), vec![moved(), ticked]).await;
        assert_eq!(came, (Became::Done, 6700, 3));
    }

    /// The app lists no box there, or nothing at all.
    #[tokio::test(start_paused = true)]
    async fn what_nobody_can_read_counts_once_it_rests_for_two_seconds() {
        let other = || vec![area(90, 40, 30)];
        for listed in [None, Some(vec![])] {
            let came = after(listed, vec![(3000, other(), None)]).await;
            assert_eq!((came.0, came.1), (Became::Changed, 5000));
        }
        // It goes on, such as what they type.
        let types = (0..6).map(|n| (1000, vec![area(80 + 3 * n, 40, 30)], None)).collect();
        assert_eq!(after(None, types).await.1, 8000);
        // It is as it was again, such as under the pointer.
        let came = after(None, vec![(3000, other(), None), (300, vec![], None)]).await;
        assert_eq!(came.0, Became::Open);
        // A text cursor blinks.
        let cursor = || {
            vec![Area {
                x: 100,
                y: 52,
                w: 2,
                h: 16,
            }]
        };
        assert_eq!(after(None, vec![(3000, cursor(), None)]).await.0, Became::Open);
        // The box has gone with its page.
        let gone = after(Some(vec![robot(false, 50)]), vec![(1000, other(), Some(vec![]))]).await;
        assert_eq!((gone.0, gone.1), (Became::Changed, 3000));
    }

    /// They are to type a code there, or a password, which no app says.
    #[tokio::test(start_paused = true)]
    async fn a_field_is_open_until_something_stands_in_it() {
        let has_the_keys = || vec![area(60, 50, 12)];
        let written = || vec![area(60, 50, 12), area(80, 52, 14)];
        let empty = || Some(vec![field("AXTextField", "")]);
        let changes = vec![
            (1000, has_the_keys(), None),
            (9000, written(), Some(vec![field("AXTextField", "481 516")])),
        ];
        assert_eq!(after(empty(), changes).await, (Became::Changed, 12_000, 3));
        let secret = vec![(1000, written(), None)];
        let came = after(Some(vec![field("AXSecureTextField", "")]), secret).await;
        assert_eq!((came.0, came.1), (Became::Changed, 3000));
    }

    #[test]
    fn whoever_points_at_its_words_means_the_box() {
        let policy = Element {
            title: "I agree".into(),
            ..robot(true, 20)
        };
        let all = [policy, robot(false, 50), field("AXTextField", "")];
        let named = |at: Point| meant(&all, at, None).map(|it| it.title.as_str());
        for (at, title) in [
            ((110, 60), Some("I'm not a robot")),
            ((230, 60), Some("I'm not a robot")),
            ((230, 32), Some("I agree")),
            ((70, 60), Some("Code")),
            ((230, 120), None),
            ((300, 60), None),
        ] {
            assert_eq!(named(at), title, "{at:?}");
        }
    }
}

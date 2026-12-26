//! What only the user can do, such as to tick the box that asks whether they are a person, and
//! how anybody can see that they have. No model is asked meanwhile, and nothing disturbs them:
//! such a box often brings up a puzzle first. What nobody may see, such as a password, waits for
//! their word.

use std::cell::RefCell;
use std::fmt::{self, Display, Formatter};
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::{asks_for_a_person, hides, takes_text};
use dardo_kernel::Frame;
use dardo_kernel::redact::{names_a_code, names_a_secret};
use dardo_lines::secrets::Names;
use dardo_lines::{Area, Element, Point};
use tokio::time::{sleep, timeout};

use crate::desk::Desk;
use crate::eyes::{Eyes, Spot, View};
use crate::matching::TAB;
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
    /// Nobody has said in all that time that it is done, and nobody could see it.
    Open,
}

/// For the model.
impl Display for Became {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Became::Done => "ok, they did it",
            Became::Changed => "ok, that place shows something else now: look whether they did it",
            Became::Left => "not done: they want to leave it",
            Became::Open => "not yet: nobody has said that it is done, so look whether it is",
        })
    }
}

/// Once the place shows that they did it: [`Became::Done`] or [`Became::Changed`]. The model
/// pointed `at` it in the screenshot that it was `shown`, and tells them `what` to do there.
pub async fn shows(desk: &dyn Desk, eyes: &Eyes, (at, what): (Point, &str), shown: Option<Rc<Frame>>) -> Became {
    let front = RefCell::new(desk.front_app());
    // They fetch a code there, and its window can be over the place.
    let is_elsewhere = || front.borrow().is_some() && desk.front_app() != *front.borrow();
    let listed = desk.elements().await.unwrap_or_default();
    let tab = tab_of(&listed, at);
    let mut it = meant(&listed, at, what).cloned();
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
        if !is_elsewhere() {
            seen = eyes.rests_in(spot, &seen, RESTS).await;
        }
        if is_elsewhere() {
            while is_elsewhere() {
                sleep(RESTS).await;
                let now = desk.front_app();
                // The page stood beside what they worked in, and came to the front with their click.
                if it.is_none() && now.is_some() && has_the_box(desk, at, what).await {
                    front.replace(now);
                }
            }
            seen = match eyes.look() {
                Some(newest) => View::of(&newest).await,
                None => seen,
            };
        }
        if !open.differs(&seen, spot) {
            // The pointer was over it, or another window.
            continue;
        }
        let listed = desk.elements().await.unwrap_or_default();
        let still = it.as_ref().and_then(|was| again(&listed, was));
        if still.is_none() && tab.is_some_and(|tab| is_behind(tab, &listed)) {
            // They fetch a code in another one, and come back. As long as the box or the field is there, its page is in
            // front: what they chose above it in a form has the role of a tab, too.
            continue;
        }
        let now = match &it {
            Some(_) => still,
            // Its app was slow to list it.
            None => meant(&listed, at, what).filter(|it| it.is_on().is_some()),
        };
        // Its field is black, or they are told to type something there that nobody may see.
        let is_hidden = if open.hides(at) {
            seen.hides(at)
        } else {
            is_secret(what)
        };
        match now.and_then(is_done) {
            Some(true) => return Became::Done,
            Some(false) => (it, open) = (now.cloned(), seen.clone()),
            // It waits for their word: also once the first of two fields is full, for as long as that one is there.
            None if is_hidden && (it.is_none() || now.is_some()) => {}
            None => {
                let goes_on = eyes.changes_in(spot, &seen);
                if timeout(RESTS_FOR_GOOD - RESTS, goes_on).await.is_err() && !is_elsewhere() {
                    return Became::Changed;
                }
            }
        }
    }
}

/// Whether the app in front asks there if they are a person. Any other box could be of an app that
/// they only went to for something else.
async fn has_the_box(desk: &dyn Desk, at: Point, what: &str) -> bool {
    let listed = desk.elements().await.unwrap_or_default();
    meant(&listed, at, what).is_some_and(asks_for_a_person)
}

/// The tab that shows that place, by its name. The page in it can have some of its own, further down. Another window of
/// its app can begin higher up, and no list says which tab is in which: then this is one of that window, and nobody
/// notices that they go to another tab in theirs. `None`: its app lists none above that place, or does not say which
/// one is in front.
fn tab_of(listed: &[Element], (_, y): Point) -> Option<&str> {
    let is_above = |it: &&Element| is_in_front(it) == Some(true) && it.area.y + it.area.h <= y;
    let tab = listed.iter().filter(is_above).min_by_key(|it| it.area.y)?;
    Some(tab.name()).filter(|name| !name.is_empty())
}

/// Whether the tab of that name is still there, with another one in front of it.
fn is_behind(tab: &str, listed: &[Element]) -> bool {
    let of_its_name = listed.iter().filter(|it| it.name() == tab);
    // Of two with that name, one in front is enough: it can be theirs.
    of_its_name.filter_map(is_in_front).max() == Some(false)
}

/// Of a tab, when its app says it.
fn is_in_front(it: &Element) -> Option<bool> {
    let is_tab = TAB.contains(&&*it.role);
    match it.value.as_str() {
        "1" if is_tab => Some(true),
        "0" if is_tab => Some(false),
        _ => None,
    }
}

/// The box or the field that they are told of. `None`: its app lists none, such as the field for a
/// password on a Mac.
fn meant<'a>(listed: &'a [Element], at: Point, what: &str) -> Option<&'a Element> {
    let is_its_box = |it: &Element| {
        let is_near = match apart(it.area, at) {
            (0, 0) => true,
            // Another one in its row can be on already.
            (aside, above) => it.is_on() == Some(false) && aside <= ITS_WORDS && above <= ITS_ROW,
        };
        // Beside a password there is one that shows it.
        it.is_on().is_some() && is_near && !it.names().into_iter().chain([what]).any(is_secret)
    };
    let is_it = |it: &&Element| is_its_box(it) || takes_text(it) && it.area.contains(at);
    nearest(listed.iter().filter(is_it), at)
}

/// The same one, as it is now. Its page may have moved, and it still has its name.
fn again<'a>(listed: &'a [Element], was: &Element) -> Option<&'a Element> {
    let was_at = was.area.center();
    let is_it = |it: &&Element| match was.name() {
        "" => it.role == was.role && it.area.contains(was_at),
        name => it.role == was.role && it.name() == name,
    };
    nearest(listed.iter().filter(is_it), was_at)
}

fn nearest<'a>(them: impl Iterator<Item = &'a Element>, at: Point) -> Option<&'a Element> {
    them.min_by_key(|it| {
        let (aside, above) = apart(it.area, at);
        aside + above
    })
}

/// These words are about a password, a code or a card. "Your e-mail and your password" is no name of a field for one.
fn is_secret(words: &str) -> bool {
    names_a_secret(words) || names_a_code(words) || Names::new([words, "", ""], "", ["", ""]).hides().is_some()
}

/// How far to the side of it that is, and how far above or below: nothing when it is in there.
fn apart(area: Area, (x, y): Point) -> (i64, i64) {
    let apart = |start: i64, length: i64, at: i64| (start - at).max(at - start - length).max(0);
    (apart(area.x, area.w, x), apart(area.y, area.h, y))
}

/// Whether they have, as its app says it. What stands in a field can be a part of it. Of one
/// that hides it only they can say so, for as long as it is there.
fn is_done(it: &Element) -> Option<bool> {
    let is_open = takes_text(it) && (it.value.is_empty() || hides(it));
    it.is_on().or(is_open.then_some(false))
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
    use dardo_protocol::brain::Hidden;
    use futures_util::future::{join, join3};
    use tokio::time::Instant;

    use super::*;
    use crate::testing::{World, marked, painted};

    const AT: Point = (110, 60);
    const TICK_IT: &str = "Tick the box";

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

    fn field(title: &str, value: &str) -> Element {
        Element {
            role: "AXTextField".into(),
            title: title.into(),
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

    /// In the window of a browser, above the page.
    fn tab(title: &str, is_on: bool) -> Element {
        Element {
            role: "AXRadioButton".into(),
            title: title.into(),
            ..robot(is_on, 0)
        }
    }

    /// So many milliseconds after the one before, the screen shows these marks, and the app
    /// lists that.
    type Change = (u64, Vec<Area>, Option<Vec<Element>>);

    /// What became of it, after how many milliseconds, and how often the app was asked. After an
    /// hour nobody has done it.
    async fn after(first: Option<Vec<Element>>, changes: Vec<Change>) -> (Became, u64, usize) {
        watched(TICK_IT, first, changes, vec![]).await
    }

    /// The same when they are told `what` to do in their browser, and so many milliseconds after
    /// the one before each of these `apps` comes to the front.
    async fn watched(
        what: &str,
        first: Option<Vec<Element>>,
        changes: Vec<Change>,
        apps: Vec<(u64, &str)>,
    ) -> (Became, u64, usize) {
        let world = World::new();
        let shows = |elements: Option<Vec<Element>>| elements.into_iter().for_each(|all| world.desk.shows(all));
        let comes = |app: &str| drop(world.desk.front_app.replace(Some(app.into())));
        shows(first);
        comes("Browser");
        let start = Instant::now();
        let (desk, eyes) = (world.desk.clone(), world.eyes());
        let changing = async {
            for (ms, marks, elements) in changes {
                sleep(Duration::from_millis(ms)).await;
                shows(elements);
                world.ring.push(marked(world.clock.now(), &marks));
            }
        };
        let switching = async {
            for (ms, app) in apps {
                sleep(Duration::from_millis(ms)).await;
                comes(app);
            }
        };
        let watching = async {
            let became = timeout(Duration::from_secs(3600), super::shows(&*desk, &eyes, (AT, what), None)).await;
            (became.unwrap_or(Became::Open), start.elapsed().as_millis() as u64)
        };
        let ((became, ms), (), ()) = join3(watching, changing, switching).await;
        (became, ms, world.desk.asked.get())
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

    /// Unless they are told to type a code as well: they still look for that one.
    #[tokio::test(start_paused = true)]
    async fn the_tick_is_all_of_it_whatever_they_are_told_of_the_box() {
        for (what, became) in [
            (TICK_IT, Became::Done),
            ("Tick the box about the postcode", Became::Done),
            ("Pass the robot check", Became::Done),
            ("Passe la vérification", Became::Done),
            ("Passa la verifica", Became::Done),
            ("Tick the box and type the code", Became::Open),
        ] {
            let ticks = vec![(1000, vec![area(106, 56, 8)], Some(vec![robot(true, 50)]))];
            let came = watched(what, Some(vec![robot(false, 50)]), ticks, vec![]).await;
            assert_eq!(came.0, became, "{what}");
        }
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
        // Its app was slow to list it.
        let came = after(None, vec![(3000, other(), Some(vec![robot(true, 50)]))]).await;
        assert_eq!(came, (Became::Done, 3700, 2));
    }

    /// The same place, and no app lists its field, which is not black either. Or one does, and nothing calls it a field
    /// for a secret: they have typed half of it and look at their phone.
    #[tokio::test(start_paused = true)]
    async fn where_they_type_a_secret_nothing_that_comes_up_counts() {
        let written = |listed| vec![(3000, vec![area(90, 40, 30)], Some(listed))];
        for what in [
            "Type your password",
            "Escribe tu contraseña",
            "Escribe el número de la tarjeta",
            "Enter the verification code",
            "Type the code",
            "Gib den Code ein",
            "Tape le code",
            "Escribe el código",
        ] {
            for (empty, half) in [
                (vec![], vec![]),
                (vec![field("Digits", "")], vec![field("Digits", "481")]),
            ] {
                let came = watched(what, Some(empty), written(half), vec![]).await;
                assert_eq!(came.0, Became::Open, "{what}");
            }
        }
        // Nobody types that one, and it goes with its page.
        let came = watched("Scan the QR code", Some(vec![]), written(vec![]), vec![]).await;
        assert_eq!((came.0, came.1), (Became::Changed, 5000));
    }

    /// The place is in the first field, and their password comes after that.
    #[tokio::test(start_paused = true)]
    async fn who_signs_in_is_left_alone_until_both_fields_are_full() {
        let mail = |written: &str| Some(vec![field("E-mail", written)]);
        let written = || (3000, vec![area(80, 52, 14)], mail("nora@example.com"));
        let what = "Type your e-mail and your password";
        assert_eq!(watched(what, mail(""), vec![written()], vec![]).await.0, Became::Open);
        let goes_on = (9000, vec![area(20, 20, 90)], Some(vec![]));
        let came = watched(what, mail(""), vec![written(), goes_on], vec![]).await;
        assert_eq!((came.0, came.1), (Became::Changed, 14_000));
    }

    #[tokio::test(start_paused = true)]
    async fn a_field_is_open_until_something_stands_in_it() {
        let has_the_keys = || vec![area(60, 50, 12)];
        let written = || vec![area(60, 50, 12), area(80, 52, 14)];
        let named = |name: &str| Some(vec![field("Your name", name)]);
        let changes = vec![(1000, has_the_keys(), None), (9000, written(), named("Nora"))];
        assert_eq!(after(named(""), changes).await, (Became::Changed, 12_000, 3));
    }

    /// A code or a password. Nobody can see whether all of it is there.
    #[tokio::test(start_paused = true)]
    async fn what_nobody_may_see_waits_for_their_word() {
        let hidden = |hidden| Element {
            hidden: Some(hidden),
            ..field("Number", "")
        };
        let password = Element {
            role: "AXSecureTextField".into(),
            ..field("", "")
        };
        let written = || vec![area(60, 50, 12), area(80, 52, 14)];
        for (empty, filled) in [
            (hidden(Hidden::Empty), hidden(Hidden::Filled)),
            (field("Code", ""), field("Code", "481 516")),
            (password.clone(), password),
        ] {
            let types = || (1000, written(), Some(vec![filled.clone()]));
            let first = || Some(vec![empty.clone()]);
            assert_eq!(after(first(), vec![types()]).await.0, Became::Open, "{filled:?}");
            // After the last digit its page goes on by itself.
            let goes_on = (3000, vec![area(20, 20, 90)], Some(vec![]));
            let came = after(first(), vec![types(), goes_on]).await;
            assert_eq!((came.0, came.1), (Became::Changed, 6000), "{filled:?}");
        }
    }

    /// On a Mac its field is in no list and black in each picture. Around it one sees that it has
    /// the keys.
    #[tokio::test(start_paused = true)]
    async fn a_password_waits_for_their_word_or_until_its_page_goes_on() {
        let wide = |x, y, w, h| Area { x, y, w, h };
        let (hidden, has_the_keys) = ((wide(60, 50, 100, 20), 0), (wide(56, 46, 108, 28), 255));
        // The next page can be dark, and that is not black.
        let dark = (wide(0, 0, 300, 200), 17);
        for goes_on in [None, Some((area(20, 20, 30), 255)), Some(dark)] {
            let world = World::new();
            world.desk.shows([]);
            let shows = |areas: &[(Area, u8)]| world.ring.push(painted(world.clock.now(), areas));
            sleep(Duration::from_secs(1)).await;
            shows(&[hidden]);
            let start = Instant::now();
            let types = async {
                sleep(Duration::from_secs(1)).await;
                shows(&[has_the_keys, hidden]);
                sleep(Duration::from_secs(5)).await;
                if let Some(page) = goes_on {
                    shows(&[page]);
                }
            };
            let (desk, eyes) = (world.desk.clone(), world.eyes());
            let what = "Type your password";
            let watching = async {
                let watching = super::shows(&*desk, &eyes, (AT, what), None);
                let became = timeout(Duration::from_secs(3600), watching).await;
                (became.ok(), start.elapsed().as_secs())
            };
            let expected = if goes_on.is_some() {
                (Some(Became::Changed), 8)
            } else {
                (None, 3600)
            };
            assert_eq!(join(watching, types).await.0, expected);
        }
    }

    /// It is beside the field, and on a Mac no app lists that one.
    #[tokio::test(start_paused = true)]
    async fn the_switch_that_shows_a_password_is_never_the_box() {
        for (title, what) in [
            ("Show password", "Type it there"),
            ("Mostrar contraseña", "Escríbela ahí"),
            ("Show", "Type your password"),
        ] {
            let beside = |is_on| {
                Some(vec![Element {
                    title: title.into(),
                    area: area(180, 50, 20),
                    ..robot(is_on, 50)
                }])
            };
            let press_it = vec![(1000, vec![area(186, 56, 8)], beside(true))];
            let came = watched(what, beside(false), press_it, vec![]).await;
            assert_eq!(came.0, Became::Open, "{title}");
        }
    }

    /// They look the code up there, and its window can be over the place.
    #[tokio::test(start_paused = true)]
    async fn nothing_counts_while_another_app_is_in_front() {
        let (off, on) = (|| Some(vec![robot(false, 50)]), || Some(vec![robot(true, 50)]));
        let (over, tick) = (|| vec![area(60, 20, 90)], || vec![area(106, 56, 8)]);
        let there_and_back = || vec![(1000, "Mail"), (20_000, "Browser")];
        for it in ["a code", "a box", "nothing that is listed"] {
            let first = || match it {
                "a code" => Some(vec![field("Code", "")]),
                "a box" => off(),
                _ => None,
            };
            let then = |more: Option<Change>| {
                let mut changes = vec![(1000, over(), Some(vec![])), (20_000, vec![], first())];
                changes.extend(more);
                watched(TICK_IT, first(), changes, there_and_back())
            };
            assert_eq!(then(None).await.0, Became::Open, "{it}");
            let came = then(Some((2000, over(), Some(vec![])))).await;
            assert_eq!((came.0, came.1), (Became::Changed, 25_000), "{it}");
        }
        // They ticked it and went at once, and nothing is over it.
        let came = watched(TICK_IT, off(), vec![(900, tick(), on())], there_and_back()).await;
        assert_eq!((came.0, came.1), (Became::Done, 21_200));
    }

    /// Their mail is in another tab, and shows something else in the same place.
    #[tokio::test(start_paused = true)]
    async fn nothing_counts_while_another_tab_is_in_front() {
        let other = || vec![area(60, 20, 90)];
        for (what, it) in [("Type the code", field("Code", "")), (TICK_IT, robot(false, 50))] {
            let page = || Some(vec![tab("Sign in", true), tab("Inbox", false), it.clone()]);
            let mail = || Some(vec![tab("Sign in", false), tab("Inbox", true)]);
            let there_and_back = || vec![(1000, other(), mail()), (20_000, vec![], page())];
            let came = watched(what, page(), there_and_back(), vec![]).await;
            assert_eq!(
                came,
                (Became::Open, 3_600_000, 2),
                "{what}: the app is asked at the start, and once their mail rests"
            );
            // Then their page goes on.
            let mut changes = there_and_back();
            changes.push((2000, other(), Some(vec![tab("Account", true), tab("Inbox", false)])));
            let came = watched(what, page(), changes, vec![]).await;
            assert_eq!((came.0, came.1), (Became::Changed, 25_000), "{what}");
        }
        // They ticked it and went at once.
        let page = |is_on| Some(vec![tab("Sign in", true), tab("Inbox", false), robot(is_on, 50)]);
        let mail = Some(vec![tab("Sign in", false), tab("Inbox", true)]);
        let tick = || vec![area(106, 56, 8)];
        let changes = vec![
            (900, tick(), page(true)),
            (100, other(), mail),
            (20_000, tick(), page(true)),
        ];
        let came = watched(TICK_IT, page(false), changes, vec![]).await;
        assert_eq!((came.0, came.1), (Became::Done, 21_700));
    }

    /// Nothing says that they went to another one: their page goes on.
    #[tokio::test(start_paused = true)]
    async fn a_page_that_goes_on_counts_whatever_tabs_there_are() {
        let of_the_page = |title: &str, is_on| Element {
            area: area(100, 25, 20),
            ..tab(title, is_on)
        };
        for (before, after) in [
            (vec![], vec![]),
            (vec![tab("Sign in", true)], vec![tab("Sign in", true)]),
            (
                vec![tab("Sign in", true), tab("Inbox", false)],
                vec![tab("Account", true), tab("Inbox", false)],
            ),
            // Nobody can tell the two apart.
            (
                vec![tab("Sign in", true), tab("Sign in", false)],
                vec![tab("Sign in", false), tab("Sign in", true)],
            ),
            // Its page has some of its own.
            (
                vec![
                    of_the_page("Code", true),
                    of_the_page("Name", false),
                    tab("Sign in", true),
                ],
                vec![
                    of_the_page("Code", false),
                    of_the_page("Name", true),
                    tab("Sign in", true),
                ],
            ),
        ] {
            let first = [before, vec![field("Code", "")]].concat();
            let goes_on = vec![(1000, vec![area(60, 20, 90)], Some(after.clone()))];
            let came = watched("Type the code", Some(first), goes_on, vec![]).await;
            assert_eq!((came.0, came.1), (Became::Changed, 3000), "{after:?}");
        }
    }

    /// It has the role of a tab, and a browser with only one of those can list none.
    #[tokio::test(start_paused = true)]
    async fn a_choice_above_it_in_a_form_is_no_other_tab() {
        let name = |written| field("Your name", written);
        for (what, before, after, became) in [
            (TICK_IT, robot(false, 50), robot(true, 50), (Became::Done, 1700)),
            ("Type your name", name(""), name("Nora"), (Became::Changed, 3000)),
        ] {
            let standard = Some(vec![tab("Standard", true), tab("Express", false), before]);
            let express = Some(vec![tab("Standard", false), tab("Express", true), after]);
            let fills_it_in = vec![(1000, vec![area(90, 40, 30)], express)];
            let came = watched(what, standard, fills_it_in, vec![]).await;
            assert_eq!((came.0, came.1), became, "{what}");
        }
    }

    /// They work in a terminal, and the page stands beside it.
    #[tokio::test(start_paused = true)]
    async fn a_page_that_comes_to_the_front_with_their_click_counts() {
        let other = Element {
            title: "Remember me".into(),
            ..robot(true, 50)
        };
        for (there, became) in [(robot(true, 50), Some(Became::Done)), (other, None)] {
            let world = World::new();
            world.desk.shows([]);
            world.desk.front_app.replace(Some("Terminal".into()));
            let clicks = async {
                sleep(Duration::from_secs(3)).await;
                world.desk.front_app.replace(Some("Browser".into()));
                world.desk.shows([there]);
                world.ring.push(marked(world.clock.now(), &[area(106, 56, 8)]));
            };
            let (desk, eyes) = (world.desk.clone(), world.eyes());
            let watching = super::shows(&*desk, &eyes, (AT, TICK_IT), None);
            let watching = timeout(Duration::from_secs(3600), watching);
            assert_eq!(join(watching, clicks).await.0.ok(), became);
        }
    }

    /// Their finger, or the password of an administrator. The dialog goes, and the app behind it
    /// comes to the front.
    #[tokio::test(start_paused = true)]
    async fn a_dialog_of_macos_counts_once_it_has_gone() {
        let world = World::new();
        let answers = async {
            sleep(Duration::from_secs(3)).await;
            world.desk.front_app.replace(Some("Browser".into()));
            world.ring.push(marked(world.clock.now(), &[area(60, 20, 90)]));
        };
        let (desk, eyes) = (world.desk.clone(), world.eyes());
        let watching = super::shows(&*desk, &eyes, (AT, "Put your finger on the key"), None);
        let watching = timeout(Duration::from_secs(3600), watching);
        assert_eq!(join(watching, answers).await.0.ok(), Some(Became::Changed));
    }

    #[test]
    fn whoever_points_at_its_words_means_the_box() {
        let policy = Element {
            title: "I agree".into(),
            ..robot(false, 20)
        };
        let beside = Element {
            title: "Remember me".into(),
            area: area(200, 50, 20),
            ..robot(true, 50)
        };
        let all = [policy, beside, robot(false, 50), field("Your name", "")];
        let named = |at: Point| meant(&all, at, TICK_IT).map(|it| it.title.as_str());
        for (at, title) in [
            ((110, 60), Some("I'm not a robot")),
            ((190, 60), Some("I'm not a robot")),
            ((230, 60), Some("I'm not a robot")),
            ((210, 60), Some("Remember me")),
            ((230, 32), Some("I agree")),
            ((70, 60), Some("Your name")),
            ((230, 120), None),
            ((300, 60), None),
        ] {
            assert_eq!(named(at), title, "{at:?}");
        }
    }
}

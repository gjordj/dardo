//! What Live sees of the screen.

use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::clock::seconds;
use dardo_kernel::job::off_thread;
use dardo_kernel::{Frame, FrameRing, Look, SessionClock};
use dardo_lines::{self as lines, Point};
use dardo_picture::{Area, Gray, VISIBLY};
use dardo_planner::{FrameHold, Posted};
use tokio::time::{Instant, sleep, timeout};

use crate::still::{self, A_CURSOR, Seen};

/// The screen may stay as it is.
const A_LONG_TIME: Duration = Duration::from_secs(60 * 60);
/// An action that changed nothing by now changes nothing. A picture of before
/// it costs more than the wait: the model does it again.
const REACTS_WITHIN: Duration = Duration::from_secs(1);
/// A button first shows that it was pressed, and then what it does.
const SHOWS_WITHIN: Duration = Duration::from_millis(250);
/// Why something is not done, for the model that says it is.
pub const DID_NOTHING: &str = "Nothing on the screen changed after your last command: it may have done nothing.";
/// How often it looks whether something is so.
const A_MOMENT: Duration = Duration::from_millis(100);
/// Nothing opens or slides any more when nothing changed for so long.
const STILL: Duration = Duration::from_millis(150);
/// A video never holds still.
const MOVES_FOR: Duration = Duration::from_millis(400);

/// Another view, not something that moves in the same one.
const MOST_OF_THE_SCREEN: f64 = 0.35;
/// In bytes. No cursor makes as much of a difference.
const ANOTHER_SCREEN: usize = 4096;
/// In seconds. A counter that went on for longer has other numbers than the
/// ones in the picture.
const GOES_ON: f64 = 10.0;
const PART_OF_THE_SPOT: f64 = 0.05;
/// Around a point, in pixels to each side.
const SPOT: i64 = 30;
/// The same, in the middle of a field: what shows that it has the keys is around it.
const IN_A_FIELD: i64 = 4;

/// Something that was done on the screen.
#[derive(Debug, Clone, Copy)]
pub struct Act {
    pub posted: Posted,
    /// What it opened was there when it ended.
    pub opened: bool,
    /// Something on the screen changes, or it has done nothing.
    pub has_to_show: bool,
    /// A click on the text of a terminal. What it opens comes in front of it.
    pub in_a_terminal: bool,
}

/// It was done then, and nobody knows what it was.
impl From<Posted> for Act {
    fn from(posted: Posted) -> Act {
        Act {
            posted,
            opened: false,
            has_to_show: false,
            in_a_terminal: false,
        }
    }
}

#[derive(Clone)]
pub struct Eyes {
    ring: Rc<FrameRing>,
    hold: Rc<FrameHold>,
    clock: SessionClock,
}

impl Eyes {
    pub fn new(ring: Rc<FrameRing>, hold: Rc<FrameHold>, clock: SessionClock) -> Eyes {
        Eyes { ring, hold, clock }
    }

    /// Something was done at that moment. The app did not say when it was.
    pub fn at(&self, moment: Instant) -> Posted {
        Posted {
            at: self.clock.at(moment),
            client_at: None,
        }
    }

    /// The newest screenshot, unless the app hides something on the screen.
    pub fn look(&self) -> Option<Rc<Frame>> {
        self.ring.newest().filter(|frame| !self.hold.covers(frame))
    }

    /// The same as soon as it is from after `t`.
    pub async fn newer_than(&self, t: f64) -> Rc<Frame> {
        let fresh = |frame: &Frame| frame.t > t && !self.hold.covers(frame);
        loop {
            if self.ring.wait_for(fresh, A_LONG_TIME).await.is_some()
                && let Some(frame) = self.look()
            {
                return frame;
            }
        }
    }

    /// Why there is nothing to see.
    pub fn why_not(&self) -> String {
        self.hold.why()
    }

    /// Whether `act` did nothing, as far as anybody can see. If it did, that is
    /// known as soon as the first of it shows. What moved all the time, such as
    /// the sign of a program that works, is not it.
    pub async fn did_nothing(&self, act: Act) -> bool {
        let Act {
            posted, has_to_show, ..
        } = act;
        if !has_to_show {
            return false;
        }
        let frames = self.ring.latest(usize::MAX);
        let was_there = |frame: &&Rc<Frame>| !frame.shows_after(posted.at, posted.client_at);
        let before = frames.iter().rfind(was_there).map(|frame| self.trail(frame));
        let mut changed = self.reaction(posted, REACTS_WITHIN).await;
        while let Some(now) = changed {
            if !self
                .is_same_but_for(0, before.as_deref().unwrap_or_default(), &now)
                .await
            {
                return false;
            }
            let left = self.left(posted, REACTS_WITHIN);
            changed = self.ring.wait_change_after(now.t, left, None).await;
        }
        true
    }

    /// Whether `is_so` holds, now or until so long after `act`. If it does, that
    /// is known at once.
    pub async fn is_so_within(&self, act: Act, time: Duration, is_so: impl Fn() -> bool) -> bool {
        while !is_so() {
            let left = self.left(act.posted, time);
            if left.is_zero() {
                return false;
            }
            sleep(left.min(A_MOMENT)).await;
        }
        true
    }

    /// Wait until the screen shows what `act` did. The answer is how it did.
    pub async fn settled(&self, act: Act) -> Look {
        let reacts_within = if act.opened { SHOWS_WITHIN } else { REACTS_WITHIN };
        self.settle(act.posted, reacts_within).await
    }

    /// The same, for so long at most when nothing changes.
    pub async fn settle(&self, posted: Posted, reacts_within: Duration) -> Look {
        let first = self.reaction(posted, reacts_within).await;
        let look = || Look::after(posted.at, first.as_ref(), &self.ring, self.clock.now());
        if first.is_none() {
            return look();
        }
        sleep(self.left(posted, SHOWS_WITHIN.min(reacts_within))).await;
        let holds_still = async {
            loop {
                let rest = self.moves_for();
                if rest.is_zero() {
                    break;
                }
                self.wait_change(self.changes(), rest).await;
            }
        };
        // One that never does is looked at as it is.
        let _ = timeout(MOVES_FOR, holds_still).await;
        look()
    }

    /// The first picture that shows it, within so long. That can be there before
    /// the app has said that it did it.
    async fn reaction(&self, posted: Posted, within: Duration) -> Option<Rc<Frame>> {
        let limit = self.left(posted, within);
        self.ring.wait_change_after(posted.at, limit, posted.client_at).await
    }

    /// Of a time that began with that.
    fn left(&self, posted: Posted, time: Duration) -> Duration {
        time.saturating_sub(seconds(self.clock.now() - posted.at))
    }

    /// The screen is still when nothing changes for so much longer.
    fn moves_for(&self) -> Duration {
        STILL.saturating_sub(self.still_for())
    }

    /// Since when nothing on the screen changed.
    pub fn still_for(&self) -> Duration {
        let changed = self.ring.last_changed_t();
        changed.map_or(Duration::MAX, |t| seconds(self.clock.now() - t))
    }

    /// How many times the screen changed so far.
    pub fn changes(&self) -> u64 {
        self.ring.changes()
    }

    /// Wait for one more change than the `seen` ones.
    pub async fn wait_change(&self, seen: u64, limit: Duration) {
        self.ring.wait_for(|_| self.changes() > seen, limit).await;
    }

    /// A screenshot, and those before it, the newest first. From one to the next
    /// one sees what does not rest.
    pub fn trail(&self, of: &Rc<Frame>) -> Vec<Rc<Frame>> {
        let frames = self.ring.latest(usize::MAX);
        let before = frames.iter().rev().skip_while(|frame| !Rc::ptr_eq(frame, of)).skip(1);
        let seen = before.take_while(|frame| !self.hold.covers(frame));
        let mut trail: Vec<_> = [of].into_iter().chain(seen).cloned().collect();
        trail.dedup_by(|older, newer| older.jpeg == newer.jpeg);
        trail
    }

    /// Whether a screenshot shows what an earlier one did, the one that `before`
    /// begins with. What never rested until then is left out: only its [trail]
    /// tells what that is.
    ///
    /// [trail]: Eyes::trail
    pub async fn is_same(&self, before: &[Rc<Frame>], after: &Rc<Frame>) -> bool {
        self.is_same_but_for(A_CURSOR, before, after).await
    }

    /// `pixels`: so many may be others.
    async fn is_same_but_for(&self, pixels: usize, before: &[Rc<Frame>], after: &Rc<Frame>) -> bool {
        let Some(then) = before.first() else {
            return false;
        };
        if then.jpeg == after.jpeg {
            return true;
        }
        if then.jpeg.len().abs_diff(after.jpeg.len()) > ANOTHER_SCREEN {
            return false;
        }
        let is_recent = after.t - then.t < GOES_ON;
        let before = &before[..if is_recent { before.len() } else { 1 }];
        let before: Vec<_> = before.iter().map(|frame| (frame.t, frame.jpeg.clone())).collect();
        let after = after.jpeg.clone();
        off_thread(move || {
            let before = before.into_iter().map_while(|(at, jpeg)| {
                let gray = Gray::from_jpeg(&jpeg).ok()?;
                Some(Seen { at, gray })
            });
            Gray::from_jpeg(&after).is_ok_and(|after| still::is_same(before, &after, pixels))
        })
        .await
    }

    /// The first one after `before` that shows something else there.
    pub async fn changes_in(&self, spot: Spot, before: &View) -> Rc<View> {
        let mut last = before.t;
        loop {
            let newer = self.newer_than(last).await;
            let now = View::of(&newer).await;
            if before.differs(&now, spot) {
                return now;
            }
            last = now.t;
            // A film may play beside it.
            sleep(A_MOMENT).await;
        }
    }

    /// The same, once it has shown that for so long.
    pub async fn rests_in(&self, spot: Spot, before: &View, rest: Duration) -> Rc<View> {
        let mut now = self.changes_in(spot, before).await;
        while let Ok(next) = timeout(rest, self.changes_in(spot, &now)).await {
            now = next;
        }
        now
    }

    /// What is on the screen now, beside the screenshot that was `shown`.
    pub async fn since(&self, shown: &Rc<Frame>) -> Option<Since> {
        let (before, after) = (shown.jpeg.clone(), self.look()?.jpeg.clone());
        off_thread(move || {
            Some(Since {
                before: Gray::from_jpeg(&before).ok()?,
                after: Gray::from_jpeg(&after).ok()?,
            })
        })
        .await
    }

    /// Whether what a model points at changed since the screenshot it was
    /// shown, or most of the screen did. A clock or a cursor somewhere else
    /// does not count: asking the model again takes a whole step.
    pub async fn moved(&self, shown: &Rc<Frame>, points: Vec<Point>) -> bool {
        let Some(now) = self.look().filter(|now| now.jpeg != shown.jpeg) else {
            return false;
        };
        let (before, after) = (shown.jpeg.clone(), now.jpeg.clone());
        off_thread(move || match (Gray::from_jpeg(&before), Gray::from_jpeg(&after)) {
            (Ok(before), Ok(after)) => changed_at(&before, &after, &points),
            // They cannot be compared: look again.
            _ => true,
        })
        .await
    }
}

/// A place on the screen. It shows something else when more than `but_for` of its pixels are
/// others.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub area: lines::Area,
    pub but_for: usize,
}

impl Spot {
    pub fn around((x, y): Point, but_for: usize) -> Spot {
        let area = lines::Area {
            x: x - SPOT,
            y: y - SPOT,
            w: 2 * SPOT,
            h: 2 * SPOT,
        };
        Spot { area, but_for }
    }
}

/// A screenshot, to compare others with.
pub struct View {
    t: f64,
    /// `None`: nobody can read it.
    gray: Option<Gray>,
}

impl View {
    pub async fn of(frame: &Frame) -> Rc<View> {
        let (t, jpeg) = (frame.t, frame.jpeg.clone());
        let gray = off_thread(move || Gray::from_jpeg(&jpeg).ok()).await;
        Rc::new(View { t, gray })
    }

    /// Whether nobody may see what is there: such a field is black in each picture.
    pub fn hides(&self, (x, y): Point) -> bool {
        let Some(gray) = &self.gray else { return false };
        let side = 2 * IN_A_FIELD;
        Area::within(x - IN_A_FIELD, y - IN_A_FIELD, side, side, gray.width, gray.height)
            .is_some_and(|area| gray.is_black(area))
    }

    /// Whether the other one shows something else there. Of one that nobody can read that is a
    /// no.
    pub fn differs(&self, other: &View, spot: Spot) -> bool {
        let Some((ours, theirs)) = self.gray.as_ref().zip(other.gray.as_ref()) else {
            return false;
        };
        let (width, height) = (ours.width, ours.height);
        if (theirs.width, theirs.height) != (width, height) {
            return true;
        }
        let lines::Area { x, y, w, h } = spot.area;
        let changed = Area::within(x, y, w, h, width, height).is_some_and(|area| {
            let pixels = (area.width() * area.height()) as f64;
            ours.changed(theirs, area, VISIBLY) * pixels > spot.but_for as f64
        });
        // Where a hidden field was, a dark page is nearly as dark.
        let center = spot.area.center();
        changed || self.hides(center) != other.hides(center)
    }
}

/// A screenshot, and what the screen showed later.
pub struct Since {
    before: Gray,
    after: Gray,
}

impl Since {
    /// What can be seen in `area` was there before. An empty page can also have
    /// come over another empty one: that is a no.
    pub fn was_there(&self, area: lines::Area) -> bool {
        let (width, height) = (self.after.width, self.after.height);
        (self.before.width, self.before.height) == (width, height)
            && Area::within(area.x, area.y, area.w, area.h, width, height).is_some_and(|area| {
                self.after.has_marks(area, VISIBLY)
                    && self.before.changed(&self.after, area, VISIBLY) <= PART_OF_THE_SPOT
            })
    }
}

fn changed_at(before: &Gray, after: &Gray, points: &[Point]) -> bool {
    let (width, height) = (before.width, before.height);
    if (after.width, after.height) != (width, height) {
        return true;
    }
    let spots = points
        .iter()
        .filter_map(|(x, y)| Area::within(x - SPOT, y - SPOT, 2 * SPOT, 2 * SPOT, width, height));
    before.changed(after, before.whole(), VISIBLY) > MOST_OF_THE_SCREEN
        || spots
            .into_iter()
            .any(|spot| before.changed(after, spot, VISIBLY) > PART_OF_THE_SPOT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{marked, painted, screen};
    use dardo_protocol::brain::FrameMeta;
    use futures_util::future::join;
    use std::future::pending;
    use tokio::time::{Instant, sleep, sleep_until};

    fn eyes() -> (Rc<FrameRing>, Rc<FrameHold>, Eyes) {
        let (ring, hold) = (Rc::new(FrameRing::new(8)), Rc::new(FrameHold::default()));
        let clock = SessionClock::start();
        (ring.clone(), hold.clone(), Eyes::new(ring, hold, clock))
    }

    #[test]
    fn sees_nothing_while_the_app_hides_something() {
        let (ring, hold, eyes) = eyes();
        assert!(eyes.look().is_none());
        ring.push(screen(0.0, None));
        assert_eq!(eyes.look().unwrap().t, 0.0);
        hold.report(Some("a password field".into()));
        assert!(eyes.look().is_none());
        assert_eq!(eyes.why_not(), "a password field");
        // What it showed before is old, until a new frame arrives.
        hold.report(None);
        assert!(eyes.look().is_none());
    }

    fn at_the_start(opened: bool) -> Act {
        let posted = Posted {
            at: 0.0,
            client_at: None,
        };
        Act {
            opened,
            ..posted.into()
        }
    }

    /// An action ended at the start, and the screen changes after so many
    /// milliseconds each time. When what is seen changed, and when it is seen,
    /// by somebody who looks from `from` on.
    async fn seen_after(changes: impl IntoIterator<Item = u64>, from: u64) -> (u64, u64) {
        let (ring, _, eyes) = eyes();
        ring.push(screen(0.0, None));
        let start = Instant::now();
        let changing = async {
            for ms in changes {
                sleep_until(start + Duration::from_millis(ms)).await;
                ring.push(screen(ms as f64 / 1000.0, Some((ms as usize % 200, 0))));
            }
            pending::<()>().await;
        };
        let looking = async {
            sleep(Duration::from_millis(from)).await;
            eyes.settled(at_the_start(false)).await;
            let seen = eyes.look().unwrap();
            ((seen.t * 1000.0).round() as u64, start.elapsed().as_millis() as u64)
        };
        tokio::select! { seen = looking => seen, () = changing => unreachable!() }
    }

    #[tokio::test(start_paused = true)]
    async fn looks_once_the_screen_has_reacted_and_settled() {
        assert_eq!(seen_after([200], 0).await, (200, 350));
        assert_eq!(seen_after([20], 0).await, (20, 250), "something was typed");
        assert_eq!(
            seen_after([20, 180], 0).await,
            (180, 330),
            "a button, and what it opens"
        );
        assert_eq!(seen_after([700], 0).await, (700, 850), "a slow app");
        assert_eq!(seen_after([200, 260, 320, 380], 0).await, (380, 530), "a window opened");
        assert_eq!(
            seen_after([200, 260], 1000).await,
            (260, 1000),
            "it has been still for long"
        );
        assert_eq!(seen_after([], 0).await, (0, 1000), "it changed nothing");
        assert_eq!(
            seen_after((1..50).map(|i| 90 * i), 0).await,
            (630, 650),
            "a video plays"
        );
    }

    /// A button that shows that it was pressed, and the window that it opens.
    #[tokio::test(start_paused = true)]
    async fn says_how_the_screen_took_it() {
        let (ring, _, eyes) = eyes();
        let changing = async {
            for (at, area) in [(20, [0, 0, 32, 24]), (160, [0, 0, 160, 120])] {
                sleep(Duration::from_millis(at)).await;
                let frame = screen(at as f64 / 1000.0, None);
                frame.describe(FrameMeta {
                    changed_rect: Some(area.into()),
                    ..FrameMeta::default()
                });
                ring.push(frame);
            }
        };
        let (look, ()) = join(eyes.settled(at_the_start(false)), changing).await;
        let expected = Look {
            first: Some(20),
            last: Some(160),
            look: 310,
            then: Some(0.25),
        };
        assert_eq!(look, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn what_was_opened_is_not_waited_for() {
        let (_, _, eyes) = eyes();
        let start = Instant::now();
        eyes.settled(at_the_start(true)).await;
        assert_eq!(start.elapsed(), SHOWS_WITHIN);
    }

    #[tokio::test(start_paused = true)]
    async fn a_picture_counts_from_when_the_app_acted_and_not_from_when_it_said_so() {
        // The clock of the app is 100 seconds ahead of this one.
        for (captured, took) in [(100.21, 400), (100.19, 1000)] {
            let (ring, _, eyes) = eyes();
            let start = Instant::now();
            let mut frame = screen(0.25, Some((40, 40)));
            frame.client_ts = Some(100.24);
            frame.describe(FrameMeta {
                captured: Some(captured),
                ..FrameMeta::default()
            });
            ring.push(frame);
            let posted = Posted {
                at: 0.0,
                client_at: Some(100.2),
            };
            eyes.settled(posted.into()).await;
            assert_eq!(start.elapsed().as_millis(), took, "{captured}");
        }
    }

    /// Something on the screen never rests, such as the sign of a program that works.
    #[tokio::test(start_paused = true)]
    async fn what_never_rests_is_not_what_an_act_did() {
        const PACE: Duration = Duration::from_millis(250);
        let area = |x, y, side| lines::Area { x, y, w: side, h: side };
        // A box that is ticked shows no more than that.
        let ticked = area(40, 60, 6);
        for (shows, nothing, after) in [(vec![], true, 1000), (vec![ticked], false, 501)] {
            let (ring, _, eyes) = eyes();
            let goes_on = async {
                for n in 0.. {
                    let mut there = vec![area(100 + 5 * (n % 3), 200, 10)];
                    // The act comes right before the seventh.
                    there.extend(shows.iter().filter(|_| n >= 8));
                    ring.push(marked(eyes.clock.now(), &there));
                    sleep(PACE).await;
                }
            };
            let acts = async {
                sleep(PACE * 6 - Duration::from_millis(1)).await;
                let start = Instant::now();
                let act = Act {
                    has_to_show: true,
                    ..Act::from(eyes.at(start))
                };
                (eyes.did_nothing(act).await, start.elapsed().as_millis())
            };
            let (did_nothing, took) = tokio::select! {
                told = acts => told,
                () = goes_on => unreachable!(),
            };
            assert_eq!((did_nothing, took), (nothing, after), "{shows:?}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn waits_for_a_newer_frame_that_may_be_seen() {
        let (ring, hold, eyes) = eyes();
        ring.push(screen(1.0, None));
        ring.push(screen(2.0, None));
        assert_eq!(eyes.newer_than(0.5).await.t, 2.0);
        let hidden = async {
            sleep(Duration::from_secs(5000)).await;
            hold.report(Some("a password field".into()));
            ring.push(screen(3.0, None));
            sleep(Duration::from_secs(1)).await;
            hold.report(None);
            ring.notify();
            sleep(Duration::from_secs(1)).await;
            let mut fresh = screen(4.0, None);
            fresh.hold_generation = hold.mark();
            ring.push(fresh);
        };
        let start = Instant::now();
        let (seen, ()) = join(eyes.newer_than(2.0), hidden).await;
        assert_eq!((seen.t, start.elapsed().as_secs()), (4.0, 5002));
    }

    #[tokio::test]
    async fn only_a_change_where_the_model_points_matters() {
        for (spot, points, moved) in [
            (Some((100, 100)), &[(110, 110)][..], true),
            (Some((100, 100)), &[(110, 200)], false),
            (Some((100, 100)), &[(110, 200), (95, 95)], true),
            (Some((100, 100)), &[], false),
            (None, &[(110, 110)], false),
        ] {
            let (ring, _, eyes) = eyes();
            let shown = ring.push(screen(0.0, None));
            ring.push(screen(1.0, spot));
            assert_eq!(eyes.moved(&shown, points.to_vec()).await, moved, "{spot:?} {points:?}");
        }
    }

    /// The page that comes after a password can be as dark as the one before.
    #[tokio::test]
    async fn where_a_hidden_field_was_a_dark_page_is_something_else() {
        let area = |x, y, w, h| lines::Area { x, y, w, h };
        let (page, field) = ((area(0, 0, 320, 240), 17), (area(60, 50, 100, 20), 0));
        let before = View::of(&painted(0.0, &[page, field])).await;
        let after = View::of(&painted(1.0, &[page])).await;
        let there = (110, 60);
        assert_eq!((before.hides(there), after.hides(there)), (true, false));
        let differs = |other: &View| before.differs(other, Spot::around(there, 60));
        assert_eq!((differs(&before), differs(&after)), (false, true));
    }

    #[tokio::test]
    async fn another_view_or_another_size_is_a_change_anywhere() {
        let (ring, _, eyes) = eyes();
        let shown = ring.push(screen(0.0, None));
        assert!(!eyes.moved(&shown, vec![(1, 1)]).await);
        ring.push(crate::testing::view(1.0, 320, 240, 250));
        assert!(eyes.moved(&shown, vec![]).await);
        ring.push(crate::testing::view(2.0, 400, 240, 90));
        assert!(eyes.moved(&shown, vec![]).await);
    }
}

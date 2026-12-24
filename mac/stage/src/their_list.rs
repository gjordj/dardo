//! What the user has to do, as they told it: how long they see the card of it, and
//! what on that is new or done.

use std::time::{Duration, Instant};

use crate::life::Life;
use crate::list::{DONE, Kind, List, Part, Step, fold};
use crate::small::Small;
use crate::stay::Stay;
use crate::touch::Touch;

/// Who has put something on it sees all of it for so long.
const LASTS: Duration = Duration::from_secs(6);
/// What is new is marked for so long.
const MARKED: Duration = Duration::from_secs(3);
/// When the card comes up for what they have done, they see it first as it was.
const BEFORE: Duration = Duration::from_millis(400);
/// What is done goes from a card that stays. One that does not is gone by then.
const GOES: Duration = Duration::from_secs(5);
/// So many lines fit well.
const MOST: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TheirList {
    /// In their order, and between them what was done since the card is there.
    things: Vec<Thing>,
    /// When that came up.
    since: Instant,
    /// Until then it is there, whether the pointer is on it or not.
    until: Instant,
    /// `None`: there is nothing to see of it.
    life: Option<Life>,
}

#[derive(Debug, Clone, PartialEq)]
struct Thing {
    says: String,
    how: How,
}

/// As one sees it on this card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    ToDo,
    /// It is on the list since then.
    New(Instant),
    /// It is no more on it since then.
    Done(Instant),
}

impl TheirList {
    /// Nothing of what was there before is new.
    pub fn new(all: &[String], now: Instant) -> TheirList {
        let thing = |says: &String| Thing {
            says: says.clone(),
            how: How::ToDo,
        };
        TheirList {
            things: all.iter().map(thing).collect(),
            since: now,
            until: now,
            life: None,
        }
    }

    /// All that is on it now. They see it when that is something else. Returns
    /// whether it is.
    pub fn go_on(&mut self, all: &[String], now: Instant) -> bool {
        if self.left().eq(all) {
            return false;
        }
        let mut done = now;
        if !self.is_open(now) {
            self.settle();
            done += BEFORE;
        }
        self.things.retain(|thing| thing.goes().is_none_or(|at| now < at));
        let old: Vec<&Thing> = self.things.iter().filter(|thing| !thing.is_done()).collect();
        // Whoever says it once more finds it at the end, as if it was new.
        let mut last: Option<usize> = None;
        let mut things: Vec<Thing> = Vec::with_capacity(all.len());
        for says in all {
            let place = old.iter().position(|old| old.says == *says);
            let how = match place {
                Some(there) if place >= last => old[there].how,
                _ => How::New(now),
            };
            last = last.max(place);
            things.push(Thing {
                says: says.clone(),
                how,
            });
        }
        let has_new = things.iter().any(|thing| thing.how == How::New(now));
        // What is gone stays for a moment where it was.
        let is_there = |thing: &Thing| all.iter().any(|says| is_same(says, &thing.says));
        for (place, thing) in self.things.iter().enumerate() {
            let how = match thing.how {
                How::Done(at) => How::Done(at),
                _ if is_there(thing) => continue,
                _ => How::Done(done),
            };
            let says = thing.says.clone();
            things.insert(place.min(things.len()), Thing { says, how });
        }
        let has_gone = things.iter().any(|thing| thing.how == How::Done(done));
        self.things = things;
        if has_new {
            self.open(LASTS, now);
        } else if has_gone {
            self.open(DONE, now);
        }
        true
    }

    /// They want to see it: for as long as it takes to read it. Returns whether
    /// anything is on it.
    pub fn show(&mut self, now: Instant) -> bool {
        if self.left().next().is_none() {
            return false;
        }
        if !self.is_open(now) {
            self.settle();
        }
        let words: Vec<&str> = self.left().take(MOST).map(String::as_str).collect();
        let read = Stay::to_read(&words.concat(), now).until();
        self.open(read.map_or(LASTS, |read| read - now).max(LASTS), now);
        true
    }

    /// So long from now on, or as long as it is there anyhow.
    fn open(&mut self, lasts: Duration, now: Instant) {
        if !self.is_open(now) {
            (self.since, self.until, self.life) = (now, now, Some(Life::open(now)));
        }
        self.until = self.until.max(now + lasts);
        if let Some(life) = &mut self.life {
            life.stay(Some(self.until - now), now);
        }
    }

    pub fn close(&mut self) {
        self.life = None;
    }

    /// Whether the pointer is on it now.
    pub fn point(&mut self, is_on: bool, now: Instant) {
        if let Some(life) = &mut self.life {
            life.point(is_on, now);
        }
    }

    fn is_open(&self, now: Instant) -> bool {
        self.life.is_some_and(|life| !life.is_gone(now))
    }

    /// What was new or done on the last card is not on the next one.
    fn settle(&mut self) {
        self.things.retain(|thing| !thing.is_done());
        self.things.iter_mut().for_each(|thing| thing.how = How::ToDo);
    }

    /// All that is still to do.
    fn left(&self) -> impl Iterator<Item = &String> {
        let left = self.things.iter().filter(|thing| !thing.is_done());
        left.map(|thing| &thing.says)
    }

    /// `None`: there is nothing to see of it.
    pub fn list(&self, now: Instant) -> Option<List<'_>> {
        let life = self.life.filter(|life| !life.is_gone(now))?;
        let is_through = self.left().next().is_none();
        // Something is always on the card.
        let goes = |thing: &Thing| thing.goes().filter(|_| !is_through);
        let things = self.things.iter();
        let things: Vec<&Thing> = things.filter(|thing| goes(thing).is_none_or(|at| now < at)).collect();
        // What it came up for is on it, wherever that is.
        let (places, more) = fold(things.len(), MOST, |place| usize::from(things[place].how == How::ToDo));
        let changes = things.iter().flat_map(|thing| [thing.settles(), goes(thing)]).flatten();
        Some(List {
            since: self.since,
            kind: Kind::Theirs,
            more,
            changes: changes.filter(|at| *at > now).min(),
            steps: places.into_iter().map(|place| things[place].step(place, now)).collect(),
            is_going_on: false,
            life,
            closes: Touch::DismissToDo,
        })
    }

    /// `None`: nothing is on it, or they see all of it.
    pub fn small(&self, now: Instant) -> Option<Small<'_>> {
        let mut left = self.left().filter(|_| !self.is_open(now));
        let says = left.next()?;
        let more = left.count();
        Some(Small {
            says,
            part: Part::ToCome,
            count: (more > 0).then(|| format!("+{more}")),
            is_going_on: false,
            opens: Touch::OpenToDo,
        })
    }
}

impl Thing {
    fn is_done(&self) -> bool {
        matches!(self.how, How::Done(_))
    }

    /// When it is marked no more.
    fn settles(&self) -> Option<Instant> {
        match self.how {
            How::New(since) => Some(since + MARKED),
            How::ToDo | How::Done(_) => None,
        }
    }

    /// When it is no more on the card.
    fn goes(&self) -> Option<Instant> {
        match self.how {
            How::Done(at) => Some(at + GOES),
            How::ToDo | How::New(_) => None,
        }
    }

    fn step(&self, place: usize, now: Instant) -> Step<'_> {
        let (part, was) = match (self.how, self.settles()) {
            (How::Done(at), _) => (Part::Done, Some((Part::ToCome, at))),
            (_, Some(settles)) if now < settles => (Part::New, None),
            (_, settles) => (Part::ToCome, settles.map(|settles| (Part::New, settles))),
        };
        Step {
            place,
            says: &self.says,
            part,
            was,
        }
    }
}

/// Whoever says it in capitals means the same.
fn is_same(one: &str, other: &str) -> bool {
    one.to_lowercase() == other.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LATER: f64 = 3600.0;

    struct World {
        list: TheirList,
        start: Instant,
    }

    impl World {
        /// This was on it yesterday.
        fn with(all: &[&str]) -> World {
            let start = Instant::now();
            let list = TheirList::new(&words(all), start);
            World { list, start }
        }

        fn at(&self, seconds: f64) -> Instant {
            self.start + Duration::from_secs_f64(seconds)
        }

        /// This is on it now. Returns whether that is something else.
        fn is(&mut self, all: &[&str], seconds: f64) -> bool {
            self.list.go_on(&words(all), self.at(seconds))
        }

        /// How much of its card one sees then, from 0 to 1.
        fn seen(&self, seconds: f64) -> f64 {
            let now = self.at(seconds);
            self.list.list(now).map_or(0.0, |list| list.life.opacity(now))
        }

        /// The lines on it, and how far each is.
        fn lines(&self, seconds: f64) -> Vec<(&str, Part)> {
            let list = self.list.list(self.at(seconds)).expect("one sees it");
            list.steps.iter().map(|step| (step.says, step.part)).collect()
        }
    }

    fn words(all: &[&str]) -> Vec<String> {
        all.iter().map(|one| (*one).into()).collect()
    }

    use Part::{Done, New, ToCome};

    #[test]
    fn what_was_there_before_is_nothing_new() {
        let mut world = World::with(&["Buy milk"]);
        assert_eq!(world.seen(0.0), 0.0);
        assert!(!world.is(&["Buy milk"], 1.0));
        assert_eq!(world.seen(1.5), 0.0);
        assert_eq!(world.list.small(world.at(1.5)).unwrap().says, "Buy milk");
    }

    #[test]
    fn what_they_put_on_it_is_marked_on_all_of_it() {
        let mut world = World::with(&["Buy milk"]);
        assert!(world.is(&["Buy milk", "Call Ana"], 10.0));
        assert_eq!([10.075, 10.15, 16.0].map(|at| world.seen(at)), [0.5, 1.0, 1.0]);
        assert_eq!([16.4, 16.8].map(|at| world.seen(at)), [0.5, 0.0], "after six seconds");
        assert_eq!(world.lines(10.0), [("Buy milk", ToCome), ("Call Ana", New)]);
        assert_eq!(world.lines(13.0), [("Buy milk", ToCome), ("Call Ana", ToCome)]);
        let list = |at: f64| world.list.list(world.at(at)).unwrap();
        assert_eq!(list(10.0).changes, Some(world.at(13.0)), "somebody paints it then");
        assert_eq!(list(13.0).steps[1].was, Some((New, world.at(13.0))));
        assert_eq!(list(13.0).changes, None);
    }

    #[test]
    fn one_after_the_other_is_new() {
        let mut world = World::with(&[]);
        world.is(&["Buy milk"], 0.0);
        world.is(&["Buy milk", "Call Ana"], 2.0);
        assert_eq!(world.lines(2.5), [("Buy milk", New), ("Call Ana", New)]);
        assert_eq!(world.lines(3.5), [("Buy milk", ToCome), ("Call Ana", New)]);
        assert_eq!(
            [8.0, 8.8].map(|at| world.seen(at)),
            [1.0, 0.0],
            "six seconds after the last"
        );
        world.is(&["Buy milk", "Call Ana", "Book the court"], 20.0);
        let marked = world.lines(20.0).into_iter().filter(|(_, part)| *part == New);
        assert_eq!(marked.count(), 1, "the others were on another card");
    }

    #[test]
    fn what_they_have_done_is_crossed_off_and_goes() {
        let mut world = World::with(&["Buy milk", "Call Ana", "Book the court"]);
        assert!(world.is(&["Buy milk", "Book the court"], 10.0));
        assert_eq!(
            world.lines(10.0),
            [("Buy milk", ToCome), ("Call Ana", Done), ("Book the court", ToCome)],
            "it is where it was"
        );
        let step = world.list.list(world.at(10.0)).unwrap().steps[1];
        assert_eq!(step.was, Some((ToCome, world.at(10.4))), "first they see it as it was");
        assert_eq!([14.0, 14.4, 14.8].map(|at| world.seen(at)), [1.0, 0.5, 0.0]);
        assert_eq!(world.list.small(world.at(15.0)).unwrap().count.as_deref(), Some("+1"));
    }

    #[test]
    fn a_line_that_is_done_goes_from_a_card_that_stays() {
        let mut world = World::with(&["Buy milk", "Call Ana"]);
        world.list.show(world.at(0.0));
        world.list.point(true, world.at(1.0));
        world.is(&["Call Ana"], 2.0);
        let was = world.list.list(world.at(2.0)).unwrap().steps[0].was;
        assert_eq!(was, Some((ToCome, world.at(2.0))), "they see it already");
        assert_eq!(world.lines(6.9).len(), 2);
        assert_eq!(world.list.list(world.at(6.9)).unwrap().changes, Some(world.at(7.0)));
        assert_eq!(world.lines(7.0), [("Call Ana", ToCome)]);
        world.is(&[], 10.0);
        assert_eq!(world.lines(LATER), [("Call Ana", Done)], "it is never empty");
    }

    #[test]
    fn the_last_one_is_seen_to_go_too() {
        let mut world = World::with(&["Buy milk"]);
        assert!(world.is(&[], 10.0));
        assert_eq!(world.lines(12.0), [("Buy milk", Done)]);
        assert_eq!([14.0, 14.8].map(|at| world.seen(at)), [1.0, 0.0]);
        assert_eq!(world.list.small(world.at(20.0)), None);
        assert!(
            !world.list.show(world.at(21.0)) && world.seen(21.5) == 0.0,
            "nothing is on it"
        );
    }

    #[test]
    fn whoever_says_it_twice_finds_it_at_the_end() {
        let mut world = World::with(&["Buy milk", "Call Ana"]);
        assert!(world.is(&["Call Ana", "Buy milk"], 1.0));
        assert_eq!(world.lines(1.0), [("Call Ana", ToCome), ("Buy milk", New)]);
        assert!(world.is(&["Call Ana", "buy MILK"], 20.0));
        assert_eq!(world.lines(20.0), [("Call Ana", ToCome), ("buy MILK", New)]);
    }

    #[test]
    fn who_asks_for_it_can_read_it() {
        let mut world = World::with(&["Buy milk"]);
        assert!(world.list.show(world.at(0.0)));
        assert_eq!([6.0, 6.8].map(|at| world.seen(at)), [1.0, 0.0]);
        let long = "Look for the bill of the new windows and send it to the bank";
        world.is(&["Buy milk", long], 10.0);
        world.list.close();
        assert!(world.list.show(world.at(20.0)));
        assert_eq!(world.lines(20.0), [("Buy milk", ToCome), (long, ToCome)], "none is new");
        assert_eq!(world.seen(27.0), 1.0, "it takes longer to read");
        world.is(&["Buy milk"], 21.0);
        assert_eq!(world.seen(27.0), 1.0, "what they do meanwhile does not take it away");
        assert_eq!(world.seen(40.0), 0.0);
    }

    #[test]
    fn it_waits_for_the_pointer() {
        let mut world = World::with(&[]);
        world.is(&["Buy milk"], 0.0);
        world.list.point(true, world.at(1.0));
        assert_eq!(world.seen(LATER), 1.0);
        world.list.point(false, world.at(LATER));
        assert_eq!([3.0, 3.8].map(|at| world.seen(LATER + at)), [1.0, 0.0]);
    }

    #[test]
    fn who_closes_it_sees_it_again_with_the_next_change() {
        let mut world = World::with(&["Buy milk"]);
        world.list.show(world.at(0.0));
        world.list.close();
        assert_eq!(world.seen(0.5), 0.0, "at once");
        assert!(world.list.small(world.at(0.5)).is_some());
        world.is(&["Buy milk", "Call Ana"], 1.0);
        assert_eq!(world.seen(1.5), 1.0);
    }

    #[test]
    fn a_long_one_has_what_is_new_and_says_how_many_more_there_are() {
        let all: Vec<String> = (1..=12).map(|number| format!("Thing {number}")).collect();
        let mut world = World::with(&[]);
        world.list = TheirList::new(&all[..11], world.start);
        world.list.go_on(&all, world.at(1.0));
        let more = |at: f64| world.list.list(world.at(at)).unwrap().more;
        for at in [1.0, 5.0] {
            let seen: Vec<&str> = world.lines(at).into_iter().map(|(says, _)| says).collect();
            let expected = ["Thing 1", "Thing 2", "Thing 3", "Thing 4", "Thing 5", "Thing 12"];
            assert_eq!((seen, more(at)), (expected.into(), 6), "after {at} s");
        }
    }
}

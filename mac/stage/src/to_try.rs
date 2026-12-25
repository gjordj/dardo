//! Things for the user to try: how long they see the list of them.

use std::time::{Duration, Instant};

use crate::life::Life;
use crate::list::{DONE, Kind, List, Part, Step, Talk};
use crate::touch::Touch;

/// Who does nothing with what is new has read it by then.
const LASTS: Duration = Duration::from_secs(60);
/// Who has done some of what comes first, and no more of it for so long, goes
/// their own way.
const RESTS: Duration = Duration::from_secs(600);

/// What newer versions of Dardo bring.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatsNew {
    pub title: String,
    /// What the user can do, and whether they have. What is in quotes is for them
    /// to say.
    pub tries: Vec<(String, bool)>,
    /// `None`: somebody hears them.
    pub talk: Option<Talk>,
}

/// What somebody does who has never used it, one thing after the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstSteps {
    /// What Dardo itself does before they can begin, and how far that is.
    /// `None`: they can.
    pub waits: Option<String>,
    /// What the user can do, and whether they have.
    pub tries: Vec<(String, bool)>,
}

/// As they see it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ToTry {
    /// `None`: it is what somebody does first.
    news: Option<News>,
    waits: Option<String>,
    /// What they can do, and when it was known that they have.
    tries: Vec<(String, Option<Instant>)>,
    since: Instant,
    /// `None`: they have closed it, and do not want to see it again.
    life: Option<Life>,
}

#[derive(Debug, Clone, PartialEq)]
struct News {
    title: String,
    talk: Option<Talk>,
}

impl ToTry {
    pub fn news(new: &WhatsNew, now: Instant) -> ToTry {
        let news = News {
            title: new.title.clone(),
            talk: new.talk.clone(),
        };
        ToTry::new(Some(news), None, &new.tries, now)
    }

    pub fn first(steps: &FirstSteps, now: Instant) -> ToTry {
        ToTry::new(None, steps.waits.clone(), &steps.tries, now)
    }

    fn new(news: Option<News>, waits: Option<String>, tries: &[(String, bool)], now: Instant) -> ToTry {
        let tries = tries.iter().map(|(says, tried)| (says.clone(), tried.then_some(now)));
        let mut to_try = ToTry {
            news,
            waits,
            tries: tries.collect(),
            since: now,
            life: Some(Life::open(now)),
        };
        to_try.stay(now);
        to_try
    }

    /// Whatever they have tried of it since, whoever hears them and however far
    /// Dardo itself is.
    pub fn is_same(&self, other: &ToTry) -> bool {
        fn all(of: &ToTry) -> impl Iterator<Item = &String> {
            let title = of.news.iter().map(|news| &news.title);
            title.chain(of.tries.iter().map(|(says, _)| says))
        }
        all(self).eq(all(other))
    }

    /// `other`: the same as it is now.
    pub fn go_on(&mut self, other: ToTry, now: Instant) {
        (self.news, self.waits) = (other.news, other.waits);
        let mut has_tried = false;
        for ((_, tried), (_, new)) in self.tries.iter_mut().zip(other.tries) {
            if tried.is_none() && new.is_some() {
                (*tried, has_tried) = (new, true);
            }
        }
        if has_tried {
            self.stay(now);
        }
    }

    /// The first ones wait until somebody begins.
    fn stay(&mut self, now: Instant) {
        let tried = self.tries.iter().filter(|(_, tried)| tried.is_some()).count();
        let lasts = match &self.news {
            _ if tried == self.tries.len() => Some(DONE),
            Some(_) => Some(LASTS),
            None => (tried > 0).then_some(RESTS),
        };
        if let Some(life) = &mut self.life {
            life.stay(lasts, now);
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

    /// `None`: there is nothing to see of it.
    pub fn list(&self, now: Instant) -> Option<List<'_>> {
        let last = self.tries.iter().filter_map(|(_, tried)| *tried).max();
        let parts = self.parts(|_| true);
        let before = self.parts(|at| Some(at) != last);
        let steps = self.tries.iter().zip(parts.iter().zip(before));
        let steps = steps.map(|((says, _), (part, was))| {
            let was = last.filter(|_| was != *part).map(|last| (was, last));
            (says, *part, was)
        });
        let waits = self.waits.iter().map(|says| (says, Part::Loads, None));
        let steps = waits.chain(steps).enumerate();
        let steps = steps.map(|(place, (says, part, was))| Step { place, says, part, was });
        Some(List {
            since: self.since,
            kind: match &self.news {
                Some(News { title, talk }) => Kind::News {
                    title,
                    talk: talk.as_ref(),
                },
                None => Kind::Steps,
            },
            steps: steps.collect(),
            more: 0,
            changes: None,
            is_going_on: false,
            life: self.life.filter(|life| !life.is_gone(now))?,
            closes: match self.news {
                Some(_) => Touch::DismissWhatsNew,
                None => Touch::DismissFirstSteps,
            },
        })
    }

    /// `counts`: whether they had tried what they tried at that moment.
    fn parts(&self, counts: impl Fn(Instant) -> bool) -> Vec<Part> {
        let mut next = if self.waits.is_some() { Part::ToCome } else { Part::Now };
        let part = |tried: Option<Instant>| match tried {
            Some(at) if counts(at) => Part::Done,
            _ if self.news.is_some() => Part::ToTry,
            _ => std::mem::replace(&mut next, Part::ToCome),
        };
        self.tries.iter().map(|(_, tried)| *tried).map(part).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{Cap, Keys};

    const LATER: f64 = 3600.0;
    const SAYS: [&str; 2] = ["Say “one”", "Say “two”"];

    struct World {
        to_try: ToTry,
        start: Instant,
        is_news: bool,
    }

    fn numbers(tried: [bool; 2]) -> WhatsNew {
        WhatsNew {
            title: "What’s new".into(),
            tries: SAYS.map(String::from).into_iter().zip(tried).collect(),
            talk: None,
        }
    }

    fn first(waits: Option<&str>, tried: [bool; 2]) -> FirstSteps {
        FirstSteps {
            waits: waits.map(String::from),
            tries: SAYS.map(String::from).into_iter().zip(tried).collect(),
        }
    }

    fn talk() -> Talk {
        Talk {
            text: ["Press ", "Control twice", " to talk"].map(String::from),
            keys: Keys::Twice(Cap {
                sign: Some('⌃'),
                name: "control".into(),
            }),
        }
    }

    impl World {
        fn new(is_news: bool) -> World {
            let start = Instant::now();
            World {
                to_try: made(is_news, [false; 2], start),
                start,
                is_news,
            }
        }

        fn at(&self, seconds: f64) -> Instant {
            self.start + Duration::from_secs_f64(seconds)
        }

        fn tried(&mut self, tried: [bool; 2], seconds: f64) {
            let now = self.at(seconds);
            self.to_try.go_on(made(self.is_news, tried, now), now);
        }

        /// How much of it one sees then, from 0 to 1.
        fn seen(&self, seconds: f64) -> f64 {
            let now = self.at(seconds);
            self.to_try.list(now).map_or(0.0, |list| list.life.opacity(now))
        }

        /// How far each is, and how far it was.
        fn parts(&self) -> Vec<(Part, Option<Part>)> {
            let list = self.to_try.list(self.start).unwrap();
            let step = |step: &Step| (step.part, step.was.map(|(was, _)| was));
            list.steps.iter().map(step).collect()
        }
    }

    fn made(is_news: bool, tried: [bool; 2], now: Instant) -> ToTry {
        match is_news {
            true => ToTry::news(&numbers(tried), now),
            false => ToTry::first(&first(None, tried), now),
        }
    }

    #[test]
    fn what_is_new_goes_by_itself_after_a_minute_without_them() {
        let mut world = World::new(true);
        assert_eq!([59.9, 60.4, 60.8].map(|at| world.seen(at)), [1.0, 0.5, 0.0]);
        world.tried([false, true], 50.0);
        assert_eq!([109.9, 110.8].map(|at| world.seen(at)), [1.0, 0.0], "they are at it");
        world.tried([true, true], 100.0);
        assert_eq!([104.0, 104.8].map(|at| world.seen(at)), [1.0, 0.0], "that was all");
    }

    #[test]
    fn what_they_do_first_stays_until_they_have_done_it() {
        let mut world = World::new(false);
        assert_eq!(world.seen(LATER), 1.0);
        world.tried([true, false], LATER);
        world.tried([true, true], LATER + 500.0);
        assert_eq!([504.0, 504.8].map(|at| world.seen(LATER + at)), [1.0, 0.0]);
    }

    #[test]
    fn who_has_begun_and_does_something_else_is_left_alone() {
        let mut world = World::new(false);
        world.tried([true, false], LATER);
        assert_eq!([600.0, 600.8].map(|at| world.seen(LATER + at)), [1.0, 0.0]);
    }

    #[test]
    fn what_comes_first_waits_until_somebody_hears_them() {
        use Part::{Done, Loads, Now, ToCome};
        let world = World::new(false);
        let parts = |to_try: &ToTry| -> Vec<(String, Part)> {
            let list = to_try.list(world.start).unwrap();
            list.steps
                .iter()
                .map(|step| (step.says.to_owned(), step.part))
                .collect()
        };
        let [one, two] = SAYS.map(String::from);
        let mut to_try = ToTry::first(&first(Some("62%"), [false; 2]), world.start);
        assert_eq!(
            parts(&to_try),
            [("62%".into(), Loads), (one.clone(), ToCome), (two.clone(), ToCome)]
        );
        for (waits, tried) in [(Some("63%"), [false; 2]), (None, [false, true])] {
            let next = ToTry::first(&first(waits, tried), world.start);
            assert!(to_try.is_same(&next));
            to_try.go_on(next, world.start);
        }
        assert_eq!(parts(&to_try), [(one, Now), (two, Done)]);
    }

    #[test]
    fn what_is_new_has_no_order_and_what_comes_first_has() {
        use Part::{Done, Now, ToCome, ToTry};
        let mut world = World::new(true);
        assert_eq!(world.parts(), [(ToTry, None), (ToTry, None)]);
        world.tried([false, true], 10.0);
        assert_eq!(world.parts(), [(ToTry, None), (Done, Some(ToTry))]);

        let mut world = World::new(false);
        assert_eq!(world.parts(), [(Now, None), (ToCome, None)]);
        world.tried([true, false], 10.0);
        assert_eq!(world.parts(), [(Done, Some(Now)), (Now, Some(ToCome))]);
        let was = world.to_try.list(world.start).unwrap().steps[0].was;
        assert_eq!(was, Some((Now, world.at(10.0))));

        // They may well begin with the second one.
        let mut world = World::new(false);
        world.tried([false, true], 10.0);
        assert_eq!(world.parts(), [(Now, None), (Done, Some(ToCome))]);
        world.tried([true, true], 20.0);
        assert_eq!(world.parts(), [(Done, Some(Now)), (Done, None)]);
    }

    #[test]
    fn who_has_closed_it_does_not_see_it_again() {
        for is_news in [true, false] {
            let mut world = World::new(is_news);
            world.to_try.close();
            world.tried([true, false], 1.0);
            assert_eq!(world.seen(1.5), 0.0);
        }
    }

    #[test]
    fn it_is_the_same_whatever_they_have_tried_and_whoever_hears_them() {
        let mut world = World::new(true);
        let mut muted = numbers([true, false]);
        muted.talk = Some(talk());
        let now = world.at(30.0);
        assert!(world.to_try.is_same(&ToTry::news(&muted, now)));
        world.to_try.go_on(ToTry::news(&muted, now), now);
        let kind = world.to_try.list(now).unwrap().kind;
        assert!(matches!(kind, Kind::News { talk: Some(said), .. } if *said == talk()));

        let mut in_spanish = numbers([false; 2]);
        in_spanish.tries[0].0 = "Di «uno»".into();
        assert!(!world.to_try.is_same(&ToTry::news(&in_spanish, now)));
        let other = WhatsNew {
            title: "Something else".into(),
            ..numbers([false; 2])
        };
        assert!(!world.to_try.is_same(&ToTry::news(&other, now)));
    }

    #[test]
    fn it_waits_for_the_pointer() {
        let mut world = World::new(true);
        world.to_try.point(true, world.at(1.0));
        assert_eq!(world.seen(LATER), 1.0);
        world.to_try.point(false, world.at(LATER));
        assert_eq!([3.0, 3.8].map(|at| world.seen(LATER + at)), [1.0, 0.0]);
    }
}

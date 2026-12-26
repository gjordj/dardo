//! What one sees of a list while its card is not there: a single line, small, in a
//! corner of the screen.

use crate::list::Part;
use crate::touch::Touch;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Small<'a> {
    /// The first thing that is to do, or the step that the agent is at.
    pub says: &'a str,
    pub part: Part,
    /// Behind that, and paler: how many more there are, or which step it is.
    pub count: Option<String>,
    /// The agent acts now, and does not wait for the user.
    pub is_going_on: bool,
    /// What a click on it does.
    pub opens: Touch,
}

/// What the Mac knows of a display on which something waits all day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Sight {
    /// Nobody sees what is on it.
    pub is_locked: bool,
    /// An app has all of it to itself.
    pub is_full_screen: bool,
}

impl Sight {
    pub fn has_room(self) -> bool {
        !self.is_locked && !self.is_full_screen
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use dardo_language::Written;
    use dardo_protocol::Label;
    use tokio::sync::watch;

    use super::*;
    use crate::choices::Choices;
    use crate::scene::Scene;
    use crate::stage::Stage;
    use crate::testing::to_do;

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        start: Instant,
        sight: Sight,
    }

    impl World {
        /// So much is on their list since yesterday.
        fn with(all: &[&str]) -> World {
            let start = Instant::now();
            let (stage, scene) = Stage::new(Choices::default(), start);
            let mut world = World {
                stage,
                scene,
                start,
                sight: Sight::default(),
            };
            world.list(all, 0.0);
            world
        }

        fn at(&self, seconds: f64) -> Instant {
            self.start + Duration::from_secs_f64(seconds)
        }

        fn list(&mut self, all: &[&str], seconds: f64) {
            let all: Vec<String> = all.iter().map(|one| (*one).into()).collect();
            self.stage.to_do(&all, self.at(seconds));
        }

        /// The agent has done so many of five things.
        fn plan(&mut self, done: usize, seconds: f64) {
            let steps = [
                "Open it",
                "Find the page",
                "Copy the total",
                "Write it down",
                "Close it",
            ];
            self.stage.label(Label::Working, self.at(seconds));
            self.stage.plan(&to_do(&steps, done), self.at(seconds));
        }

        fn touch(&mut self, touch: Touch, seconds: f64) {
            self.stage.touched(&touch, self.at(seconds));
        }

        /// What is large, and what is small then.
        fn seen(&self, seconds: f64) -> (Vec<&'static str>, Option<String>) {
            let (scene, now) = (self.scene.borrow(), self.at(seconds));
            let large = [(scene.list(now), "steps"), (scene.to_do(now), "theirs")];
            let large = large.into_iter().filter_map(|(list, name)| list.map(|_| name));
            let small = scene.small(self.sight, now);
            let small = small.map(|small| [small.says, small.count.as_deref().unwrap_or_default()].join(" "));
            (large.collect(), small.map(|small| small.trim().to_owned()))
        }
    }

    const LIST: [&str; 4] = ["Buy milk", "Call the dentist", "Look at the bill", "Book the court"];
    const MILK: &str = "Buy milk +3";

    /// When each of the two is there, and when it is not.
    #[test]
    fn one_sees_a_list_large_or_small_or_not_at_all() {
        type Happens = fn(&mut World);
        // What is on their list, what happens, and what is large and what small then.
        type Case<'a> = (&'a str, &'a [&'a str], Happens, &'a [&'a str], Option<&'a str>);
        let cases: [Case; 18] = [
            ("nothing is on it", &[], |_| {}, &[], None),
            ("one thing is", &["Buy milk"], |_| {}, &[], Some("Buy milk")),
            ("four are", &LIST, |_| {}, &[], Some(MILK)),
            (
                "they ask for it",
                &LIST,
                |world| assert!(world.stage.show_to_do(world.at(5.0))),
                &["theirs"],
                None,
            ),
            (
                "they click on the small one",
                &LIST,
                |world| world.touch(Touch::OpenToDo, 5.0),
                &["theirs"],
                None,
            ),
            (
                "and close the large one",
                &LIST,
                |world| {
                    world.touch(Touch::OpenToDo, 4.0);
                    world.touch(Touch::DismissToDo, 5.0);
                },
                &[],
                Some(MILK),
            ),
            (
                "they hide the small one",
                &LIST,
                |world| world.touch(Touch::HideSmall, 5.0),
                &[],
                None,
            ),
            (
                "they do not want it at all",
                &LIST,
                |world| {
                    let choices = Choices {
                        list_in_corner: false,
                        ..Choices::default()
                    };
                    world.stage.choose(choices);
                },
                &[],
                None,
            ),
            (
                "the agent is at work",
                &LIST,
                |world| world.plan(1, 5.0),
                &["steps"],
                Some(MILK),
            ),
            (
                "and they have closed that",
                &LIST,
                |world| {
                    world.plan(1, 4.0);
                    world.touch(Touch::DismissPlan, 5.0);
                },
                &[],
                Some("Find the page 2 of 5"),
            ),
            (
                "and nothing is on their own",
                &[],
                |world| {
                    world.plan(1, 4.0);
                    world.touch(Touch::DismissPlan, 5.0);
                },
                &[],
                Some("Find the page 2 of 5"),
            ),
            (
                "and they want to see it again",
                &LIST,
                |world| {
                    world.plan(1, 3.0);
                    world.touch(Touch::DismissPlan, 4.0);
                    world.touch(Touch::OpenPlan, 5.0);
                },
                &["steps"],
                Some(MILK),
            ),
            (
                "and they hide that too",
                &LIST,
                |world| {
                    world.plan(1, 3.0);
                    world.touch(Touch::DismissPlan, 4.0);
                    world.touch(Touch::HideSmall, 4.5);
                    world.plan(2, 5.0);
                },
                &[],
                None,
            ),
            (
                "and it is over",
                &LIST,
                |world| {
                    world.plan(1, 3.0);
                    world.touch(Touch::DismissPlan, 4.0);
                    world.plan(5, 5.0);
                },
                &[],
                Some(MILK),
            ),
            (
                "and it leaves off before the end",
                &LIST,
                |world| {
                    world.plan(1, 3.0);
                    world.touch(Touch::DismissPlan, 4.0);
                    world.stage.label(Label::Listening, world.at(5.0));
                },
                &[],
                Some(MILK),
            ),
            (
                "and the model thinks between two of its steps",
                &LIST,
                |world| {
                    world.plan(1, 3.0);
                    world.touch(Touch::DismissPlan, 4.0);
                    world.stage.label(Label::Listening, world.at(5.0));
                    world.stage.thinks(true, world.at(5.0));
                },
                &[],
                Some("Find the page 2 of 5"),
            ),
            (
                "an app has the whole screen",
                &LIST,
                |world| world.sight.is_full_screen = true,
                &[],
                None,
            ),
            (
                "the screen is locked",
                &LIST,
                |world| world.sight.is_locked = true,
                &[],
                None,
            ),
        ];
        for (name, all, happens, large, small) in cases {
            let mut world = World::with(all);
            happens(&mut world);
            assert_eq!(world.seen(5.5), (large.to_vec(), small.map(String::from)), "{name}");
        }
    }

    #[test]
    fn what_is_new_is_large_for_a_moment_and_then_small_again() {
        let mut world = World::with(&["Buy milk"]);
        world.list(&["Buy milk", "Call Ana"], 10.0);
        let small = Some("Buy milk +1".to_owned());
        for seconds in [10.0, 16.0, 16.7] {
            assert_eq!(world.seen(seconds), (vec!["theirs"], None), "after {seconds} s");
        }
        assert_eq!(world.seen(16.8), (vec![], small));
        // They have done all of it.
        world.list(&[], 20.0);
        assert_eq!(world.seen(24.0), (vec!["theirs"], None));
        assert_eq!(world.seen(26.0), (vec![], None));
    }

    #[test]
    fn what_they_have_hidden_is_back_when_something_on_it_is_another() {
        let mut world = World::with(&LIST);
        world.touch(Touch::HideSmall, 1.0);
        world.list(&LIST, 2.0);
        assert_eq!(world.seen(3600.0), (vec![], None), "the same once more");
        world.list(&LIST[1..], 3600.0);
        assert_eq!(world.seen(3601.0), (vec!["theirs"], None));
        assert_eq!(world.seen(3700.0).1.as_deref(), Some("Call the dentist +2"));

        world.touch(Touch::HideSmall, 3700.0);
        world.plan(0, 3701.0);
        world.touch(Touch::DismissPlan, 3702.0);
        assert_eq!(
            world.seen(3703.0).1.as_deref(),
            Some("Open it 1 of 5"),
            "that is new too"
        );
    }

    #[test]
    fn its_circle_turns_while_the_agent_acts() {
        let mut world = World::with(&LIST);
        let turns = |world: &World| {
            let scene = world.scene.borrow();
            let small = scene.small(world.sight, world.at(9.0)).unwrap();
            (small.part, small.is_going_on)
        };
        assert_eq!(turns(&world), (Part::ToCome, false));
        world.plan(2, 1.0);
        world.touch(Touch::DismissPlan, 2.0);
        assert_eq!(turns(&world), (Part::Now, true));
        world.stage.label(Label::Asking, world.at(3.0));
        assert_eq!(turns(&world), (Part::Now, false), "it waits for the user");
    }

    #[test]
    fn nobody_goes_on_with_what_did_not_work() {
        use dardo_system::testing::FakeDesk;

        use crate::landing::Landing;
        let mut world = World::with(&LIST);
        world.plan(2, 1.0);
        let failed = Landing::of_failure(&FakeDesk::new(), "I cannot find it.", &[]);
        world.stage.draw(failed, world.at(2.0)).unwrap();
        assert_eq!(world.seen(2.1), (vec![], Some(MILK.into())));
        world.plan(3, 3.0);
        assert_eq!(
            world.seen(3.1).1.as_deref(),
            Some("Write it down 4 of 5"),
            "now somebody does"
        );
    }

    #[test]
    fn it_counts_in_the_language_that_they_chose() {
        let mut world = World::with(&[]);
        world.stage.choose(Choices {
            shown_in: Written::of("es"),
            ..Choices::default()
        });
        world.plan(1, 1.0);
        world.touch(Touch::DismissPlan, 2.0);
        assert_eq!(world.seen(3.0).1.as_deref(), Some("Find the page 2 de 5"));
    }
}

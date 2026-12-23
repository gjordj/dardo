//! A line that would press or type something in a window of Freefall itself: only one that the brain has checked for it.

use std::process;

use freefall_protocol::NotDone;
use freefall_system::{App, Process, Window};

use super::Runner;
use crate::order::{Action, Refusal, Scope};

impl Runner {
    /// The brain asks the user before a line changes something of Freefall. But it looked before the lines in front of
    /// this one ran, and such a window can have come up since. `behind`: the app that gets the line when nothing comes to
    /// the front.
    pub(super) fn check_ours(&self, action: &Action, scope: &Scope, behind: Option<Process>) -> Result<(), Refusal> {
        let changes_nothing = matches!(
            action,
            Action::Move(_) | Action::Scroll { .. } | Action::Release(_) | Action::ReleaseMouse | Action::ReleaseAll
        );
        match scope.own || changes_nothing || !self.acts_in_ours(action, behind) {
            true => Ok(()),
            false => Err(Refusal::new(NotDone::StaleTarget)),
        }
    }

    fn acts_in_ours(&self, action: &Action, behind: Option<Process>) -> bool {
        let us = process::id() as i32;
        if let Some(app) = behind {
            return app.pid == us;
        }
        let place = match action {
            Action::HoldMouse(_) => Some(self.pointer()),
            _ => action.place(),
        };
        let in_front = |app: App| app.pid == us;
        match place {
            Some(place) => self.desk.clicked(place).is_some_and(|window| window.is_ours()),
            None => self.desk.front().is_some_and(in_front) || self.desk.windows().iter().any(Window::is_our_box),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use freefall_lines::Button;
    use freefall_protocol::Mode;
    use freefall_system::testing::FakeDesk;
    use freefall_system::{OwnWindows, Point, Rect};

    use super::*;
    use crate::brake::Brake;
    use crate::order::{Order, Target};
    use crate::testing::{FakePoster, FakeWorkspace};

    const EDITOR: i32 = 500;
    const EDITORS: Point = Point::new(50.0, 50.0);
    const OURS: Point = Point::new(550.0, 50.0);

    /// The editor on the left, and a window of Freefall on the right.
    struct World {
        desk: Arc<FakeDesk>,
        sent: FakePoster,
        runner: Runner,
    }

    fn world(layer: i64) -> World {
        let desk = Arc::new(FakeDesk::new());
        let us = process::id() as i32;
        desk.open_app(us, "Freefall", "org.example.freefall");
        desk.open_app(EDITOR, "Editor", "org.example.editor");
        desk.open_window(1, EDITOR, Rect::new(0.0, 0.0, 400.0, 400.0));
        desk.show(Window {
            id: 2,
            pid: us,
            owner: "Freefall".into(),
            layer,
            area: Rect::new(500.0, 0.0, 400.0, 400.0),
            alpha: 1.0,
        });
        let sent = FakePoster::default();
        let runner = Runner::new(
            desk.clone(),
            OwnWindows::default(),
            Box::new(sent.clone()),
            Box::new(FakeWorkspace::default()),
        );
        World { desk, sent, runner }
    }

    impl World {
        /// Whether the line was done, or else the code: then nothing went out.
        fn does(&mut self, action: &Action, mode: Mode, own: bool) -> Result<(), String> {
            self.does_in(None, action, mode, own)
        }

        /// The same with one app only.
        fn does_in(&mut self, app: Option<&str>, action: &Action, mode: Mode, own: bool) -> Result<(), String> {
            let app = app.map(|name| Target {
                name: name.into(),
                shared: None,
            });
            let scope = Scope { mode, app, own };
            let order = Order::Act(action.clone());
            let done = self.runner.run(&order, &scope, &Brake::default().ticket());
            assert!(self.sent.sent().is_empty() || done.is_ok(), "{action:?}");
            done.map(drop).map_err(|refused| refused.error.into())
        }
    }

    fn click(at: Point) -> Action {
        Action::Click {
            at,
            button: Button::Left,
            count: 1,
        }
    }

    fn stale() -> Result<(), String> {
        Err("stale_target".into())
    }

    #[test]
    fn nothing_is_pressed_in_a_window_of_freefall_that_was_not_checked_for_it() {
        for mode in [Mode::Drive, Mode::Background] {
            for (action, is_ours) in [
                (click(OURS), true),
                (click(EDITORS), false),
                (
                    Action::Drag {
                        from: OURS,
                        to: EDITORS,
                    },
                    true,
                ),
                (
                    Action::Drag {
                        from: EDITORS,
                        to: OURS,
                    },
                    false,
                ),
            ] {
                let refused = if is_ours { stale() } else { Ok(()) };
                assert_eq!(world(0).does(&action, mode, false), refused, "{action:?}");
                assert_eq!(world(0).does(&action, mode, true), Ok(()), "{action:?}");
            }
        }
        // The user answers there, and the clicks of the agent go beneath.
        assert_eq!(world(999).does(&click(OURS), Mode::Drive, false), Ok(()));
    }

    #[test]
    fn nothing_is_typed_while_a_window_of_freefall_has_the_keys() {
        let keys = [
            Action::Type("hello".into()),
            Action::Press(vec!["space"]),
            Action::Press(vec!["up"]),
            Action::Hold("down"),
        ];
        for (layer, in_front, is_ours) in [
            (0, process::id() as i32, true),
            (0, EDITOR, false),
            // The box under the icon has them while another app is in front.
            (3, EDITOR, true),
            (25, EDITOR, false),
            (999, EDITOR, false),
        ] {
            for action in &keys {
                let mut world = world(layer);
                world.desk.bring_forward(in_front);
                let refused = if is_ours { stale() } else { Ok(()) };
                assert_eq!(world.does(action, Mode::Drive, false), refused, "{action:?} on {layer}");
                assert_eq!(world.does(action, Mode::Drive, true), Ok(()), "{action:?} on {layer}");
            }
        }
    }

    /// The last line went to a window of Freefall there.
    #[test]
    fn behind_the_others_the_keys_follow_the_last_line() {
        let mut world = world(0);
        world.does(&click(OURS), Mode::Background, true).unwrap();
        let space = Action::Press(vec!["space"]);
        assert_eq!(world.does(&space, Mode::Background, false), stale());
        assert_eq!(world.does(&space, Mode::Background, true), Ok(()));
        world.does(&click(EDITORS), Mode::Background, false).unwrap();
        assert_eq!(world.does(&space, Mode::Background, false), Ok(()));
    }

    #[test]
    fn to_look_on_and_to_let_go_is_free() {
        let mut world = world(0);
        world.desk.bring_forward(process::id() as i32);
        let by = (0.0, 100.0);
        world.does(&Action::Hold("shift"), Mode::Drive, true).unwrap();
        for action in [
            Action::Move(OURS),
            Action::Scroll {
                at: OURS,
                by,
                reach: None,
            },
            Action::Release("shift"),
            Action::ReleaseAll,
            // No app hears of it.
            Action::Press(vec!["volumeup"]),
        ] {
            assert_eq!(world.does(&action, Mode::Drive, false), Ok(()), "{action:?}");
        }
        assert_eq!(
            world.does(&click(OURS), Mode::DryRun, false),
            Ok(()),
            "it says what it would do"
        );
    }

    /// A key goes to that app wherever it is, and no place says that it is ours.
    #[test]
    fn a_key_is_checked_also_when_freefall_is_the_only_app_to_act_in() {
        for (own, done) in [(false, stale()), (true, Ok(()))] {
            let mut world = world(0);
            world.desk.bring_forward(process::id() as i32);
            let key = Action::Press(vec!["space"]);
            assert_eq!(world.does_in(Some("Freefall"), &key, Mode::Drive, own), done);
        }
    }

    /// It goes down where the pointer is.
    #[test]
    fn a_button_that_is_held_is_checked_where_the_pointer_is() {
        let mut world = world(0);
        for (at, done) in [(EDITORS, Ok(())), (OURS, stale())] {
            world.does(&Action::Move(at), Mode::Drive, false).unwrap();
            assert_eq!(world.does(&Action::HoldMouse(Button::Left), Mode::Drive, false), done);
            world.does(&Action::ReleaseMouse, Mode::Drive, false).unwrap();
        }
    }
}

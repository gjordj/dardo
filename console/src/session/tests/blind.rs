//! What the hands are told that cannot see what is in front, as on Wayland.

use super::*;

#[derive(Default, Clone)]
struct Blind(Rc<Cell<u32>>);

impl Input for Blind {
    fn post(&mut self, _: &[PlannedEvent], _: Mode, _: Option<TargetBinding>) -> Result<(), String> {
        Ok(())
    }
    fn terminal_is_in_front(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn they_hear_when_the_user_is_in_the_terminal_and_stays_there() {
    // After a yes they go back to the window that it works in.
    for (typed, stays) in [("yes", 0), ("no", 1), ("the other one", 1), ("", 1)] {
        let hands = Blind::default();
        let told = hands.clone();
        let mut world = with(Mode::Drive, None, Platform::Linux, |backends| {
            backends.input = Box::new(hands);
        });
        world.fakes.desk.borrow_mut().windows = None;
        world = world.at_work();
        assert_eq!(told.0.take(), 1, "they have asked for something");
        let question = json!({"confirm_id": "c", "summary": "Send it?", "countdown_s": 4, "by_itself": false});
        world.brain.say("confirm.request", question);
        world.client.pump(Duration::ZERO).unwrap();
        world.client.answer(typed).unwrap();
        assert_eq!(told.0.take(), stays, "{typed:?}");
    }
}

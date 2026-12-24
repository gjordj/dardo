//! Whether they are at the Mac and between two things, as far as their mouse
//! and their keyboard tell.

use std::time::Duration;

use dardo_system::{Desk, Point};
use tokio::time::Instant;

/// Who has pressed nothing for so long is not in the middle of a word.
const LASTS: Duration = Duration::from_secs(3);
/// Who has touched nothing for so long may have gone.
pub(super) const THERE: Duration = Duration::from_secs(60);

/// It knows only what it has seen. So somebody has to look all the time.
#[derive(Default)]
pub(super) struct Pause(Option<Seen>);

struct Seen {
    touches: u32,
    pointer: Point,
    pressed: Instant,
    /// `None`: they have touched nothing since the first look.
    moved: Option<Instant>,
}

impl Pause {
    /// Whether it is one now.
    pub fn look(&mut self, desk: &dyn Desk) -> bool {
        let (now, touches, pointer) = (Instant::now(), desk.touches(), desk.pointer());
        let seen = self.0.get_or_insert(Seen {
            touches,
            pointer,
            pressed: now,
            moved: None,
        });
        if seen.touches != touches {
            (seen.touches, seen.pressed, seen.moved) = (touches, now, Some(now));
        }
        if seen.pointer != pointer {
            (seen.pointer, seen.moved) = (pointer, Some(now));
        }
        let is_there = seen.moved.is_some_and(|at| at.elapsed() <= THERE);
        is_there && seen.pressed.elapsed() >= LASTS
    }
}

#[cfg(test)]
mod tests {
    use dardo_system::testing::FakeDesk;
    use tokio::time::sleep;

    use super::*;

    struct World {
        pause: Pause,
        desk: FakeDesk,
    }

    impl World {
        fn new() -> World {
            World {
                pause: Pause::default(),
                desk: FakeDesk::new(),
            }
        }

        /// It looks each second, and the last answer counts.
        async fn after(&mut self, seconds: u64) -> bool {
            let mut is_one = self.pause.look(&self.desk);
            for _ in 0..seconds {
                sleep(Duration::from_secs(1)).await;
                is_one = self.pause.look(&self.desk);
            }
            is_one
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_one_when_they_have_just_stopped() {
        let mut world = World::new();
        assert!(!world.after(100).await, "nobody has touched anything");
        world.desk.touch();
        assert!(!world.after(2).await, "they are at it");
        assert!(world.after(1).await);
        world.desk.touch();
        assert!(!world.after(0).await);
        assert!(world.after(60).await);
        assert!(!world.after(1).await, "they may have gone");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn who_only_moves_the_pointer_reads() {
        let mut world = World::new();
        world.after(0).await;
        world.desk.point(Point::new(5.0, 5.0));
        assert!(!world.after(2).await, "they may have pressed something before");
        assert!(world.after(1).await);
        world.desk.point(Point::new(6.0, 5.0));
        assert!(world.after(0).await, "that is no work");
    }
}

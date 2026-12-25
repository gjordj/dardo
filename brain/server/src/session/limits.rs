//! Tells the app how much of the user's plan is used, for as long as they want to see it.

use std::convert::Infallible;

use dardo_kernel::LimitsNow;
use dardo_kernel::job::unless;
use dardo_protocol::ev;
use tokio::sync::watch;

use super::wire::Wire;

/// `wanted`: they may turn it on and off at any time. While nobody wants it nothing of
/// it is kept.
pub async fn tell(wanted: &watch::Sender<bool>, limits: &LimitsNow, wire: &Wire) -> Infallible {
    let mut wanted = wanted.subscribe();
    loop {
        // What it waits for ends with the session, and this with it.
        if *wanted.borrow_and_update() {
            let _ = unless(wanted.changed(), follow(limits, wire)).await;
        } else {
            limits.forget();
            let _ = wanted.changed().await;
        }
    }
}

/// What is known, and then each time that somebody says it.
async fn follow(limits: &LimitsNow, wire: &Wire) -> Infallible {
    let mut known = limits.follow();
    loop {
        let told = known.borrow_and_update().clone();
        if let Some(limits) = told {
            wire.tell(ev::LIMITS_NOW, &limits);
        }
        // Whoever follows them holds those who say them, too.
        let _ = known.changed().await;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_kernel::{Limit, Limits};
    use serde_json::{Value, json};
    use tokio::time::sleep;

    use crate::session::testing::World;

    fn week(percent: u32) -> Limits {
        Limits {
            at: 1_790_000_000.0,
            all: vec![Limit {
                hours: 168,
                percent,
                until: 1_790_300_000.0,
            }],
        }
    }

    /// What the app was told until now.
    async fn told(world: &World) -> Vec<Value> {
        sleep(Duration::from_millis(1)).await;
        let told = world.app.heard("limits.now");
        told.iter().map(|limits| limits["all"][0]["percent"].clone()).collect()
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_app_is_told_for_as_long_as_its_user_wants_to_see_it() {
        let world = World::unseen(json!({}));
        let limits = world.place.config.limits.clone();
        let turn = async |on: bool| world.say("session.update", json!({"limits": on})).await;
        limits.say(week(5));
        assert!(told(&world).await.is_empty(), "nobody has turned it on");
        turn(true).await;
        assert!(told(&world).await.is_empty(), "and nothing was kept until then");
        limits.say(week(94));
        assert_eq!(told(&world).await, [94]);
        turn(false).await;
        limits.say(week(95));
        turn(true).await;
        assert_eq!(told(&world).await, [94], "what was known is forgotten");
        limits.say(week(96));
        assert_eq!(told(&world).await, [94, 96]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_app_can_want_it_from_the_start() {
        let world = World::unseen(json!({"limits": true}));
        assert!(told(&world).await.is_empty());
        world.place.config.limits.say(week(5));
        assert_eq!(told(&world).await, [5]);
    }
}

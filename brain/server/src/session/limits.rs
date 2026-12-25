//! Tells the app how much of the user's plan is used, for as long as they want to see it.
//! What Claude Code says after an answer is enough while they use it here. They use the
//! same plan elsewhere, too, so it is asked when nobody has said anything for a while.

use std::convert::Infallible;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dardo_kernel::job::unless;
use dardo_kernel::{Limits, LimitsNow};
use dardo_protocol::ev;
use futures_util::future::join;
use tokio::sync::watch::Receiver;
use tokio::time::sleep;

use super::wire::Wire;
use super::workplace::Workplace;

/// So long nobody asks for something newer, in seconds.
const FRESH: f64 = 15.0 * 60.0;
/// Each question that nobody answers makes the next one wait so many times as long, and
/// after so many that is all.
const LONGER: f64 = 4.0;
const AT_MOST: i32 = 3;
/// Looks so often whether somebody has to ask.
const LOOKS: Duration = Duration::from_secs(60);

/// They may turn it on and off at any time. While nobody wants it nobody is asked, and
/// nothing of it is kept. `is_at_work`: whether something goes on for the user.
pub async fn tell(place: &Workplace, is_at_work: impl Fn() -> bool) -> Infallible {
    let limits = &place.config.limits;
    let mut wanted = place.terms.limits.subscribe();
    loop {
        // What it waits for ends with the session, and this with it.
        if *wanted.borrow_and_update() {
            let tells = join(follow(limits, &place.client.wire), keep_fresh(place, &is_at_work));
            let _ = unless(wanted.changed(), tells).await;
        } else {
            limits.let_go();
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

/// Asks at once where nobody has said anything, and only while nobody waits for
/// something else.
async fn keep_fresh(place: &Workplace, is_at_work: impl Fn() -> bool) -> Infallible {
    let mut known = place.config.limits.follow();
    let mut asked = None;
    loop {
        // They have signed in, and what was asked before was about another account.
        if known.has_changed().unwrap_or(false) && known.borrow_and_update().is_none() {
            asked = None;
        }
        let at = since_1970();
        if is_due(said(&known), asked, at) && place.config.online.is() && !is_at_work() {
            place.services.ask_limits().await;
            let in_vain = match said(&known) {
                Some(said) if said >= at => 0,
                _ => asked.map_or(1, |asked: Asked| asked.in_vain + 1),
            };
            asked = Some(Asked { at, in_vain });
        }
        sleep(LOOKS).await;
    }
}

/// When somebody said it last. That there is no plan can be over with the next sign-in.
fn said(known: &Receiver<Option<Limits>>) -> Option<f64> {
    let known = known.borrow();
    let limits = known.as_ref().filter(|limits| !limits.all.is_empty());
    limits.map(|limits| limits.at)
}

#[derive(Debug, Clone, Copy)]
struct Asked {
    at: f64,
    /// So many in a row that nobody answered.
    in_vain: i32,
}

/// `said`: when somebody said it last. All of it by the clock on the wall, which goes on
/// while the computer sleeps, and which somebody may put right.
fn is_due(said: Option<f64>, asked: Option<Asked>, now: f64) -> bool {
    let is_over = |since: f64, holds: f64| (now - since).abs() >= holds;
    let waits = |asked: Asked| FRESH * LONGER.powi(asked.in_vain.min(AT_MOST));
    said.is_none_or(|at| is_over(at, FRESH)) && asked.is_none_or(|asked| is_over(asked.at, waits(asked)))
}

fn since_1970() -> f64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_secs_f64()
}

#[cfg(test)]
mod tests {
    use dardo_kernel::Limit;
    use serde_json::{Value, json};

    use super::*;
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

    /// So often somebody has asked until a second after so many minutes.
    async fn asked_after(world: &World, minutes: u64) -> usize {
        sleep(Duration::from_secs(60 * minutes + 1)).await;
        world.services.asks_limits.get()
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_asked_at_once_and_only_while_they_want_to_see_it() {
        let world = World::unseen(json!({}));
        assert_eq!(asked_after(&world, 600).await, 0, "nobody wants to see it");
        world.say("session.update", json!({"limits": true})).await;
        assert_eq!(asked_after(&world, 0).await, 1);
        // The clock on the wall stands still here.
        assert_eq!(asked_after(&world, 600).await, 1);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nobody_is_asked_while_something_goes_on_or_there_is_no_internet() {
        let world = World::unseen(json!({"limits": true}));
        let online = &world.place.config.online;
        online.set(false);
        let turn = world.place.floor.take().unwrap();
        assert_eq!(asked_after(&world, 5).await, 0, "there is no internet");
        online.set(true);
        assert_eq!(asked_after(&world, 5).await, 0, "it does something for them");
        drop(turn);
        assert_eq!(asked_after(&world, 1).await, 1);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_asked_again_once_they_have_signed_in() {
        let world = World::unseen(json!({"limits": true}));
        assert_eq!(asked_after(&world, 10).await, 1);
        world.place.config.limits.forget();
        assert_eq!(asked_after(&world, 1).await, 2);
    }

    #[test]
    fn it_is_asked_when_nobody_has_said_it_for_a_while() {
        const NOW: f64 = 1_790_000_000.0;
        const HOUR: f64 = 3600.0;
        let ago = |seconds: f64| Some(NOW - seconds);
        for (said, is_due_then) in [
            (None, true),
            (ago(0.0), false),
            (ago(899.0), false),
            (ago(900.0), true),
            // The clock was wrong when somebody said it.
            (ago(-HOUR), true),
        ] {
            assert_eq!(is_due(said, None, NOW), is_due_then, "{said:?}");
        }
        for (in_vain, waits) in [
            (0, HOUR / 4.0),
            (1, HOUR),
            (2, 4.0 * HOUR),
            (3, 16.0 * HOUR),
            (9, 16.0 * HOUR),
        ] {
            let asked = |seconds| {
                Some(Asked {
                    at: NOW - seconds,
                    in_vain,
                })
            };
            assert!(!is_due(None, asked(waits - 1.0), NOW), "{in_vain}");
            assert!(is_due(None, asked(waits), NOW), "{in_vain}");
            assert!(!is_due(ago(60.0), asked(waits), NOW), "somebody has said it meanwhile");
        }
    }
}

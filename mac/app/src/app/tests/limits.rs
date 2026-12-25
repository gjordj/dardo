//! How much of their plan with Claude is used: only while they want to see it.

use super::*;
use crate::app::telling::since_1970;
use crate::limits::Used;

/// Of the week, as the brain says it: it begins anew in so many seconds.
fn week(percent: u32, ends_in: f64) -> Value {
    let now = since_1970();
    json!({"at": now, "all": [{"hours": 168, "percent": percent, "until": now + ends_in}]})
}

impl World {
    async fn shows_limits(&self, on: bool) {
        self.change(move |settings| settings.shows_limits = on).await;
    }

    /// What the brain says of it, and the percent that they see then.
    async fn is_told(&self, limits: Value) -> Option<u32> {
        self.say("limits.now", limits).await;
        self.percent()
    }

    fn percent(&self) -> Option<u32> {
        match self.view().used {
            Used::So(limit) => Some(limit.percent),
            Used::Unknown => None,
            Used::NoPlan => panic!("there is one"),
        }
    }
}

#[tokio::test(flavor = "local")]
async fn they_see_it_from_when_they_want_to_until_they_do_not() {
    let world = World::ready().await;
    assert_eq!(world.is_told(week(5, 9000.0)).await, None, "nobody wants to see it");
    world.shows_limits(true).await;
    let heard = world.brain().heard();
    assert!(matches!(&heard[..], [ClientEvent::SessionUpdate(new)] if new.limits == Some(true)));
    assert_eq!(world.percent(), None, "nothing was kept of before");
    assert_eq!(world.is_told(week(93, 9000.0)).await, Some(93));
    assert_eq!(world.is_told(week(94, 9000.0)).await, Some(94));
    world.shows_limits(false).await;
    assert_eq!(world.percent(), None);
    world.shows_limits(true).await;
    assert_eq!(world.percent(), None);
}

#[tokio::test(flavor = "local")]
async fn none_is_there_of_a_week_that_is_over() {
    let world = World::ready().await;
    world.shows_limits(true).await;
    assert_eq!(world.is_told(week(94, 9000.0)).await, Some(94));
    assert_eq!(world.is_told(week(94, -1.0)).await, None);
    world.say("limits.now", json!({"at": since_1970(), "all": []})).await;
    assert_eq!(world.view().used, Used::NoPlan);
}

/// It would be the number of another account, or of nobody.
#[tokio::test(flavor = "local")]
async fn another_model_begins_without_a_number() {
    let world = World::ready().await;
    world.shows_limits(true).await;
    assert_eq!(world.is_told(week(94, 9000.0)).await, Some(94));
    world
        .change(|settings| settings.model = Some("ollama:qwen3-vl:4b".into()))
        .await;
    world.until(|view| view.used == Used::NoPlan).await;
    world.change(|settings| settings.model = Some(CLAUDE.into())).await;
    let view = world.until(|view| view.used != Used::NoPlan).await;
    assert_eq!(view.used, Used::Unknown, "until somebody says it again");
}

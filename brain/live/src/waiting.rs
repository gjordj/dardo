//! How long a model waits for something that is not on the screen yet, such as a film that
//! is being made. As long as it is not there the model writes LOOK and nothing else.

use std::time::Duration;

use dardo_kernel::Look;
use tokio::time::{Instant, sleep, timeout};

use crate::eyes::Eyes;
use crate::sight::Sight;

const A_SECOND: Duration = Duration::from_secs(1);
/// It looks again after that at the latest.
const A_MINUTE: Duration = Duration::from_secs(60);
/// What is not there by then does not come any more.
const HALF_AN_HOUR: Duration = Duration::from_secs(30 * 60);
/// Two pictures are compared once in so long. A sign that turns makes many.
const COMPARES: Duration = Duration::from_millis(500);

#[derive(Debug, Default)]
pub struct Waiting {
    since: Option<Instant>,
}

impl Waiting {
    /// It has waited before, and nothing came. What opens after a click is there by then.
    pub fn is_long(&self) -> bool {
        self.since.is_some()
    }

    /// Until the screen shows something that the model has not seen, or until it has waited
    /// as long again as it has so far. `None`: it has waited long enough.
    pub async fn goes_on(&mut self, eyes: &Eyes, sight: &Sight) -> Option<Look> {
        let so_far = self.since.get_or_insert_with(Instant::now).elapsed();
        if so_far >= HALF_AN_HOUR {
            return None;
        }
        let most = so_far.clamp(A_SECOND, A_MINUTE);
        // Where a film plays there is something new each time.
        let least = most.min(so_far / 4);
        let began = eyes.at(Instant::now());
        let news = async {
            loop {
                let (seen, next) = (eyes.changes(), sleep(COMPARES));
                if let Some(now) = eyes.look()
                    && !sight.has(eyes, &now).await
                {
                    return;
                }
                eyes.wait_change(seen, A_MINUTE).await;
                next.await;
            }
        };
        sleep(least).await;
        let _ = timeout(most - least, news).await;
        // What comes may still open or slide.
        Some(eyes.settle(began, Duration::ZERO).await)
    }
}

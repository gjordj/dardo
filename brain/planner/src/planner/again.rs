//! After a call to the model that failed: whether to ask it once more.

use dardo_kernel::ModelError;
use dardo_kernel::clock::seconds;
use tokio::time::sleep;

use super::Planner;

/// The kinds of failure a turn was already planned again for.
#[derive(Default)]
pub(super) struct Tried {
    unreadable: bool,
    blip: bool,
}

impl Tried {
    pub(super) fn any(&self) -> bool {
        self.unreadable || self.blip
    }
}

impl Planner {
    /// Whether to plan the turn again after a failed call that ran nothing:
    /// once for a reply the server could not read, and once for a busy server
    /// or a broken connection.
    pub(super) async fn worth_another_try(&self, error: &ModelError, tried: &mut Tried) -> bool {
        if error.unreadable_reply() && !std::mem::replace(&mut tried.unreadable, true) {
            self.runner.story.tell(
                "Your last reply could not be read by the model server. Answer in plain command lines only, one per \
                 line, with no XML or tool-call markup.",
            );
            return true;
        }
        match error.blip_delay() {
            Some(wait) if !std::mem::replace(&mut tried.blip, true) => {
                sleep(seconds(wait)).await;
                true
            }
            _ => false,
        }
    }
}

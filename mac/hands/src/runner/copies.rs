//! The keys that put a picture of the screen into the clipboard.

use std::time::{Duration, Instant};

use freefall_lines::keys::copies_the_screen;
use freefall_protocol::{Mode, NotDone};

use super::Runner;
use super::send::LOOK;
use crate::brake::Ticket;
use crate::order::{Action, Done, Order, Refusal, Scope};

/// Large screens take macOS a while, and longer when the Mac has a lot to do.
const TAKES: Duration = Duration::from_secs(8);

/// What the clipboard was before the keys, by its number.
pub(super) struct Copying(isize);

impl Runner {
    pub(super) fn copying_of(&self, order: &Order, scope: &Scope) -> Option<Copying> {
        let Order::Act(Action::Press(keys)) = order else {
            return None;
        };
        let acts = matches!(scope.mode, Mode::Drive | Mode::Background);
        (acts && copies_the_screen(keys)).then(|| Copying(self.workspace.clipboard()))
    }

    /// Waits until the picture is there: the next line may paste it.
    pub(super) fn sees_it_copied(
        &self,
        Copying(before): Copying,
        done: Done,
        ticket: &Ticket,
    ) -> Result<Done, Refusal> {
        let until = Instant::now() + TAKES;
        while self.workspace.clipboard() == before {
            if Instant::now() >= until {
                return Err(Refusal::new(NotDone::CopyFailed).since(done.at));
            }
            if !ticket.rest(LOOK) {
                break;
            }
        }
        Ok(done)
    }
}

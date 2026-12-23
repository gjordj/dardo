//! What is open already comes to the front, and nothing opens once more.

use freefall_lines::Tab as Wanted;
use freefall_protocol::{Mode, NotDone};

use super::Runner;
use crate::brake::Ticket;
use crate::order::{Done, Refusal, Scope};

impl Runner {
    /// Nothing that opens has that name: a tab or a window may have it. `unknown`: the answer when none has. It names
    /// none of those that are there, since nobody asked for a tab.
    pub(super) fn open_a_tab_called(
        &mut self,
        name: &str,
        scope: &Scope,
        ticket: &Ticket,
        unknown: Refusal,
    ) -> Result<Done, Refusal> {
        if scope.mode == Mode::Background {
            return Err(unknown);
        }
        match self.tab(&Wanted::Named(name.into()), scope, ticket) {
            Ok(done) => Ok(Done {
                was_open: done.opened.is_some(),
                ..done
            }),
            Err(refused) => Err(match NotDone::of(&refused.error) {
                Some(NotDone::NoTab | NotDone::NoTargetApp) => unknown,
                _ => refused,
            }),
        }
    }
}

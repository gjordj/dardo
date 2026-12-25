//! How much of the user's plan with Claude is used, for as long as they want to see it.

use std::time::Duration;

use dardo_kernel::config::split_spec;

use super::telling::since_1970;
use super::{App, Errand};
use crate::limits::Used;

/// A number holds until its limit begins anew, or until it is too old.
const LOOKS: Duration = Duration::from_secs(60);

impl App {
    pub(super) fn show_limits(&mut self) {
        let is_wanted = self.view.settings.shows_limits;
        self.limits.take_if(|_| !is_wanted);
        let told = self.limits.as_ref().map(|limits| Used::of(limits, since_1970()));
        let has_none = is_wanted && self.thinker.is_some() && !self.asks_claude_code();
        self.view.used = told.unwrap_or(if has_none { Used::NoPlan } else { Used::Unknown });
        self.look_while(self.limits.is_some(), Errand::Limits, LOOKS, App::show_limits);
    }

    /// Another account may have another plan, and another model none.
    pub(super) fn forget_limits(&mut self) {
        self.limits = None;
        if let Some(thinker) = &self.thinker {
            thinker.config.limits.forget();
        }
    }

    fn asks_claude_code(&self) -> bool {
        let mut models = self.models().into_iter().flatten();
        models.any(|model| split_spec(model).0 == "claude-code")
    }
}

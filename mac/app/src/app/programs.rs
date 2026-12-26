//! Other programs of the user may ask it for something, once they let them.

use futures_util::stream::once;

use super::{App, Errand, then};
use crate::notice::Notice;

impl App {
    pub(super) fn let_programs_ask(&self) {
        let brain = self.thinker.as_ref().map(|thinker| &thinker.brain);
        if let Some(Ok(brain)) = brain {
            brain.let_programs_ask(self.view.settings.programs_ask);
        }
    }

    pub(super) fn add_to_claude(&mut self) {
        if self.errands.is_under_way(&Errand::AddsToClaude) {
            return;
        }
        let adds = self.ports.brains.add_to_claude();
        let news = async move {
            let added = adds.await;
            then(|app| match added {
                Ok(()) => app.view.added_to_claude = true,
                Err(why) => app.notify(&Notice::new(app.shown().claude.was_not_told, why(app.shown()))),
            })
        };
        self.errands.start(Errand::AddsToClaude, once(news));
    }
}

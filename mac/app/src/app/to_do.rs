//! What the user has to do, when they ask for it.

use dardo_language::{Language, texts};

use super::App;
use crate::show::now;

impl App {
    /// It is on its card. Only who wants to hear their answers gets the same words
    /// once more.
    pub(super) fn show_to_do(&mut self) {
        // The brain may have changed it a moment ago.
        let learned = self.mind.learned().map(|learned| learned.to_do);
        let all = learned.unwrap_or_else(|| self.view.settings.to_do.clone());
        let stage = &mut self.show.stage;
        stage.to_do(&all, now());
        if stage.show_to_do(now()) {
            return self.reads(&all.join("\n"));
        }
        let empty = [Language::English, Language::Spanish].map(|one| texts(Some(one)).list.empty);
        let empty = self.tongue.pick(empty);
        stage.say(empty, now());
        self.reads(empty);
    }
}

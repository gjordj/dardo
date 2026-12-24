//! A picture of the screen that went into the clipboard, over the screen for a
//! moment. Clicks fall through it.

use std::sync::Arc;
use std::time::Instant;

use dardo_system::{Display, Rect};

use super::cover::Cover;
use super::panel::{Level, Setting};
use crate::copied::Copied;
use crate::life::Life;
use crate::paint::copied;
use crate::theme::Look;

pub(super) struct OnCopied {
    picture: Arc<[u8]>,
    cover: Cover,
}

impl OnCopied {
    /// `cards`: where others are. `None`: nobody can read it.
    pub fn new(setting: &Setting, new: &Copied, home: Display, cards: &[Rect]) -> Option<OnCopied> {
        let layer = copied(setting.canvas(home), &new.picture, home.area, cards)?;
        Some(OnCopied {
            picture: new.picture.clone(),
            cover: Cover::new(setting, Level::Drawings, home, &layer),
        })
    }

    pub fn is_of(&self, copied: &Copied) -> bool {
        Arc::ptr_eq(&copied.picture, &self.picture)
    }

    /// Returns when it looks different the next time by itself.
    pub fn show(&mut self, life: Life, look: Look, now: Instant) -> Option<Instant> {
        let life = life.seen_with(look);
        self.cover.window.fade(life.opacity(now));
        self.cover.window.show();
        life.changes(now)
    }
}

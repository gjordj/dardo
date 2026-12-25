//! What its light means is said beside it, the first time that they see it. All
//! of them at once would be read by nobody.

use std::time::Duration;

use dardo_protocol::Label;
use futures_util::stream::once;
use tokio::time::sleep;

use super::{App, Errand, then};
use crate::light::Light;
use crate::show::now;

/// What is over sooner needs no word, and they have read by then what they
/// said themselves.
const SEES: Duration = Duration::from_millis(900);
/// A line is read in that time.
const READS: Duration = Duration::from_millis(1500);

impl App {
    /// Whether it is new to them. From now on it is not.
    pub(super) fn learns(&mut self, light: Light) -> bool {
        let is_new = self.is_new(light);
        if is_new {
            self.change(move |settings| {
                settings.known_lights.insert(light);
            });
        }
        is_new
    }

    fn is_new(&self, light: Light) -> bool {
        !self.view.settings.known_lights.contains(&light)
    }

    /// Of the two that come and go by themselves.
    pub(super) fn look_at_light(&mut self) {
        let light = self.light();
        for one in [Light::Hears, Light::Thinks] {
            let is_new = light == Some(one) && self.is_new(one);
            self.look_while(is_new, Errand::Light(one), SEES, App::explain_light);
        }
    }

    fn light(&self) -> Option<Light> {
        // They read what they say.
        if self.view.is_offline || self.live.hears_somebody() {
            return None;
        }
        // At rest only who wants it all the time sees it.
        let is_there = self.view.settings.companion;
        // Who has muted it does not see that.
        let thinks = self.view.thinks && self.live.is_on() && self.hears();
        match self.view.doing {
            Some(Label::Thinking) => Some(Light::Thinks),
            _ if thinks => Some(Light::Thinks),
            _ => (is_there && self.live.is_on() && !self.is_at_work()).then_some(Light::Hears),
        }
    }

    /// When there is nothing else to read.
    fn explain_light(&mut self) {
        let Some(light) = self.light().filter(|_| !self.show.stage.is_read(now())) else {
            return;
        };
        let texts = &self.shown().light;
        let means = match light {
            Light::Thinks => texts.thinks,
            _ => texts.hears,
        };
        self.show.stage.say(means, now());
        let read = async move {
            sleep(READS).await;
            then(move |app| {
                // An answer may have come in its place. Then it is told again.
                if app.show.stage.says(means, now()) {
                    app.learns(light);
                }
            })
        };
        self.errands.start(Errand::ReadsLight, once(read));
    }
}

//! What the user sees of it all.

use dardo_data::AppCheck;
use dardo_language::{Texts, shown_in, texts};

use super::App;
use super::live::Live;
use super::yielding::called;
use crate::view::Talk;

impl App {
    /// The words for all that comes by itself. What answers them is in their
    /// `tongue`.
    pub(super) fn shown(&self) -> &'static Texts {
        texts(self.view.shown_in)
    }

    /// From the next word on.
    pub(super) fn follow_language(&mut self) {
        let chosen = self.view.settings.shown_in.as_deref();
        self.view.shown_in = Some(shown_in(chosen, &self.ports.mac.languages()));
    }

    /// Fills in what follows from the rest, and shows it if it is new.
    pub(super) fn publish(&mut self) {
        let shown = self.shown();
        let problem = self.problem(shown);
        let is_live = self.view.settings.live;
        let (sharing, asks) = (self.sharing(is_live), self.asks(is_live));
        let (talk, live_waits, claude) = (self.talks(), self.live_waits(shown), self.claude());
        let view = &mut self.view;
        (view.problem, view.sharing, view.asks) = (problem, sharing, asks);
        (view.talk, view.live_waits, view.claude) = (talk, live_waits, claude);
        (view.orders, view.goes_on) = (self.orders.all(), self.orders.goes_on());
        view.tongue = self.tongue;
        self.seen.send_if_modified(|seen| {
            let is_new = *seen != self.view;
            if is_new {
                seen.clone_from(&self.view);
            }
            is_new
        });
        self.write_check();
    }

    pub(super) fn talks(&self) -> Talk {
        let hears = self.microphone.as_ref().filter(|microphone| microphone.is_open());
        let notices = &self.shown().notices;
        match (hears, self.yields(), &self.live) {
            (Some(microphone), ..) if !microphone.is_live() || !self.view.settings.live => Talk::Held,
            (_, Some(who), _) => Talk::Waits(notices.on_a_call(called(who, notices))),
            _ if !self.view.settings.live => Talk::Off,
            (_, _, Live::On { with, fps, .. }) => Talk::Live {
                with: with.clone(),
                fps: *fps,
            },
            _ => Talk::LiveStarts,
        }
    }

    fn why_no_talk_keys(&self) -> Option<String> {
        match &self.talk_keys {
            Ok(keys) => self.unguarded.clone().filter(|_| keys.need_the_guard()),
            Err(why) => Some(why.clone()),
        }
    }

    /// For `dardo doctor`, which macOS tells nothing about the app.
    fn write_check(&mut self) {
        let Some(thinker) = &self.thinker else { return };
        let config = &thinker.config;
        let check = AppCheck {
            app: self.ports.places.app.clone(),
            lacks: self.view.lacks.clone(),
            some_apps_only: self.some_apps_only,
            no_picture: self.unseen.is_some() && !self.is_blocked(),
            shortcut_problem: self.why_no_talk_keys(),
            model: config.provider.clone(),
            missing_key: config.missing_key(&config.provider).and_then(|key| key.variable),
        };
        if self.check.as_ref() != Some(&check) {
            // It is only for when something else does not work.
            let _ = check.save(&self.ports.env.home());
            self.check = Some(check);
        }
    }
}

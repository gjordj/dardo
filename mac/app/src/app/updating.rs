//! A newer version takes the place of this one when nobody would notice.

use std::path::Path;
use std::process;
use std::time::Duration;

use dardo_protocol::brain::Speaker;
use dardo_stage::{COMPANION, LIST};
use dardo_system::Window;
use dardo_text::tongue::Tongue;
use dardo_update::{Update, Version};
use futures_util::stream::once;
use futures_util::{FutureExt, StreamExt};
use tokio::time::sleep;

use super::pause::THERE;
use super::{App, Errand, Event, then};
use crate::notice::Notice;
use crate::open;
use crate::session::Told;
use crate::show::{self, now};

/// So long nobody did anything, and it did nothing for them. It is short: who
/// talks to it all day never leaves a long one.
const QUIET: Duration = Duration::from_secs(5);
/// A window that nobody touched for so long was left open.
const LEFT_OPEN: Duration = Duration::from_secs(60);
const LOOKS: Duration = Duration::from_secs(1);
/// By then it has seen the screen and heard the user. A version that ends before
/// that by itself is taken back.
const GOES_WELL_AFTER: Duration = Duration::from_secs(60);

/// Where they have to take it. An app that was left among the downloads runs
/// where nobody may write, and a company may keep /Applications closed.
pub(super) fn elsewhere(newer: Version, app: &Path, tongue: Tongue) -> Notice {
    let short = tongue.pick(["Dardo cannot update itself here", "Dardo no puede actualizarse aquí"]);
    let why = tongue.pick([
        format!("Version {newer} is out, and Dardo cannot update itself where it is."),
        format!("Ha salido la versión {newer}, y Dardo no puede actualizarse donde está."),
    ]);
    let way = tongue.pick(match app.starts_with("/Applications") {
        true => [
            "Quit it, copy it to a folder “Applications” in your home folder and open it there.",
            "Ciérralo, cópialo a una carpeta «Applications» en tu carpeta de inicio y ábrelo ahí.",
        ],
        false => [
            "Quit it, move it to Applications and open it there.",
            "Ciérralo, llévalo a Aplicaciones y ábrelo ahí.",
        ],
    });
    Notice::new(short, format!("{why} {way}"))
}

impl Event {
    /// Somebody did something, or it did something for them. That there is talk
    /// in the room is none: only what comes of it tells for whom it was.
    pub(super) fn is_life(&self) -> bool {
        match self {
            Event::Wish(_) | Event::Session(open::News::Takeover(_)) | Event::Show(show::News::Touch(_)) => true,
            Event::Session(open::News::Told(news)) => match news {
                Told::Sees(_) | Told::Live(_) | Told::Talks(_) | Told::Ended => false,
                // What was done for it has told so already.
                Told::Began(_) | Told::Order(_) => false,
                Told::Heard(words) => words.role == Speaker::Agent && !words.text.is_empty(),
                _ => true,
            },
            Event::Microphone(_) | Event::Show(_) | Event::Mind(_) | Event::Errand(_) => false,
        }
    }
}

impl App {
    /// An older version was here a moment ago.
    pub(super) fn say_if_updated(&mut self) {
        let Some(version) = self.ports.updates.arrived() else {
            return;
        };
        let settings = &self.view.settings;
        let updated = format!("🎉 Updated to {version}");
        if settings.live {
            return self.show.stage.say(&updated, now());
        }
        // It comes back as they left it, and they may have forgotten how.
        let keys = settings.talk_key();
        let before = format!("{updated}. Still muted: press ");
        let text = [&*before, &keys.to_string(), " to unmute"];
        self.show.stage.say_keys(text, keys.keys(), now());
    }

    pub(super) fn settles(&mut self) {
        let settled = once(async {
            sleep(GOES_WELL_AFTER).await;
            then(|app| app.ports.updates.settled())
        });
        self.errands.start(Errand::Settles, settled);
    }

    /// Looks for newer versions for as long as the user wants that.
    pub(super) fn look_for_updates(&mut self) {
        // Without their settings file nobody knows.
        let Some(thinker) = &self.thinker else { return };
        if !thinker.config.updates || self.view.settings.agreed.is_none() {
            self.errands.cancel(&Errand::Updates);
            self.view.update = None;
            self.is_due = false;
        } else if !self.errands.is_under_way(&Errand::Updates) {
            let news = self.ports.updates.news();
            let news = news.map(|update| then(move |app| app.follow_update(update)));
            self.errands.start(Errand::Updates, news);
        }
    }

    /// It is told every few seconds, and what fails is tried once each time.
    fn follow_update(&mut self, update: Update) {
        self.is_due = matches!(update, Update::Coming(_));
        if let Update::Out(release) = &update {
            self.say_that_it_stays(release.version);
        }
        self.view.update = Some(update);
    }

    /// Once, and while they are there: it never comes by itself, and only they
    /// can do something about it.
    fn say_that_it_stays(&mut self, newer: Version) {
        let is_there = self.stirred.elapsed() < THERE && !self.is_busy();
        if is_there && !self.view.settings.told_to_move {
            self.mention(&elsewhere(newer, &self.ports.places.app, self.tongue));
            self.change(|settings| settings.told_to_move = true);
        }
    }

    pub(super) fn look_for_a_gap(&mut self) {
        if self.is_due && self.is_quiet() {
            self.is_due = false;
            let install = self.ports.updates.install();
            let install = install.map(|is_done| then(move |app| app.is_replaced = is_done));
            self.errands.start(Errand::Install, once(install));
        }
        // Often only time has to go by.
        self.look_while(self.is_due, Errand::Gap, LOOKS, |_| {});
    }

    /// Nobody would notice that the app is gone for a moment. That Live is on
    /// is no reason to wait: it goes on by itself.
    fn is_quiet(&self) -> bool {
        if self.unseen.is_some() {
            // The card that says so stays, and a newer version may put that right.
            return !self.waits() && self.stirred.elapsed() >= LEFT_OPEN;
        }
        let quiet = if self.has_open_windows() { LEFT_OPEN } else { QUIET };
        !self.is_busy() && self.stirred.elapsed() >= quiet
    }

    /// They wait for something, or read it.
    pub(super) fn is_busy(&self) -> bool {
        self.waits() || self.show.stage.is_read(now())
    }

    fn waits(&self) -> bool {
        // They would have to begin once more with these.
        let mut errands = [Errand::Download, Errand::Words, Errand::Claude, Errand::Permissions].iter();
        self.is_at_work()
            || self.wants_anything()
            || self.live.is_in_talk()
            // What they said may wait for it.
            || !self.mind.online.is()
            || errands.any(|errand| self.errands.is_under_way(errand))
    }

    /// Also what the agent drew is in one. The icon and the companion are
    /// always there, and the list of what comes first can stay for days.
    fn has_open_windows(&self) -> bool {
        let is_open = |window: &Window| {
            i64::from(window.pid) == i64::from(process::id())
                && ![COMPANION, LIST].contains(&window.layer)
                && !window.is_icon()
        };
        self.ports.mac.desk().windows().iter().any(is_open)
    }
}

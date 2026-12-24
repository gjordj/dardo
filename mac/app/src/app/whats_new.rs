//! What is new since they were here last, for them to try. It comes up in the
//! middle of the screen, so it waits until it breaks into nothing.

use std::time::Duration;

use dardo_stage::{Talk, WhatsNew};
use dardo_system::Desk;
use dardo_text::tongue::Tongue;

use super::did::Did;
use super::pause::Pause;
use super::{App, Errand};
use crate::show::now;

/// It is a name, and the same in every language.
const TITLE: &str = "What’s new";

struct New {
    /// What they can do now, in English and in Spanish. What is in quotes is for
    /// them to say.
    says: [&'static str; 2],
    /// Whether they have tried it, when that came of what they said.
    is_it: fn(Did) -> bool,
}

/// What a card has room for, from the oldest. The settings say how many they have
/// seen of all that there ever were: a new one goes to the end, and the first of
/// them to [`OLDER`].
const ALL: [New; 5] = [
    New {
        says: [
            "Say “what’s new?” to see this again",
            "Di «¿qué hay de nuevo?» para volver a ver esto",
        ],
        is_it: |did| did == Did::AskedWhatIsNew,
    },
    New {
        says: [
            "Let Claude Code use Dardo: say “open Dardo’s settings”",
            "Deja que Claude Code use Dardo: di «abre los ajustes de Dardo»",
        ],
        is_it: |did| did == Did::LetProgramsAsk,
    },
    New {
        says: [
            "Say “put milk on my list”, and later “what’s on my list?”",
            "Di «apunta comprar leche», y luego «¿qué tengo en mi lista?»",
        ],
        is_it: |did| did == Did::PutOnTheirList,
    },
    New {
        says: [
            "Hide the arrow beside your mouse: say “open Dardo’s settings”",
            "Oculta la flecha junto a tu ratón: di «abre los ajustes de Dardo»",
        ],
        is_it: |did| did == Did::HidTheArrow,
    },
    New {
        says: [
            "Say “press Save”: the button is pressed at once",
            "Di «pulsa Guardar»: el botón se pulsa al momento",
        ],
        is_it: |did| did == Did::Pressed,
    },
];

/// So many were new before those.
const OLDER: usize = 4;
/// Whoever is told how it goes has nothing new to learn.
pub(super) const ALL_OF_IT: usize = OLDER + ALL.len();

const LOOKS: Duration = Duration::from_secs(1);

pub(super) struct News {
    /// Each with whether they have tried it.
    tries: Vec<(&'static New, bool)>,
    /// On the card, from its start to its end. `None`: it waits.
    tongue: Option<Tongue>,
    pause: Pause,
}

impl News {
    /// For who knows so many of them. `None`: that is all there is.
    pub fn after(known: usize) -> Option<News> {
        let new = ALL.get(known.saturating_sub(OLDER)..)?;
        (!new.is_empty()).then(|| News {
            tries: new.iter().map(|new| (new, false)).collect(),
            tongue: None,
            pause: Pause::default(),
        })
    }

    pub fn did(&mut self, did: Did) {
        for (new, is_tried) in &mut self.tries {
            *is_tried |= (new.is_it)(did);
        }
    }

    pub fn is_shown(&self) -> bool {
        self.tongue.is_some()
    }

    fn on_the_card(&self, tongue: Tongue, talk: Option<Talk>) -> WhatsNew {
        let tries = self.tries.iter();
        WhatsNew {
            title: TITLE.into(),
            tries: tries
                .map(|(new, tried)| (tongue.pick(new.says).to_owned(), *tried))
                .collect(),
            talk,
        }
    }
}

impl App {
    pub(super) fn follow_news(&mut self) {
        self.look_while(self.news.is_some(), Errand::News, LOOKS, App::look_at_news);
        if let Some(news) = &self.news
            && let Some(tongue) = news.tongue
        {
            let card = news.on_the_card(tongue, self.how_to_talk(tongue));
            self.show.stage.whats_new(Some(&card), now());
        }
    }

    /// They want to see it, whatever they know of it.
    pub(super) fn show_whats_new(&mut self) {
        if !self.news.as_ref().is_some_and(News::is_shown) {
            self.news = News::after(0);
            self.bring_news();
        }
        self.did(Did::AskedWhatIsNew);
    }

    /// They have seen it, and it is not new to them the next time.
    pub(super) fn knows_whats_new(&mut self) {
        self.put_news_away();
        self.change(|settings| settings.known_news = ALL_OF_IT);
    }

    /// For now.
    pub(super) fn put_news_away(&mut self) {
        self.news = None;
        self.show.stage.whats_new(None, now());
    }

    fn look_at_news(&mut self) {
        let desk = self.ports.mac.desk();
        let Some(news) = &mut self.news else { return };
        if news.is_shown() {
            // They have tried all of it, or left it there.
            if !self.show.stage.shows_whats_new(now()) {
                self.knows_whats_new();
            }
        } else if news.pause.look(&*desk) && self.has_room_for_news(&*desk) {
            self.bring_news();
        }
    }

    fn bring_news(&mut self) {
        let Some(news) = &mut self.news else { return };
        news.tries.retain(|(_, is_tried)| !is_tried);
        news.tongue = Some(self.tongue);
        if news.tries.is_empty() {
            self.knows_whats_new();
        }
    }

    /// They can try it at once, and look at nothing else.
    fn has_room_for_news(&self, desk: &dyn Desk) -> bool {
        let can_talk = self.live.is_on() || !self.view.settings.live;
        let is_free = self.open.is_some() && can_talk && !self.is_busy() && !self.ports.mac.is_locked();
        let display = || desk.display_at(desk.pointer());
        is_free && display().is_some_and(|display| !desk.is_full_screen(&display))
    }

    /// `None`: it hears them, or no keys change that.
    fn how_to_talk(&self, tongue: Tongue) -> Option<Talk> {
        let keys = self.talk_keys.as_ref().ok().filter(|_| !self.live.is_on())?;
        let [before, after] = tongue.pick([["Press ", " to talk"], ["Pulsa ", " para hablar"]]);
        Some(Talk {
            text: [before.into(), keys.to_string(), after.into()],
            keys: keys.keys(),
        })
    }
}

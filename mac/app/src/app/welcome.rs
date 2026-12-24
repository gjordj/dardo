//! Whoever has never used it has a list of what to do first, and then sees where
//! it lives. Nobody else is told any of it.

use std::time::Duration;

use dardo_lines::Verb;
use dardo_stage::FirstSteps;
use dardo_stage::brand::NAME;
use dardo_system::Point;
use dardo_text::tongue::Tongue;

use super::did::{Did, REPORT_THIS};
use super::live::Live;
use super::whats_new::ALL_OF_IT;
use super::{App, Errand};
use crate::shortcut::TalkKey;
use crate::show::now;
use crate::view::Download;

const LOOKS: Duration = Duration::from_secs(1);

/// What they do first, in this order. Every Mac has what that takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum First {
    Open,
    Write,
    Mute,
    Report,
}

const ALL: [First; 4] = [First::Open, First::Write, First::Mute, First::Report];

#[derive(Default)]
pub(super) struct Welcome {
    at: At,
    /// From its first list to its end.
    tongue: Tongue,
    /// What they have done of it.
    done: Vec<First>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum At {
    /// Something else is missing, and they are told so elsewhere.
    #[default]
    Waits,
    List,
    /// Its icon in the menu bar. Only the windows know where that is.
    Home,
}

impl First {
    /// `keys`: those that mute it. `None`: they cannot do that.
    fn says(self, tongue: Tongue, keys: Option<&TalkKey>) -> Option<String> {
        let says = match self {
            First::Open => ["Say “open Notes”", "Di «abre Notas»"],
            First::Write => ["Say “write a shopping list”", "Di «escribe una lista de la compra»"],
            First::Mute => match keys? {
                TalkKey::ControlTwice => [
                    "Mute me with Control twice, and twice again",
                    "Silénciame con Control dos veces, y otras dos para volver",
                ],
                TalkKey::Keys(keys) => {
                    return Some(tongue.pick([
                        format!("Mute me with {keys}, and once again"),
                        format!("Silénciame con {keys}, y otra vez para volver"),
                    ]));
                }
            },
            First::Report => REPORT_THIS,
        };
        Some(tongue.pick(says).to_owned())
    }

    /// Whether they have done it, when that came of what they said or pressed.
    fn is_it(self, did: Did) -> bool {
        match self {
            First::Open => matches!(did, Did::Ran(Verb::Open { .. })),
            First::Write => did == Did::Wrote,
            First::Mute => did == Did::Unmuted,
            First::Report => did == Did::Reported,
        }
    }
}

impl Welcome {
    pub fn did(&mut self, did: Did) {
        let new = ALL.into_iter().filter(|first| first.is_it(did));
        self.done.extend(new);
    }

    /// `download`: what they wait for. `keys`: those that mute it.
    fn steps(&self, download: Option<&Download>, keys: Option<&TalkKey>) -> FirstSteps {
        let tries = ALL.into_iter().filter_map(|first| {
            let says = first.says(self.tongue, keys)?;
            Some((says, self.done.contains(&first)))
        });
        FirstSteps {
            waits: download.map(|download| loads(download, self.tongue)),
            tries: tries.collect(),
        }
    }
}

impl App {
    /// What they have to click on is beside the pointer until they do.
    pub(super) fn hint(&mut self) {
        let hint = self.is_at_the_switch().then(|| format!("Turn on {NAME}"));
        self.show.stage.hint(hint.as_deref(), now());
    }

    pub(super) fn follow_welcome(&mut self) {
        self.view.seeks_icon = self.welcomes(At::Home);
        // Whatever else it lacks, they are told before its speech model comes.
        let is_deaf = self.view.download.is_some();
        if self.welcomes(At::Waits) && (self.live.is_on() || is_deaf && self.live_waits().is_some()) {
            self.begin_welcome(is_deaf);
        }
        let is_list = self.welcomes(At::List);
        self.look_while(is_list, Errand::Welcome, LOOKS, App::look_at_welcome);
        if let Some(welcome) = self.welcome.as_ref().filter(|_| is_list) {
            let steps = welcome.steps(self.view.download.as_ref(), self.talk_keys.as_ref().ok());
            self.show.stage.first_steps(Some(&steps), now());
        }
    }

    fn welcomes(&self, at: At) -> bool {
        self.welcome.as_ref().is_some_and(|welcome| welcome.at == at)
    }

    fn begin_welcome(&mut self, is_deaf: bool) {
        let Some(welcome) = &mut self.welcome else { return };
        (welcome.at, welcome.tongue) = (At::List, self.tongue);
        if is_deaf {
            let not_yet = ["Dim: I can’t hear you yet", "Apagada: aún no te oigo"];
            self.show.stage.say(self.tongue.pick(not_yet), now());
        }
    }

    /// Once they have done all of it, or want no more of it.
    fn look_at_welcome(&mut self) {
        let is_over = !self.show.stage.shows_first_steps(now());
        // First they look at what it did for them.
        let is_free = !self.live.hears_somebody() && !self.is_at_work() && !self.show.stage.is_read(now());
        if is_over && is_free {
            self.show.stage.first_steps(None, now());
            self.welcome.iter_mut().for_each(|welcome| welcome.at = At::Home);
        }
    }

    /// `None`: nobody sees its icon there. The others leave it no room, or the
    /// whole menu bar is hidden.
    pub(super) fn found_home(&mut self, place: Option<Point>) {
        let Some(welcome) = self.welcome.take_if(|welcome| welcome.at == At::Home) else {
            return;
        };
        let [home, does] = welcome.tongue.pick(match place {
            Some(_) => [
                ["I live up here.", " mutes me."],
                ["Vivo aquí arriba.", " me silencia."],
            ],
            None => [
                ["My icon does not show in the menu bar.", " opens my menu."],
                ["Mi icono no se ve en la barra de menús.", " abre mi menú."],
            ],
        });
        let is_known = welcome.done.contains(&First::Mute) || self.live == Live::Off;
        let keys = match place {
            Some(_) => self.talk_keys.clone().ok().filter(|_| !is_known),
            None => self.view.settings.open.clone().map(TalkKey::Keys),
        };
        if let Some(place) = place {
            self.show.stage.point(place, now());
        }
        match keys {
            Some(keys) => {
                let text = [&*format!("{home} "), &keys.to_string(), does];
                self.show.stage.say_keys(text, keys.keys(), now());
            }
            None => self.show.stage.say(home, now()),
        }
        self.change(|settings| {
            settings.welcomed = true;
            settings.known_news = ALL_OF_IT;
        });
    }
}

/// How far its speech model is, or why that does not come.
fn loads(download: &Download, tongue: Tongue) -> String {
    match &download.share {
        Ok(share) => tongue.pick([
            format!("Getting ready to hear you, {:.0}%", 100.0 * share),
            format!("Me preparo para oírte, {:.0} %", 100.0 * share),
        ]),
        Err(why) => why.clone(),
    }
}

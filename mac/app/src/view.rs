//! What there is to see in the windows of the app.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use dardo_data::Lack;
use dardo_language::Language;
use dardo_protocol::Label;
use dardo_protocol::brain::{Order, OrderBegan, Tokens};
use dardo_text::tongue::Tongue;
use dardo_update::Update;

use crate::claude::{Claude, Missing};
use crate::limits::Used;
use crate::notice::Notice;
use crate::ports::{Provider, SpeechModel};
use crate::settings::Settings;
use crate::sharing::Sharing;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// Of the program.
    pub version: &'static str,
    pub settings: Arc<Settings>,
    /// What the windows and the cards are written in, whatever they speak.
    /// `None`: nobody has asked their Mac yet.
    pub shown_in: Option<Language>,
    /// What they speak. An order in it cannot be a shortcut of theirs.
    pub tongue: Tongue,
    /// What the user has to put right before anything can be done.
    pub problem: Option<Problem>,
    /// Who gets what. `None` until it is known.
    pub sharing: Option<Sharing>,
    /// The user has to say yes to that first.
    pub asks: bool,
    /// `None`: it was ready from the start, or somebody else thinks.
    pub claude: Option<Claude>,
    /// It is among the tools of Claude Code, since they wanted that just now.
    pub added_to_claude: bool,
    /// What the agent is doing. `None`: nobody is there yet.
    pub doing: Option<Label>,
    /// Nothing acts, and the model thinks about what they said in the conversation. There is
    /// nothing to stop, and they go on with what they do.
    pub thinks: bool,
    pub talk: Talk,
    /// Why nobody hears them although they want it, when `problem` and `asks`
    /// do not say it. It goes on by itself once it can.
    pub live_waits: Option<Notice>,
    /// There is no internet, and what needs it waits until it is back.
    pub is_offline: bool,
    pub rehearsal: Option<Rehearsal>,
    /// What they asked for lately and what came of it, from the one that they
    /// said last.
    pub orders: Arc<Vec<Order>>,
    /// What they asked for last and is not over yet. It is in none of `orders`.
    pub goes_on: Option<OrderBegan>,
    /// What macOS does not let the app do.
    pub lacks: BTreeSet<Lack>,
    /// What they are asked for now, one after another, and how it can come.
    pub asked: Option<(Lack, Way)>,
    /// It wants to show them its icon in the menu bar, and only the windows
    /// know where that is: they answer with [`Wish::Icon`](crate::Wish::Icon).
    pub seeks_icon: bool,
    /// Empty until somebody asked them what they need.
    pub providers: Vec<Provider>,
    pub speech: Vec<SpeechModel>,
    pub download: Option<Download>,
    /// The model knows something about the user: what they asked for or said
    /// they prefer, or how they want it in one of their apps.
    pub knows_them: bool,
    /// How much of what they said is kept as sound.
    pub recorded: Duration,
    /// An older version of the app kept a list of tasks, and it is still there.
    pub has_old_tasks: bool,
    /// What is known of newer versions. `None`: nobody has looked yet, or
    /// nobody does.
    pub update: Option<Update>,
    /// What the models have read and written on one day, and when that was, in
    /// seconds since 1970. `None`: the brain has not said it.
    pub tokens: Option<(Tokens, f64)>,
    /// How much of their plan with Claude is used, while they want to see it.
    pub used: Used,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// See [`View::problem`] and [`View::asks`].
    NeedsYou,
    Starting,
    /// Nothing comes of what they say until the internet is back.
    Offline,
    /// Live is off, or waits for another app: they hold the talk keys while
    /// they speak.
    Ready,
    Listening,
    Thinking,
    Working,
    /// There is a question on the screen.
    Asking,
    Paused,
}

impl View {
    /// Whether there is anything of them that can be forgotten. A record has
    /// something in it from the first order on.
    pub fn keeps_anything(&self) -> bool {
        let is_in_a_file = self.has_old_tasks || self.settings.record || !self.recorded.is_zero();
        is_in_a_file || self.knows_them || !self.orders.is_empty()
    }

    /// All of it in one word, for the icon in the menu bar and for whoever
    /// opens the box.
    pub fn status(&self) -> Status {
        match self.does() {
            Status::Starting | Status::Listening | Status::Thinking if self.is_offline => Status::Offline,
            status => status,
        }
    }

    /// The same, whether or not there is internet.
    fn does(&self) -> Status {
        match self.doing {
            Some(Label::Asking) => Status::Asking,
            Some(Label::Working) => Status::Working,
            // Who mutes it sees that at once.
            _ if self.hears() && self.thinks => Status::Thinking,
            _ if self.hears() => Status::Listening,
            Some(Label::Thinking) => Status::Thinking,
            _ if self.problem.is_some() || self.asks => Status::NeedsYou,
            None => Status::Starting,
            Some(Label::Paused) => Status::Paused,
            Some(Label::Listening) if self.live_waits.is_some() || self.talk == Talk::LiveStarts => Status::Starting,
            Some(Label::Listening) => Status::Ready,
        }
    }

    /// Whether what they say now is for it.
    pub fn hears(&self) -> bool {
        self.live_waits.is_none() && matches!(self.talk, Talk::Held | Talk::Live { .. })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    pub notice: Notice,
    pub fix: Fix,
}

/// What puts a problem right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fix {
    /// To have it brought.
    Claude(Missing),
    /// To ask macOS for it.
    Allow(Lack),
    /// To change it in the settings of macOS, which asks nothing more.
    OpenSettings,
    /// To look at the models again.
    Models,
    /// To try once more.
    Again,
}

/// How something can still come that macOS was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// They have its question or its settings in front of them.
    Asks,
    /// They did not allow it, and its settings are left.
    Settings,
    /// They were there, and only an app that begins sees what they changed.
    Restart,
}

/// Who hears the microphone.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Talk {
    #[default]
    Off,
    /// For as long as they hold the talk keys.
    Held,
    LiveStarts,
    /// Another app, as on a call, and this says which. Live goes on after that.
    Waits(String),
    /// With whom, and how many pictures a second they get.
    Live {
        with: String,
        fps: Option<f64>,
    },
}

/// Something that is only shown, and not done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rehearsal {
    Runs,
    /// The newest task has its steps.
    Done,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Download {
    pub spec: String,
    /// How much of it is here, from 0 to 1, or why it did not come.
    pub share: Result<f64, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_word_says_how_things_are() {
        let ready = View {
            doing: Some(Label::Listening),
            ..View::default()
        };
        assert_eq!(View::default().status(), Status::Starting);
        assert_eq!(ready.status(), Status::Ready);
        let paused = View {
            doing: Some(Label::Paused),
            ..View::default()
        };
        assert_eq!(paused.status(), Status::Paused);
        let asks = View {
            asks: true,
            ..View::default()
        };
        assert_eq!(asks.status(), Status::NeedsYou);
        let broken = View {
            problem: Some(Problem {
                notice: Notice::line("Pick a model"),
                fix: Fix::Models,
            }),
            ..ready.clone()
        };
        assert_eq!(broken.status(), Status::NeedsYou);
    }

    #[test]
    fn without_internet_it_does_only_what_needs_none() {
        for (doing, talk, status) in [
            (None, Talk::Off, Status::Offline),
            (Some(Label::Listening), Talk::Held, Status::Offline),
            (Some(Label::Listening), Talk::LiveStarts, Status::Offline),
            (Some(Label::Thinking), Talk::Off, Status::Offline),
            (Some(Label::Listening), Talk::Off, Status::Ready),
            (Some(Label::Paused), Talk::Off, Status::Paused),
            (Some(Label::Working), Talk::Held, Status::Working),
            (Some(Label::Asking), Talk::Held, Status::Asking),
        ] {
            let view = View {
                doing,
                talk,
                is_offline: true,
                ..View::default()
            };
            assert_eq!(view.status(), status, "{doing:?}");
        }
        let asks = View {
            asks: true,
            is_offline: true,
            ..View::default()
        };
        assert_eq!(asks.status(), Status::NeedsYou, "they can say yes meanwhile");
    }

    #[test]
    fn what_goes_on_comes_before_what_is_missing() {
        let mut view = View {
            doing: Some(Label::Listening),
            talk: Talk::Held,
            asks: true,
            ..View::default()
        };
        assert_eq!(view.status(), Status::Listening);
        for (label, status) in [
            (Label::Thinking, Status::Listening),
            (Label::Working, Status::Working),
            (Label::Asking, Status::Asking),
        ] {
            view.doing = Some(label);
            assert_eq!(view.status(), status);
        }
        (view.doing, view.thinks) = (Some(Label::Listening), true);
        assert_eq!(view.status(), Status::Thinking, "about what they have just said");
        view.talk = Talk::Off;
        assert_eq!(view.status(), Status::NeedsYou, "they have muted it");
        view.thinks = false;
        view.talk = Talk::LiveStarts;
        view.doing = Some(Label::Thinking);
        assert_eq!(view.status(), Status::Thinking);
        (view.doing, view.asks) = (Some(Label::Listening), false);
        assert_eq!(view.status(), Status::Starting, "nobody hears them yet");
        view.talk = Talk::Waits("Zoom uses the microphone".into());
        for (label, status) in [(Label::Listening, Status::Ready), (Label::Working, Status::Working)] {
            view.doing = Some(label);
            assert_eq!(view.status(), status, "it is as if they had muted it");
        }
        view.live_waits = Some(Notice::line("The lid is closed"));
        for (label, status) in [
            (Label::Listening, Status::Starting),
            (Label::Thinking, Status::Thinking),
            (Label::Working, Status::Working),
        ] {
            (view.doing, view.talk) = (Some(label), Talk::Held);
            assert_eq!(view.status(), status, "nobody hears them now");
        }
    }
}

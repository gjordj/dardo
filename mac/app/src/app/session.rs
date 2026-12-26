//! Which session there is now, or why there can be none.

use dardo_data::Lack;
use dardo_kernel::Config;
use dardo_kernel::config::split_spec;
use dardo_language::{Texts, notices};
use dardo_protocol::{Label, Mode};
use dardo_text::tongue::Tongue;

use super::live::Live;
use super::{App, missing, some_apps_only};
use crate::mind::Thinker;
use crate::notice::Notice;
use crate::open::Open;
use crate::ports::Provider;
use crate::session::Plan;
use crate::sharing::Sharing;
use crate::show::now;
use crate::view::{Fix, Problem, Rehearsal};

/// It says it in the language that the windows have by then.
pub(super) enum Broken {
    /// Nobody could stop it for them.
    CannotBeStopped(String),
    SettingsFile(String),
    /// The brain ended, and may have said why.
    Stopped(Option<String>),
}

impl Broken {
    pub fn notice(&self, texts: &notices::Texts) -> Notice {
        match self {
            Broken::CannotBeStopped(why) => Notice::new(texts.cannot_be_stopped, why),
            Broken::SettingsFile(why) => Notice::new(texts.settings_file, why),
            Broken::Stopped(why) => Notice::new(texts.stopped, texts.stopped_because(why.as_deref())),
        }
    }
}

impl App {
    /// The session there should be. `None`: there can be none now.
    pub(super) fn plan(&self) -> Option<Plan> {
        let can = self.thinker.is_some() && !self.is_blocked() && self.agreed(false);
        let plan = Plan::of(&self.view.settings);
        can.then(|| if self.rehearses() { plan.rehearsed() } else { plan })
    }

    pub(super) fn rehearses(&self) -> bool {
        self.view.rehearsal == Some(Rehearsal::Runs)
    }

    pub(super) fn enter(&mut self, plan: Plan) {
        let Some(Ok(brain)) = self.thinker.as_ref().map(|thinker| &thinker.brain) else {
            return;
        };
        self.mind.apps.set(self.ports.mac.apps());
        match Open::new(plan, &**brain, self.ports.mac.clone(), &self.view.settings) {
            Ok(open) => {
                let is_news = open.unguarded != self.unguarded;
                self.unguarded.clone_from(&open.unguarded);
                self.open = Some(open);
                if let Some(why) = self.unguarded.clone().filter(|_| is_news) {
                    self.notify(&Broken::CannotBeStopped(why).notice(&self.shown().notices));
                }
                self.await_a_picture();
                self.view.doing = Some(Label::Listening);
                self.tell_memory();
                self.tell_record();
            }
            Err(why) => {
                self.unguarded = Some(why.clone());
                self.broken = Some(Broken::CannotBeStopped(why));
                self.brain_failed();
            }
        }
    }

    /// They want something, and mean the display they are at. What works goes on
    /// where it is. They may call something that is open by its name: with one
    /// app shared, those of the others are nobody's business.
    pub(super) fn looks(&mut self) {
        match self.view.settings.only_app {
            None => self.ports.mac.read_open(&self.mind.open),
            Some(_) => self.mind.open.set(vec![]),
        }
        if !self.tasks.go_on()
            && let Some(open) = &mut self.open
        {
            open.look();
        }
    }

    /// Of a payment that has begun: whoever could tell what comes of it is about to go. `None`: there is none.
    pub(super) fn is_paid_or_not(&self) -> Option<&'static str> {
        let is_paying = self.show.stage.is_paying();
        is_paying.then(|| self.tongue.texts().payment.paid_or_not)
    }

    /// Nothing of the session goes on, and nothing that it brought. Why, if it
    /// was the brain that ended it.
    pub(super) async fn leave(&mut self) -> Option<String> {
        let open = self.open.take()?;
        self.awaited = None;
        self.ports.sound.hush();
        self.microphone = None;
        self.pictured = open.session.last_picture().or(self.pictured);
        self.live = Live::Off;
        self.is_unheard = false;
        (self.view.doing, self.view.thinks) = (None, false);
        self.tasks.end();
        self.orders.end();
        if let Some(unknown) = self.is_paid_or_not() {
            self.is_not_paid(unknown);
        }
        let stage = &mut self.show.stage;
        stage.answered(false, now());
        stage.cancel_preview(now());
        stage.label(Label::Listening, now());
        stage.thinks(false, now());
        open.close().await
    }

    pub(super) async fn thinks(&mut self, news: Result<Thinker, String>) {
        self.leave().await;
        self.broken = None;
        self.forget_limits();
        match news {
            Ok(thinker) => {
                self.tongue = self.knows_tongue(&thinker.config).then(self.tongue);
                self.thinker = Some(thinker);
                self.let_programs_ask();
                self.look_at_models();
                self.look_at_what_it_knows();
                self.read_orders();
            }
            Err(why) => {
                self.thinker = None;
                self.broken = Some(Broken::SettingsFile(why));
            }
        }
    }

    /// Before they say anything. Whoever chose the language that they speak is answered
    /// in it, too, and who chose one for the windows in that one.
    pub(super) fn knows_tongue(&self, config: &Config) -> Tongue {
        let languages = self.ports.mac.languages();
        let tongue = match &*config.stt_language {
            "" => Tongue::reading(self.view.settings.shown_in.as_deref(), &languages),
            spoken => Tongue::chosen(spoken, &languages),
        };
        let is_deaf_to = |theirs| self.named(config).any(|model| !model.hears.contains(&theirs));
        match tongue.other().is_some_and(is_deaf_to) {
            // They would be told to say what nobody can write down.
            true => tongue.unheard(),
            false => tongue,
        }
    }

    pub(super) fn is_blocked(&self) -> bool {
        self.blocked(self.shown()).is_some()
    }

    /// Why nothing can be done, however long the user waits.
    pub(super) fn blocked(&self, texts: &Texts) -> Option<Problem> {
        let broken = self.broken.as_ref().map(|broken| Problem {
            notice: broken.notice(&texts.notices),
            fix: Fix::Again,
        });
        let brain = self.thinker.as_ref().and_then(|thinker| thinker.brain.as_ref().err());
        let brain = brain.map(|why| Problem {
            notice: Notice::new(texts.notices.model, why),
            fix: Fix::Models,
        });
        let lacks = [Lack::Screen, Lack::Accessibility];
        let lack = lacks.into_iter().find(|lack| self.view.lacks.contains(lack));
        let claude = self.without_claude(texts);
        broken
            .or(brain)
            .or(claude)
            .or_else(|| lack.map(|lack| missing(lack, texts)))
    }

    /// What the user has to put right.
    pub(super) fn problem(&self, texts: &Texts) -> Option<Problem> {
        let provider = self.not_ready().and_then(|provider| {
            let short = texts.notices.not_ready(&provider.name);
            Some(Problem {
                notice: Notice::new(&short, provider.problem.as_ref()?),
                fix: Fix::Models,
            })
        });
        let is_deaf = self.deaf || self.view.settings.live && self.view.lacks.contains(&Lack::Microphone);
        let deaf = is_deaf.then(|| missing(Lack::Microphone, texts));
        self.blocked(texts).or(provider).or(deaf).or(self.falls_short(texts))
    }

    /// What it types and clicks may not arrive. In Background it sends that to
    /// one app alone, and they may have chosen that one.
    pub(super) fn falls_short(&self, texts: &Texts) -> Option<Problem> {
        let is_behind = self.view.settings.mode == Mode::Background;
        (self.some_apps_only && !is_behind).then(|| some_apps_only(texts))
    }

    /// Whoever has to think now, or to answer in Live, and cannot.
    pub(super) fn not_ready(&self) -> Option<&Provider> {
        let mut models = self.models().into_iter().flatten();
        models.find_map(|model| self.is_not_ready(model))
    }

    /// Who thinks, and who answers in Live while that is on.
    pub(super) fn models(&self) -> [Option<&str>; 2] {
        let config = self.thinker.as_ref().map(|thinker| &thinker.config);
        let live = config.filter(|_| self.view.settings.live);
        [
            config.map(|config| &*config.provider),
            live.map(|config| &*config.live_provider),
        ]
    }

    /// Whose model this is, when they cannot be used now.
    pub(super) fn is_not_ready(&self, model: &str) -> Option<&Provider> {
        let (vendor, _) = split_spec(model);
        let mut idle = self.view.providers.iter().filter(|one| one.problem.is_some());
        idle.find(|one| one.vendor == vendor)
    }

    /// With everybody that Live needs, or without.
    pub(super) fn sharing(&self, live: bool) -> Option<Sharing> {
        let thinker = self.thinker.as_ref()?;
        Some(Sharing::of(&thinker.config, live))
    }

    pub(super) fn agreed(&self, live: bool) -> bool {
        let agreed = self.view.settings.agreed.as_ref();
        self.sharing(live).is_some_and(|sharing| sharing.is_agreed(agreed))
    }

    /// They have to agree to what is sent before that can happen.
    pub(super) fn asks(&self, live: bool) -> bool {
        self.thinker.is_some() && !self.agreed(live)
    }
}

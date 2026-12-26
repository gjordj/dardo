//! What the session tells, and what the user does on the screen.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dardo_eyes::Hold;
use dardo_hands::{Takeover, Twice};
use dardo_language::Written;
use dardo_lines::Verb;
use dardo_protocol::brain::{LiveTranscript, Paid, Speaker, numbered};
use dardo_protocol::{ErrorEvent, NackScope, TaskUpdated};
use dardo_stage::{Touch, plain};
use futures_util::stream::once;

use super::did::{Did, press};
use super::live::Live;
use super::session::Broken;
use super::unseen::{advice, lost};
use super::whats_new::News;
use super::{App, Errand, some_apps_only, then};
use crate::notice::Notice;
use crate::open;
use crate::session::{Sees, Told};
use crate::show::{self, now};
use crate::tongue::{asks, pay_words, stops, theirs};
use crate::view::Rehearsal;
use crate::words;

/// So long they can stop money that goes by itself, at least.
const STOPS_MONEY: Duration = Duration::from_secs(3);

impl App {
    pub(super) async fn told(&mut self, news: open::News) {
        let news = match news {
            open::News::Told(news) => news,
            open::News::Takeover(takeover) => return self.takes_over(takeover),
        };
        let only = self.open.as_ref().and_then(|open| open.plan.only_app.clone());
        let stage = &mut self.show.stage;
        match news {
            Told::Label { label, thinks } => {
                self.live.works();
                (self.view.doing, self.view.thinks) = (Some(label), thinks);
                stage.label(label, now());
                stage.thinks(thinks, now());
            }
            Told::Task(task) => self.follow_task(task),
            Told::ToDo(plan) => {
                stage.plan(&plan, now());
                if plan.steps.iter().any(|step| numbered(step).is_some()) {
                    self.did(Did::BeganWrittenSteps);
                }
            }
            Told::Ran(line) => self.did(Did::Ran(&line.verb)),
            Told::Began(order) => {
                // What they say themselves they see as they say it.
                match order.who {
                    Some(_) => stage.transcript(&words::asks(&order, self.view.shown_in), now()),
                    // Nobody else tells the app what they said with the keys held.
                    None => self.tongue.hears(&order.said),
                }
                self.orders.begin(order);
            }
            Told::Order(order) => {
                self.evidence.ends(&order);
                self.forget_what_it_hides(&order.said);
                if let Some(did) = press(&order) {
                    self.did(did);
                }
                self.leaves(&order);
                let how = order.ended;
                self.orders.add(order);
                if self.orders.are_over(how)
                    && let Some(open) = &self.open
                {
                    open.session.has_read();
                }
            }
            Told::Says(text) => {
                let text = self.with_what_helps(text);
                self.show.stage.say(&text, now());
                self.reads(&text);
            }
            Told::Error(error) => self.failed(error),
            Told::Blocked(note) => self.mention(&Notice::line(&note)),
            Told::Asks {
                by_itself: true,
                pays: None,
                ..
            } if self.view.settings.ultra_fast && !self.ports.mac.is_locked() => {
                self.answers(true);
            }
            Told::Asks {
                about,
                language,
                by_itself: true,
                pays,
                ..
            } if !self.ports.mac.is_locked() => {
                let tongue = self.tongue.beside(language.as_deref());
                let lasts = Duration::from_secs(self.view.settings.countdown.into());
                let how = stops(tongue, self.live.is_on() && self.hears());
                let stage = &mut self.show.stage;
                match pays {
                    Some(payment) => {
                        self.payment_tongue = tongue;
                        let (words, lasts) = (pay_words(tongue), lasts.max(STOPS_MONEY));
                        stage.pays_soon(payment, about, words, how, lasts, now());
                    }
                    None => stage.notice(&about, how, lasts, now()),
                }
            }
            Told::Asks {
                about,
                language,
                by_itself,
                pays,
                is_theirs,
                within,
            } => {
                let tongue = self.tongue.beside(language.as_deref());
                // It would go by itself, and nobody sees that on a locked Mac. It is no
                // question yet.
                let about = match by_itself {
                    true => tongue.texts().asks.asked(&about),
                    false => about,
                };
                let words = if is_theirs { theirs } else { asks };
                match pays {
                    Some(payment) => {
                        self.payment_tongue = tongue;
                        stage.ask_to_pay(payment, about, pay_words(tongue), now());
                    }
                    None => stage.ask(words(tongue, about), within, now()),
                }
            }
            Told::SaysTooLittle => stage.nods(now()),
            Told::Pays => stage.pays(now()),
            Told::SeesThePage => stage.sees_the_page(now()),
            Told::Paid(ended, why) => self.shows_payment(ended, why.as_deref()),
            Told::Answered => stage.answered_aloud(now()),
            Told::NeverMind => stage.answered(false, now()),
            Told::Plans(at) => stage.preview(at, now()),
            Told::GivesUp(why) => {
                stage.cancel_preview(now());
                if let Some(why) = why {
                    self.mention(&Notice::line(&why));
                }
            }
            Told::Acts(at) => stage.fly(at, now()),
            Told::Types(text) => {
                stage.typing(&text, now());
                self.evidence.writes(&text);
                self.did(Did::Wrote);
            }
            Told::Shows(what) => {
                // With the rest of what is there.
                if what.line.verb == Verb::Clear && self.news.as_ref().is_some_and(News::is_shown) {
                    self.knows_whats_new();
                }
                self.show.draw(*what, only);
            }
            Told::Copied(picture) => stage.copied(&picture, now()),
            Told::Reports => self.report(),
            Told::ShowsWhatIsNew => self.show_whats_new(),
            Told::ShowsToDo => self.show_to_do(),
            Told::Looked(shape, area, lasts) => self.show.look(shape, area, lasts, only),
            Told::Sees(sees) => self.sees(sees),
            Told::Live(state) => self.follow_live(state),
            Told::Heard(LiveTranscript { role, text, .. }) => match role {
                Speaker::User => {
                    stage.transcript(&text, now());
                    self.tongue.hears(&text);
                }
                Speaker::Agent if text.is_empty() => self.live.answers(),
                Speaker::Agent => stage.say(&text, now()),
            },
            Told::Talks(activity) => {
                if activity.who == Speaker::User {
                    self.live.hears(activity.active);
                    self.is_unheard = activity.active;
                }
                if activity.who == Speaker::User && activity.active {
                    self.looks();
                }
                if activity.interrupted == Some(true) {
                    self.ports.sound.hush();
                }
            }
            Told::Voice(samples) => {
                if self.view.settings.speaks {
                    self.ports.sound.play(&samples);
                }
            }
            Told::Tokens(tokens) => self.view.tokens = Some((tokens, since_1970())),
            Told::Limits(limits) => self.limits = Some(limits),
            Told::Ended => self.lost_brain().await,
        }
    }

    fn takes_over(&mut self, takeover: Takeover) {
        match takeover {
            Takeover::Escape => {
                // The first of two ends what goes on, before the second comes.
                self.escaped = [self.escaped[1], self.is_at_work()];
                self.ports.sound.hush();
                self.show.clear();
                // It may have been for something else.
                self.news.take_if(|news| news.is_shown());
                if self.show.stage.waits() {
                    self.show.stage.answered(false, now());
                    self.answers(false);
                }
            }
            Takeover::Interrupt => {
                self.show.stage.cancel_preview(now());
                if let Some(open) = &self.open {
                    open.session.stop(NackScope::UserInput);
                }
            }
            Takeover::StopAll => {
                let switches = self.does_esc_switch();
                // Also what the app knows nothing of.
                self.stop();
                if self.escaped != [false; 2] {
                    self.mention(&Notice::line(self.tongue.texts().meanwhile.stopped));
                } else if switches {
                    self.switch_with_esc();
                }
            }
            // Who chose other keys means nothing by it.
            Takeover::Control(_) if self.view.settings.talk.is_some() => {}
            Takeover::Control(keys) | Takeover::Modifiers(keys) => match keys {
                Twice::Down => self.talk(true),
                Twice::Up => self.talk(false),
                Twice::Lost => self.meant_another_key(),
            },
        }
    }

    /// Something goes on that they may want to stop.
    pub(super) fn is_at_work(&self) -> bool {
        self.view.doing.is_some_and(|label| !label.is_rest()) || self.tasks.go_on()
    }

    /// What it changes on the screen has changed already.
    pub(super) fn touched(&mut self, news: show::News) {
        let touch = match news {
            show::News::Touch(touch) => touch,
            show::News::Drawings(event) => {
                if let Some(open) = &self.open {
                    open.session.drawings_changed(&event);
                }
                return;
            }
        };
        match touch {
            Touch::Stop => self.stop(),
            Touch::Yes | Touch::No => self.answers(touch == Touch::Yes),
            Touch::Copy(text) => self.ports.mac.copy(&text),
            Touch::Report => {
                self.evidence.is_on_the_card();
                self.report();
            }
            Touch::DismissWhatsNew => self.knows_whats_new(),
            // The next look at the list sees it.
            Touch::DismissFirstSteps => {}
            Touch::Over(_) | Touch::Dismiss(_) | Touch::DismissWindow(_) | Touch::Clear => {}
            Touch::DismissPlan | Touch::DismissToDo | Touch::OpenPlan | Touch::OpenToDo | Touch::HideSmall => {}
        }
    }

    /// What came of it, and never more than the brain knows.
    fn shows_payment(&mut self, ended: Paid, why: Option<&str>) {
        match (ended, why) {
            (Paid::Yes, _) => self.show.stage.paid(now()),
            (Paid::No, None) => self.show.stage.not_paid(None, now()),
            (Paid::No, Some(why)) => self.is_not_paid(&self.payment_tongue.texts().payment.not_paid(why)),
            // Nobody has looked, or somebody says it already.
            (Paid::Unknown, None) => self.show.stage.nothing_is_known(now()),
            (Paid::Unknown, Some(why)) => self.is_not_paid(why),
        }
    }

    /// As far as anybody knows.
    pub(super) fn is_not_paid(&mut self, why: &str) {
        self.show.stage.not_paid(Some(why), now());
        self.reads(why);
    }

    /// To what waits for them.
    pub(super) fn answers(&self, yes: bool) {
        let line = if yes { "It may go on" } else { "It may not go on" };
        self.ports.diary.write(line);
        if let Some(open) = &self.open {
            open.session.answer(yes);
        }
    }

    fn follow_task(&mut self, task: TaskUpdated) {
        let begins = self.tasks.update(&task);
        if task.state == "done" {
            self.show.stage.done(now());
        }
        if self.rehearses() {
            match &*task.state {
                "done" => self.view.rehearsal = Some(Rehearsal::Done),
                "stopped" => {
                    let note = task.notes.and_then(|mut notes| notes.pop());
                    let why = note.unwrap_or_else(|| self.shown().orders.ended.stopped.into());
                    self.view.rehearsal = Some(Rehearsal::Failed(why));
                }
                _ => {}
            }
        } else if begins {
            self.remember(&task.title);
        }
    }

    fn failed(&mut self, mut error: ErrorEvent) {
        let said = std::mem::take(&mut self.said);
        if error.speech_fallback == Some(true) {
            if !said.is_empty() {
                return self.understand_here(said, error);
            }
            self.misheard();
        }
        error.message = self.with_what_helps(error.message);
        let notice = Notice::of(&error, self.tongue.texts());
        if self.rehearses() {
            self.view.rehearsal = Some(Rehearsal::Failed(notice.full.clone()));
        }
        match error.tried {
            Some(tried) => {
                self.evidence.fails(&notice.full, &tried);
                self.reads(&notice.full);
                self.show.failed(notice.full, tried);
            }
            None => self.notify(&notice),
        }
    }

    /// Nobody the brain can ask understood it, and macOS may.
    fn understand_here(&mut self, said: Vec<i16>, error: ErrorEvent) {
        let Some(thinker) = &self.thinker else { return };
        let words = self.ports.sound.transcribe(said, &thinker.config.stt_language);
        let words = async move {
            let words = words.await.unwrap_or_default().trim().to_owned();
            then(move |app| match &app.open {
                Some(open) if !words.is_empty() => {
                    app.show.stage.transcript(&words, now());
                    app.tongue.hears(&words);
                    open.session.ask_as_spoken(words);
                }
                _ => {
                    app.misheard();
                    app.notify(&Notice::of(&error, app.tongue.texts()));
                }
            })
        };
        self.errands.start(Errand::Words, once(words));
    }

    /// What the brain has `said`, and what helps when that is that it gets no picture: only the
    /// app knows why. Its words tell that and no code does, for what needs no picture can fail
    /// meanwhile, too.
    fn with_what_helps(&self, said: String) -> String {
        let is_held = || Written::all().any(|language| language.texts().not_done.held == said);
        let Some(why) = self.hides.filter(|_| is_held()) else {
            return said;
        };
        let texts = self.tongue.texts();
        texts.writing.sentences(&said, advice(why, &texts.unseen))
    }

    fn sees(&mut self, sees: Sees) {
        self.hides = match sees {
            Sees::Hidden(why) => Some(why),
            _ => None,
        };
        self.follow_picture(&sees);
        match sees {
            Sees::Screen => {}
            Sees::Hidden(Hold::NoAccess) => {
                self.look_at_permissions();
                // Nothing is missing then, and yet it cannot read what is there.
                if self.some_apps_only {
                    self.notify(&some_apps_only(self.shown()).notice);
                }
            }
            Sees::Hidden(Hold::Unreadable) => self.cannot_read_pictures(),
            Sees::Hidden(why) => self.notify(&Notice::line(advice(why, &self.shown().unseen))),
            // It tries again by itself.
            Sees::Lost { again: true, .. } => {}
            Sees::Lost { why, .. } => {
                self.look_at_permissions();
                if !self.is_blocked() {
                    let why = lost(&why, self.shown());
                    self.unseen = Some(why.clone());
                    self.notify(&Notice::new(self.shown().notices.sees_nothing, why));
                }
            }
        }
    }

    /// Another session opens after a pause, or for the next thing they want.
    async fn lost_brain(&mut self) {
        let is_paying = self.show.stage.is_paying();
        let broken = Broken::Stopped(self.leave().await);
        if self.brain_failed() == 1 {
            let texts = self.shown();
            let mut notice = broken.notice(&texts.notices);
            // First what is about their money.
            if is_paying {
                notice.full = texts.writing.sentences(texts.payment.paid_or_not, &notice.full);
            }
            self.give_up(&notice);
        }
        self.broken = Some(broken);
    }

    /// To who wants to hear it. In Live the model has a voice of its own.
    pub(super) fn reads(&self, text: &str) {
        if self.view.settings.speaks && self.live == Live::Off {
            self.read_aloud(&plain(text));
        }
    }

    pub(super) fn read_aloud(&self, text: &str) {
        let settings = &self.view.settings;
        self.ports.sound.read(text, settings.voice.as_deref(), settings.rate);
    }
}

pub(super) fn since_1970() -> f64 {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    since_1970.unwrap_or_default().as_secs_f64()
}

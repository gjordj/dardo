//! The conversation: who talks, what is under way, and what breaks it off.

use std::cell::Cell;
use std::future::pending;
use std::mem::take;
use std::pin::pin;
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::says_escape;
use dardo_kernel::job::unless;
use dardo_kernel::online::Online;
use dardo_kernel::phrases::Phrases;
use dardo_kernel::speech::Samples;
use dardo_kernel::{Conversation, Job, ModelError, Recognizer, SpeechError};
use dardo_speech::{doubted, ends_with_para_dardo, is_cancel, is_murmur, is_mute, is_stop, may_be_for_dardo};
use tokio::sync::SetOnce;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::sleep;

use crate::app_asks::{after_the_end, is_meant};
use crate::desk::{Desk, News, Note, Order};
use crate::ears::{Ears, Heard};
use crate::finder::Finder;
use crate::history::{Past, SAID};
use crate::mind::{HELD_BACK, INTERRUPTED, Mind};
use crate::request::needs_screen;
use crate::targets::Targets;
use crate::thinking::{BLINK, Thinking};
use crate::tools::Tools;
use crate::user::{Request, User};

/// An order that does no harm runs when the user is still silent so long after
/// its words were understood, unless they want it at once. That is less than it
/// takes to be sure that they have finished.
const SOON: Duration = Duration::from_millis(80);

/// What the model is told of a "para Dardo" at the end of a request. Told that it can mean
/// "stop" as well, it stopped in 5 of 17 tries, and did nothing of what they had asked for.
const FOR_WHOM: &str = "\"Para Dardo\" is Spanish for \"for Dardo\": it says who their request is for, so do the \
                        request. It means \"stop, Dardo\" only when they take the request back in other words \
                        too, such as \"no\" or \"espera\": then write stop.";
/// The same when it is all that they say, to a question of the model.
const FOR_WHOM_OR_STOP: &str = "\"Para Dardo\" is Spanish for \"for Dardo\": it says who their request is for. It can \
                                also mean that they want everything stopped. If that is what they want, write stop.";

/// What a conversation is made of.
pub struct Parts {
    /// It was told the [`crate::instructions`].
    pub model: Box<dyn Conversation>,
    /// Whether it can be reached.
    pub online: Online,
    pub speech: Rc<dyn Recognizer>,
    /// Where all that they say goes.
    pub phrases: Phrases,
    /// The user has finished after this much of it.
    pub silence: Duration,
    pub finder: Finder,
    /// Of the conversation before this one, and for the one after it.
    pub past: Past,
}

/// A live conversation. It ends when this is dropped.
pub struct Live {
    input: UnboundedSender<Input>,
    is_at_work: Rc<Cell<bool>>,
    _talk: Job<()>,
}

enum Input {
    Sound(Samples),
    Stop,
}

impl Live {
    /// Fails when there is no model to talk to.
    pub async fn start(mut parts: Parts) -> Result<Live, ModelError> {
        parts.model.ready().await?;
        let (input, inbox) = unbounded_channel();
        let (news, notes) = unbounded_channel();
        let (desk, eyes) = (parts.finder.desk.clone(), parts.finder.eyes.clone());
        let asked = desk.clone();
        let is_dictation = move |words: &str| asked.is_dictation(words);
        let tools = Tools::new(desk.clone(), Targets::new(parts.finder), news).goes_on_from(parts.past.clone());
        let is_at_work = Rc::<Cell<bool>>::default();
        // As many replies as it takes: the user hears and sees what goes on.
        let thinking = Thinking::new(desk.clone());
        let mut mind = Mind::new(parts.model, tools, eyes, parts.online, thinking, usize::MAX);
        mind.history = parts.past.take();
        let talk = Talk {
            sounds: Sounds {
                inbox,
                ears: Ears::new(parts.speech, parts.phrases, parts.silence, is_dictation),
            },
            notes,
            user: User::new(desk.clone()),
            mind,
            is_at_work: is_at_work.clone(),
            desk,
            past: parts.past,
        };
        Ok(Live {
            input,
            is_at_work,
            _talk: Job::spawn(talk.go_on()),
        })
    }

    /// What the microphone hears next, at [`RATE`](dardo_protocol::media::RATE).
    pub fn hear(&self, samples: Samples) {
        self.send(Input::Sound(samples));
    }

    /// The user stopped everything: what is under way ends here.
    pub fn stop(&self) {
        self.send(Input::Stop);
    }

    /// Something is under way, waits or was asked.
    pub fn is_at_work(&self) -> bool {
        self.is_at_work.get()
    }

    fn send(&self, input: Input) {
        // The conversation listens for as long as this exists.
        let _ = self.input.send(input);
    }
}

enum Event {
    Heard(Heard),
    Stop,
    Note(String),
    /// An app, because of what was done last.
    AppAsks(String),
}

struct Sounds {
    inbox: UnboundedReceiver<Input>,
    ears: Ears,
}

impl Sounds {
    /// Nothing is lost when this is dropped before it is ready.
    async fn next(&mut self) -> Event {
        loop {
            match unless(self.inbox.recv(), self.ears.next()).await {
                Err(Some(Input::Sound(samples))) => self.ears.feed(&samples),
                Err(Some(Input::Stop)) => return Event::Stop,
                Err(None) => pending().await,
                Ok(heard) => return Event::Heard(heard),
            }
        }
    }
}

/// Something for the model to answer, unless it is an `order` that needs none.
struct Task {
    order: Option<Order>,
    /// Nobody asked for it when it is about a job that ended, or about what an app
    /// asks.
    request: Option<Request>,
    /// With the screen from the start.
    look: bool,
    /// Set when the user has finished talking. The model may begin before, to
    /// save time, but nothing it wants is done or shown.
    sure: SetOnce<()>,
}

impl Task {
    /// Nobody has to finish talking first. When an `order` does not do it, the
    /// model looks at what it left.
    fn at_once(order: Option<Order>) -> Task {
        Task {
            look: order.is_some(),
            order,
            request: None,
            sure: SetOnce::new_with(Some(())),
        }
    }
}

/// What broke an answer off.
struct Broken {
    by: Event,
    /// A line waited for the user's yes then. It can be one of a job.
    asked: bool,
}

struct Talk {
    sounds: Sounds,
    /// How the things ended that the model had started.
    notes: UnboundedReceiver<String>,
    user: User,
    mind: Mind,
    /// For whoever types something beside the conversation.
    is_at_work: Rc<Cell<bool>>,
    desk: Rc<dyn Desk>,
    past: Past,
}

impl Drop for Talk {
    /// They muted it, or whoever answered is gone. What they had not finished
    /// saying is for nobody.
    fn drop(&mut self) {
        if self.user.talking && !self.user.words().is_empty() {
            self.mind.take_back();
        }
        let was_waiting = self.desk.question().is_some() && self.mind.was_acting();
        self.mind.break_off("not run: the conversation ended", was_waiting);
        self.mind.thinking.ends();
        self.mind.history.settle();
        self.gives_up();
        self.reads_notes();
        self.past.leave(take(&mut self.mind.history));
    }
}

impl Talk {
    async fn go_on(mut self) {
        let mut next = None;
        loop {
            let event = match next.take() {
                Some(event) => event,
                None => self.rest().await,
            };
            if let Some(task) = self.react(event).await {
                self.is_at_work.set(true);
                next = self.answer(task).await;
            }
            self.is_at_work.set(self.goes_on());
        }
    }

    async fn rest(&mut self) -> Event {
        self.user.rests();
        let is_done = self.mind.done.is_some();
        let note = async {
            if self.user.talking {
                pending::<()>().await;
            }
            let app_asks = async {
                match is_done {
                    true => self.desk.app_asks().await,
                    false => pending().await,
                }
            };
            match unless(app_asks, self.notes.recv()).await {
                Err(asks) => Event::AppAsks(asks),
                Ok(Some(note)) => Event::Note(note),
                Ok(None) => pending().await,
            }
        };
        match unless(self.sounds.next(), unless(note, self.mind.rest(self.user.talking))).await {
            Err(event) | Ok(Err(event)) => event,
        }
    }

    /// Nothing is under way. The answer is what to do now.
    async fn react(&mut self, event: Event) -> Option<Task> {
        // They may have chosen another one in the settings meanwhile.
        self.mind.tongue = self.desk.tongue();
        match event {
            Event::Heard(Heard::Talking) => {
                self.user.talks(self.goes_on());
                None
            }
            Event::Heard(Heard::Paused(said)) => self.they_pause(said),
            Event::Heard(Heard::Done) => self.they_finish().await,
            Event::Stop => {
                self.sounds.ears.forget();
                self.user.takes_back();
                self.stop("");
                None
            }
            Event::Note(note) => {
                self.mind.tools.serves_the_user(false);
                self.mind.history.note(note);
                Some(Task::at_once(None))
            }
            Event::AppAsks(asks) => self.an_app_asks(&asks),
        }
    }

    /// They may go on, but the model can already begin with what they said.
    fn they_pause(&mut self, said: Result<String, SpeechError>) -> Option<Task> {
        let is_asked = self.user.asked.is_some() || self.mind.history.asks;
        let said = said.map(|words| counted(&words, is_asked).to_owned());
        // A job asks. What the model asked itself comes first.
        let seen = self.user.asked.clone();
        let asks = self.desk.question();
        let is_answer = |words: &str| {
            let Some(seen) = &seen else {
                return false;
            };
            let still_asks = asks.as_ref().filter(|asks| asks.is_same(seen));
            let is_for_it = still_asks.is_some_and(|line| line.reply(words, Some(seen)).is_some());
            seen.stays_or_goes(words) || is_for_it && !is_stop(words) && !is_mute(words)
        };
        let goes_on = self.goes_on();
        // Whatever the model has asked them, "escape" is for the card that they see.
        let is_escape = |words: &String| says_escape(self.desk.means(words).as_ref().unwrap_or(words));
        let may_answer_a_line = !goes_on || said.as_ref().is_ok_and(is_escape);
        if may_answer_a_line && self.user.answers(&said, is_answer) {
            return None;
        }
        self.desk.note(Note::Silent(self.sounds.ears.quiet_since));
        let may_say_for_whom = self.may_say_for_whom();
        self.user.pauses(said, goes_on, may_say_for_whom);
        self.words()
    }

    /// "Para Dardo" can belong to a request: nothing came of it yet, or the model
    /// asked them something, and there is nothing to stop. A stop that nobody takes
    /// is worse than a request that is lost.
    fn may_say_for_whom(&self) -> bool {
        let (user, mind) = (&self.user, &self.mind);
        let is_open = user.unanswered.is_some() || mind.history.asks;
        let is_at_work = user.interrupted.is_some() || mind.waits() || mind.tools.has_a_job();
        // It may have gone on by itself while they talked.
        let was_asked = user.asked.is_some() || self.desk.question().is_some();
        is_open && !is_at_work && !was_asked
    }

    /// Nothing that they said was for the model, or it would be at work.
    async fn they_finish(&mut self) -> Option<Task> {
        let (was_asked, was_busy) = (self.user.asked.is_some(), self.goes_on());
        self.user.finishes();
        let words = self.user.words().to_owned();
        if self.user.stops {
            // To a line that waited for them it was a no, and that is all.
            let is_for_an_app = is_cancel(&words) && !was_asked;
            let order = is_for_an_app.then(|| self.desk.cancel(&words, was_busy));
            self.stop(&format!("{SAID} {words}\n"));
            self.desk.stop().await;
            let order = order.flatten()?;
            self.mind.tools.serves_the_user(true);
            return Some(Task::at_once(Some(order)));
        }
        self.gives_up();
        if is_mute(&words) {
            self.desk.tell(News::Muted);
        }
        None
    }

    fn an_app_asks(&mut self, asks: &str) -> Option<Task> {
        // Once is enough.
        let about = self.mind.done.take()?;
        if is_meant(&about) {
            return None;
        }
        self.mind.tools.serves_the_user(false);
        self.mind.history.note(after_the_end(asks));
        Some(Task {
            look: true,
            ..Task::at_once(None)
        })
    }

    /// Nothing comes of what they had asked for. They may come back to it.
    fn gives_up(&mut self) {
        if let Some(Request { words, .. }) = self.user.unanswered.take() {
            self.mind.history.hears(&words, self.mind.tongue);
        }
    }

    /// The user stopped everything, and what was under way is broken off.
    fn stop(&mut self, said: &str) {
        self.gives_up();
        self.mind.let_go();
        self.reads_notes();
        let note = format!("{said}[Dardo note] Everything was stopped.");
        self.mind.history.tell(note);
    }

    /// What ended before is still worth knowing, and no reason to go on.
    fn reads_notes(&mut self) {
        while let Ok(note) = self.notes.try_recv() {
            self.mind.history.note(note);
        }
    }

    /// "The next one" can be about what is under way, waits or was asked.
    fn goes_on(&self) -> bool {
        let was_begun = self.user.unanswered.is_some() || self.user.interrupted.is_some();
        was_begun || self.mind.waits() || self.mind.history.asks
    }

    /// What the words so far ask for.
    fn words(&mut self) -> Option<Task> {
        let (said, request) = (self.user.words(), self.user.request());
        let waits = self.mind.waits();
        let is_for_it = !request.words.is_empty() || request.interrupted.is_some() || waits;
        if self.user.stops || is_mute(said) || !is_for_it {
            return None;
        }
        let Request {
            words,
            goes_on,
            interrupted,
        } = &request;
        if self.desk.is_unfinished(words) {
            self.sounds.ears.wait();
        }
        // What needs no model does not wait with the rest.
        let order = if *goes_on && !waits {
            None
        } else {
            self.desk.order(words)
        };
        let history = &mut self.mind.history;
        history.suppose();
        if words.is_empty() {
            // The model decides whether to pick up what it was doing.
            history.note("A noise interrupted you; no words were heard.");
        } else {
            self.mind.tools.serves_the_user(true);
            self.mind.tongue.hears(words);
            history.hears(words, self.mind.tongue);
            if ends_with_para_dardo(said) {
                let is_all = may_be_for_dardo(words);
                history.note(if is_all { FOR_WHOM_OR_STOP } else { FOR_WHOM });
            }
            if let Some((said, means)) = self.user.shortcut() {
                // To a question of the model it may be the answer.
                history.note(format!(
                    "Their word was {said:?}, which is their shortcut for {means:?}."
                ));
            }
            if order.is_none()
                && let Some(nth) = self.desk.tab_alone(words)
            {
                // Or they answer the model, or go on with a text.
                history.note(format!(
                    "A number alone goes to that tab of their terminal: tab {nth}. Write that line, unless \
                     the number answers you or belongs to what they said before."
                ));
            }
            interrupted.iter().for_each(|note| history.tell(*note));
            self.mind.tools.hears(words);
            self.mind.tells_what_is_left(words);
        }
        Some(Task {
            look: *goes_on || order.is_some() || needs_screen(words),
            order,
            request: Some(request),
            sure: SetOnce::new(),
        })
    }

    /// Until it is done, or something breaks it off: then that comes next.
    async fn answer(&mut self, mut task: Task) -> Option<Event> {
        let broken = self.work_on(&mut task).await;
        self.mind.thinking.ends();
        self.sounds.ears.is_patient = false;
        let sure = task.sure.initialized();
        let talks = matches!(
            &broken,
            Some(Broken {
                by: Event::Heard(_),
                ..
            })
        );
        if !sure || talks && task.request.is_some() && self.mind.did_nothing() {
            // What they say next is a part of it.
            self.mind.take_back();
            if sure {
                self.user.unanswered = task.request;
            }
            return broken.map(|broken| broken.by);
        }
        self.user.unanswered = None;
        match &broken {
            Some(broken) => self.break_off(broken),
            // What an app asks now does not come from anything they said.
            None if task.request.is_none() => self.mind.done = None,
            None => {}
        }
        self.mind.history.settle();
        broken.map(|broken| broken.by)
    }

    /// `None`: it is done.
    async fn work_on(&mut self, task: &mut Task) -> Option<Broken> {
        let Talk {
            sounds,
            user,
            mind,
            desk,
            ..
        } = self;
        let (gives_time, thinking) = (mind.gives_time.clone(), mind.thinking.clone());
        // They may be set when the last answer was broken off.
        gives_time.set(false);
        thinking.waits(false);
        if task.sure.initialized() {
            // Something has ended, or an app asks: nobody talks, and the model is asked at once.
            thinking.begins(Duration::ZERO);
        }
        // They began to talk while they had time to look, or about what only they can do.
        // Nothing goes on until it is known whether that was only a noise, or what they say.
        let mut holds = false;
        let order = task.order.take();
        let is_harmless = order.as_ref().is_some_and(|order| order.is_harmless);
        let soon = if desk.is_ultra_fast() { Duration::ZERO } else { SOON };
        let mut soon = pin!(sleep(soon));
        let mut work = pin!(mind.carry_out(order, task.request.as_ref(), task.look, &task.sure));
        loop {
            let says_it_all = async {
                match is_harmless && !task.sure.initialized() {
                    true => soon.as_mut().await,
                    false => pending().await,
                }
            };
            let result = async {
                if holds {
                    pending::<()>().await;
                }
                work.as_mut().await
            };
            let next = unless(sounds.next(), unless(says_it_all, result)).await;
            let next = match next {
                Ok(Ok(problem)) => {
                    problem.into_iter().for_each(|news| desk.tell(news));
                    return None;
                }
                Ok(Err(())) => {
                    sounds.ears.finish();
                    Event::Heard(Heard::Done)
                }
                Err(event) => event,
            };
            let goes_on = match &next {
                Event::Heard(Heard::Done) => {
                    user.finishes();
                    holds = false;
                    // It is already when they only answered a question.
                    let _ = task.sure.set(());
                    thinking.begins(BLINK);
                    true
                }
                Event::Heard(Heard::Talking) => {
                    user.talks(true);
                    thinking.ends();
                    sounds.ears.is_patient = gives_time.get();
                    holds = gives_time.get() || user.is_at_theirs();
                    holds || user.asked.is_some()
                }
                Event::Heard(Heard::Paused(said)) => {
                    let was_noise = holds && said.as_ref().is_ok_and(|words| counted(words, false).is_empty());
                    let said = said
                        .clone()
                        .map(|words| counted(&words, user.asked.is_some()).to_owned());
                    holds &= user.is_at_theirs();
                    let (line, now) = (user.asked.clone(), desk.question());
                    let is_answer = |words: &str| {
                        let Some(line) = &line else {
                            return false;
                        };
                        // The work goes on without what they do not want to do themselves, and
                        // without the line after an "escape". Any other no is for the model,
                        // too: it may be about the rest of it.
                        let still_waits = now.as_ref().is_some_and(|now| now.is_same(line));
                        let stops = is_stop(words) || is_cancel(words) || is_mute(words);
                        line.stays_or_goes(words) || still_waits && line.leaves_it(words) && !stops
                    };
                    user.answers(&said, is_answer) || was_noise
                }
                Event::Stop | Event::Note(_) | Event::AppAsks(_) => false,
            };
            if !goes_on {
                let asked = desk.question().is_some();
                return Some(Broken { by: next, asked });
            }
        }
    }

    /// The model hears what was not done, and why.
    fn break_off(&mut self, broken: &Broken) {
        let was_waiting = broken.asked && self.mind.was_acting();
        if matches!(broken.by, Event::Stop) {
            return self.mind.break_off("not run: the user stopped it", was_waiting);
        }
        let (why, note) = match was_waiting {
            true => (
                "not run: the user was asked about it, and said something else",
                HELD_BACK,
            ),
            false => ("not run: the user started talking over you", INTERRUPTED),
        };
        if was_waiting {
            self.desk.tell(News::HeldBack);
        }
        // Nothing was under way while it only waited.
        if !self.mind.waits() {
            self.user.interrupted = Some(note);
            self.mind.tools.goes_on_with_the_list();
        }
        self.mind.break_off(why, was_waiting);
    }
}

/// What counts of the words. When nobody asked them anything, "mm-hmm" says no more than a
/// cough, and neither does a "yeah" that is in doubt.
fn counted(words: &str, is_asked: bool) -> &str {
    match doubted(words) {
        Some(words) if is_asked => words,
        None if is_asked || !is_murmur(words) => words,
        _ => "",
    }
}

#[cfg(test)]
mod tests;

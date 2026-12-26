//! What a conversation may do in this session, and what the app hears of it.

use std::rc::{Rc, Weak};

use dardo_data::End;
use dardo_gate::{Asks, Question, Reply};
use dardo_instant::{is_dictation, is_unfinished};
use dardo_kernel::Model;
use dardo_kernel::job::unless;
use dardo_kernel::redact::redact;
use dardo_lines::apps::{asks_for_macos, is_terminal_by_name};
use dardo_lines::{Element, Point};
use dardo_live::{
    ActingTurn, Adds, Answer, Before, Delegated, Desk, Eyes, Finder, News, Note, Order, Ordered, Plan, Since, Step,
};
use dardo_planner::Ended;
use dardo_protocol::brain::{InkDraw, InkShape, LiveActivity, LiveTranscript, PlanUpdated, Speaker, StepWhy, Unread};
use dardo_protocol::{Mode, Origin, TaskUpdated, WireCommand, ev};
use dardo_text::text::squash;
use dardo_text::tongue::Tongue;
use futures_util::future::LocalBoxFuture;

use super::agreed;
use super::asked::{Asked, end};
use super::board::Board;
use super::client::LISTS_WITHIN;
use super::floor::Turn;
use super::instant::{Instant, first_step, tab_alone};
use super::live::LiveMode;
use super::paying::NOTHING_TO_PAY;
use super::planning::{Planning, Wanted};
use super::refusal::BUSY;
use super::remembered;
use super::reported::name;
use super::shortcuts::{self, Lesson};
use super::spoken::Spoken;
use super::to_do;
use super::watching;
use super::working::Working;
use super::workplace::{Workplace, needs_an_app};

/// The `code` of an error that the model itself told.
const GAVE_UP: &str = "failed";
/// What it is told of a job that made room for something else.
const LEFT_OVER: &str = ". Hand over what is left of it, unless they no longer want it.";
/// The same, of any other that is over: its last words were for the user.
const HAS_READ: &str = " (they have read that: reply SILENT, unless there is more to do for them)";
/// What it is told of a list of messages that another program wants sent.
const EACH_ASKS: &str = "another program asks for this, and Dardo asks the user before each message goes out: write and \
                         send them one by one, without a list, and ask nothing yourself";
/// The same when they said "ask me first".
const THEY_ASK: &str = "they want to be asked first, and Dardo asks them before each message goes out: write and send \
                        them one by one, without a list, and ask nothing yourself";
/// What it is told when another program asks for a change in what is the user's own.
const ONLY_THEY: &str = "another program asks for this, and only the user changes their words, shortcuts and list, \
                         and what you remember for them";

pub struct LiveDesk {
    pub place: Rc<Workplace>,
    pub planning: Rc<Planning>,
    /// Of the task that it is for. Without one, each reply that acts takes the
    /// turn.
    pub turn: Option<Rc<Turn>>,
    pub asked: Rc<Asked>,
    pub spoken: Rc<Spoken>,
    /// Where the conversation is held that this desk is for. A task has none.
    pub live: Weak<LiveMode>,
}

impl LiveDesk {
    /// Finds on this desk what a model names. `pointer`: another model, for
    /// what accessibility does not list.
    pub fn finder(self, pointer: Option<Rc<dyn Model>>) -> Finder {
        let place = self.place.clone();
        Finder {
            desk: Rc::new(self),
            eyes: Eyes::new(place.screen.ring.clone(), place.screen.hold.clone(), place.clock),
            // One that cannot be made is told with the first line.
            judge: place.decider().unwrap_or_default(),
            pointer,
        }
    }

    /// It takes the turn when it runs.
    fn to_run(&self, order: Instant) -> Order {
        let (place, spoken, asked) = (self.place.clone(), self.spoken.clone(), self.asked.clone());
        // "Send it" may go on with "to Ana". Ultra fast it does not wait for that,
        // unless they want to be asked before anything is sent.
        let sends_at_once = place.terms.is_ultra_fast() && place.terms.may().sends;
        let is_harmless = order.is_harmless() || sends_at_once && order.sends();
        let run = Box::pin(async move {
            let Some(turn) = place.floor.take_for(spoken.trace()) else {
                return Ordered::Failed(order.give_back(&place, BUSY.into()));
            };
            asked.begins();
            // Before its lines: a text asks the app what has the keys.
            if order.needs_an_app() {
                place.works();
            }
            order.run(&place, turn).await
        });
        Order {
            is_harmless,
            acts: true,
            run,
        }
    }

    /// `None`: something else acts.
    fn turn(&self) -> Option<Rc<Turn>> {
        match &self.turn {
            Some(turn) => Some(turn.clone()),
            None => Some(Rc::new(self.place.floor.take_for(self.spoken.works())?)),
        }
    }

    /// Their words, their shortcuts, their list and what they want remembered change
    /// without a question, so no other program may do that, nor read what they have to
    /// do.
    fn is_for_them(&self) -> Result<(), String> {
        match self.asked.cause().asked.program() {
            Some(_) => Err(ONLY_THEY.into()),
            None => Ok(()),
        }
    }
}

impl Desk for LiveDesk {
    fn is_ultra_fast(&self) -> bool {
        self.place.terms.is_ultra_fast()
    }

    fn tongue(&self) -> Tongue {
        self.place.tongue()
    }

    fn tell(&self, news: News) {
        self.spoken.hears(&news);
        let wire = &self.place.client.wire;
        match news {
            News::Talking(active) => {
                match active {
                    true => drop(self.place.client.begins()),
                    false => self.place.client.falls_silent(),
                }
                wire.talks(Speaker::User, active);
            }
            News::Heard {
                words,
                means,
                complete,
                goes_on,
                ..
            } => {
                let wants = means.as_deref().unwrap_or(&words);
                let hears = || self.asked.hear(wants, complete, goes_on);
                match complete && !goes_on {
                    true => self.place.payments.begin(&self.asked, hears),
                    false => hears(),
                }
                if complete {
                    // The conversation may keep it to itself.
                    self.planning.overhears(wants);
                    self.planning.hands_on(wants, || self.spoken.trace());
                    self.place.client.overhears(wants);
                    // Whatever waits to know it goes on now, and it can be a message to somebody.
                    self.place.client.is_understood();
                }
                wire.tell(ev::LIVE_TRANSCRIPT, &said(Speaker::User, &words, complete));
            }
            News::Answered(words) => wire.tell(ev::LIVE_TRANSCRIPT, &said(Speaker::User, &words, true)),
            News::HeldBack => self.asked.answered(&Reply::No, self.place.terms.asks()),
            News::Answers { words, complete } => {
                self.asked.told(&words);
                self.place.client.talks_on();
                wire.tell(ev::LIVE_TRANSCRIPT, &said(Speaker::Agent, &words, complete));
            }
            News::Thinks(thinks) => wire.thinks(thinks),
            News::Through => {
                self.asked.is_over();
                self.place.client.is_through();
                wire.tell(ev::LIVE_TRANSCRIPT, &said(Speaker::Agent, "", true));
            }
            News::Voice(sound) => wire.play(&sound),
            News::Hush => {
                let activity = LiveActivity {
                    who: Speaker::Agent,
                    active: false,
                    interrupted: Some(true),
                };
                wire.tell(ev::LIVE_ACTIVITY, &activity);
            }
            News::Problem(why) => crate::log(&format!("Live: {}", squash(&redact(&why)))),
            News::Says(text) => {
                self.asked.told(&text);
                self.spoken.trace().tells(&text);
                self.place.says(text);
            }
            // It is about the question that waits, so what they say next is to that.
            News::NotThat(text) => {
                self.asked.told(&text);
                self.spoken.trace().tells(&text);
                wire.say(text);
            }
            News::Failed(failure) => {
                self.asked.told(&failure.what);
                self.place.failed(GAVE_UP, failure);
            }
            News::Found(at) => wire.tell(ev::INK_DRAW, &circle(at)),
            News::Plan(plan) => {
                self.asked.list(plan.agreed(), &plan.got_none());
                wire.tell(ev::PLAN_UPDATED, &listed(plan));
            }
            News::Muted => {
                if let Some(live) = self.live.upgrade() {
                    live.mute();
                }
            }
        }
    }

    fn note(&self, note: Note<'_>) {
        match note {
            Note::Asks(shown) => {
                let client = &self.place.client;
                if shown.is_some() {
                    client.app_questions.shown();
                    self.asked.looks();
                }
                let keys = client.reported.report(client.last_line()).focus;
                self.asked.sees(keys.as_deref());
            }
            Note::Names(line) => self.asked.writes(line),
            Note::Answered(Answer::Given(words) | Answer::Asked(words)) if !words.trim().is_empty() => {
                self.asked.is_told();
            }
            Note::Answered(_) | Note::Ordered(_) => self.asked.is_over(),
            _ => {}
        }
        self.spoken.notes(note);
    }

    fn begins(&self) {
        self.place.begins();
    }

    fn elements(&self) -> LocalBoxFuture<'_, Option<Vec<Element>>> {
        Box::pin(async {
            match self.place.terms.can("ax.query") {
                true => self.place.client.elements(LISTS_WITHIN).await,
                false => None,
            }
        })
    }

    fn means(&self, words: &str) -> Option<String> {
        shortcuts::means(words, &self.place)
    }

    fn order(&self, words: &str) -> Option<Order> {
        if let Some(lesson) = Lesson::read(words, &self.place) {
            let (place, spoken) = (self.place.clone(), self.spoken.clone());
            return Some(Order {
                is_harmless: false,
                acts: false,
                run: Box::pin(async move { lesson.keep(&place, spoken.trace()).await }),
            });
        }
        if let Some(order) = watching::Order::read(words, &self.place) {
            let (place, spoken) = (self.place.clone(), self.spoken.clone());
            return Some(Order {
                is_harmless: false,
                acts: false,
                run: Box::pin(async move { order.run(&place, &spoken.trace(), None).await }),
            });
        }
        Some(self.to_run(Instant::read(words, None, true, &self.place)?))
    }

    fn named<'a>(&'a self, words: &'a str) -> LocalBoxFuture<'a, Option<Order>> {
        Box::pin(async move {
            let control = Instant::named(words, true, &self.place)?;
            Some(self.to_run(control.found(&self.place).await?))
        })
    }

    fn tab_alone(&self, words: &str) -> Option<u8> {
        tab_alone(words, &self.place)
    }

    fn cancel(&self, words: &str, was_busy: bool) -> Option<Order> {
        let cancel = Instant::cancels(words, was_busy || self.spoken.was_busy(), &self.place)?;
        let (place, trace) = (self.place.clone(), self.spoken.cancels(words));
        let run = Box::pin(async move {
            match place.floor.take_for(trace) {
                Some(turn) => cancel.run(&place, turn).await,
                None => Ordered::Nothing,
            }
        });
        Some(Order {
            is_harmless: false,
            acts: true,
            run,
        })
    }

    fn first_step<'a>(&'a self, words: &'a str) -> LocalBoxFuture<'a, Option<String>> {
        // A task was typed, or said with the talk keys.
        Box::pin(first_step(words, self.turn.is_none(), &self.place))
    }

    fn is_dictation(&self, words: &str) -> bool {
        is_dictation(words)
    }

    fn is_unfinished(&self, words: &str) -> bool {
        is_unfinished(words, self.place.tongue().other())
    }

    fn take_turn(&self) -> Option<Box<dyn ActingTurn>> {
        let turn = self.turn()?;
        let (place, asked) = (self.place.clone(), self.asked.clone());
        Some(Box::new(LiveTurn { place, turn, asked }))
    }

    fn delegate(&self, job: &str) -> Result<Delegated, String> {
        let wanted = Wanted {
            asked: Some(self.asked.cause().asked),
            open: Some(self.asked.leaves_open()),
            trace: self.spoken.trace(),
            ..Wanted::new(job, Origin::Model)
        };
        let started = self.planning.start(wanted);
        let started = started.map_err(|refusal| refusal.to_string())?;
        let (planning, asked, spoken) = (self.planning.clone(), self.asked.clone(), self.spoken.clone());
        let adds: Adds = Box::new(move |more| planning.adds(started.task, more, asked.cause().asked, spoken.trace()));
        let (place, planning, asked) = (self.place.clone(), self.planning.clone(), self.asked.clone());
        let working = Working::on(started.task, place.clone(), "Live ended");
        Ok(Delegated {
            task: started.task,
            adds: started.takes_more.then_some(adds),
            ended: Box::pin(async move {
                let _ = started.work.await;
                working.leaves_it();
                if place.board.made_room(started.task) {
                    // Nobody can take it up again before that.
                    place.floor.is_free().await;
                }
                // The model hears now how it ended, whatever they have said since, and can go on with what is left of it.
                place.payments.known_to(&asked);
                planning.leaves_to(&asked, |it| it == started.task);
                how_it_ended(&place.board, started.task)
            }),
        })
    }

    fn task(&self, what: &str, on: bool) -> Result<String, String> {
        self.is_for_them()?;
        let change = if on { to_do::put } else { to_do::take_off };
        change(&self.place.config.to_do, what)
    }

    fn tasks(&self) -> Result<String, String> {
        self.is_for_them()?;
        Ok(to_do::told(&self.place.config.to_do.list()))
    }

    fn learn(&self, word: &str, on: bool) -> Result<(), String> {
        self.is_for_them()?;
        self.place.config.words.learn(word, on)
    }

    fn remember(&self, what: &str, instead: Option<&str>) -> Result<String, String> {
        self.is_for_them()?;
        let said = self.asked.in_their_words().unwrap_or_default();
        remembered::keep(&self.place.config, what, instead, &said)
    }

    fn forget<'a>(&'a self, what: Option<&'a str>) -> LocalBoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            self.is_for_them()?;
            if let Some(words) = what {
                let said = self.asked.in_their_words().unwrap_or_default();
                return remembered::forget(&self.place.config.remembered, words, &said);
            }
            let turn = self.turn().ok_or(BUSY)?;
            remembered::forget_all(&self.place, &turn).await
        })
    }

    fn remembered(&self) -> Option<String> {
        remembered::told(&self.place.config.remembered, &self.asked.cause().asked)
    }

    fn agrees(&self, messages: Plan, before: Before) -> LocalBoxFuture<'_, Result<(), String>> {
        Box::pin(async move {
            let theirs = self.asked.cause().asked;
            if theirs.program().is_some() {
                return Err(EACH_ASKS.into());
            }
            let to = messages.readers();
            let goes_on = match &before {
                Before::Unasked if theirs.asks_first() => return Err(THEY_ASK.into()),
                Before::Unasked => None,
                // They are asked about each.
                Before::Agreed(since) => Some(since).filter(|since| self.asked.asks_first(since)),
                Before::GoesOn(since) => Some(since),
            };
            if let Some(since) = goes_on {
                self.asked.goes_on_with(to, since);
                return Ok(());
            }
            let is_left = before != Before::Unasked;
            // Who has just named each of them for this has said all that they would be asked. One
            // who had theirs by that can be on it by mistake. And some want no questions at all.
            let asks_nothing = self.place.terms.asks() == Asks::AtOnce || theirs.asks_nothing();
            let is_named = || theirs.sends_to(&to) && !self.asked.had_one(&to);
            let is_said = self.place.terms.may().sends && (asks_nothing || is_named());
            let turn = match is_said {
                true => None,
                false => Some(self.turn().ok_or(BUSY)?),
            };
            self.asked.begins_a_list();
            if let Some(turn) = turn {
                self.tell(News::Plan(messages));
                agreed::asks(&self.place, &turn, &to, is_left).await?;
            }
            self.asked.agrees(to, is_left);
            Ok(())
        })
    }

    fn since_their_yes(&self) -> Since {
        self.asked.since_their_yes()
    }

    fn is_paying(&self) -> bool {
        self.asked.paying().is_some_and(|paying| paying.is_unseen())
    }

    fn paid(&self, why_not: Option<&str>) -> Result<String, String> {
        let paying = self.asked.paying().ok_or(NOTHING_TO_PAY)?;
        paying.is_paid(why_not)?;
        self.asked.is_answered(why_not.is_none());
        self.place.payments.left_by(&self.asked);
        if why_not.is_none() {
            return Ok("ok".into());
        }
        self.place.stays();
        Ok(format!("ok{HAS_READ}"))
    }

    fn shortcut(&self, says: &str, means: Option<&str>) -> Result<(), String> {
        self.is_for_them()?;
        let own = &self.place.config.shortcuts;
        match means {
            Some(means) => shortcuts::add(own, says, means, &self.asked.cause().asked, self.place.tongue()),
            None => shortcuts::remove(own, says),
        }
    }

    fn stop(&self) -> LocalBoxFuture<'_, ()> {
        self.place.traces.stopped(End::ByVoice, &self.spoken.trace());
        self.place.watches.stop_all(&self.place);
        Box::pin(self.place.halt("the user said stop"))
    }

    fn make_room(&self) -> LocalBoxFuture<'_, Option<String>> {
        Box::pin(async {
            let task = self.planning.make_room().await?;
            let board = &self.place.board;
            let title = board.tasks.get(task)?.title;
            Some(format!("Their request {title:?} ended: {}", how_it_ended(board, task)))
        })
    }

    fn unread(&self) -> LocalBoxFuture<'_, Option<Unread>> {
        Box::pin(self.place.client.unread())
    }

    /// Not in Background, where nothing comes to the front, nor with one app only.
    fn is_in_a_terminal(&self) -> bool {
        let Workplace { terms, client, .. } = &*self.place;
        let others_come = terms.mode() == Mode::Drive && terms.target_app.is_none();
        others_come && client.reported.front_app().is_some_and(|app| is_terminal_by_name(&app))
    }

    fn front_app(&self) -> Option<String> {
        let Workplace { terms, client, .. } = &*self.place;
        let is_behind = terms.mode() == Mode::Background;
        let front = client.reported.front_app();
        front.filter(|app| !is_behind && !asks_for_macos(app))
    }

    fn app_asks(&self) -> LocalBoxFuture<'_, String> {
        Box::pin(self.place.app_asks(self.turn.is_some()))
    }

    fn question(&self) -> Option<Question> {
        self.place.client.question()
    }

    fn just_done(&self) -> Option<Question> {
        self.place.client.just_done()
    }

    fn answer(&self, words: &str, seen: Option<&Question>) {
        self.place.client.hears(words, seen);
        // That was all of it, also when it was only a cough.
        self.place.client.is_understood();
    }
}

/// A conversation can end in the middle of a sentence, and nobody will know the rest of that.
impl Drop for LiveDesk {
    fn drop(&mut self) {
        if self.turn.is_none() {
            self.place.client.is_understood();
        }
    }
}

/// What the model is told of a task that is over.
fn how_it_ended(board: &Board, task: u64) -> String {
    let TaskUpdated { state, notes, .. } = board.describe(task).expect("it is on the list");
    let note = notes.iter().flatten().last().map_or("", |note| note);
    let next = match state.as_str() {
        _ if board.made_room(task) => LEFT_OVER,
        "done" | "stopped" if !note.is_empty() => HAS_READ,
        _ => "",
    };
    format!("{state}: {note}{next}")
}

fn said(role: Speaker, words: &str, complete: bool) -> LiveTranscript {
    LiveTranscript {
        role,
        text: end(words).into(),
        is_final: Some(complete),
    }
}

/// As the app gets it.
fn listed(plan: Plan) -> PlanUpdated {
    let mut to_do = PlanUpdated {
        done: plan.over(),
        waits: plan.waits,
        ..PlanUpdated::default()
    };
    for (step, Step { says, is_added, end }) in plan.steps.into_iter().enumerate() {
        to_do.steps.push(says);
        to_do.added.extend(is_added.then_some(step));
        match end {
            Some(dardo_live::End::Skipped(why)) => to_do.skipped.push(StepWhy { step, why }),
            Some(dardo_live::End::Failed(why)) => to_do.failed.push(StepWhy { step, why }),
            Some(dardo_live::End::Done) | None => {}
        }
    }
    to_do
}

/// Where the model found something.
fn circle((x, y): Point) -> InkDraw {
    const RADIUS: i64 = 14;
    const SHOWS_MS: u64 = 900;
    let size = 2 * RADIUS;
    InkDraw {
        shape: InkShape::Circle,
        x: x - RADIUS,
        y: y - RADIUS,
        w: size,
        h: size,
        ttl_ms: SHOWS_MS,
    }
}

struct LiveTurn {
    place: Rc<Workplace>,
    turn: Rc<Turn>,
    asked: Rc<Asked>,
}

impl ActingTurn for LiveTurn {
    fn act<'a>(&'a self, line: &'a str) -> LocalBoxFuture<'a, Result<Ended, String>> {
        if needs_an_app(line) {
            self.place.works();
        }
        self.asked.writes(line);
        let ended = self.place.act(self.turn.clone(), self.asked.clone(), vec![line.into()]);
        Box::pin(async move {
            let mut lines = ended.await.map_err(|refusal| refusal.to_string())?;
            let ended = lines.pop().ok_or("the line did not run")?;
            if ended.is_gone() {
                // No model has to find the words for that.
                self.place.paid_nothing();
                return Err(format!("{}{HAS_READ}", ended.how));
            }
            Ok(ended)
        })
    }

    fn leaves_to_them<'a>(
        &'a self,
        what: &'a str,
        at: Option<Point>,
        done: LocalBoxFuture<'a, ()>,
    ) -> LocalBoxFuture<'a, Reply> {
        Box::pin(async move {
            let (place, trace) = (&self.place, self.turn.trace());
            let since = place.clock.now();
            trace.leaves(what);
            let ring = at.map(|at| Ring::around(place.clone(), at));
            let reply = unless(self.turn.stopped(), place.client.leaves_to_them(what.into(), done)).await;
            drop(ring);
            trace.waited(place.clock.now() - since);
            reply.unwrap_or(Reply::Nothing)
        })
    }
}

/// Around what they are to do themselves, on the screen of an app that can `draw`. It goes when
/// it is dropped, also when nobody waits for them any more.
struct Ring(Rc<Workplace>);

impl Ring {
    const RADIUS: i64 = 24;

    fn around(place: Rc<Workplace>, (x, y): Point) -> Ring {
        let ring = Ring(place);
        ring.has_drawn(format!("circle {x} {y} {} @theirs keep", Ring::RADIUS));
        ring
    }

    /// Nobody waits until it has: over a password field it draws none.
    fn has_drawn(&self, line: String) {
        let Workplace { client, terms, .. } = &*self.0;
        if terms.can("draw") {
            drop(client.run(WireCommand {
                cmd_id: name(client.begin_line()),
                line,
                ..WireCommand::default()
            }));
        }
    }
}

impl Drop for Ring {
    fn drop(&mut self) {
        self.has_drawn("erase @theirs".into());
    }
}

#[cfg(test)]
mod tests;

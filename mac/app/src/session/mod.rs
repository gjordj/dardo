//! A session with the brain: it sees the screen, and what it wants done is
//! done here.

mod app_asks;
mod frames;
mod plan;
mod report;
mod screen;
#[cfg(test)]
mod tests;
mod told;
mod user;
mod wanted;
mod watch;
mod worker;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::future::{pending, poll_fn};
use std::pin::pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dardo_eyes::{Scope, Seen, clicked, typing};
use dardo_hands::{Hands, MenuCommand, Stops, Watched, command, commands};
use dardo_kernel::connection::Message;
use dardo_kernel::job::{off_thread, unless, wait_until};
use dardo_kernel::wire::Wire;
use dardo_lines::way::way;
use dardo_protocol::brain::{
    AxElement, AxFocus, AxResult, InkDraw, LiveActivity, PaymentBegan, PaymentEnded, PaymentSeen, SafetyEvent,
    SafetyOutcome, Speaker, Unread,
};
use dardo_protocol::media::{self, MediaKind};
use dardo_protocol::{AxPlace, AxQuery, BrainEvent, Label, Mode, TaskUpdated, ev};
use dardo_system::{Attribute, Desk, Handle, Mapping, Rect, Unanswered};
use futures_util::future::{join, join5};
use serde_json::Value;
use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::{sleep, timeout};

use self::app_asks::AppQuestions;
pub use self::plan::Plan;
use self::report::{Known, Typing, Work};
use self::screen::Screen;
#[cfg(test)]
pub use self::told::On;
pub use self::told::{Sees, Showing, Told};
use self::worker::Worker;

/// How often the brain hears about the Mac.
const REPORTS: Duration = Duration::from_millis(500);

/// The brain waits a little longer for what is in all menus of an app.
const TELLS_MENUS_WITHIN: Duration = Duration::from_millis(250);
/// An app that nobody has opened a menu of has to make them first. So they are read
/// on when the brain waits no longer, and the next time they are there.
const READS_MENUS_WITHIN: Duration = Duration::from_secs(1);

/// For so long after they had to do something themselves their hand is still on the mouse, on its
/// way from there: that the pointer moves is no stop.
const THEIR_HAND: Duration = Duration::from_secs(2);

/// What a session works with.
pub struct Devices {
    pub desk: Arc<dyn Desk>,
    pub hands: Rc<Hands>,
    /// Told whether the user has something to interrupt now, and with what.
    pub heed: Box<dyn Fn(Stops)>,
}

pub struct Session {
    devices: Devices,
    wire: Rc<Wire>,
    told: UnboundedSender<Told>,
    screen: Rc<Screen>,
    worker: Worker,
    /// Where the user wants it to work. The worker follows, see [`Session::change`].
    wanted: Cell<Mode>,
    /// What the brain says it is doing.
    label: Cell<Label>,
    /// It was told to stop, and has not said yet that it did.
    stopping: Cell<bool>,
    /// The task at work.
    task: RefCell<Option<Value>>,
    /// What the user has to say yes or no to.
    question: RefCell<Option<String>>,
    /// That is no yes or no, but something that only they can do.
    is_theirs: Cell<bool>,
    /// When the last one of those was over.
    theirs_ended: Cell<Option<tokio::time::Instant>>,
    /// The payment that they were asked about last: its card is there until it ends.
    payment: RefCell<Option<String>>,
    typing: RefCell<Option<Typing>>,
    app_questions: AppQuestions,
    sees: Cell<bool>,
    /// What it asks of accessibility, the first question first.
    queries: RefCell<VecDeque<AxQuery>>,
    asks: Notify,
    /// What the user is asked to pay with, to tell when it is gone.
    kept: RefCell<Option<Handle>>,
    /// The tabs of a terminal that they want to hear of, by the names that the brain gave them.
    watched: RefCell<Vec<(String, Arc<Mutex<Watched>>)>>,
}

impl Session {
    /// `brain`: where it hears the app. It hears of the session first.
    pub fn open(plan: Plan, brain: UnboundedSender<Message>, devices: Devices) -> (Session, UnboundedReceiver<Told>) {
        let (told, news) = unbounded_channel();
        let wire = Rc::new(Wire::new(brain));
        wire.tell(ev::SESSION_CREATE, &plan.greeting());
        let screen = Rc::new(Screen::new(wire.clone(), devices.desk.clone()));
        let hands = devices.hands.clone();
        let session = Session {
            wanted: Cell::new(plan.mode),
            app_questions: AppQuestions::new(devices.desk.clone()),
            worker: Worker::new(plan, hands, screen.clone(), wire.clone(), told.clone()),
            devices,
            wire,
            told,
            screen,
            label: Cell::new(Label::Listening),
            stopping: Cell::default(),
            task: RefCell::default(),
            question: RefCell::default(),
            is_theirs: Cell::default(),
            theirs_ended: Cell::default(),
            payment: RefCell::default(),
            typing: RefCell::default(),
            sees: Cell::default(),
            queries: RefCell::default(),
            asks: Notify::new(),
            kept: RefCell::default(),
            watched: RefCell::default(),
        };
        (session, news)
    }

    /// Goes on until the brain is gone. `seen`: what the eyes see.
    pub async fn work(&self, heard: UnboundedReceiver<Message>, seen: UnboundedReceiver<Seen>) {
        let beside = join5(
            self.follow_eyes(seen),
            self.screen.list(),
            self.follow_queries(),
            self.report(),
            self.worker.work(),
        );
        let beside = join(beside, self.follow_app_questions());
        let mut all = pin!(unless(self.follow_brain(heard), beside));
        // Whatever happened, the user can interrupt it from now on.
        poll_fn(|cx| {
            let done = all.as_mut().poll(cx);
            self.heed();
            done.map(drop)
        })
        .await;
        self.tell(Told::Ended);
    }

    fn rest(&self) {
        self.worker.stop();
        self.void_question(Told::NeverMind);
    }

    fn void_question(&self, why: Told) {
        if self.question_ends().is_some() {
            self.tell(why);
        }
    }

    /// `None`: there is none.
    fn question_ends(&self) -> Option<String> {
        let question = self.question.take()?;
        if self.is_theirs.take() {
            self.theirs_ended.set(Some(tokio::time::Instant::now()));
        }
        Some(question)
    }

    /// Whether what is there to see is about this payment. They have answered it by now.
    fn has_card(&self, confirm_id: &str) -> bool {
        self.question.borrow_mut().take_if(|asked| asked == confirm_id);
        self.payment.borrow().as_deref() == Some(confirm_id)
    }

    fn held(&self) -> Vec<String> {
        self.devices.hands.work().held()
    }

    /// What the user stops it with. This is looked at with all that happens, twice a second at
    /// least: the reports are a part of that.
    fn heed(&self) {
        let is_their_hand = || {
            self.theirs_ended
                .get()
                .is_some_and(|ended| ended.elapsed() < THEIR_HAND)
        };
        (self.devices.heed)(match self.is_busy() {
            false => Stops::Nothing,
            true if is_their_hand() => Stops::AllButMotion,
            true => Stops::All,
        });
    }

    fn is_busy(&self) -> bool {
        // The agent has its own pointer there, so the user goes on with
        // theirs.
        let beside_user = matches!(self.worker.mode.get(), Mode::Background | Mode::Guide);
        // While the model only thinks about what they said, the label rests.
        let acts = matches!(self.label.get(), Label::Thinking | Label::Working) || !self.worker.is_idle();
        !beside_user && !self.stopping.get() && (acts || !self.held().is_empty())
    }

    async fn follow_eyes(&self, mut seen: UnboundedReceiver<Seen>) -> Infallible {
        while let Some(seen) = seen.recv().await {
            let sees = match seen {
                Seen::Bound(_, process) => {
                    self.screen.shared.set(Some(process));
                    continue;
                }
                Seen::Shot(shot) => {
                    if self.screen.hides.take().is_some() {
                        // The brain believes no picture that comes before.
                        self.tell_state();
                    }
                    let is_another = shot.changed.is_some();
                    self.screen.show(shot);
                    if is_another {
                        self.app_questions.picture_changed();
                    }
                    if self.sees.replace(true) {
                        continue;
                    }
                    Sees::Screen
                }
                Seen::Held(why) => {
                    self.screen.hides.set(Some(why));
                    self.tell_state();
                    Sees::Hidden(why)
                }
                Seen::Lost { why, again } => Sees::Lost { why, again },
            };
            self.sees.set(sees == Sees::Screen);
            self.tell(Told::Sees(sees));
        }
        pending().await
    }

    async fn follow_queries(&self) -> Infallible {
        loop {
            let query = wait_until(&self.asks, || self.queries.borrow_mut().pop_front()).await;
            if let Some(watch) = query.watch {
                if let Some(found) = self.watch(watch).await {
                    let query_id = query.query_id;
                    self.wire.tell(ev::AX_RESULT, &AxResult { query_id, ..found });
                }
                continue;
            }
            let mut found = AxResult {
                query_id: query.query_id,
                ..AxResult::default()
            };
            if query.kept == Some(true) {
                // While its app does not say, nobody else does.
                let Ok(kept) = self.has_it_still().await else { continue };
                found.elements.extend(kept);
                self.wire.tell(ev::AX_RESULT, &found);
                continue;
            }
            if query.keeps == Some(true) {
                self.keep(query.at).await;
            }
            match (query.unread, query.focus, query.at, query.opens) {
                (Some(true), ..) => (found.unread, found.read) = self.unread().await.unwrap_or_default(),
                (_, Some(true), ..) => found.elements.extend(self.focused().await.map(Typing::element)),
                (_, _, Some(at), _) => found.elements.extend(self.under(at).await),
                (.., Some(name)) => found.elements.extend(self.worker.finds(name).await.map(app)),
                _ if query.menus == Some(true) || query.chooses.is_some() => {
                    let commands = self.in_menus(query.chooses).await;
                    found.truncated = commands.is_none().then_some(true);
                    found.elements = commands.unwrap_or_default();
                }
                _ => {
                    if let Some(scope) = self.place().sees(&*self.devices.desk) {
                        let only_front = query.front == Some(true);
                        let (elements, is_cut) = self.screen.search(scope, only_front).await;
                        found.elements = elements;
                        found.truncated = is_cut.then_some(true);
                    }
                }
            }
            self.wire.tell(ev::AX_RESULT, &found);
        }
    }

    /// Keeps hold of what takes a click there, or of what has the keys.
    async fn keep(&self, at: Option<AxPlace>) {
        self.kept.take();
        let desk = self.devices.desk.clone();
        let found = match at {
            Some(at) => {
                let picture = self.screen.frames.borrow().mapping(Some(at.frame_seq));
                let Some((picture, scope)) = picture.zip(self.place().sees(&*desk)) else {
                    return;
                };
                let place = picture.on_screen(at.x as f64, at.y as f64);
                off_thread(move || clicked(&*desk, scope, place)).await
            }
            None => {
                let Some(scope) = self.scope() else { return };
                off_thread(move || desk.elements(typing(&desk, scope)?).focused()).await
            }
        };
        self.kept.replace(found);
    }

    /// Whether that still exists, wherever it is by now. It is gone with its page, its
    /// window or its app. The error: its app does not say.
    async fn has_it_still(&self) -> Result<Option<AxElement>, Unanswered> {
        let Some(kept) = self.kept.borrow().clone() else {
            return Ok(None);
        };
        let desk = self.devices.desk.clone();
        let role = off_thread(move || {
            let runs = desk.process(kept.pid()).is_some();
            runs.then(|| kept.ask(&["AXRole"]).pop()).flatten()
        });
        match role.await {
            Some(Err(why @ (Unanswered::NoReply | Unanswered::NotAllowed))) => Err(why),
            Some(Ok(role)) => Ok(role.and_then(Attribute::text).map(|role| AxElement {
                role,
                ..AxElement::default()
            })),
            _ => Ok(None),
        }
    }

    async fn under(&self, at: AxPlace) -> Option<AxElement> {
        let picture = self.screen.frames.borrow().mapping(Some(at.frame_seq))?;
        let place = picture.on_screen(at.x as f64, at.y as f64);
        let scope = self.place().sees(&*self.devices.desk)?;
        self.screen.under(scope, place, picture).await
    }

    /// The commands of the app that a line would press them in, or only the one at
    /// the end of this `way`. `None`: there is no time to read them all, or the brain
    /// may see nothing now.
    async fn in_menus(&self, way: Option<String>) -> Option<Vec<AxElement>> {
        let app = match self.scope().filter(|_| self.screen.hides.get().is_none()) {
            Some(Scope::App(app) | Scope::Screen { front: Some(app) }) => app,
            _ => return None,
        };
        let desk = self.devices.desk.clone();
        let found = off_thread(move || {
            let app = desk.glance(app);
            match way {
                Some(way) => Some(command(&app, &way).into_iter().collect()),
                None => commands(&app, Instant::now() + READS_MENUS_WITHIN),
            }
        });
        let found = timeout(TELLS_MENUS_WITHIN, found).await.ok()??;
        Some(found.into_iter().map(in_a_menu).collect())
    }

    /// What has the keys now. Of a password field, too, while it keeps back the
    /// pictures.
    async fn focused(&self) -> Option<Typing> {
        let desk = self.devices.desk.clone();
        let scope = self.scope()?;
        off_thread(move || Typing::find(&desk, scope)).await
    }

    /// What became of the text that a line sent last to a program in a terminal,
    /// and whether it is sure to have been read.
    async fn unread(&self) -> Option<(Option<Unread>, Option<bool>)> {
        let sent = self.devices.hands.work().sent()?;
        off_thread(move || Some((sent.now(), sent.is_read().then_some(true)))).await
    }

    async fn report(&self) -> Infallible {
        loop {
            // What a line that runs meanwhile does to it, the next one tells.
            let after_cmd = self.worker.last();
            let found = self.focused().await;
            self.typing.replace(found.map(|found| Typing {
                focus: AxFocus {
                    after_cmd,
                    ..found.focus
                },
                ..found
            }));
            self.tell_state();
            sleep(REPORTS).await;
        }
    }

    fn tell_state(&self) {
        let hides = self.screen.hides.get();
        let known = Known {
            down: self.held(),
            hides: hides.map(|why| why.reason().into()),
            drive: self.worker.drive,
            asks: self.app_questions.now().filter(|_| hides.is_none()),
        };
        let typing = self.typing.borrow().clone();
        let state = self.place().report(&*self.devices.desk, typing, known);
        self.wire.tell(ev::CLIENT_STATE, &state);
    }

    fn place(&self) -> Work<'_> {
        Work {
            mode: self.worker.mode.get(),
            only_app: self.worker.only_app.as_deref(),
            shared: self.screen.shared.get(),
            behind: self.devices.hands.work().app(),
        }
    }

    fn scope(&self) -> Option<Scope> {
        self.place().scope(&*self.devices.desk)
    }

    async fn follow_brain(&self, mut heard: UnboundedReceiver<Message>) {
        while let Some(message) = heard.recv().await {
            let done = match message {
                Message::Text(text) => BrainEvent::parse(&text).map(|event| self.receive(event)),
                Message::Media(media) => media::decode(&media).map(|(kind, _, _, sound)| {
                    if kind == MediaKind::VoiceOut {
                        let samples = sound.as_chunks::<2>().0.iter();
                        self.tell(Told::Voice(samples.map(|sample| i16::from_le_bytes(*sample)).collect()));
                    }
                }),
            };
            if let Err(why) = done {
                eprintln!("the brain said something else: {why}");
            }
        }
    }

    fn receive(&self, event: BrainEvent) {
        self.tell(match event {
            BrainEvent::SessionCreated(_) | BrainEvent::ClockReport(_) => return,
            BrainEvent::Label(news) => {
                let Some(label) = Label::parse(&news.label) else { return };
                self.label.set(label);
                if label.is_rest() {
                    self.stopping.set(false);
                    self.rest();
                } else if label != Label::Asking {
                    self.void_question(Told::Answered);
                }
                Told::Label {
                    label,
                    thinks: label.is_rest() && news.thinks == Some(true),
                }
            }
            BrainEvent::Commands(batch) => {
                if self.app_questions.pause() {
                    self.tell_state();
                }
                for line in batch.cmds {
                    match self.stopping.get() {
                        true => self.worker.refuse(&line),
                        false => self.worker.add(line),
                    }
                }
                return;
            }
            BrainEvent::ConfirmRequest(request) => {
                if self.stopping.get() {
                    return;
                }
                let id = request.confirm_id;
                let is_again = self.question.replace(Some(id.clone())).is_some_and(|asked| asked == id);
                let (by_itself, is_theirs) = (request.by_itself == Some(true), request.theirs == Some(true));
                self.is_theirs.set(is_theirs);
                let pays = (request.pays == Some(true)).then(|| request.payment.unwrap_or_default());
                if pays.is_some() {
                    self.payment.replace(Some(id));
                }
                if pays.is_some() && is_again {
                    Told::SaysTooLittle
                } else {
                    let within = Duration::try_from_secs_f64(request.countdown_s).unwrap_or_default();
                    let has_no_end = is_theirs || pays.is_some() && !by_itself;
                    Told::Asks {
                        about: request.summary,
                        language: request.language,
                        by_itself,
                        within: (!has_no_end).then_some(within),
                        is_theirs,
                        pays,
                    }
                }
            }
            BrainEvent::PaymentBegan(PaymentBegan { confirm_id }) => {
                if !self.has_card(&confirm_id) || self.stopping.get() {
                    return;
                }
                Told::Pays
            }
            BrainEvent::PaymentSeen(PaymentSeen { confirm_id }) => {
                if !self.has_card(&confirm_id) {
                    return;
                }
                Told::SeesThePage
            }
            // Also when they have stopped it: it may be too late for that.
            BrainEvent::PaymentEnded(PaymentEnded { confirm_id, ended, why }) => {
                if !self.has_card(&confirm_id) {
                    return;
                }
                self.payment.take();
                Told::Paid(ended, why)
            }
            BrainEvent::SafetyStarted(check) => {
                let Some(place) = check.target.zip(self.picture(&check)) else {
                    return;
                };
                let (at, picture) = place;
                Told::Plans(picture.on_screen(at.x, at.y))
            }
            BrainEvent::SafetyFinished(check) => match check.outcome {
                Some(SafetyOutcome::Block) => Told::GivesUp(check.reason),
                _ if check.withdrawn == Some(true) => Told::GivesUp(None),
                _ => return,
            },
            BrainEvent::InkDraw(ink) => {
                let Some(picture) = self.last_picture() else { return };
                Told::Looked(ink.shape, area(&ink, picture), Duration::from_millis(ink.ttl_ms))
            }
            BrainEvent::AxQuery(query) => {
                self.queries.borrow_mut().push_back(query);
                self.asks.notify_one();
                return;
            }
            BrainEvent::Say(said) => Told::Says(said.text),
            BrainEvent::Error(error) => Told::Error(error),
            BrainEvent::PlanUpdated(plan) => Told::ToDo(plan),
            BrainEvent::TaskUpdated(task) => {
                self.follow_task(&task);
                Told::Task(task)
            }
            BrainEvent::OrderBegan(order) => Told::Began(order),
            BrainEvent::OrderEnded(order) => Told::Order(order),
            BrainEvent::LiveState(state) => Told::Live(state),
            BrainEvent::LiveTranscript(words) => Told::Heard(words),
            BrainEvent::LiveActivity(activity) => {
                self.follow_talk(&activity);
                Told::Talks(activity)
            }
            BrainEvent::TokensToday(tokens) => Told::Tokens(tokens),
            BrainEvent::LimitsNow(limits) => Told::Limits(limits),
        });
    }

    /// The lines of a task go on from each other, and from no others.
    fn follow_task(&self, task: &TaskUpdated) {
        let mut at_work = self.task.borrow_mut();
        let is_active = task.state == "active";
        if is_active != (at_work.as_ref() == Some(&task.task_id)) {
            *at_work = is_active.then(|| task.task_id.clone());
            self.is_through();
            if is_active {
                self.begin_afresh();
            }
        }
    }

    /// Live has nothing left to do and nobody cut it off: what comes next is
    /// new. A task goes on beside that.
    fn follow_talk(&self, activity: &LiveActivity) {
        let cut_off = activity.interrupted == Some(true);
        let is_done = activity.who == Speaker::Agent && !activity.active && !cut_off;
        if is_done && self.task.borrow().is_none() {
            self.is_through();
            self.begin_afresh();
        }
    }

    /// Nobody works any more for what they asked for.
    pub fn has_read(&self) {
        self.worker.has_read();
    }

    /// Nothing goes on from the lines until now.
    fn is_through(&self) {
        self.devices.hands.forget();
        self.moves();
    }

    /// `None`: the brain has got none yet.
    pub fn last_picture(&self) -> Option<Mapping> {
        self.screen.frames.borrow().mapping(None)
    }

    fn picture(&self, check: &SafetyEvent) -> Option<Mapping> {
        self.screen.frames.borrow().mapping(check.frame_seq)
    }

    fn tell(&self, news: Told) {
        // The app that let go of its session wants to hear nothing more.
        let _ = self.told.send(news);
    }
}

/// As accessibility would list it.
fn app(name: String) -> AxElement {
    AxElement {
        role: "AXApplication".into(),
        title: Some(name),
        ..AxElement::default()
    }
}

fn in_a_menu(command: MenuCommand) -> AxElement {
    AxElement {
        role: "AXMenuItem".into(),
        ancestor: Some(way(&command.menus)),
        title: Some(command.title),
        keys: command.keys,
        enabled: Some(!command.is_disabled),
        ..AxElement::default()
    }
}

/// Where on the screens.
fn area(ink: &InkDraw, picture: Mapping) -> Rect {
    let place = |x, y| picture.on_screen(x as f64, y as f64);
    let (from, to) = (place(ink.x, ink.y), place(ink.x + ink.w, ink.y + ink.h));
    Rect::new(from.x, from.y, to.x - from.x, to.y - from.y)
}

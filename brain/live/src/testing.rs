//! What the tests of Live share: a 320x240 screen, what is on it, and
//! a session that notes what Live asks of it.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};
use std::time::Duration;

use dardo_gate::{Matter, Question, Reply};
use dardo_kernel::config::{Remembered, SpokenShortcut, SpokenShortcuts, ToDo, Words};
use dardo_kernel::job::{unless, wait_until};
use dardo_kernel::online::Online;
use dardo_kernel::{Frame, FrameRing, SessionClock};
use dardo_lines::{Area, Element, Point};
use dardo_picture::Picture;
use dardo_planner::{Ended, FrameHold, How, Posted};
use dardo_protocol::brain::Unread;
use dardo_text::tongue::Tongue;
use futures_util::future::{LocalBoxFuture, ready};
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::{sleep, timeout};

use crate::desk::{ActingTurn, Adds, Before, Delegated, Desk, News, Note, Order, Ordered, Since};
use crate::eyes::Eyes;
use crate::finder::Finder;
use crate::plan::Plan;
use crate::targets::Targets;
use crate::theirs::THEIRS_LASTS;
use crate::tools::Tools;

const WIDTH: usize = 320;
const HEIGHT: usize = 240;
const SPOT: usize = 40;

/// One flat color, `level` bright.
pub fn view(t: f64, width: usize, height: usize, level: u8) -> Frame {
    frame(
        t,
        Picture {
            width,
            height,
            rgb: vec![level; width * height * 3],
        },
    )
}

/// A gray screen with a white square on it, from its left top corner.
pub fn screen(t: f64, square: Option<(usize, usize)>) -> Frame {
    let square = square.map(|(left, top)| Area {
        x: left as i64,
        y: top as i64,
        w: SPOT as i64,
        h: SPOT as i64,
    });
    marked(t, square.as_slice())
}

/// A gray screen where these areas are white.
pub fn marked(t: f64, areas: &[Area]) -> Frame {
    let white: Vec<_> = areas.iter().map(|area| (*area, 255)).collect();
    painted(t, &white)
}

/// The same with areas that are as bright as that, the later ones on top.
pub fn painted(t: f64, areas: &[(Area, u8)]) -> Frame {
    let mut rgb = vec![90; WIDTH * HEIGHT * 3];
    for (area, level) in areas {
        let (left, wide) = (area.x as usize, area.w as usize);
        for y in area.y as usize..(area.y + area.h) as usize {
            rgb[(y * WIDTH + left) * 3..(y * WIDTH + left + wide) * 3].fill(*level);
        }
    }
    frame(
        t,
        Picture {
            width: WIDTH,
            height: HEIGHT,
            rgb,
        },
    )
}

fn frame(t: f64, picture: Picture) -> Frame {
    Frame::new(picture.to_jpeg(90), picture.width as u32, picture.height as u32, t)
}

/// The box that asks whether one is a person.
pub fn robot(is_on: bool) -> Element {
    Element {
        role: "AXCheckBox".into(),
        title: "I'm not a robot".into(),
        value: i32::from(is_on).to_string(),
        area: Area {
            x: 100,
            y: 50,
            w: 20,
            h: 20,
        },
        ..Element::default()
    }
}

/// A 40x20 button, from its left top corner.
pub fn button(title: &str, x: i64, y: i64) -> Element {
    Element {
        role: "AXButton".into(),
        title: title.into(),
        area: Area { x, y, w: 40, h: 20 },
        ..Element::default()
    }
}

pub struct World {
    pub desk: Rc<FakeDesk>,
    pub ring: Rc<FrameRing>,
    pub hold: Rc<FrameHold>,
    pub clock: SessionClock,
    pub online: Online,
}

impl World {
    /// An app that cannot say what it shows, on an empty screen.
    pub fn new() -> World {
        let world = World {
            desk: Rc::new_cyclic(|me| FakeDesk {
                me: me.clone(),
                ..FakeDesk::default()
            }),
            ring: Rc::new(FrameRing::new(8)),
            hold: Rc::default(),
            clock: SessionClock::start(),
            online: Online::default(),
        };
        world.push_screen(0.0, None);
        world
    }

    pub fn push_screen(&self, t: f64, square: Option<(usize, usize)>) {
        self.ring.push(screen(t, square));
    }

    /// A screen that is like none of the ones before.
    pub fn show_another(&self) {
        let n = 10 * self.ring.changes() as usize;
        self.push_screen(self.clock.now(), Some((n % 250, 60 + n / 250 % 100)));
    }

    pub fn eyes(&self) -> Eyes {
        Eyes::new(self.ring.clone(), self.hold.clone(), self.clock)
    }

    pub fn finder(&self) -> Finder {
        Finder {
            desk: self.desk.clone(),
            eyes: self.eyes(),
            judge: None,
            pointer: None,
        }
    }

    pub fn tools(&self, notes: UnboundedSender<String>) -> Tools {
        Tools::new(self.desk.clone(), Targets::new(self.finder()), notes)
    }
}

impl Default for World {
    fn default() -> World {
        World::new()
    }
}

/// Every line runs, unless a test says otherwise.
#[derive(Default)]
pub struct FakeDesk {
    me: Weak<FakeDesk>,
    elements: RefCell<Option<Vec<Element>>>,
    /// How many times somebody asked for those.
    pub asked: Cell<usize>,
    /// What the user saw and heard.
    pub news: RefCell<Vec<News>>,
    /// What it was told for a record.
    pub notes: RefCell<Vec<String>>,
    /// How many times the model was through with what they said.
    pub through: Cell<usize>,
    /// Each time that it began to think about it, and that this was over.
    pub thinks: RefCell<Vec<bool>>,
    /// What they are told things in. Like a session, it hears what they said once that
    /// is complete.
    pub tongue: Cell<Tongue>,
    /// How many times something new began.
    pub begins: Cell<usize>,
    /// The lines that got a turn, in order.
    pub lines: RefCell<Vec<String>>,
    /// How the next lines end.
    pub ends: RefCell<VecDeque<Result<How, String>>>,
    /// When the app did the next lines, if it says so.
    pub posted: Cell<Option<Posted>>,
    /// What comes of the next words, which are orders then.
    pub orders: RefCell<VecDeque<Ordered>>,
    /// The same of words that name a control, and how long it takes to find it.
    pub names: RefCell<VecDeque<Ordered>>,
    pub finds_in: Cell<Duration>,
    pub is_harmless: Cell<bool>,
    pub is_ultra_fast: Cell<bool>,
    /// They do nothing on the computer.
    pub is_lesson: Cell<bool>,
    /// What the requests begin with that a model reads.
    pub first: RefCell<Option<String>>,
    /// The orders that began.
    pub ordered: Rc<RefCell<Vec<String>>>,
    /// The next line is one that they let pay.
    pub pays: Cell<bool>,
    is_paying: Cell<bool>,
    /// What the model said of that: why it is not paid, or that it is.
    pub paid: RefCell<Vec<Option<String>>>,
    /// What they said to cancel something, and whether that may have been the
    /// work.
    pub cancels: RefCell<Vec<(String, bool)>>,
    /// How long a line takes.
    pub takes: Cell<Duration>,
    /// How long a job takes, unless it is stopped.
    pub jobs_take: Cell<Duration>,
    /// Whoever does it can be told of more.
    pub jobs_take_more: Cell<bool>,
    stopped: Rc<Notify>,
    /// Turns taken so far.
    pub turns: Cell<usize>,
    pub stops: Cell<usize>,
    /// How many times somebody had to stop for the user.
    pub rooms: Cell<usize>,
    /// What they had asked for elsewhere, and stops the next time.
    pub elsewhere: RefCell<Option<String>>,
    /// A line waits until the user answers this.
    pub asks: RefCell<Option<Question>>,
    /// What they were to do themselves, and where.
    pub theirs: RefCell<Vec<(String, Option<Point>)>>,
    just_done: RefCell<Option<Question>>,
    /// Who was on each list of messages that they were asked about.
    pub lists: RefCell<Vec<Vec<String>>>,
    /// And on each that went on without a question, since they had said yes to it.
    pub again: RefCell<Vec<Vec<String>>>,
    pub since: RefCell<Since>,
    pub answers: RefCell<Vec<Reply>>,
    acting: Rc<Cell<bool>>,
    /// What was sent waits, for this reason.
    pub unread: Cell<Option<Unread>>,
    /// Until something else comes in front of it.
    pub is_in_a_terminal: Cell<bool>,
    pub front_app: RefCell<Option<String>>,
    /// What the lines land on, by its name.
    pub on: RefCell<Option<String>>,
    /// What an app asks when the next lines have run.
    pub bring_up: RefCell<VecDeque<Option<&'static str>>>,
    app_asks: RefCell<Option<String>>,
    came_up: Notify,
    /// What was handed over, by its number.
    pub jobs: RefCell<Vec<String>>,
    /// What the one at work was told of since.
    pub added: Rc<RefCell<Vec<String>>>,
    /// The user's own.
    pub words: Words,
    pub shortcuts: SpokenShortcuts,
    pub to_do: ToDo,
    /// `None`: they want no memory.
    pub remembered: Remembered,
}

impl FakeDesk {
    pub fn shows(&self, elements: impl IntoIterator<Item = Element>) {
        self.elements.replace(Some(elements.into_iter().collect()));
    }

    pub fn is_acting(&self) -> bool {
        self.acting.get()
    }

    fn comes_to(&self, words: &str, came: Ordered) -> Order {
        let (ordered, words) = (self.ordered.clone(), words.to_owned());
        Order {
            is_harmless: self.is_harmless.get(),
            acts: !self.is_lesson.get(),
            run: Box::pin(async move {
                ordered.borrow_mut().push(words);
                came
            }),
        }
    }

    /// A job stops. A line of the test has to end by itself.
    fn let_go(&self) -> LocalBoxFuture<'_, ()> {
        self.stopped.notify_waiters();
        Box::pin(async {
            while self.is_acting() {
                sleep(Duration::from_millis(1)).await;
            }
        })
    }

    /// An app does.
    pub fn app_asks(&self, question: &str) {
        self.app_asks.replace(Some(question.into()));
        self.came_up.notify_waiters();
    }

    pub fn ask(&self, question: &str) {
        self.asks(question, false, Matter::Line);
    }

    /// The same, but it runs in a moment, unless they say something else.
    pub fn announce(&self, question: &str) {
        self.asks(question, true, Matter::Line);
    }

    pub fn asks(&self, question: &str, by_itself: bool, matter: Matter) {
        self.asks.replace(Some(Question {
            name: question.into(),
            by_itself,
            matter,
            ..Question::default()
        }));
    }
}

impl Desk for FakeDesk {
    fn tell(&self, news: News) {
        if let News::Heard {
            words, complete: true, ..
        } = &news
        {
            self.tongue.set(self.tongue.get().then(Tongue::of(words)));
        }
        match news {
            News::Through => self.through.set(self.through.get() + 1),
            News::Thinks(thinks) => self.thinks.borrow_mut().push(thinks),
            news => self.news.borrow_mut().push(news),
        }
    }

    fn note(&self, note: Note<'_>) {
        if let Note::Asks(Some(_)) = note {
            self.app_asks.take();
            self.is_paying.set(false);
        }
        self.notes.borrow_mut().push(match note {
            Note::Silent(since) => format!("silent for {} ms", since.elapsed().as_millis()),
            Note::Asks(shown) => shown.map_or("asks without a picture", |_| "asks with a picture").into(),
            note => format!("{note:?}"),
        });
    }

    fn begins(&self) {
        self.begins.set(self.begins.get() + 1);
    }

    fn elements(&self) -> LocalBoxFuture<'_, Option<Vec<Element>>> {
        self.asked.set(self.asked.get() + 1);
        Box::pin(ready(self.elements.borrow().clone()))
    }

    fn means(&self, words: &str) -> Option<String> {
        let own = self.shortcuts.list();
        own.into_iter().find(|own| own.says == words).map(|own| own.means)
    }

    fn is_ultra_fast(&self) -> bool {
        self.is_ultra_fast.get()
    }

    fn tongue(&self) -> Tongue {
        self.tongue.get()
    }

    fn order(&self, words: &str) -> Option<Order> {
        let came = self.orders.borrow_mut().pop_front()?;
        Some(self.comes_to(words, came))
    }

    fn named<'a>(&'a self, words: &'a str) -> LocalBoxFuture<'a, Option<Order>> {
        Box::pin(async move {
            let came = self.names.borrow_mut().pop_front()?;
            sleep(self.finds_in.get()).await;
            Some(self.comes_to(words, came))
        })
    }

    fn tab_alone(&self, words: &str) -> Option<u8> {
        words.parse().ok()
    }

    fn cancel(&self, words: &str, was_busy: bool) -> Option<Order> {
        self.cancels.borrow_mut().push((words.into(), was_busy));
        self.order(words)
    }

    fn first_step<'a>(&'a self, _: &'a str) -> LocalBoxFuture<'a, Option<String>> {
        Box::pin(ready(self.first.borrow().clone()))
    }

    fn is_dictation(&self, words: &str) -> bool {
        words.starts_with("type")
    }

    fn is_unfinished(&self, words: &str) -> bool {
        words.ends_with(" the")
    }

    fn take_turn(&self) -> Option<Box<dyn ActingTurn>> {
        let acts = Acts::begin(&self.acting)?;
        self.turns.set(self.turns.get() + 1);
        Some(Box::new(FakeTurn {
            desk: self.me.upgrade()?,
            _acts: acts,
        }))
    }

    fn delegate(&self, job: &str) -> Result<Delegated, String> {
        let acts = Acts::begin(&self.acting).ok_or("busy")?;
        let (takes, stopped, job) = (self.jobs_take.get(), self.stopped.clone(), job.to_owned());
        self.jobs.borrow_mut().push(job.clone());
        let (added, is_over) = (self.added.clone(), Rc::<Cell<bool>>::default());
        let ends = is_over.clone();
        let adds: Adds = Box::new(move |more| {
            let is_told = !is_over.get();
            added.borrow_mut().extend(is_told.then(|| more.to_owned()));
            is_told
        });
        Ok(Delegated {
            task: self.jobs.borrow().len() as u64,
            adds: self.jobs_take_more.get().then_some(adds),
            ended: Box::pin(async move {
                let ended = timeout(takes, stopped.notified()).await;
                ends.set(true);
                drop(acts);
                format!("{}: {job}", if ended.is_ok() { "stopped" } else { "done" })
            }),
        })
    }

    fn task(&self, what: &str, on: bool) -> Result<String, String> {
        self.to_do.change(|all| match on {
            true => all.push(what.into()),
            false => all.retain(|one| one != what),
        });
        Ok("ok".into())
    }

    fn tasks(&self) -> Result<String, String> {
        Ok(self.to_do.list().join("\n"))
    }

    fn learn(&self, word: &str, on: bool) -> Result<(), String> {
        self.words.learn(word, on)
    }

    fn remember(&self, what: &str, instead: Option<&str>) -> Result<String, String> {
        let kept = self.remembered.change(|all| {
            all.retain(|one| Some(one.as_str()) != instead);
            all.push(what.into());
        });
        kept.map(|()| "ok".into()).ok_or("they want no memory".into())
    }

    /// Like a session, it asks them in a turn of its own.
    fn forget<'a>(&'a self, what: Option<&'a str>) -> LocalBoxFuture<'a, Result<String, String>> {
        Box::pin(async move {
            if what.is_none() && self.is_acting() {
                return Err("busy".into());
            }
            let gone = self
                .remembered
                .change(|all| all.retain(|one| what.is_some_and(|what| one != what)));
            gone.map(|()| "ok".into()).ok_or("they want no memory".into())
        })
    }

    fn remembered(&self) -> Option<String> {
        self.remembered.told()
    }

    /// Like a session, it asks them in a turn of its own.
    fn agrees(&self, messages: Plan, before: Before) -> LocalBoxFuture<'_, Result<(), String>> {
        Box::pin(async move {
            if let Before::GoesOn(_) = before {
                self.again.borrow_mut().push(messages.readers());
                return Ok(());
            }
            let _acts = Acts::begin(&self.acting).ok_or("busy")?;
            self.lists.borrow_mut().push(messages.readers());
            self.tell(News::Plan(messages));
            self.ask("messages");
            let _asks = Asks(self);
            while self.question().is_some() {
                sleep(Duration::from_millis(1)).await;
            }
            match self.answers.borrow().last() {
                Some(reply) if reply.is_a_yes() => Ok(()),
                _ => Err("they did not say yes".into()),
            }
        })
    }

    fn since_their_yes(&self) -> Since {
        self.since.borrow().clone()
    }

    fn is_paying(&self) -> bool {
        self.is_paying.get()
    }

    fn paid(&self, why_not: Option<&str>) -> Result<String, String> {
        self.paid.borrow_mut().push(why_not.map(str::to_owned));
        Ok("ok".into())
    }

    fn shortcut(&self, says: &str, means: Option<&str>) -> Result<(), String> {
        let means = means.ok_or("they have none")?;
        let new = SpokenShortcut {
            says: says.into(),
            means: means.into(),
        };
        self.shortcuts.change(|own| own.push(new));
        Ok(())
    }

    /// Like a session, it waits until whoever acts has let go.
    fn stop(&self) -> LocalBoxFuture<'_, ()> {
        self.stops.set(self.stops.get() + 1);
        self.let_go()
    }

    fn make_room(&self) -> LocalBoxFuture<'_, Option<String>> {
        self.rooms.set(self.rooms.get() + 1);
        Box::pin(async {
            self.let_go().await;
            self.elsewhere.take()
        })
    }

    fn unread(&self) -> LocalBoxFuture<'_, Option<Unread>> {
        Box::pin(ready(self.unread.take()))
    }

    fn is_in_a_terminal(&self) -> bool {
        self.is_in_a_terminal.get()
    }

    fn front_app(&self) -> Option<String> {
        self.front_app.borrow().clone()
    }

    fn app_asks(&self) -> LocalBoxFuture<'_, String> {
        Box::pin(wait_until(&self.came_up, || self.app_asks.take()))
    }

    fn question(&self) -> Option<Question> {
        self.asks.borrow().clone()
    }

    fn just_done(&self) -> Option<Question> {
        self.just_done.borrow().clone()
    }

    fn answer(&self, words: &str, seen: Option<&Question>) {
        let reply = self.question().and_then(|question| question.reply(words, seen));
        if reply.is_some() {
            self.asks.take();
        }
        self.answers.borrow_mut().extend(reply);
    }
}

/// Somebody has the one turn, until this is dropped.
struct Acts(Rc<Cell<bool>>);

impl Acts {
    fn begin(acting: &Rc<Cell<bool>>) -> Option<Acts> {
        (!acting.replace(true)).then(|| Acts(acting.clone()))
    }
}

impl Drop for Acts {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

struct FakeTurn {
    desk: Rc<FakeDesk>,
    _acts: Acts,
}

impl ActingTurn for FakeTurn {
    fn act<'a>(&'a self, line: &'a str) -> LocalBoxFuture<'a, Result<Ended, String>> {
        Box::pin(async move {
            self.desk.lines.borrow_mut().push(line.into());
            sleep(self.desk.takes.get()).await;
            let asks = Asks(&self.desk);
            while self.desk.question().is_some() {
                sleep(Duration::from_millis(1)).await;
            }
            drop(asks);
            if let Some(question) = self.desk.bring_up.borrow_mut().pop_front().flatten() {
                self.desk.app_asks(question);
            }
            if self.desk.pays.take() {
                self.desk.is_paying.set(true);
            }
            let how = self.desk.ends.borrow_mut().pop_front().unwrap_or(Ok(How::Ran));
            how.map(|how| Ended {
                line: line.into(),
                on: self.desk.on.borrow().clone(),
                how,
                posted: self.desk.posted.get(),
            })
        })
    }

    /// Like a session, for so long at most.
    fn leaves_to_them<'a>(
        &'a self,
        what: &'a str,
        at: Option<Point>,
        done: LocalBoxFuture<'a, ()>,
    ) -> LocalBoxFuture<'a, Reply> {
        Box::pin(async move {
            let desk = &self.desk;
            desk.theirs.borrow_mut().push((what.into(), at));
            desk.asks(what, false, Matter::Theirs);
            let _asks = Asks(desk);
            let answered = async {
                while desk.question().is_some() {
                    sleep(Duration::from_millis(1)).await;
                }
                desk.answers.borrow().last().cloned()
            };
            match timeout(THEIRS_LASTS, unless(done, answered)).await {
                Ok(Ok(reply)) => reply.unwrap_or(Reply::Nothing),
                Ok(Err(())) => {
                    desk.just_done.replace(desk.question());
                    Reply::Yes
                }
                Err(_) => Reply::Nothing,
            }
        })
    }
}

/// Whoever drops a line has no question any more.
struct Asks<'a>(&'a FakeDesk);

impl Drop for Asks<'_> {
    fn drop(&mut self) {
        self.0.asks.take();
    }
}

/// Somebody talks, as the microphone hears it at 24 kHz.
pub fn speech(ms: usize) -> Vec<i16> {
    let tone = |i: usize| (6_000.0 * (std::f64::consts::TAU * 200.0 * i as f64 / 24_000.0).sin()) as i16;
    (0..24 * ms).map(tone).collect()
}

pub fn quiet(ms: usize) -> Vec<i16> {
    vec![0; 24 * ms]
}

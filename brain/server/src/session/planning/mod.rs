//! The tasks, from the request to what the next task hears about it. A model
//! does them, but for the few whose words say what to do.

mod app_asks;
mod errand;
mod report;
mod wanted;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::convert::Infallible;
use std::future::pending;
use std::iter::once;
use std::panic::AssertUnwindSafe;
use std::rc::{Rc, Weak};

use dardo_data::{By, End};
use dardo_gate::{AskedFor, is_an_answer, names_what_not};
use dardo_kernel::job::unless;
use dardo_kernel::model::Space;
use dardo_kernel::online::Online;
use dardo_kernel::{Conversation, Decider, egress};
use dardo_live::Ordered;
use dardo_planner::{Briefing, Ended, Minds, Outcome, Planner, Runner, drawing_news, untyped};
use dardo_protocol::brain::DrawEvent;
use dardo_protocol::{Label, Mode, Origin};
use futures_util::FutureExt;
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::{JoinHandle, spawn_local};
use tokio::time::sleep;

pub use self::wanted::{Wanted, What};
use super::asked::{Asked, Cause, Open};
use super::board::Ending;
use super::floor::{Stop, Turn};
use super::instant::{self, Instant};
use super::memory::Memory;
use super::refusal::{BUSY, Refusal, check_key, is_scripted};
use super::remembered;
use super::trace::{Came, Trace};
use super::watching;
use super::workplace::{Cut, Workplace};
use crate::services::Judge;

/// What the user did to the drawings since the last task, in lines.
const MAX_DRAWING_NEWS: usize = 4;
/// What the model of a task hears when it was at work before.
const AGAIN: &str = "This was stopped in the middle, for something else that the user asked for.";
const NOT_TWICE: &str = "Part of it may be done: look, and do nothing twice.";

/// A task at work. It goes on when this is dropped.
pub struct Started {
    pub task: u64,
    /// Whoever does it can be told of more: [`Planning::adds`].
    pub takes_more: bool,
    pub work: JoinHandle<()>,
}

/// What everybody needs who does a task: which it is, what it is for, and the
/// turn that is taken for it.
struct AtWork {
    task: u64,
    asked: Rc<Asked>,
    turn: Rc<Turn>,
}

/// The way to an errand at work.
struct More {
    words: UnboundedSender<String>,
    /// The orders of theirs that came on top of the one that it began with.
    along: Vec<Trace>,
}

/// How a task gets done.
enum Way {
    /// Its words say it.
    Instant(Instant, Option<Rc<dyn Decider>>),
    /// The same, and nothing is done on the screen for it.
    Watch(watching::Order),
    /// By a model that writes the whole way at once. It may only go on with what an
    /// app asks since it was done.
    Errand(Box<dyn Conversation>, Option<String>),
    /// Turn by turn, by the model of this name.
    Planned(String, Minds),
}

pub struct Planning {
    place: Rc<Workplace>,
    pub memory: Memory,
    /// The task at work.
    runner: RefCell<Weak<Runner>>,
    /// And what it is for.
    asked: RefCell<Weak<Asked>>,
    /// What they add to it goes there. `None`: whoever does it cannot be told of more.
    more: RefCell<Option<More>>,
    drawing_news: RefCell<Vec<String>>,
    /// The line that a task began with, which says what its words may mean: for
    /// the model that goes on with it.
    tried: RefCell<Option<(u64, String)>>,
    /// The requests of theirs that were stopped for the one at work, each for
    /// the next, until somebody takes them up again.
    left: RefCell<Vec<u64>>,
    /// Those that the one at work was told of.
    told: RefCell<Vec<u64>>,
    /// Those that were stopped before anything was done for them.
    unbegun: RefCell<Vec<u64>>,
    /// What was pressed to pay for those that made room, by their number: see [`Planning::leaves_to`].
    aside: RefCell<BTreeMap<u64, Open>>,
    /// Started ahead for the next errand.
    next: RefCell<Option<Box<dyn Conversation>>>,
}

impl Planning {
    pub fn new(place: Rc<Workplace>) -> Planning {
        Planning {
            place,
            memory: Memory::default(),
            runner: RefCell::default(),
            asked: RefCell::default(),
            more: RefCell::default(),
            drawing_news: RefCell::default(),
            tried: RefCell::default(),
            left: RefCell::default(),
            told: RefCell::default(),
            unbegun: RefCell::default(),
            aside: RefCell::default(),
            next: RefCell::default(),
        }
    }

    /// What the user asks for now does not wait for what is at work.
    pub async fn begin(self: &Rc<Self>, wanted: Wanted) -> Result<(), Refusal> {
        let before = match &wanted.what {
            // Whoever is at work has heard it, and goes on.
            What::New { title, .. } if title.trim().is_empty() || is_an_answer(title) => None,
            _ => self.make_room().await,
        };
        self.start(wanted)?;
        // The one that was stopped was to do what it was told of, too.
        let told = self.told.take();
        let before = before.filter(|&task| self.place.board.made_room(task));
        self.left
            .replace(before.map_or(vec![], |task| [told, vec![task]].concat()));
        Ok(())
    }

    /// They said "cancel", and everything stopped: now what an app asks in front of
    /// them goes, too. When it stays, a model looks at it. Before that it is no task,
    /// and nobody waits for it.
    pub fn cancel(self: &Rc<Self>, cancel: Instant, trace: Trace) {
        let planning = self.clone();
        spawn_local(async move {
            let place = &planning.place;
            let Some(turn) = place.floor.take_for(trace.clone()) else {
                return;
            };
            // "Paused" says that something was stopped.
            let rests = place.client.wire.label();
            match cancel.run(place, turn).await {
                Ordered::Unknown { tried, .. } => {
                    let wanted = Wanted {
                        tried,
                        trace: trace.clone(),
                        ..Wanted::new(cancel.title(), Origin::User)
                    };
                    if let Err(refusal) = trace.unless_begun(planning.begin(wanted).await) {
                        place.error(refusal.code(), refusal.told(place.texts()));
                    }
                }
                came => {
                    trace.ends(End::Done);
                    if came == Ordered::Nothing && !place.floor.is_busy() {
                        place.client.rest(rests);
                    }
                }
            }
        });
    }

    /// Whoever acts stops for something that the user asks for. Returns what they
    /// had typed themselves: nobody else would take it up again.
    pub async fn make_room(&self) -> Option<u64> {
        let board = &self.place.board;
        let theirs = board.current().filter(|&task| board.is_by_user(task));
        self.place.make_room().await;
        theirs
    }

    pub fn start(self: &Rc<Self>, wanted: Wanted) -> Result<Started, Refusal> {
        let place = &self.place;
        let turn = place.floor.take_for(wanted.trace.clone()).ok_or(BUSY)?;
        if matches!(&wanted.what, What::New { title, .. } if title.trim().is_empty()) {
            return Err("empty task".into());
        }
        let watch = match &wanted.what {
            What::New { title, .. } if wanted.tried.is_none() => watching::Order::read(title, place),
            _ => None,
        };
        let instant = match &wanted.what {
            What::New { title, .. } if wanted.tried.is_none() && watch.is_none() => {
                let order = Instant::read(title, wanted.pointer, false, place);
                order.or_else(|| Instant::named(title, false, place))
            }
            _ => None,
        };
        let way = match (watch, instant, wanted.asks) {
            (Some(order), ..) => Way::Watch(order),
            (_, Some(instant), _) => Way::Instant(instant, place.decider()?),
            (.., None) => self.by_a_model()?,
            // The planner would do all of it again.
            (.., asks) => Way::Errand(self.for_an_errand().ok_or("no model for it")?, asks),
        };
        let task = match wanted.what {
            What::New { title, origin } => {
                if origin == Origin::User {
                    self.memory.past.hears(&title);
                }
                place.board.begin(&title, origin)
            }
            What::Again(task) => {
                place.board.resume(task);
                task
            }
        };
        if let Some(line) = wanted.tried {
            self.tried.replace(Some((task, line)));
        }
        let cause = match (wanted.asked, place.board.is_by_user(task)) {
            (Some(asked), _) => Cause {
                task: self.title(task),
                asked,
                ..Cause::default()
            },
            (None, true) => Cause::request(self.title(task)),
            (None, false) => Cause {
                task: self.title(task),
                ..Cause::default()
            },
        };
        let is_new = wanted.open.is_none();
        let (planning, asked) = (self.clone(), Asked::once(cause));
        asked.takes_up(&wanted.open.unwrap_or_default());
        place.payments.begin(&asked, || {
            if is_new {
                asked.asks_anew(&self.title(task));
            }
            // What is left of one that made room is handed over as a job of its own, and nobody says of which one.
            self.leaves_to(&asked, |it| it == task || !is_new);
        });
        self.aside.borrow_mut().retain(|it, _| *it != task && is_new);
        self.asked.replace(Rc::downgrade(&asked));
        let turn = Rc::new(turn);
        let at_work = AtWork { task, asked, turn };
        let takes_more = matches!(way, Way::Errand(..));
        let work = spawn_local(async move { planning.work_on(at_work, way).await });
        Ok(Started { task, takes_more, work })
    }

    /// Whoever carries this out goes on with these tasks, too. What was pressed to pay for those of them that made room
    /// may be paid.
    pub fn leaves_to(&self, asked: &Asked, is_it: impl Fn(u64) -> bool) {
        let aside = self.aside.borrow();
        let left = aside.iter().filter(|(task, _)| is_it(**task));
        left.for_each(|(_, open)| asked.takes_up(open));
    }

    /// They want `more` of this task, too, and `asked` for it. `trace`: the order of
    /// theirs that says so. False: it is over, or whoever does it cannot be told.
    pub fn adds(&self, task: u64, more: &str, asked: AskedFor, trace: Trace) -> bool {
        let is_told = self.tells(task, more, trace);
        if is_told && let Some(cause) = self.asked.borrow().upgrade() {
            cause.adds(more, asked);
        }
        is_told
    }

    /// Whoever does this task reads these words.
    fn tells(&self, task: u64, words: &str, trace: Trace) -> bool {
        let mut errand = self.more.borrow_mut();
        let errand = errand.as_mut().filter(|_| self.place.board.current() == Some(task));
        let Some(errand) = errand.filter(|errand| errand.words.send(words.into()).is_ok()) else {
            return false;
        };
        errand.along.push(trace);
        true
    }

    /// After [`Planning::overhears`]. "Don't send any more" and "don't send it to Theo" ask for
    /// nothing, and still whoever writes to the people on a list has to know: it would go on with
    /// them, and each message would ask. So it is with "solo a Nora" and "I told Theo myself".
    /// `trace`: see [`Planning::adds`].
    pub fn hands_on(&self, words: &str, trace: impl FnOnce() -> Trace) {
        let is_for_it =
            |asked: &Rc<Asked>| asked.is_at_a_list() && (names_what_not(words) || asked.is_about_the_rest(words));
        let at_work = self.asked.borrow().upgrade();
        if let Some(asked) = at_work.filter(is_for_it)
            && let Some(task) = self.place.board.current()
            && self.tells(task, words, trace())
        {
            asked.is_clear();
        }
    }

    fn by_a_model(&self) -> Result<Way, Refusal> {
        match self.for_an_errand() {
            Some(model) => Ok(Way::Errand(model, None)),
            None => self.planned(),
        }
    }

    fn planned(&self) -> Result<Way, Refusal> {
        let place = &self.place;
        let spec = place.config.provider.clone();
        check_key(&spec, &place.config, &place.terms)?;
        if is_scripted(&spec) && !place.terms.takes_scripts(place.terms.mode()) {
            return Err(Refusal::Scripted);
        }
        let model = place.services.model(&spec)?;
        let decider = place.decider()?;
        let checker = match &decider {
            Some(decider) => Some(decider.clone()),
            None => self.second_look(&spec)?,
        };
        // One on this computer needs none.
        let online = match egress::is_local(egress::Job::Planner, &spec, &place.config) {
            true => Online::default(),
            false => place.config.online.clone(),
        };
        let minds = Minds {
            model,
            online,
            decider,
            checker,
        };
        Ok(Way::Planned(spec, minds))
    }

    /// Where no decider can tell whether a task is done, its own model looks
    /// at the screen once more, which it sees anyway. One on this computer
    /// would take too long.
    fn second_look(&self, model: &str) -> Judge {
        let place = &self.place;
        let is_slow = egress::is_local(egress::Job::Planner, model, &place.config);
        if place.terms.mode().posts_nothing() || is_slow {
            return Ok(None);
        }
        place.services.decider(&format!("structured:{model}"))
    }

    async fn work_on(self: &Rc<Self>, at_work: AtWork, way: Way) {
        let task = at_work.task;
        // The app forgets where it worked when a task begins, and when it ends.
        self.place.board.publish();
        self.place.client.app_questions.begin();
        self.place.forgot();
        let work = async {
            match way {
                Way::Instant(instant, decider) => self.run_lines(&at_work, instant, decider).await,
                Way::Watch(order) => self.watch(&at_work, order).await,
                Way::Errand(model, asks) => self.run_errand(&at_work, model, asks).await,
                Way::Planned(model, minds) => self.carry_out(&at_work, &model, minds).await,
            }
        };
        let ending = AssertUnwindSafe(work).catch_unwind().await;
        let broke = self.place.texts().gave_up.broke;
        let mut ending = ending.unwrap_or_else(|_| self.gave_up(task, "task", broke.into()));
        let stop = at_work.turn.stop();
        if ending == Ending::Stopped && stop == Some(Stop::MadeRoom) {
            self.place.board.note(task, Stop::MadeRoom.as_str());
            self.aside.borrow_mut().insert(task, at_work.asked.leaves_open());
            ending = Ending::MadeRoom;
        }
        self.place.board.end(task, ending);
        self.records(&at_work, ending, stop);
        self.place.forgot();
        if matches!(ending, Ending::Done | Ending::Asked) {
            at_work.asked.is_done();
        }
        // Whoever has the turn next knows them, also when they have said something else meanwhile.
        self.place.payments.left_by(&at_work.asked);
        drop(at_work);
        // This one needed no model that could go on with it.
        let mut left = self.left.take();
        if let Some(last) = left.pop().filter(|_| stop.is_none()) {
            self.left.replace(left);
            // What they had asked for may be done, so they hear of it now.
            let asked = AskedFor::default().in_the_tongue_of(&self.title(last));
            let again = Wanted {
                asked: Some(asked),
                open: Some(self.aside.borrow_mut().remove(&last).unwrap_or_default()),
                ..self.once_more(last)
            };
            // It has ended, and says why.
            let _ = self.start(again);
        }
        self.get_ready().await;
    }

    /// For the record: how it ended, with all that they added to it.
    fn records(&self, at_work: &AtWork, ending: Ending, stop: Option<Stop>) {
        let along = self.more.take().map_or(vec![], |more| more.along);
        for trace in once(at_work.turn.trace()).chain(&along) {
            self.record(at_work.task, ending, stop, trace);
        }
    }

    pub fn title(&self, task: u64) -> String {
        self.place.board.tasks.get(task).map(|t| t.title).unwrap_or_default()
    }

    /// A task of the list again, as an order of its own.
    pub fn once_more(&self, task: u64) -> Wanted {
        let place = &self.place;
        Wanted {
            trace: place.orders(&self.title(task), By::Again, Came::now(place.clock)),
            ..Wanted::again(task)
        }
    }

    /// The user asked for lines that no model has to write.
    async fn run_lines(
        self: &Rc<Self>,
        at_work: &AtWork,
        instant: Instant,
        decider: Option<Rc<dyn Decider>>,
    ) -> Ending {
        let (place, task) = (&self.place, at_work.task);
        let lines = match unless(at_work.turn.stopped(), instant.lines(place)).await {
            Ok(Ok(Some(lines))) if lines.is_empty() => {
                place.board.note(task, &format!("instant: {}", instant::IS_SO));
                return Ending::Done;
            }
            Ok(Ok(Some(lines))) => lines,
            Ok(Ok(None)) => {
                let ending = self.hand_on(at_work).await;
                return ending.unwrap_or_else(|| self.gave_up(task, instant::CODE, instant.has_no_place(&self.place)));
            }
            Ok(Err(why)) => return self.gave_up(task, instant::CODE, why),
            Err(_) => return Ending::Stopped,
        };
        let by_another = (!place.board.is_by_user(task)).then(|| at_work.asked.cause().asked);
        let this_line = Asked::once(instant.cause(by_another));
        this_line.takes_up(&at_work.asked.leaves_open());
        let run = match place.run(at_work.turn.clone(), this_line.clone(), Space::Pixels, decider) {
            Ok(run) => run,
            Err(refusal) => return self.gave_up(task, refusal.code(), refusal.told(place.texts())),
        };
        let ended = run.finish(self.too_late(), run.runner.act(&lines)).await;
        at_work.asked.takes_up(&this_line.leaves_open());
        match ended {
            (_, Some(Cut::Stopped)) => Ending::Stopped,
            (_, Some(Cut::Late)) => self.report(task, &Outcome::OutOfTime, "", None),
            (Ok(lines), None) if lines.iter().any(Ended::is_gone) => self.paid_nothing(task, &self.title(task)),
            (ended, None) => match instant.came(place, &this_line, ended).await {
                Ordered::Done(line) => {
                    this_line.is_done();
                    place.board.note(task, &format!("instant: {}", untyped(&line)));
                    Ending::Done
                }
                Ordered::Waits { told, .. } => {
                    place.board.note(task, told);
                    at_work.turn.trace().tells(told);
                    place.client.says(told);
                    Ending::Done
                }
                Ordered::Nothing => Ending::Done,
                Ordered::Failed(why) => self.gave_up(task, instant::CODE, why),
                Ordered::Unknown { why, tried } => {
                    drop((run, this_line));
                    self.tried.replace(tried.map(|line| (task, line)));
                    let ending = self.hand_on(at_work).await;
                    ending.unwrap_or_else(|| self.gave_up(task, instant::CODE, why))
                }
            },
        }
    }

    /// Its words did not say it: a model does it. `None`: there is none.
    async fn hand_on(self: &Rc<Self>, at_work: &AtWork) -> Option<Ending> {
        match self.by_a_model().ok()? {
            Way::Errand(model, asks) => Some(self.run_errand(at_work, model, asks).await),
            Way::Planned(model, minds) => Some(self.carry_out(at_work, &model, minds).await),
            Way::Instant(..) | Way::Watch(_) => None,
        }
    }

    /// They want to hear of a tab of the terminal, or no longer. What is watched goes on after this.
    async fn watch(&self, at_work: &AtWork, order: watching::Order) -> Ending {
        let (place, task) = (&self.place, at_work.task);
        let by_another = (!place.board.is_by_user(task)).then(|| at_work.asked.cause().asked);
        match order.run(place, at_work.turn.trace(), by_another).await {
            Ordered::Failed(why) => self.gave_up(task, watching::CODE, why),
            _ => Ending::Done,
        }
    }

    async fn carry_out(&self, at_work: &AtWork, model: &str, minds: Minds) -> Ending {
        let (place, task) = (&self.place, at_work.task);
        place.show(Label::Thinking);
        let title = at_work.asked.cause().task;
        let space = place.config.coordinate_space.or(minds.model.space());
        let run = match place.run(
            at_work.turn.clone(),
            at_work.asked.clone(),
            space,
            minds.decider.clone(),
        ) {
            Ok(run) => run,
            Err(refusal) => return self.gave_up(task, refusal.code(), refusal.told(place.texts())),
        };
        self.runner.replace(Rc::downgrade(&run.runner));
        let online = minds.online.clone();
        let own = &place.config.remembered;
        let in_their_words = at_work.asked.in_their_words();
        if let Some(words) = in_their_words.filter(|_| place.terms.mode() != Mode::DryRun) {
            remembered::overhears(own, &words.now);
        }
        let mut briefing = self.briefing(task, at_work.turn.trace());
        briefing
            .hints
            .extend(remembered::told(own, &at_work.asked.cause().asked));
        let planner = Planner::new(run.runner.clone(), minds, briefing);
        let says_so = async {
            online.goes().await;
            place.client.says(place.texts().meanwhile.offline);
            pending::<Infallible>().await
        };
        let work = async {
            // It is large, and whoever waits for it would hold it twice.
            let Ok(outcome) = unless(says_so, Box::pin(planner.run())).await;
            outcome
        };
        let outcome = match run.finish(self.too_late(), work).await {
            (_, Some(Cut::Stopped)) => return Ending::Stopped,
            (_, Some(Cut::Late)) => Outcome::OutOfTime,
            (outcome, None) => outcome,
        };
        // What was to follow it did not run either.
        if run.runner.lines().iter().any(Ended::is_gone) {
            return self.paid_nothing(task, &title);
        }
        if place.terms.mode() == Mode::Guide {
            let shown: Vec<_> = run.runner.lines().iter().map(ToString::to_string).collect();
            self.memory.answered(&title, &shown.join("; "));
        } else {
            self.remember(task, &title, &outcome, &run.runner.last_words());
        }
        self.report(task, &outcome, model, None)
    }

    /// The user said this, and not to a line that waits for them. Whether that is
    /// all: a task at work has heard it, and it asks for nothing else.
    pub fn overhears(&self, words: &str) -> bool {
        self.memory.past.hears(words);
        let at_work = self.asked.borrow().upgrade();
        at_work.is_some_and(|asked| {
            asked.overhear(words);
            is_an_answer(words)
        })
    }

    /// Ends when a task that began now takes too long.
    fn too_late(&self) -> impl Future<Output = ()> + use<> {
        sleep(self.place.config.most_time())
    }

    fn briefing(&self, task: u64, trace: &Trace) -> Briefing {
        let place = &self.place;
        let mut hints = self.drawing_news.take();
        let tried = self.tried.take().filter(|(of, _)| *of == task);
        hints.extend(tried.map(|(_, line)| format!("This was tried before you, and it did not work: {line}")));
        hints.extend(place.board.made_room(task).then(|| format!("{AGAIN} {NOT_TWICE}")));
        let left = self.left.take();
        if !left.is_empty() {
            let titles: Vec<_> = left.iter().map(|&task| format!("{:?}", self.title(task))).collect();
            hints.push(format!(
                "This request stopped another one of theirs that was at work: {}. When it is about that, do them as \
                 one. Else do it first, and then what is left of the other, unless they no longer want that. \
                 {NOT_TWICE}",
                titles.join(" and ")
            ));
        }
        if let Some(asked) = self.asked.borrow().upgrade() {
            self.leaves_to(&asked, |it| left.contains(&it));
        }
        let unbegun = self.unbegun.borrow();
        for &task in left.iter().rev().filter(|task| unbegun.contains(task)) {
            trace.takes_along(&self.title(task));
        }
        self.told.replace(left);
        hints.extend(place.client.reported.hint());
        hints.extend(place.config.words.told());
        hints.extend(self.memory.hints(place.clock.now(), place.terms.mode()));
        let place = place.clone();
        Briefing {
            hints,
            app_notes: Box::new(move || {
                let app = place.app().filter(|_| place.terms.app_notes)?;
                place.services.app_notes(&app)
            }),
        }
    }

    /// The user or the app did something to the agent's drawings.
    pub fn drawings_changed(&self, event: &DrawEvent) {
        if let Some(runner) = self.runner.borrow().upgrade() {
            return runner.drawings_changed(event);
        }
        let mut news = self.drawing_news.borrow_mut();
        let line = drawing_news(event);
        if !news.contains(&line) {
            news.push(line);
            let old = news.len().saturating_sub(MAX_DRAWING_NEWS);
            news.drain(..old);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_gate::acting;
    use dardo_kernel::decider::NOTHING_TO_SEE;
    use dardo_kernel::model::Cause;
    use dardo_kernel::testing::{Reply, ScriptedModel};
    use dardo_kernel::{Config, Model, ModelError, Turn as Asked};
    use dardo_language::ENGLISH;
    use dardo_text::text::len;
    use futures_util::future::join;
    use futures_util::stream::LocalBoxStream;
    use serde_json::{Value, json};

    use super::report::MAX_MESSAGE;
    use super::*;
    use crate::session::testing::{World, judged, judged_by_words};

    /// The user types it, and it runs to its end.
    async fn ask(planning: &Rc<Planning>, title: &str) -> u64 {
        let started = planning.start(Wanted::new(title, Origin::User)).unwrap();
        started.work.await.unwrap();
        // Let the app read the last of it.
        sleep(Duration::from_millis(1)).await;
        started.task
    }

    fn with(model: &str) -> Config {
        Config {
            provider: model.into(),
            ..judged()
        }
    }

    fn update(world: &World, state: &str) -> Value {
        let updates = world.app.heard("task.updated");
        updates.into_iter().rfind(|task| task["state"] == state).unwrap()
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_task_runs_from_the_request_to_the_note() {
        let (world, _) = World::planning(json!({}), ["press tab\ndone \"moved on\"\n"]);
        let task = ask(&world.session.planning, "go to the next field").await;
        assert_eq!(world.app.lines(), ["press tab", "done \"moved on\""]);
        assert_eq!(world.app.labels(), ["Thinking", "Working", "Listening"]);
        assert_eq!(world.app.values("task.updated", "state"), ["active", "done"]);
        let done = update(&world, "done");
        assert_eq!(
            done,
            json!({
                "task_id": task, "title": "go to the next field", "state": "done", "notes": ["moved on"],
                "origin": "user",
            })
        );
        assert_eq!(world.services.asked.borrow()[0], "claude-code:m");
        assert!(!world.place.floor.is_busy());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn without_internet_it_says_so_and_waits_unless_the_model_is_here() {
        for (model, turns) in [("claude-code:m", 0), ("ollama:m", 1)] {
            let asked = ScriptedModel::new(["press tab\ndone \"moved on\"\n"]);
            let world = World::with(json!({"mode": "background"}), asked.clone(), with(model));
            world.place.config.online.set(false);
            let wanted = Wanted::new("go to the next field", Origin::User);
            let started = world.session.planning.start(wanted).unwrap();
            sleep(Duration::from_secs(600)).await;
            assert_eq!(asked.turns(), turns, "{model}");
            assert_eq!(
                world.app.values("say", "text"),
                vec![ENGLISH.meanwhile.offline; 1 - turns]
            );
            world.place.config.online.set(true);
            started.work.await.unwrap();
            assert_eq!(world.app.lines(), ["press tab", "done \"moved on\""]);
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn without_a_decider_the_model_looks_once_more() {
        for (mode, model, checked) in [
            ("drive", "claude-code:m", true),
            // Too slow, and nothing happened that could be seen.
            ("drive", "ollama:m", false),
            ("dry-run", "claude-code:m", false),
        ] {
            let config = Config {
                decider: "local".into(),
                ..with(model)
            };
            let played = ScriptedModel::new(["press tab\ndone \"moved on\"\n"]);
            let world = World::with(json!({"mode": mode}), played, config);
            ask(&world.session.planning, "go to the next field").await;
            let looks = format!("structured:{model}");
            assert_eq!(
                world.services.asked.borrow().contains(&looks),
                checked,
                "{mode} {model}"
            );
            let judged = world.services.decider.asked.borrow().concat();
            assert_eq!(judged, vec!["shown"; usize::from(checked)], "{mode} {model}");
        }
    }

    /// Played as a model did it: each turn begins with the app. It asked four
    /// times, because the task says "send".
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_message_asks_once_right_before_it_is_sent_or_not_at_all() {
        let turns = [
            "open \"Messages\"\nclick 20 20\n",
            "open \"Messages\"\nclick 60 80\ntype \"I am late\"\n",
            "open \"Messages\"\nclick 60 80\npress return\n",
            "done \"told Bob\"\n",
        ];
        for (origin, asks) in [
            // Another program wants it.
            (Origin::Model, &["Send the message?"][..]),
            (Origin::User, &[]),
        ] {
            let asked = json!({"mode": "drive", "capabilities": ["ax.at"]});
            let world = World::with(asked, ScriptedModel::new(turns), judged_by_words());
            let field = json!({"role": "AXTextArea", "title": "Message", "x": 0, "y": 0, "w": 128, "h": 96});
            world.app.there.replace(Some(field));
            world.app.says_yes.set(true);
            world.app.draws_in.set(Duration::from_millis(1));
            let wanted = Wanted::new("Send Bob a message: I am late", origin);
            world.session.planning.start(wanted).unwrap().work.await.unwrap();
            assert_eq!(world.app.lines().last().unwrap(), "done \"told Bob\"");
            assert_eq!(world.app.values("confirm.request", "summary"), asks, "{origin:?}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_decider_nobody_knows_is_no_reason_to_go_on_without_one() {
        let config = Config {
            decider: "acme".into(),
            ..Config::default()
        };
        let world = World::with(json!({}), ScriptedModel::new(["press tab\n"]), config);
        let wanted = Wanted::new("go to the next field", Origin::User);
        let refusal = world.session.planning.start(wanted).err().unwrap();
        assert_eq!(refusal.to_string(), "unknown decider 'acme'");
        assert!(!world.place.floor.is_busy());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_question_to_the_user_is_no_failure() {
        let (world, _) = World::planning(json!({}), ["say \"which one?\"\n"]);
        let task = ask(&world.session.planning, "delete the file").await;
        assert_eq!(update(&world, "done")["notes"], json!(["which one?"]));
        assert_eq!(world.place.board.ending(task), Some(Ending::Asked));
        assert!(world.app.heard("error").is_empty());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_task_that_is_stopped_ends_without_a_word() {
        let reply = Reply {
            before_first: Duration::from_secs(60),
            ..Reply::from("done\n")
        };
        let world = World::new(json!({}), ScriptedModel::new([reply]));
        let planning = &world.session.planning;
        let started = planning.start(Wanted::new("wait", Origin::User)).unwrap();
        sleep(Duration::from_secs(1)).await;
        world.place.floor.clear("the user stopped it").await;
        assert_eq!(world.place.board.ending(started.task), Some(Ending::Stopped));
        assert_eq!(world.place.board.current(), None);
        sleep(Duration::from_millis(1)).await;
        assert_eq!(world.app.labels(), ["Thinking"], "whoever stopped it says so");
        assert!(world.app.heard("error").is_empty() && started.work.is_finished());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_task_can_have_a_time_limit() {
        for (provider, platform, hint) in [
            ("claude-code:m", "macos", ""),
            (
                "ollama:m",
                "macos",
                " The model on this computer is too slow: pick a smaller model.",
            ),
            ("ollama:m", "linux", "--max-width 1280"),
        ] {
            let reply = Reply {
                before_first: Duration::from_secs(9999),
                ..Reply::from("done\n")
            };
            let config = Config {
                max_seconds: 120.0,
                ..with(provider)
            };
            let world = World::with(json!({"platform": platform}), ScriptedModel::new([reply]), config);
            ask(&world.session.planning, "wait").await;
            sleep(Duration::from_millis(1)).await;
            let error = &world.app.heard("error")[0];
            let message = error["message"].as_str().unwrap();
            assert_eq!(
                (&error["code"], &error["tried"]),
                (&json!("timeout"), &json!([])),
                "{message}"
            );
            assert!(
                message.starts_with(ENGLISH.gave_up.too_late) && message.contains(hint),
                "{message}"
            );
            assert_eq!(update(&world, "stopped")["notes"], json!([message]));
            assert_eq!(world.app.labels().last().unwrap(), "Listening");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_failure_says_why_with_its_hint_whole() {
        let error = ModelError::new(Cause::TimedOut, "x".repeat(500));
        let played = ScriptedModel::new([error.clone(), error]);
        let world = World::with(json!({"platform": "linux"}), played, with("ollama:m"));
        ask(&world.session.planning, "look").await;
        sleep(Duration::from_millis(1)).await;
        let error = &world.app.heard("error")[0];
        let message = error["message"].as_str().unwrap();
        assert_eq!((&error["code"], len(message)), (&json!("error"), MAX_MESSAGE));
        let begins = "Check your connection or proxy, then try again. The model failed: xxx";
        assert!(
            message.starts_with(begins) && message.ends_with("a smaller model."),
            "{message}"
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_claim_nobody_saw_is_marked() {
        let world = World::planning(json!({"mode": "drive"}), ["press tab\ndone \"sent it\"\n"]).0;
        *world.services.decider.choice.borrow_mut() = Some(NOTHING_TO_SEE.into());
        ask(&world.session.planning, "send it").await;
        let errors = world.app.heard("error");
        assert_eq!((errors.len(), &errors[0]["code"]), (1, &json!("unverified")));
        assert_eq!(errors[0].get("tried"), None, "it may be done");
        assert_eq!(update(&world, "stopped")["notes"], json!(["Not verified: sent it"]));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn says_no_before_there_is_a_task() {
        let world = |model| World::with(json!({"mode": "background"}), ScriptedModel::new([""; 0]), with(model));
        let refused = |world: &World, title| {
            let wanted = Wanted::new(title, Origin::User);
            let refusal = world.session.planning.start(wanted).err().unwrap();
            assert!(world.place.board.describe(1).is_none(), "{title}");
            refusal
        };
        let ready = world("claude-code:m");
        assert_eq!(refused(&ready, " "), "empty task".into());
        assert!(!ready.place.floor.is_busy());
        let turn = ready.place.floor.take();
        assert_eq!(refused(&ready, "add up the budget"), BUSY.into());
        drop(turn);
        assert_eq!(refused(&world("openai:x"), "add up the budget").code(), "missing_key");
        assert_eq!(refused(&world("fake:demo"), "add up the budget"), Refusal::Scripted);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn only_one_agent_acts_on_this_computer() {
        let (world, model) = World::planning(json!({"mode": "background"}), ["done\n"]);
        let _other = acting::lock(world.home.path()).unwrap();
        ask(&world.session.planning, "press tab").await;
        assert_eq!(world.app.values("error", "code"), ["agent_acting"]);
        assert!(
            update(&world, "stopped")["notes"][0]
                .as_str()
                .unwrap()
                .starts_with("Another Dardo agent")
        );
        assert_eq!(model.turns(), 0);
    }

    /// A model with a bug.
    struct Broken;

    impl Model for Broken {
        fn name(&self) -> &str {
            "broken:m"
        }

        fn stream<'a>(&'a self, _: Asked<'a>) -> LocalBoxStream<'a, Result<String, ModelError>> {
            panic!("a bug")
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_bug_ends_the_task_and_not_the_session() {
        let world = World::new(json!({}), Rc::new(Broken));
        let planning = &world.session.planning;
        ask(planning, "a").await;
        assert_eq!(
            world.app.heard("error"),
            [json!({"code": "task", "message": "Something broke, so I stopped."})]
        );
        world.services.model.replace(ScriptedModel::new(["done\n"]));
        ask(planning, "b").await;
        assert_eq!(update(&world, "done")["title"], "b");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_task_of_the_list_runs_again_as_itself() {
        let (world, _) = World::planning(json!({}), ["done \"one\"\n", "done \"two\"\n"]);
        let planning = &world.session.planning;
        let task = ask(planning, "tidy up").await;
        let started = planning.start(Wanted::again(task)).unwrap();
        started.work.await.unwrap();
        sleep(Duration::from_millis(1)).await;
        assert_eq!(started.task, task);
        let done = update(&world, "done");
        assert_eq!(
            (&done["origin"], &done["notes"]),
            (&json!("user"), &json!(["one", "two"]))
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_next_task_hears_what_came_before() {
        let replies = ["say \"here\"\npress tab\ndone \"found it\"\n", "done\n"];
        let (world, model) = World::planning(json!({"mode": "background", "target_app": "Notes"}), replies);
        let state = json!({"held": [], "pointer": {"x": 1, "y": 2}, "frontmost_app": "Notes"});
        world
            .place
            .client
            .reported
            .update(0.0, serde_json::from_value(state).unwrap());
        let planning = &world.session.planning;
        planning.memory.set("likes tea").unwrap();
        ask(planning, "look for tea").await;
        let first = model.prompt(0);
        assert!(
            first.contains("likes tea") && first.contains("a note for Notes"),
            "{first}"
        );
        assert!(first.contains("Client state (untrusted): {\"held\":[],\"frontmost_app\":\"Notes\""));
        let turns = model.turns();
        ask(planning, "open it").await;
        let second = model.prompt(turns);
        assert!(
            second.contains("- User asked: \"look for tea\"; result: found it"),
            "{second}"
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn guide_remembers_what_it_showed() {
        let (world, model) = World::planning(json!({"mode": "guide"}), ["point 10 20 \"here\"\ndone\n", "done\n"]);
        let planning = &world.session.planning;
        ask(planning, "where is it").await;
        ask(planning, "and then").await;
        let second = model.prompt(1);
        assert!(
            second.contains("- User asked: \"where is it\"; you answered: point 10 20"),
            "{second}"
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_the_user_does_to_the_drawings_reaches_the_model() {
        let reply = |ms| Reply {
            before_first: Duration::from_millis(ms),
            ..Reply::from("press tab\n")
        };
        let model = ScriptedModel::new([reply(0), reply(50), "done\n".into(), "done\n".into()]);
        let world = World::new(json!({"capabilities": ["draw"]}), model.clone());
        world.services.decider.probability.set(0.0);
        let planning = &world.session.planning;
        let event = |id: &str| -> DrawEvent {
            serde_json::from_value(json!({"kind": "dismissed", "ids": [id], "by": "user"})).unwrap()
        };
        let working = planning.start(Wanted::new("draw", Origin::User)).unwrap().work;
        let (_, ()) = join(working, async {
            while model.turns() < 2 {
                sleep(Duration::from_millis(5)).await;
            }
            planning.drawings_changed(&event("now"));
        })
        .await;
        assert!(model.prompt(2).contains("now"), "{}", model.prompt(2));
        for id in ["a", "b", "b", "c", "d", "e"] {
            planning.drawings_changed(&event(id));
        }
        assert_eq!(planning.drawing_news.borrow().len(), MAX_DRAWING_NEWS);
        ask(planning, "go on").await;
        let last = model.prompt(3);
        assert!(
            !last.contains("\"a\"") && last.contains(&drawing_news(&event("e"))),
            "{last}"
        );
    }
}

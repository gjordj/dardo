//! What a model can do in a live conversation: act on the screen, look for
//! something on it, say something and hand over a job.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::{Frame, Job};
use dardo_planner::{Ended, why_unread};
use futures_util::FutureExt;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::Instant;

use crate::desk::{ActingTurn, Adds, Delegated, Desk, News, Note, Order};
use crate::failure::Failure;
use crate::plan::Plan;
use crate::targets::{Targets, has_to_look};

/// Of a message in the bubble, in characters.
const MAX_SAID: usize = 400;
/// Of how a delegated task ended. What it found out is in that.
const MAX_NOTE: usize = 4000;
/// A list that nobody came back to for so long is not under way any more.
const FORGOTTEN: Duration = Duration::from_secs(300);
/// What becomes of something that was to follow an action that did not go
/// well.
pub const AFTER_A_FAILURE: &str = "not run: the one before it did not finish";
/// No order to stop it: a model would, and the other action may be what the
/// user waits for.
pub const BUSY: &str = "busy: another action is running, and stop ends it";
/// What the model is told of a job that it handed over.
pub const UNDER_WAY: &str = "it is under way, and you get a note when it ends";
/// The same, of one that can be told of more.
pub const TAKES_MORE: &str = "it is under way, and you get a note when it ends. What they add to it or change about \
                              it meanwhile, delegate that alone: it goes to the same task";
/// And of what they added to it.
pub const GOES_ALONG: &str = "it is at work and has that now, too. You get one note, when all of it has ended";

pub struct Tools {
    desk: Rc<dyn Desk>,
    targets: Targets,
    /// Where the news of a delegated task goes.
    notes: UnboundedSender<String>,
    /// The last one is the one at work, if there is one.
    delegated: RefCell<Vec<HandedOver>>,
    /// The user has just asked for what the model does now, and it handed over
    /// no job for that.
    is_urgent: Cell<bool>,
    /// The last one it wrote.
    plan: RefCell<Plan>,
    /// Since when it is as it is.
    planned: Cell<Instant>,
    /// That is for what the model does now, and not for something before that.
    is_planned: Cell<bool>,
    /// The parts that were left when a request ended with a question the last time.
    asked: RefCell<Vec<String>>,
    /// They have not said yet what becomes of those.
    list_waits: Cell<bool>,
}

impl Tools {
    pub fn new(desk: Rc<dyn Desk>, targets: Targets, notes: UnboundedSender<String>) -> Tools {
        Tools {
            desk,
            targets,
            notes,
            delegated: RefCell::default(),
            is_urgent: Cell::default(),
            plan: RefCell::default(),
            planned: Cell::new(Instant::now()),
            is_planned: Cell::default(),
            asked: RefCell::default(),
            list_waits: Cell::default(),
        }
    }

    /// What the model does from now on is for what the user said last. If not, it
    /// goes on by itself.
    pub fn serves_the_user(&self, yes: bool) {
        self.is_urgent.set(yes);
    }

    /// The control that a request names, when that is all of it.
    pub async fn named(&self, request: &str) -> Option<Order> {
        self.desk.named(request).await
    }

    /// What a request begins with, when that needs no model.
    pub async fn first_step(&self, request: &str) -> Option<String> {
        self.desk.first_step(request).await
    }

    /// Before it acts: what the user asks for now does not wait for a job from
    /// before that.
    pub async fn make_room(&self) {
        if self.is_urgent.get()
            && let Some(note) = self.desk.make_room().await
        {
            // When nobody reads it, the conversation is about to end.
            let _ = self.notes.send(note);
        }
    }

    /// The model writes its next lines with this screenshot in front of it.
    pub fn looks_at(&self, shown: Option<&Rc<Frame>>) {
        self.targets.looks_at(shown);
    }

    /// Nothing else acts until it is dropped.
    pub fn take_turn(&self) -> Result<Turn<'_>, String> {
        let turn = self.desk.take_turn().ok_or(BUSY)?;
        Ok(Turn { tools: self, turn })
    }

    pub fn note(&self, note: Note<'_>) {
        self.desk.note(note);
    }

    /// Look for something and show the user where it is. The answer is a name
    /// for it (`t1`, which a line writes as `@t1`) and what it is.
    pub async fn find(&self, target: &str) -> Option<(String, String)> {
        let (name, found) = self.targets.find(target).await?;
        self.desk.tell(News::Found(found.at));
        Some((name, found.label))
    }

    /// A message in the bubble.
    pub fn say(&self, text: &str) {
        self.desk.tell(News::Says(text.chars().take(MAX_SAID).collect()));
    }

    /// What the user asked for did not work.
    pub fn give_up(&self, failure: &Failure) {
        self.end_plan();
        self.desk.tell(News::Failed(failure.clone()));
    }

    /// What the model has to know before it says that something was sent.
    pub async fn unread(&self) -> Option<&'static str> {
        self.desk.unread().await.map(why_unread)
    }

    /// See [`Desk::is_in_a_terminal`].
    pub fn is_in_a_terminal(&self) -> bool {
        self.desk.is_in_a_terminal()
    }

    /// What an app asks by now that the model has not seen. Nobody waits for it.
    pub fn app_asks(&self) -> Option<String> {
        self.desk.app_asks().now_or_never()
    }

    /// The user said something. That may go on with what they asked for before.
    pub fn begin(&self) {
        self.is_planned.set(false);
    }

    /// What is left to do for the user, part by part. A list that is not
    /// through goes on, whatever they said since.
    pub fn plan(&self, steps: &[String]) {
        self.goes_on_with_the_list();
        if !self.is_planned.replace(true) && self.left().is_empty() {
            self.plan.take();
            self.asked.take();
        }
        self.plan.borrow_mut().go_on_with(steps);
        self.show_plan();
    }

    /// The next part of it is done.
    pub fn tick(&self) {
        self.goes_on_with_the_list();
        self.is_planned.set(true);
        if self.plan.borrow_mut().tick() {
            self.show_plan();
        }
    }

    /// Whether the list is of what the model does now.
    pub fn is_planned(&self) -> bool {
        self.is_planned.get()
    }

    /// The parts of the list that are still to do.
    pub fn left(&self) -> Vec<String> {
        match self.planned.get().elapsed() < FORGOTTEN {
            true => self.plan.borrow().left().iter().map(|step| step.says.clone()).collect(),
            false => vec![],
        }
    }

    /// The request ends with a question. What is left of the list waits for what they
    /// say to that, and only once: a part that has waited before is off, unless
    /// something was done since of what waited with it.
    pub fn asks_about_the_list(&self) {
        let left = self.left();
        if left.is_empty() || self.list_waits.replace(true) {
            return;
        }
        let mut before = self.asked.take();
        if before.iter().any(|part| !left.contains(part)) {
            before.clear();
        }
        let left: Vec<String> = left.into_iter().filter(|part| !before.contains(part)).collect();
        if left.is_empty() {
            return self.end_plan();
        }
        if !before.is_empty() {
            self.plan.borrow_mut().go_on_with(&left);
            self.show_plan();
        }
        self.asked.replace(left);
    }

    /// They were asked while parts of it were left, and what they say next tells
    /// whether anybody goes on with them.
    pub fn list_waits(&self) -> bool {
        self.list_waits.get() && !self.left().is_empty()
    }

    /// Somebody is at it again, so it waits for no answer.
    pub fn goes_on_with_the_list(&self) {
        self.list_waits.set(false);
    }

    /// Nobody goes on with what is left of the list. One that is through goes
    /// by itself.
    pub fn end_plan(&self) {
        self.list_waits.set(false);
        self.asked.take();
        if !self.plan.borrow().left().is_empty() {
            self.plan.take();
            self.show_plan();
        }
    }

    fn show_plan(&self) {
        self.planned.set(Instant::now());
        self.desk.tell(News::Plan(self.plan.borrow().clone()));
    }

    /// Hand a job over. When one is at work already, that is something more for
    /// it. The answer is the number of the task, and what the model is told of
    /// it; how it ends comes as a note.
    pub fn delegate(&self, job: &str) -> Result<(u64, &'static str), String> {
        let handed = match self.adds(job) {
            Some(task) => (task, GOES_ALONG),
            None => {
                let job = self.desk.delegate(job)?;
                let told = job.adds.as_ref().map_or(UNDER_WAY, |_| TAKES_MORE);
                let task = job.task;
                self.watch(job);
                (task, told)
            }
        };
        self.is_urgent.set(false);
        Ok(handed)
    }

    /// `None`: none is at work that can be told of more.
    fn adds(&self, more: &str) -> Option<u64> {
        let delegated = self.delegated.borrow();
        let job = delegated.last()?;
        job.adds.as_ref()?(more).then_some(job.task)
    }

    fn watch(&self, job: Delegated) {
        let Delegated { task, adds, ended } = job;
        let notes = self.notes.clone();
        let mut delegated = self.delegated.borrow_mut();
        delegated.retain(|job| !job.watch.is_finished());
        let watch = Job::spawn(async move {
            let note = format!("Delegated task #{task} ended: {}", ended.await);
            // Nobody listens once the conversation is over.
            let _ = notes.send(note.chars().take(MAX_NOTE).collect());
        });
        delegated.push(HandedOver { task, adds, watch });
    }

    /// A delegated task is at work.
    pub fn has_a_job(&self) -> bool {
        self.delegated.borrow().iter().any(|job| !job.watch.is_finished())
    }

    /// Everything was stopped: how the delegated tasks end is no news.
    pub fn let_go(&self) {
        self.delegated.borrow_mut().clear();
    }

    /// The user has to do this, or no longer.
    pub fn task(&self, what: &str, on: bool) -> Result<String, String> {
        self.desk.task(what, on)
    }

    /// What the user has to do, for the model.
    pub fn tasks(&self) -> Result<String, String> {
        self.desk.tasks()
    }

    /// One of the user's own words, or none of them any more.
    pub fn learn(&self, word: &str, on: bool) -> Result<(), String> {
        self.desk.learn(word, on)
    }

    /// The user wants this kept for good, in place of what has these words.
    pub fn remember(&self, what: &str, instead: Option<&str>) -> Result<String, String> {
        self.desk.remember(what, instead)
    }

    /// Or no longer: what has these words, or all of it.
    pub async fn forget(&self, what: Option<&str>) -> Result<String, String> {
        self.desk.forget(what).await
    }

    /// All of that, for the model.
    pub fn remembered(&self) -> Option<String> {
        self.desk.remembered()
    }

    /// The user wants to say `says` for `means` from now on, or for nothing any
    /// more.
    pub fn shortcut(&self, says: &str, means: Option<&str>) -> Result<(), String> {
        self.desk.shortcut(says, means)
    }

    /// Stop everything that works for the user.
    pub async fn stop(&self) {
        self.let_go();
        self.desk.stop().await;
    }
}

struct HandedOver {
    task: u64,
    adds: Option<Adds>,
    /// Waits for its end, and tells of it.
    watch: Job<()>,
}

/// The one turn to act.
pub struct Turn<'a> {
    tools: &'a Tools,
    turn: Box<dyn ActingTurn>,
}

impl Turn<'_> {
    /// One line. It may name what it is about, as `click @"Send"`. An error:
    /// it could not even begin.
    pub async fn act(&self, line: &str) -> Result<Ended, String> {
        let line = line.trim();
        if has_to_look(line) {
            self.tools.note(Note::Names(line));
        }
        let placed = self.tools.targets.put_in(line).await;
        let placed = placed.inspect_err(|why| self.tools.note(Note::Refused { line, why }))?;
        self.turn.act(&placed).await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::sync::mpsc::unbounded_channel;
    use tokio::task::LocalSet;
    use tokio::time::sleep;

    use super::*;
    use crate::testing::{World, button};

    #[tokio::test(start_paused = true)]
    async fn shows_the_user_what_it_found_and_what_it_says() {
        let world = World::new();
        world.desk.shows([button("Search", 1180, 558)]);
        let tools = world.tools(unbounded_channel().0);
        let found = Some(("t1".into(), "button \"Search\"".into()));
        assert_eq!(tools.find("search button").await, found);
        assert_eq!(tools.find("trash").await, None);
        tools.say(&"ñ".repeat(500));
        let long = News::Says("ñ".repeat(MAX_SAID));
        assert_eq!(*world.desk.news.borrow(), [News::Found((1200, 568)), long]);
    }

    /// The last list that the user was shown: its parts, and how many are done.
    fn shown(world: &World) -> Option<(String, usize)> {
        let last = world.desk.news.take().pop();
        last.map(|news| match news {
            News::Plan(Plan { steps, done }) => {
                let says: Vec<_> = steps.into_iter().map(|step| step.says).collect();
                (says.join(", "), done)
            }
            other => panic!("{other:?}"),
        })
    }

    fn list(tools: &Tools, steps: &[&str]) {
        tools.plan(&steps.iter().map(|&step| step.into()).collect::<Vec<_>>());
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_is_open_until_all_of_it_is_done() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        tools.tick();
        tools.end_plan();
        assert!(shown(&world).is_none() && tools.left().is_empty(), "there is none");
        list(&tools, &["find it", "copy it", "send it"]);
        assert_eq!(shown(&world), Some(("find it, copy it, send it".into(), 0)));
        tools.tick();
        list(&tools, &["ask for it"]);
        assert_eq!(shown(&world), Some(("find it, ask for it".into(), 1)));
        // They ask for something more in the middle of it.
        tools.begin();
        assert_eq!(tools.left(), ["ask for it"]);
        list(&tools, &["ask for it", "send it"]);
        assert_eq!(shown(&world), Some(("find it, ask for it, send it".into(), 1)));
        tools.tick();
        tools.tick();
        assert_eq!((shown(&world).unwrap().1, tools.left()), (3, vec![]));
        list(&tools, &["archive it"]);
        assert_eq!(
            shown(&world),
            Some(("find it, ask for it, send it, archive it".into(), 3)),
            "of the same request"
        );
        tools.tick();
        tools.begin();
        list(&tools, &["another", "thing"]);
        assert_eq!(shown(&world), Some(("another, thing".into(), 0)), "nothing was left");
    }

    #[tokio::test(start_paused = true)]
    async fn a_part_that_they_were_asked_about_twice_is_off_the_list() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        tools.asks_about_the_list();
        assert!(!tools.list_waits(), "there is none");
        list(&tools, &["find it", "pay it", "send it"]);
        tools.asks_about_the_list();
        assert!(tools.list_waits());
        // One part is done, and the next one needs a word of theirs, too.
        tools.begin();
        tools.tick();
        assert!(!tools.list_waits());
        tools.asks_about_the_list();
        assert_eq!(
            (tools.left(), tools.list_waits()),
            (vec!["pay it".into(), "send it".into()], true)
        );
        // They asked for something else, and nobody went on with those two.
        tools.begin();
        list(&tools, &["+book it", "pay it", "send it"]);
        tools.asks_about_the_list();
        assert_eq!(shown(&world), Some(("find it, book it".into(), 1)));
        assert!(tools.list_waits());
        tools.begin();
        list(&tools, &["book it"]);
        tools.asks_about_the_list();
        assert_eq!((shown(&world), tools.list_waits()), (Some((String::new(), 0)), false));
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_that_is_over_goes_away() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        let nothing_worked = Failure {
            what: "No.".into(),
            tried: vec![],
        };
        for end in [&|| tools.end_plan(), &|| tools.give_up(&nothing_worked)] as [&dyn Fn(); 2] {
            list(&tools, &["find it", "copy it"]);
            tools.tick();
            world.desk.news.take();
            end();
            let gone = News::Plan(Plan::default());
            assert!(world.desk.news.take().contains(&gone) && tools.left().is_empty());
            list(&tools, &["find it"]);
            tools.tick();
            world.desk.news.take();
            end();
            assert!(
                !world.desk.news.take().contains(&gone),
                "they see that all of it is done"
            );
        }
    }

    /// Nobody pays a bill that they spoke of an hour ago.
    #[tokio::test(start_paused = true)]
    async fn a_list_that_nobody_came_back_to_is_forgotten() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        list(&tools, &["find it", "pay it"]);
        sleep(FORGOTTEN - Duration::from_secs(1)).await;
        tools.tick();
        sleep(FORGOTTEN - Duration::from_secs(1)).await;
        assert_eq!(tools.left(), ["pay it"], "since they were last at it");
        sleep(Duration::from_secs(2)).await;
        assert!(tools.left().is_empty());
        tools.begin();
        list(&tools, &["another", "thing"]);
        assert_eq!(shown(&world), Some(("another, thing".into(), 0)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_delegated_task_tells_how_it_ended_unless_it_was_let_go() {
        let world = World::new();
        LocalSet::new()
            .run_until(async {
                let (notes, mut told) = unbounded_channel();
                let tools = world.tools(notes);
                assert!(!tools.has_a_job());
                assert_eq!(tools.delegate("tidy the desktop"), Ok((1, UNDER_WAY)));
                assert!(tools.has_a_job());
                assert_eq!(
                    told.recv().await.unwrap(),
                    "Delegated task #1 ended: done: tidy the desktop"
                );
                sleep(Duration::from_millis(1)).await;
                assert!(!tools.has_a_job());
                let found = format!("{}and the last train is at nine", "a train, ".repeat(300));
                for (job, most) in [(&found, found.len() + 31), (&found.repeat(2), MAX_NOTE)] {
                    tools.delegate(job).unwrap();
                    let note = told.recv().await.unwrap();
                    assert!(note.starts_with("Delegated task #") && note.len() == most, "{note}");
                }
                tools.delegate("tidy it again").unwrap();
                tools.let_go();
                sleep(Duration::from_millis(1)).await;
                tools.delegate("and again").unwrap();
                tools.stop().await;
                sleep(Duration::from_secs(1)).await;
                assert!(told.is_empty());
            })
            .await;
    }

    /// It would begin again from nothing if it had to stop for that.
    #[tokio::test(start_paused = true)]
    async fn what_they_add_goes_to_the_job_that_is_at_work() {
        let world = World::new();
        LocalSet::new()
            .run_until(async {
                let (notes, mut told) = unbounded_channel();
                let tools = world.tools(notes);
                world.desk.jobs_take.set(Duration::from_secs(60));
                world.desk.jobs_take_more.set(true);
                assert_eq!(tools.delegate("look in the mail"), Ok((1, TAKES_MORE)));
                assert_eq!(tools.delegate("and in the calendar"), Ok((1, GOES_ALONG)));
                assert_eq!(*world.desk.added.borrow(), ["and in the calendar"]);
                sleep(Duration::from_secs(61)).await;
                assert_eq!(
                    told.recv().await.unwrap(),
                    "Delegated task #1 ended: done: look in the mail"
                );
                assert!(told.is_empty(), "one note for all of it");
                assert_eq!(
                    tools.delegate("tidy the desktop"),
                    Ok((2, TAKES_MORE)),
                    "that one is over"
                );
                assert_eq!(world.desk.added.borrow().len(), 1);
            })
            .await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_that_was_typed_tells_that_it_made_room() {
        let world = World::new();
        let (notes, mut told) = unbounded_channel();
        let tools = world.tools(notes);
        tools.serves_the_user(true);
        world.desk.elsewhere.replace(Some("\"tidy up\" was stopped".into()));
        tools.make_room().await;
        assert_eq!(told.try_recv().unwrap(), "\"tidy up\" was stopped");
        tools.make_room().await;
        assert!(told.is_empty());
    }
}

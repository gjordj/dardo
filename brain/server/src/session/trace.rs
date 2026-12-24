//! What comes of an order of the user, noted while it is carried out. Whoever
//! works for it holds its [`Trace`], and when the last one lets go, the app
//! hears of it and the record gets a line. That it goes on the app hears as soon
//! as there are words for it. Nothing here changes what is done.

mod came;
mod draft;

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use dardo_data::{By, Did, End, Record};
use dardo_kernel::clock::seconds;
use dardo_kernel::{FrameRing, Look, SessionClock};
use dardo_lines::Command;
use dardo_planner::{Ended, Journal, Posted};
use serde_json::Value;
use tokio::sync::watch;
use tokio::task::spawn_local;

use self::came::changed;
pub use self::came::{Came, LETTERS, Part, REQUEST, Talk, WORDS};
use self::draft::Draft;
use super::asker::{Asker, Heard};
use super::refusal::Refusal;
use super::wire::Wire;
use super::workplace::acts_on_an_app;

/// The orders of one session.
pub struct Traces {
    record: Rc<Record>,
    /// To an app that shows them.
    wire: Option<Rc<Wire>>,
    clock: SessionClock,
    ring: Rc<FrameRing>,
    /// So long an app may take to show what a line did.
    reacts_within: Duration,
    /// Those that somebody works for.
    open: RefCell<Vec<Weak<Worker>>>,
}

/// One of them. It is empty when nobody wants to hear of it, and for whoever
/// works for nobody's order.
#[derive(Clone, Default)]
pub struct Trace(Option<Rc<Worker>>);

/// All that work for one order. When this goes, it is over.
struct Worker {
    traces: Rc<Traces>,
    draft: Rc<RefCell<Draft>>,
}

impl Traces {
    /// `wire`: to an app that shows them. `ring`: where the screen shows what a
    /// line did.
    pub fn new(
        record: Rc<Record>,
        wire: Option<Rc<Wire>>,
        clock: SessionClock,
        ring: Rc<FrameRing>,
        reacts_within: Duration,
    ) -> Rc<Traces> {
        Rc::new(Traces {
            record,
            wire,
            clock,
            ring,
            reacts_within,
            open: RefCell::default(),
        })
    }

    /// Whether they want a record.
    pub fn is_on(&self) -> bool {
        self.record.is_on()
    }

    /// The user wants this now. `said`: in their words, when they are known.
    /// `app`: the one in front.
    pub fn begins(self: &Rc<Self>, said: &str, by: By, app: Option<String>, came: Came) -> Trace {
        match self.is_on() || self.wire.is_some() {
            true => self.opens(said, by, None, app, came),
            false => Trace::default(),
        }
    }

    /// Another program wants this now, in its words, and hears what comes of it.
    pub fn asks(self: &Rc<Self>, who: &str, said: &str, app: Option<String>) -> (Trace, watch::Receiver<Heard>) {
        let (asker, heard) = Asker::new(who);
        let came = Came::now(self.clock);
        (self.opens(said, By::Typed, Some(asker), app, came), heard)
    }

    fn opens(self: &Rc<Self>, said: &str, by: By, asker: Option<Asker>, app: Option<String>, came: Came) -> Trace {
        let ago = seconds(self.clock.now() - came.at);
        let draft = Draft {
            record: self.is_on().then(|| self.record.clone()),
            wire: self.wire.clone(),
            at: (SystemTime::now() - ago).into(),
            came,
            said: said.into(),
            along: None,
            is_secret: false,
            by,
            asker,
            app,
            did: vec![],
            written: vec![],
            names: None,
            last: None,
            ended: None,
            why: None,
        };
        draft.goes_on();
        let worker = Rc::new(Worker {
            traces: self.clone(),
            draft: Rc::new(draft.into()),
        });
        let mut open = self.open.borrow_mut();
        open.retain(|worker| worker.strong_count() > 0);
        open.push(Rc::downgrade(&worker));
        Trace(Some(worker))
    }

    /// Whoever works for the user stops, but for this one.
    pub fn stopped(&self, how: End, but: &Trace) {
        for worker in self.open.borrow().iter().filter_map(Weak::upgrade) {
            let trace = Trace(Some(worker));
            if !trace.is(but) {
                trace.ends(how);
            }
        }
    }
}

impl Trace {
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// Nobody knows yet what they said.
    pub fn is_wordless(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|worker| worker.draft.borrow().said.is_empty())
    }

    /// That is what they had said.
    pub fn says(&self, words: &str) {
        self.with(|draft, now| draft.says(words, now));
    }

    /// What they said for it, as long as nothing was done for it: with what they
    /// say next that is one order.
    pub fn undone(&self) -> Option<String> {
        let worker = self.0.as_ref().filter(|_| self.did_nothing())?;
        Some(worker.draft.borrow().said.clone())
    }

    /// What they had said `before` it is done with it.
    pub fn takes_along(&self, before: &str) {
        self.with(|draft, _| draft.takes_along(before));
    }

    /// It is done without that after all. The answer is what they had said.
    pub fn is_alone(&self) -> Option<String> {
        let worker = self.0.as_ref()?;
        worker.draft.borrow_mut().is_alone()
    }

    pub fn marks(&self, part: Part) {
        self.times(|came, now| came.marks(part, now));
    }

    pub fn times(&self, change: impl FnOnce(&mut Came, f64)) {
        self.with(|draft, now| change(&mut draft.came, now));
    }

    /// Whoever works for it, when there is a record of it.
    fn recorded(&self) -> Option<&Rc<Worker>> {
        self.0.as_ref().filter(|worker| worker.draft.borrow().record.is_some())
    }

    /// Sees how much of the screen changed while they talked. Nobody waits for
    /// that but the record.
    pub fn compares(&self) {
        let Some(worker) = self.recorded() else { return };
        let draft = worker.draft.clone();
        let Some((before, after)) = draft.borrow_mut().came.screens() else {
            return;
        };
        spawn_local(async move {
            let changed = changed(&before, &after).await;
            if let Some(talk) = &mut draft.borrow_mut().came.talk {
                talk.changed = changed;
            }
        });
    }

    /// The user reads this for it now, or hears it.
    pub fn tells(&self, words: &str) {
        self.with(|draft, _| draft.tells(words));
    }

    /// The user has to answer this first.
    pub fn asks(&self, question: &str) {
        self.with(|draft, _| {
            if let Some(asker) = &draft.asker {
                asker.asks(question);
            }
        });
    }

    /// The user was asked about a line, for so many seconds.
    pub fn waited(&self, time: f64) {
        self.with(|draft, _| draft.came.waited(time));
    }

    /// Something of it goes where a password belongs.
    pub fn hides_words(&self) {
        self.with(|draft, _| draft.hides_words());
    }

    /// The next line, before it has pixels in place of these words.
    pub fn names(&self, line: &str) {
        self.with(|draft, _| draft.names = Some(line.into()));
    }

    /// A line had its turn.
    pub fn did(&self, cmd: &Command, line: &Ended) {
        self.with(|draft, now| draft.does(cmd, line, now));
    }

    /// One that was nothing for the app.
    pub fn did_itself(&self, line: &str) {
        self.with(|draft, now| draft.adds(line, Did::ran(line, None, draft.came.until(now))));
    }

    /// One that never got its turn.
    pub fn refused(&self, line: &str, why: &str) {
        self.with(|draft, now| {
            draft.names = None;
            draft.adds(line, Did::did_not_run(line, why, draft.came.until(now)));
        });
    }

    pub fn did_nothing(&self) -> bool {
        self.0
            .as_ref()
            .is_none_or(|worker| worker.draft.borrow().did.is_empty())
    }

    /// Somebody waited until the screen showed what the last line did.
    pub fn looked(&self, look: Look) {
        self.with(|draft, _| {
            if let Some(last) = draft.last {
                draft.did[last].looked(look);
            }
        });
    }

    /// Sees whether the last line changes something on the screen in the time
    /// that an app has for that. Only the record is worth that wait.
    fn watches(&self, posted: Posted) {
        let Some(worker) = self.recorded() else { return };
        let (traces, draft) = (worker.traces.clone(), worker.draft.clone());
        let Some(last) = draft.borrow().last else { return };
        spawn_local(async move {
            let since = seconds(traces.clock.now() - posted.at);
            let left = traces.reacts_within.saturating_sub(since);
            let ring = &traces.ring;
            let changed = ring.wait_change_after(posted.at, left, posted.client_at).await;
            // While the app keeps the screen back, nobody can tell.
            let is_seen = || {
                ring.find(|frame| frame.shows_after(posted.at, posted.client_at))
                    .is_some()
            };
            if changed.is_none() && is_seen() {
                draft.borrow_mut().did[last].changed_nothing();
            }
        });
    }

    pub fn ends(&self, how: End) {
        self.with(|draft, _| {
            draft.ends(how);
        });
    }

    /// With this question for the user.
    pub fn ends_asking(&self, question: &str) {
        self.with(|draft, _| draft.ends_asking(question));
    }

    pub fn fails(&self, why: &str) {
        self.with(|draft, _| draft.fails(why));
    }

    /// Nobody works for it when it could not begin.
    pub fn unless_begun<T>(&self, begun: Result<T, Refusal>) -> Result<T, Refusal> {
        begun.inspect_err(|refusal| self.fails(&refusal.to_string()))
    }

    fn is(&self, other: &Trace) -> bool {
        matches!((&self.0, &other.0), (Some(one), Some(other)) if Rc::ptr_eq(one, other))
    }

    /// `f64`: now, on the clock of the session.
    fn with(&self, change: impl FnOnce(&mut Draft, f64)) {
        if let Some(worker) = &self.0 {
            change(&mut worker.draft.borrow_mut(), worker.traces.clock.now());
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let mut draft = self.draft.borrow_mut();
        draft.came.ms.end = draft.came.until(self.traces.clock.now());
    }
}

/// The journal of a run, whose lines are for this order.
pub struct Traced {
    journal: Rc<dyn Journal>,
    trace: Trace,
    /// The lines reach an app.
    acts: bool,
}

impl Traced {
    pub fn new(journal: Rc<dyn Journal>, trace: Trace, acts: bool) -> Traced {
        Traced { journal, trace, acts }
    }
}

impl Journal for Traced {
    fn note(&self, what: &'static str, details: Value) {
        self.journal.note(what, details);
    }

    fn asks(&self) {
        self.trace.marks(REQUEST);
    }

    fn writes(&self) {
        self.trace.marks(LETTERS);
    }

    fn rejected(&self, line: &str, why: &str) {
        self.trace.refused(line, why);
    }

    fn ended(&self, cmd: &Command, line: &Ended) {
        self.trace.did(cmd, line);
        if let Some(posted) = line.posted.filter(|_| self.acts && line.ran() && acts_on_an_app(cmd)) {
            self.trace.watches(posted);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::iter::from_fn;

    use dardo_data::{Entry, MAX_SAID, Times};
    use dardo_kernel::Frame;
    use dardo_kernel::connection::Message;
    use dardo_lines::Grammar;
    use dardo_planner::How;
    use dardo_protocol::brain::{Order, OrderBegan};
    use tempfile::TempDir;
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
    use tokio::time::sleep;

    use super::*;
    use crate::session::testing::{came, event};

    struct World {
        traces: Rc<Traces>,
        record: Rc<Record>,
        app: RefCell<UnboundedReceiver<Message>>,
        _home: TempDir,
    }

    impl World {
        /// The user wants a record.
        fn new() -> World {
            let home = tempfile::tempdir().unwrap();
            let record = Rc::new(Record::in_folder(home.path()));
            record.keep(true);
            let (out, app) = unbounded_channel();
            let clock = SessionClock::start();
            let wire = Rc::new(Wire::new("s_1".into(), clock, out));
            World {
                traces: Traces::new(record.clone(), Some(wire), clock, Rc::new(FrameRing::new(8)), REACTS),
                record,
                app: app.into(),
                _home: home,
            }
        }

        fn begins(&self, said: &str) -> Trace {
            let came = Came::now(self.traces.clock);
            self.traces.begins(said, By::Typed, Some("Mail".into()), came)
        }

        /// The app did it now.
        fn runs(&self, trace: &Trace, line: &str) {
            let cmd = Grammar::default().read(line).unwrap().unwrap();
            let posted = Some(Posted {
                at: self.traces.clock.now(),
                client_at: None,
            });
            let ended = Ended {
                line: line.into(),
                on: None,
                how: How::Ran,
                posted,
            };
            Traced::new(Rc::new(()), trace.clone(), true).ended(&cmd, &ended);
        }

        fn shows(&self, changed: bool) {
            let mut frame = Frame::new([0], 100, 100, self.traces.clock.now());
            frame.changed = changed;
            self.traces.ring.push(frame);
        }

        /// What the app was told since the last time: what goes on, and what
        /// is over.
        fn told(&self) -> (Vec<OrderBegan>, Vec<Order>) {
            let mut app = self.app.borrow_mut();
            let (mut began, mut ended) = (vec![], vec![]);
            for message in from_fn(|| app.try_recv().ok()) {
                let (kind, order) = event(message);
                match &*kind {
                    "order.began" => began.push(serde_json::from_value(order).unwrap()),
                    "order.ended" => ended.push(serde_json::from_value(order).unwrap()),
                    other => panic!("{other}"),
                }
            }
            (began, ended)
        }

        /// The only order there is.
        fn order(&self) -> Entry {
            let mut orders = self.record.all().unwrap();
            assert_eq!(orders.len(), 1);
            orders.remove(0)
        }
    }

    const REACTS: Duration = Duration::from_millis(1500);

    fn after(ms: u64) -> impl Future<Output = ()> {
        sleep(Duration::from_millis(ms))
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_order_is_written_down_once_nobody_works_for_it() {
        let world = World::new();
        let trace = world.begins("next tab");
        after(300).await;
        trace.marks(REQUEST);
        after(600).await;
        trace.marks(LETTERS);
        trace.marks(LETTERS);
        after(100).await;
        world.runs(&trace, "press control+tab");
        let job = trace.clone();
        trace.ends(End::Done);
        drop(trace);
        after(50).await;
        world.shows(true);
        after(2950).await;
        assert!(world.record.all().unwrap().is_empty(), "somebody works for it");
        drop(job);
        after(1).await;
        let entry = world.order();
        assert_eq!(
            (&*entry.said, entry.by, entry.ended),
            ("next tab", By::Typed, End::Done)
        );
        assert_eq!(entry.app.as_deref(), Some("Mail"));
        let expected = Times {
            words: None,
            request: Some(300),
            letters: Some(900),
            action: Some(1000),
            waited: None,
            end: 4000,
        };
        assert_eq!(entry.ms, expected);
        assert_eq!(came(&entry), ["press control+tab: ok"]);
        assert_eq!(world.told().1, [Order::from(entry)], "the app hears the same");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_app_hears_what_goes_on_and_knows_it_again_when_it_is_over() {
        let world = World::new();
        let trace = world.begins("");
        assert_eq!(world.told(), (vec![], vec![]), "nobody knows yet what they said");
        after(300).await;
        trace.says("Open Notes");
        trace.takes_along("Next tab");
        trace.hides_words();
        trace.hides_words();
        let (began, ended) = world.told();
        let said: Vec<_> = began.iter().map(|order| &*order.said).collect();
        assert_eq!(said, ["Open Notes", "Next tab Open Notes", "(19 letters)"]);
        assert!(ended.is_empty(), "somebody works for it");
        drop(trace);
        let (more, ended) = world.told();
        assert!(more.is_empty() && began.iter().all(|order| order.at == ended[0].at));
    }

    /// Nobody waits for that: the order is over, and its last line may still
    /// change something.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_line_that_changes_nothing_on_the_screen_says_so() {
        for (line, changes, expected) in [
            ("click 1 2", Some(true), "click 1 2: ok"),
            ("click 1 2", Some(false), "click 1 2: nothing changed"),
            // The app keeps the screen back.
            ("click 1 2", None, "click 1 2: ok"),
            // Nobody sees that.
            ("press volumeup", Some(false), "press volumeup: ok"),
        ] {
            let world = World::new();
            world.shows(true);
            after(100).await;
            let trace = world.begins("do it");
            world.runs(&trace, line);
            drop(trace);
            after(400).await;
            if let Some(changed) = changes {
                world.shows(changed);
            }
            after(1200).await;
            let order = world.order();
            assert_eq!(came(&order), [expected], "{changes:?}");
            assert_eq!(order.ms.end, 0, "it was over then");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn how_it_ended_is_what_the_last_one_said_unless_it_went_wrong() {
        for (ends, expected) in [
            (&[][..], End::Stopped),
            (&[End::Silent, End::Done], End::Done),
            (&[End::Done, End::Failed], End::Failed),
            (&[End::Failed, End::Done], End::Failed),
            (&[End::Failed, End::ByEsc], End::ByEsc),
            (&[End::ByEsc, End::Failed], End::ByEsc),
            (&[End::ByVoice, End::Stopped], End::ByVoice),
        ] {
            let world = World::new();
            let trace = world.begins("do it");
            for &end in ends {
                match end {
                    End::Failed => trace.fails("no network"),
                    end => trace.ends(end),
                }
            }
            drop(trace);
            let entry = world.order();
            assert_eq!(entry.ended, expected, "{ends:?}");
            let failed = ends.contains(&End::Failed) && ends[0] != End::ByEsc;
            assert_eq!(entry.why.is_some(), failed, "{ends:?}");
        }
    }

    /// Only while it ends with that. Who delegated the job asks it in words of its
    /// own.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_it_asked_them_last_is_kept() {
        type Then = fn(&Trace);
        let then: [(Then, End, Option<&str>); 6] = [
            (|_| {}, End::Asked, Some("Which Marta?")),
            (
                |trace| trace.ends_asking("The first or the second?"),
                End::Asked,
                Some("The first or the second?"),
            ),
            (|trace| trace.ends(End::Done), End::Done, None),
            (|trace| trace.ends(End::ByEsc), End::ByEsc, None),
            (|trace| trace.fails("no network"), End::Failed, Some("no network")),
            (|trace| trace.fails(""), End::Failed, Some("")),
        ];
        for (n, (then, ended, why)) in then.into_iter().enumerate() {
            let world = World::new();
            let trace = world.begins("text Marta");
            trace.ends_asking("Which Marta?");
            then(&trace);
            drop(trace);
            let entry = world.order();
            assert_eq!((entry.ended, entry.why.as_deref()), (ended, why), "{n}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_stop_is_for_all_that_somebody_works_for() {
        let world = World::new();
        drop(world.begins("over"));
        let [one, other, stops] = ["one", "other", "stop them"].map(|said| world.begins(said));
        world.traces.stopped(End::ByVoice, &stops);
        world.traces.stopped(End::ByEsc, &Trace::default());
        for trace in [one, other, stops] {
            trace.ends(End::Done);
        }
        let ends = [End::Stopped, End::ByVoice, End::ByVoice, End::ByEsc];
        let ended: Vec<_> = world.record.all().unwrap().iter().map(|entry| entry.ended).collect();
        assert_eq!(ended, ends);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn only_the_wait_before_the_first_action_counts() {
        let world = World::new();
        let trace = world.begins("send it");
        after(4000).await;
        trace.waited(3.5);
        world.runs(&trace, "press return");
        trace.waited(20.0);
        drop(trace);
        after(50).await;
        world.shows(true);
        after(1).await;
        let ms = world.order().ms;
        assert_eq!((ms.action, ms.waited), (Some(4000), Some(3500)));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn words_that_can_be_a_password_are_only_counted() {
        let world = World::new();
        let trace = world.begins("log me in with hunter2");
        trace.hides_words();
        trace.fails("“hunter2” is wrong");
        drop(trace);
        let entry = world.order();
        assert_eq!(
            (&*entry.said, entry.why.as_deref()),
            ("(22 letters)", Some("(18 letters)"))
        );
    }

    /// Nobody waits then until the screen shows what its last line did.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn while_the_record_is_off_the_app_hears_of_it_and_nothing_is_kept() {
        let world = World::new();
        world.record.keep(false);
        world.shows(true);
        let trace = world.begins("log me in with hunter2");
        // They want one from now on.
        world.record.keep(true);
        trace.hides_words();
        world.runs(&trace, "type \"hunter2\"");
        trace.looked(Look {
            first: None,
            last: None,
            look: 5,
            then: None,
        });
        trace.ends(End::Done);
        drop(trace);
        let told = world.told().1;
        let [order] = &told[..] else { panic!("{told:?}") };
        assert_eq!((&*order.said, order.ended), ("(22 letters)", End::Done));
        assert_eq!((&*order.did[0].line, &*order.did[0].how), ("type (7 letters)", "ok"));
        after(3000).await;
        assert!(world.record.all().unwrap().is_empty() && world.told().1.is_empty());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nothing_is_noted_when_nobody_wants_to_hear_of_it() {
        let world = World::new();
        world.record.keep(false);
        let traces = &world.traces;
        let alone = Traces::new(world.record.clone(), None, traces.clock, traces.ring.clone(), REACTS);
        let trace = alone.begins("do it", By::Typed, None, Came::now(traces.clock));
        assert!(trace.is_empty());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_they_add_before_anything_was_done_is_one_order() {
        let world = World::new();
        let with_notes = |more: &str| {
            let trace = world.begins(more);
            trace.takes_along("Open Notes");
            trace
        };
        let trace = with_notes("and write hello");
        assert_eq!(trace.undone().as_deref(), Some("Open Notes and write hello"));
        let long = "a".repeat(MAX_SAID);
        assert_eq!(with_notes(&long).undone(), Some(long), "somebody talks in the room");
        assert_eq!(trace.is_alone().as_deref(), Some("Open Notes"));
        assert_eq!(trace.undone().as_deref(), Some("and write hello"));
        assert_eq!(trace.is_alone(), None);
        world.runs(&trace, "open \"Notes\"");
        assert_eq!((trace.undone(), Trace::default().undone()), (None, None));
    }
}

//! What an app asks that nobody waits for. "Do you want to save the changes?"
//! comes up a moment after the line that brought it, when that line is long done.
//! So somebody looks for a while after the last one, and the brain hears of it. No
//! line and no picture waits for that.

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::future::pending;
use std::process;
use std::sync::Arc;
use std::time::Duration;

use dardo_eyes::{Scope, is_closed, typing, words_of};
use dardo_hands::asked_by;
use dardo_kernel::job::{off_thread, unless, wait_until};
use dardo_system::{Answer, Desk, Handle};
use futures_util::future::join;
use tokio::sync::Notify;
use tokio::time::{Instant, sleep, timeout};

use super::Session;

/// So long after the last line a question can still come from it.
const COMES_WITHIN: Duration = Duration::from_secs(2);
/// What comes up changes the picture, and then somebody looks. When nothing
/// changes they look after this all the same: an app can be late to say it.
const LOOKS: Duration = Duration::from_millis(300);
/// From one look to the next while the picture goes on changing: each takes the
/// app a few milliseconds.
const PAUSE: Duration = Duration::from_millis(100);

/// What an app asks, and in which of its elements.
struct Asked {
    element: Handle,
    words: String,
}

/// The last line has run, and none waits.
#[derive(Clone, Copy, PartialEq)]
struct Ran {
    at: Instant,
    /// Where it worked.
    scope: Scope,
    /// How often the user had touched the Mac by then. What comes up after the
    /// next time is theirs.
    touches: u32,
}

pub struct AppQuestions {
    desk: Arc<dyn Desk>,
    /// Where lines are about to work, until somebody has looked there.
    begins: Cell<Option<Scope>>,
    began: Notify,
    /// Some of them have come.
    runs: Cell<bool>,
    ran: Cell<Option<Ran>>,
    /// The last line has run, or the picture has changed.
    news: Notify,
    /// What was asked before the lines.
    before: RefCell<Option<Asked>>,
    now: RefCell<Option<Asked>>,
}

impl AppQuestions {
    pub fn new(desk: Arc<dyn Desk>) -> AppQuestions {
        AppQuestions {
            desk,
            begins: Cell::default(),
            began: Notify::new(),
            runs: Cell::default(),
            ran: Cell::default(),
            news: Notify::new(),
            before: RefCell::default(),
            now: RefCell::default(),
        }
    }

    /// Lines come next, for something new. What is asked there by now is nothing
    /// that they brought up. Whether the ones until now had.
    pub fn begin(&self, scope: Scope) -> bool {
        self.runs.set(false);
        self.ran.take();
        self.begins.set(Some(scope));
        self.began.notify_waiters();
        let now = self.now.take();
        let had = now.is_some();
        if had {
            self.before.replace(now);
        }
        had
    }

    /// More lines run, and may answer what is asked. Whether something was.
    pub fn pause(&self) -> bool {
        self.runs.set(true);
        self.ran.take();
        self.now.take().is_some()
    }

    /// The last line has run.
    pub fn go_on(&self, scope: Scope) {
        self.ran.set(Some(Ran {
            at: Instant::now(),
            scope,
            touches: self.desk.touches(),
        }));
        self.news.notify_one();
    }

    pub fn picture_changed(&self) {
        self.news.notify_one();
    }

    /// What an app asks now and did not ask before the lines.
    pub fn now(&self) -> Option<String> {
        self.now.borrow().as_ref().map(|asked| asked.words.clone())
    }

    /// Goes on. `tell`: that is another one now, or none any more.
    pub async fn watch(&self, tell: impl Fn()) -> Infallible {
        loop {
            let begins = wait_until(&self.began, || self.begins.take());
            let Err(scope) = unless(begins, self.follow_lines(&tell)).await;
            let there = self.look(scope).await;
            // An app can be slow to say it, and by then a line may have brought it up.
            if !self.runs.get() {
                self.before.replace(there.ok().flatten());
            }
        }
    }

    async fn follow_lines(&self, tell: &impl Fn()) -> Infallible {
        loop {
            wait_until(&self.news, || self.last()).await;
            let _ = timeout(LOOKS, self.news.notified()).await;
            let Some(ran) = self.last() else { continue };
            let asked = self.look(ran.scope).await;
            // It says nothing of a line that has run since then.
            if self.ran.get() == Some(ran) && asked.is_ok_and(|asked| self.learns(asked)) {
                tell();
            }
            sleep(PAUSE).await;
        }
    }

    /// The last line, as long as a question can come from it.
    fn last(&self) -> Option<Ran> {
        let is_open = |ran: &Ran| ran.at.elapsed() < COMES_WITHIN && ran.touches == self.desk.touches();
        self.ran.get().filter(is_open)
    }

    async fn look(&self, scope: Scope) -> Answer<Asked> {
        let desk = self.desk.clone();
        off_thread(move || look(&desk, scope)).await
    }

    /// Whether that is something else than what is known.
    fn learns(&self, asked: Option<Asked>) -> bool {
        let is = |one: &Option<Asked>, other: &Asked| one.as_ref().is_some_and(|one| one.element.is(&*other.element));
        let asked = asked.filter(|asked| !is(&self.before.borrow(), asked));
        let mut now = self.now.borrow_mut();
        let is_known = asked.as_ref().map_or(now.is_none(), |asked| is(&now, asked));
        if !is_known {
            *now = asked;
        }
        !is_known
    }
}

/// What the app in front asks, or one that has taken its keys, where Dardo looks. A question without
/// a word in it is not there yet. The error: somebody does not say.
fn look(desk: &Arc<dyn Desk>, scope: Scope) -> Answer<Asked> {
    let (scope, front) = match scope {
        Scope::App(app) => (scope, Some(app)),
        // Another one can have come there since.
        Scope::Screen { .. } => {
            let front = desk.front().map(|app| app.pid);
            (Scope::Screen { front }, front)
        }
    };
    let us = process::id() as i32;
    let over_it = typing(desk, scope).filter(|&app| Some(app) != front);
    let looks_into = |app: &i32| *app != us && !is_closed(&**desk, *app);
    for app in over_it.into_iter().chain(front).filter(looks_into) {
        let question = asked_by(&desk.glance(app))?;
        let asked = question.and_then(|question| {
            Some(Asked {
                words: words_of(&question.element)?,
                element: question.element,
            })
        });
        if asked.is_some() {
            return Ok(asked);
        }
    }
    Ok(None)
}

impl Session {
    pub(super) async fn follow_app_questions(&self) -> Infallible {
        if self.worker.mode.get().posts_nothing() {
            return pending().await;
        }
        let lines = async {
            loop {
                self.worker.through.notified().await;
                if let Some(scope) = self.scope() {
                    self.app_questions.go_on(scope);
                }
            }
        };
        join(lines, self.app_questions.watch(|| self.tell_state())).await.1
    }

    /// Lines come next that do not go on from the ones until now.
    pub(super) fn begin_afresh(&self) {
        if self.scope().is_some_and(|scope| self.app_questions.begin(scope)) {
            self.tell_state();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::rc::Rc;

    use dardo_kernel::job::Job;
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{Attribute, Mac, Unanswered};
    use tokio::time::sleep_until;

    use super::*;

    const EDITOR: i32 = 10;
    const CHAT: i32 = 11;
    /// In front, whoever that is by then.
    const FRONT: Scope = Scope::Screen { front: None };

    fn sheet(says: &str) -> Arc<FakeElement> {
        let text = FakeElement::new("AXStaticText").holding(says);
        FakeElement::new("AXSheet").around(&[text, FakeElement::new("AXButton").titled("OK")])
    }

    /// The app has a window with these on it.
    fn has(desk: &FakeDesk, app: i32, on_it: &[&Arc<FakeElement>]) {
        let on_it: Vec<_> = on_it.iter().map(|&element| element.clone()).collect();
        let window = FakeElement::new("AXWindow").around(&on_it);
        let root = FakeElement::new("AXApplication").with("AXFocusedWindow", Attribute::Element(window));
        desk.describe(app, root);
    }

    struct World {
        desk: Arc<FakeDesk>,
        questions: Rc<AppQuestions>,
        /// What was told, and when.
        told: Rc<RefCell<Vec<(u128, String)>>>,
        start: Instant,
        _watch: Job<Infallible>,
    }

    impl World {
        /// An editor in front of a chat, and lines are about to work there.
        async fn new(on_it: &[&Arc<FakeElement>]) -> World {
            let desk = Arc::new(FakeDesk::new());
            desk.open_app(CHAT, "Chat", "org.example.chat");
            desk.open_app(EDITOR, "Editor", "org.example.editor");
            has(&desk, EDITOR, on_it);
            has(&desk, CHAT, &[]);
            let (questions, told) = (Rc::new(AppQuestions::new(desk.clone())), Rc::default());
            questions.begin(FRONT);
            let start = Instant::now();
            let watch = {
                let (questions, told): (_, Rc<RefCell<Vec<_>>>) = (questions.clone(), Rc::clone(&told));
                async move {
                    let tell = || {
                        let asks = questions.now().unwrap_or_else(|| "nothing".into());
                        told.borrow_mut().push((start.elapsed().as_millis(), asks));
                    };
                    questions.watch(tell).await
                }
            };
            let world = World {
                desk,
                questions,
                told,
                start,
                _watch: Job::spawn(watch),
            };
            world.until(100).await;
            world
        }

        async fn until(&self, ms: u64) {
            sleep_until(self.start + Duration::from_millis(ms)).await;
        }

        /// So many ms after the start the picture shows something else.
        async fn changes(&self, ms: u64) {
            self.until(ms).await;
            self.questions.picture_changed();
        }

        fn told(&self) -> Vec<(u128, String)> {
            self.told.take()
        }
    }

    fn at(ms: u128, says: &str) -> (u128, String) {
        (ms, says.into())
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_question_is_told_when_the_picture_shows_it_and_once() {
        let world = World::new(&[]).await;
        world.questions.go_on(FRONT);
        has(&world.desk, EDITOR, &[&sheet("Replace the file?")]);
        world.changes(130).await;
        world.until(3000).await;
        assert_eq!(world.told(), [at(130, "Replace the file?")]);
        // It goes with the next lines, and nobody looks while they run.
        assert!(world.questions.pause());
        world.changes(3100).await;
        world.until(4000).await;
        assert_eq!((world.told(), world.questions.now()), (vec![], None));
        world.questions.go_on(FRONT);
        world.until(5000).await;
        assert_eq!(world.told(), [at(4300, "Replace the file?")], "they did not answer it");
    }

    /// The app is slow to say what it asks, and the line was faster.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn one_that_a_line_brings_up_before_anybody_has_looked_is_told() {
        let world = World::new(&[]).await;
        world.questions.begin(FRONT);
        world.questions.pause();
        has(&world.desk, EDITOR, &[&sheet("Replace the file?")]);
        world.questions.go_on(FRONT);
        world.until(3000).await;
        assert_eq!(world.told(), [at(100, "Replace the file?")]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn one_that_comes_late_is_found_whether_the_picture_changes_or_not() {
        for (changes, found) in [(true, 400), (false, 800)] {
            let world = World::new(&[]).await;
            world.questions.go_on(FRONT);
            world.until(400).await;
            has(&world.desk, EDITOR, &[&sheet("It did not work.")]);
            if changes {
                world.questions.picture_changed();
            }
            world.until(3000).await;
            let told = world.told();
            assert_eq!(told.len(), 1);
            assert!(told[0].0 <= found + PAUSE.as_millis(), "{changes} {told:?}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_page_asks_with_a_dialog_that_has_the_keys() {
        let world = World::new(&[]).await;
        world.questions.go_on(FRONT);
        let keys = FakeElement::new("AXButton").titled("Allow");
        let text = FakeElement::new("AXStaticText").holding("Leave the page?");
        let subrole = Attribute::Text("AXApplicationAlertDialog".into());
        let dialog = FakeElement::new("AXGroup").with("AXSubrole", subrole);
        let page = FakeElement::new("AXWebArea").around(&[dialog.around(&[text, keys.clone()])]);
        let window = FakeElement::new("AXWindow").around(&[page]);
        let root = FakeElement::new("AXApplication").with("AXFocusedWindow", Attribute::Element(window));
        let root = root.with("AXFocusedUIElement", Attribute::Element(keys));
        world.desk.describe(EDITOR, root);
        world.changes(200).await;
        world.until(300).await;
        assert_eq!(world.told(), [at(200, "Leave the page?")]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nobody_looks_for_ever_nor_after_the_user_did_something() {
        for touches in [false, true] {
            let world = World::new(&[]).await;
            world.questions.go_on(FRONT);
            if touches {
                world.until(300).await;
                world.desk.touch();
            } else {
                world.until(3000).await;
            }
            has(&world.desk, EDITOR, &[&sheet("Quit?")]);
            for ms in (3100..5000).step_by(100) {
                world.changes(ms).await;
            }
            assert_eq!(world.told(), [], "touches: {touches}");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_was_asked_before_the_lines_is_no_news() {
        let before = sheet("Install the update?");
        let world = World::new(&[&before]).await;
        world.questions.go_on(FRONT);
        world.until(1000).await;
        assert_eq!(world.told(), []);
        // Another one hangs on it.
        let both = before.clone().around(&[sheet("Really?")]);
        has(&world.desk, EDITOR, &[&both]);
        world.changes(1100).await;
        world.until(1200).await;
        assert_eq!(world.told(), [at(1100, "Really?")]);
        // It has gone, and the first is there again.
        let left = before.around(&[]);
        has(&world.desk, EDITOR, &[&left]);
        world.changes(1400).await;
        world.until(1500).await;
        assert_eq!(world.told(), [at(1400, "nothing")]);
        // The next lines are for something else, and that is there before them.
        has(&world.desk, EDITOR, &[&sheet("Save?")]);
        world.questions.begin(FRONT);
        world.until(1600).await;
        world.questions.go_on(FRONT);
        world.until(3000).await;
        assert_eq!(world.told(), []);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_app_is_the_one_in_front_by_then_or_the_one_that_was_worked_in() {
        let world = World::new(&[]).await;
        has(&world.desk, CHAT, &[&sheet("Allow it?")]);
        world.questions.go_on(FRONT);
        world.until(1000).await;
        assert_eq!(world.told(), []);
        world.desk.bring_forward(CHAT);
        world.changes(1200).await;
        world.until(1300).await;
        assert_eq!(world.told(), [at(1200, "Allow it?")]);
        world.desk.bring_forward(EDITOR);
        world.questions.pause();
        world.questions.go_on(Scope::App(CHAT));
        world.until(2000).await;
        assert_eq!(world.told().pop().unwrap().1, "Allow it?", "behind the others");
        // What the Mac itself asks has the keys, and no app is behind it.
        world.questions.pause();
        world.desk.say_who_types(Ok(Some(CHAT)));
        world.questions.go_on(FRONT);
        world.until(3000).await;
        assert_eq!(world.told().pop().unwrap().1, "Allow it?");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_silence_changes_nothing_and_a_question_without_words_waits_for_them() {
        let world = World::new(&[]).await;
        let empty = FakeElement::new("AXSheet");
        has(&world.desk, EDITOR, &[&empty]);
        world.questions.go_on(FRONT);
        world.until(1000).await;
        assert_eq!(world.told(), [], "it is being made");
        has(
            &world.desk,
            EDITOR,
            &[&empty.around(&[FakeElement::new("AXStaticText").holding("Sure?")])],
        );
        world.changes(1100).await;
        world.until(1200).await;
        assert_eq!(world.told(), [at(1100, "Sure?")]);
        let busy = FakeElement::new("AXApplication").silent_on("AXFocusedWindow", Unanswered::NoReply);
        world.desk.describe(EDITOR, busy);
        world.changes(1300).await;
        world.until(3000).await;
        assert_eq!(world.told(), []);
    }

    /// With a dialog of this Mac, to measure. Nobody may touch it meanwhile:
    /// `cargo test -p dardo-app --lib -- --ignored --nocapture a_real_dialog`
    #[tokio::test(flavor = "local")]
    #[ignore = "shows a dialog for some seconds, and needs the permission for accessibility"]
    async fn a_real_dialog_is_known_soon_after_it_came_up() {
        const ASKS: &str = "Do you want to save the changes?";
        let script = format!("display dialog \"{ASKS}\" giving up after 3");
        let mut program = Command::new("/usr/bin/osascript");
        let mut program = program.args(["-e", "delay 0.7", "-e", &script]).spawn().unwrap();
        let scope = Scope::App(program.id() as i32);
        let desk: Arc<dyn Desk> = Arc::new(Mac);
        let questions = AppQuestions::new(desk.clone());
        questions.go_on(scope);
        let (start, told) = (Instant::now(), Notify::new());
        let known = timeout(COMES_WITHIN, told.notified());
        let known = unless(questions.watch(|| told.notify_one()), known).await;
        println!("known {:?} after the last line", start.elapsed());
        let start = Instant::now();
        assert!(look(&desk, scope).is_ok_and(|asked| asked.is_some()));
        println!("a look takes {:?}", start.elapsed());
        program.wait().unwrap();
        assert!(known.is_ok_and(|known| known.is_ok()));
        assert!(questions.now().unwrap().contains(ASKS));
    }
}

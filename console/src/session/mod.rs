//! One session with the brain: it is shown the screen, and what it asks for
//! is done here, by the rules of the mode and of the app the user picked.
//!
//! It runs on one thread and never sleeps: a `wait` of the brain, a stop of
//! the user and the next picture are all heeded between two messages.

mod asking;
mod doing;
mod looking;
mod opening;
mod shown;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::mem;
use std::time::{Duration, Instant};

use dardo_picture::Picture;
use dardo_protocol::brain::{CommandResult, CommandResults, InputNack, Platform, SessionCreate};
use dardo_protocol::{BrainEvent, CAPABILITIES, Label, Mode, NackScope, NotDone, WireCommand, ev};
use dardo_text::tongue::Tongue;
use serde_json::{Map, Value};

use self::asking::Asked;
pub use self::asking::Standing;
use self::opening::Opening;
use self::shown::Shown;
use crate::backend::Backends;
use crate::link::{Link, Over};
use crate::privacy::{CaptureScope, TargetBinding};
use crate::safety::{Decision, InputArbiter, UserEvent, UserEventKind};

/// What the user agreed to.
#[derive(Debug, Clone)]
pub struct Terms {
    /// Which program this is, and its version.
    pub client: String,
    /// Whose names the keys have.
    pub platform: Platform,
    pub mode: Mode,
    pub scope: CaptureScope,
    /// The longest side of a picture.
    pub max_width: usize,
    /// Somebody is there who can answer a question.
    pub answers: bool,
    /// They want to be asked about what is otherwise only announced.
    pub asks_first: bool,
    /// What they are told things in, until their words are in another one.
    pub tongue: Tongue,
}

/// What the user did with the mouse and the keyboard since it was last asked.
/// An error, [`UNSEEN`], once nobody sees that any more.
pub type UserMonitor = Box<dyn FnMut() -> Result<Vec<UserEvent>, String>>;

/// So long after they sent something from the terminal, a key can still be the
/// Return of that.
const SEEN_LATE: Duration = Duration::from_millis(500);

/// Many only meant to look at another window meanwhile.
const TOOK_OVER: [&str; 2] = [
    "It stopped because you used the mouse or the keyboard.",
    "Se ha parado porque has usado el ratón o el teclado.",
];

/// Why the session ends then.
pub const UNSEEN: &str = "Dardo would not notice any more if you stopped it, so it ends here. Start it again.";

pub struct Client {
    terms: Terms,
    link: Link,
    backends: Backends,
    user: UserMonitor,
    arbiter: InputArbiter,
    shown: Shown,
    /// When the next picture is due.
    due: Instant,
    /// Something was done, and until then a change may still come of it.
    expects: Option<Instant>,
    /// The last picture the brain has.
    seen: Option<Picture>,
    /// The app had no window to show.
    hidden: bool,
    /// The app with a form that can be read and that nobody may see, when the
    /// whole screen is shown.
    form: Option<TargetBinding>,
    /// Lines that wait for their turn.
    queue: VecDeque<WireCommand>,
    /// When the `wait` that is the first of them is over.
    wake: Option<Instant>,
    /// What the brain is at. It thinks from the moment that something is asked for.
    label: Label,
    /// When they last sent something from the terminal.
    sent: Instant,
    /// The user stopped the task: lines on their way are not done any more.
    stopping: bool,
    /// The window of the terminal, where they read and type.
    terminal: Option<u64>,
    /// The line that waits for them.
    asked: Option<Asked>,
    /// The line that has opened something which is not there yet.
    opening: Option<Opening>,
    /// The last picture from before something came to the front that nobody can
    /// name.
    unknown: Option<u32>,
    /// What they are told in.
    tongue: Tongue,
    words: Vec<String>,
}

impl Client {
    pub fn new(terms: Terms, link: Link, backends: Backends, user: UserMonitor) -> Client {
        link.wire.tell(ev::SESSION_CREATE, &terms.greeting());
        Client {
            due: link.now(),
            sent: link.now(),
            tongue: terms.tongue,
            terms,
            link,
            backends,
            user,
            arbiter: InputArbiter::default(),
            shown: Shown::default(),
            expects: None,
            seen: None,
            hidden: false,
            form: None,
            queue: VecDeque::new(),
            wake: None,
            label: Label::Listening,
            stopping: false,
            terminal: None,
            asked: None,
            opening: None,
            unknown: None,
            words: vec![],
        }
    }

    /// Something to do for the user, on the screen as it is now.
    pub fn ask(&mut self, text: &str) -> Result<(), String> {
        self.backends.input.terminal_is_in_front();
        // The end of the task before it.
        while self.hear(Duration::ZERO)?.is_some() {}
        (self.user)()?;
        self.arbiter = InputArbiter::default();
        self.stopping = false;
        self.label = Label::Thinking;
        self.sent = self.link.now();
        // With `--text` they typed this some time ago, and may be elsewhere by now.
        self.terminal = self.backends.desk.terminal().or_else(|| self.in_front());
        self.tongue.hears(text);
        self.show()?;
        self.write(text);
        Ok(())
    }

    /// Goes on with the session until the brain says something, and at most
    /// that long. An error ends the session.
    pub fn pump(&mut self, within: Duration) -> Result<Option<BrainEvent>, String> {
        self.heed_the_user()?;
        self.heed_the_question()?;
        let shows = !self.covers_the_screen();
        if shows && self.due <= self.link.now() {
            self.show()?;
        }
        self.heed_the_opening()?;
        let picture = shows.then_some(self.due);
        let opens = self.opening.as_ref().map(|opening| opening.next);
        let first = [picture, self.wake, opens].into_iter().flatten().min();
        let until = first.map(|first| first.saturating_duration_since(self.link.now()));
        self.hear(until.map_or(within, |until| within.min(until)))
    }

    /// What there is to tell the user since it was last asked: what was done,
    /// what was not and why, and what the agent says.
    pub fn words(&mut self) -> Vec<String> {
        mem::take(&mut self.words)
    }

    fn hear(&mut self, within: Duration) -> Result<Option<BrainEvent>, String> {
        loop {
            return match self.link.hear(within) {
                Ok(Some(text)) => {
                    // What it does not know is not for it.
                    let Ok(event) = BrainEvent::parse(&text) else { continue };
                    self.obey(&event)?;
                    Ok(Some(event))
                }
                // Only now: a stop the brain has sent comes before the next line.
                Ok(None) => {
                    self.work()?;
                    Ok(None)
                }
                Err(Over) => {
                    self.let_go();
                    Err(self.link.why_over())
                }
            };
        }
    }

    fn obey(&mut self, event: &BrainEvent) -> Result<(), String> {
        match event {
            BrainEvent::Commands(lines) => {
                self.queue.extend(lines.cmds.iter().cloned());
                self.work()?;
            }
            BrainEvent::Label(label) => {
                let Some(label) = Label::parse(&label.label) else {
                    return Ok(());
                };
                self.label = label;
                match label {
                    label if label.is_rest() => self.rest(),
                    Label::Asking => {}
                    // It goes on without an answer.
                    _ => self.leave_the_question(),
                }
            }
            BrainEvent::Say(say) => self.words.push(say.text.clone()),
            BrainEvent::PlanUpdated(plan) if plan.is_asked_about() => self.words.extend_from_slice(&plan.steps),
            BrainEvent::ConfirmRequest(question) => self.asks(question),
            BrainEvent::AxQuery(query) => self.list(query)?,
            _ => {}
        }
        Ok(())
    }

    /// The task is over. The brain forgets its lines and what it held too.
    fn rest(&mut self) {
        self.queue.clear();
        self.wake = None;
        self.stopping = false;
        self.asked = None;
        self.opening = None;
        self.let_go();
    }

    /// Does the lines of the queue, up to a `wait` that is not over.
    fn work(&mut self) -> Result<(), String> {
        while !self.queue.is_empty() {
            // The user goes first.
            if self.heed_the_user()? != Decision::Ignore || self.must_wait() {
                break;
            }
            if let Some(line) = self.queue.pop_front()
                && let Some(done) = self.carry_out(&line)
            {
                self.report(line.cmd_id, done, Map::new());
            }
        }
        Ok(())
    }

    fn report(&self, cmd_id: String, done: Result<(), String>, observed: Map<String, Value>) {
        let result = CommandResult {
            cmd_id,
            ok: done.is_ok(),
            at: self.link.wire.clock.now(),
            error: done.err(),
            observed: Some(observed).filter(|observed| !observed.is_empty()),
        };
        let results = vec![result];
        self.link.wire.tell(ev::COMMAND_RESULTS, &CommandResults { results });
    }

    /// Esc twice stops the agent in every mode. Where both would use the same
    /// mouse and keyboard, any other use of them does too.
    fn heed_the_user(&mut self) -> Result<Decision, String> {
        let mut all = Decision::Ignore;
        for event in (self.user)()? {
            self.heed_the_key(event);
            let shared = self.is_in_the_way(event.kind);
            let decision = self.arbiter.observe(event, shared);
            match decision {
                Decision::Ignore => {}
                Decision::Interrupt => {
                    // Whoever presses Esc knows.
                    if event.kind != (UserEventKind::KeyDown { escape: true }) {
                        self.words.push(self.tongue.pick(TOOK_OVER).into());
                    }
                    self.stop(NackScope::UserInput);
                }
                Decision::StopAll => self.stop(NackScope::Escape),
            }
            all = all.max(decision);
        }
        Ok(all)
    }

    /// Whether both would use the mouse and the keyboard now, from the request to
    /// its end: also while it thinks, while an app opens and between two lines, when
    /// what it does next would go to whatever they have just clicked.
    fn is_in_the_way(&self, kind: UserEventKind) -> bool {
        // What they type is for the question, or it has stopped already.
        if self.terms.mode != Mode::Drive || self.asked.is_some() || self.stopping {
            return false;
        }
        if !self.queue.is_empty() || !self.backends.input.held().is_empty() {
            return true;
        }
        let is_meant = match kind {
            UserEventKind::KeyDown { escape } => escape || self.link.now() >= self.sent + SEEN_LATE,
            UserEventKind::MouseDown => true,
            // Nothing is under way that this could disturb.
            _ => false,
        };
        is_meant && matches!(self.label, Label::Thinking | Label::Working)
    }

    fn stop(&mut self, scope: NackScope) {
        let released = self.let_go();
        let opening = self.opening.take().map(|opening| opening.cmd_id);
        let left = mem::take(&mut self.queue).into_iter().map(|line| line.cmd_id);
        let left: Vec<String> = opening.into_iter().chain(left).collect();
        self.wake = None;
        self.asked = None;
        self.stopping = true;
        let stopped = InputNack {
            scope,
            cmd_ids: left.clone(),
            released,
        };
        self.link.wire.tell(ev::INPUT_NACK, &stopped);
        for cmd_id in left {
            let why = NotDone::BadCommand.saying("interrupted by the user");
            self.report(cmd_id, Err(why), Map::new());
        }
    }

    /// What the agent holds down goes up. Returns what it was.
    fn let_go(&mut self) -> Vec<String> {
        if self.terms.mode.posts_nothing() {
            return vec![];
        }
        self.backends.input.let_go().unwrap_or_else(|why| {
            self.words.push(format!("could not let go of what it held: {why}"));
            vec![]
        })
    }
}

/// However it ends, nothing stays down.
impl Drop for Client {
    fn drop(&mut self) {
        self.let_go();
    }
}

impl Terms {
    fn greeting(&self) -> SessionCreate {
        let mut modes = vec![Mode::DryRun];
        if self.mode != Mode::DryRun {
            modes.push(self.mode);
        }
        let acts = !self.mode.posts_nothing();
        let has_app = self.scope.app().is_some();
        // All elements are listed only of an app the user picked.
        let lists = CAPABILITIES.into_iter().filter(|_| has_app);
        // The brain asks what it is about to press. It says so first when that is Send
        // or Delete, and with a list it presses a button by its name. In the background
        // of Linux no click on a place reaches an app.
        let clicks = self.mode != Mode::Background || self.platform != Platform::Linux;
        // With an app to act in no other one opens.
        let opens = self.mode == Mode::Drive && !has_app;
        let can = lists
            .chain(clicks.then_some("ax.at"))
            .chain((!has_app).then_some("ax.focus"))
            .chain(opens.then_some("ax.app"))
            .chain(acts.then_some("countdown"));
        SessionCreate {
            client: Some(self.client.clone()),
            modes,
            mode: self.mode,
            target_app: self.scope.app().map(String::from),
            capabilities: Some(can.map(String::from).collect()),
            drive_consent: (self.mode == Mode::Drive).then_some(true),
            capture: None,
            // Where nobody can stop what is announced, nothing goes by itself.
            confirmations: acts.then_some(self.asks_first || !self.answers),
            platform: Some(self.platform),
            app_notes: None,
            ultra_fast: None,
            sends: None,
            pays: None,
            signs_in: None,
            limits: None,
        }
    }
}

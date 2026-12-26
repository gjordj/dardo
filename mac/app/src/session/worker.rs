//! Does what the lines of the brain say, one after another.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::rc::Rc;

use dardo_hands::{Action, Done, Hands, Order, Refusal, Scope, Target, Watched, unchanged};
use dardo_kernel::job::{off_thread, unless};
use dardo_kernel::wire::Wire;
use dardo_lines::keys::copies_the_screen;
use dardo_lines::{Command, Tab, Verb};
use dardo_protocol::brain::{CommandResult, CommandResults};
use dardo_protocol::{Mode, NotDone, WireCommand, ev};
use serde_json::{Map, json};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{Notify, oneshot};
use tokio::time::sleep;

use super::plan::Plan;
use super::screen::Screen;
use super::told::{Showing, Told};
use super::wanted::{Wanted, What, copied};
use crate::show::now;

pub struct Worker {
    /// Where it works now.
    pub mode: Cell<Mode>,
    /// It may use their mouse and keyboard.
    pub drive: bool,
    /// The only app it sees and works in.
    pub only_app: Option<String>,
    hands: Rc<Hands>,
    screen: Rc<Screen>,
    wire: Rc<Wire>,
    told: UnboundedSender<Told>,
    /// The first one runs.
    lines: RefCell<VecDeque<WireCommand>>,
    /// Before the next one runs, nothing stays held.
    lets_go: Cell<bool>,
    /// A line has opened a page that only the agent reads, and its tab may be there.
    reads: Cell<bool>,
    /// Nobody needs that any more.
    has_read: Cell<bool>,
    news: Notify,
    stopped: Notify,
    /// A line has run, and none waits.
    pub through: Notify,
    /// The last line that has run.
    last: RefCell<Option<String>>,
}

impl Worker {
    pub fn new(
        plan: Plan,
        hands: Rc<Hands>,
        screen: Rc<Screen>,
        wire: Rc<Wire>,
        told: UnboundedSender<Told>,
    ) -> Worker {
        Worker {
            mode: Cell::new(plan.mode),
            drive: plan.drive,
            only_app: plan.only_app,
            hands,
            screen,
            wire,
            told,
            lines: RefCell::default(),
            lets_go: Cell::default(),
            reads: Cell::default(),
            has_read: Cell::default(),
            news: Notify::new(),
            stopped: Notify::new(),
            through: Notify::new(),
            last: RefCell::default(),
        }
    }

    pub fn add(&self, line: WireCommand) {
        self.lines.borrow_mut().push_back(line);
        self.news.notify_one();
    }

    /// It comes from a plan that was stopped.
    pub fn refuse(&self, line: &WireCommand) {
        self.answer(line, &Err(Refusal::new(NotDone::Interrupted)));
    }

    /// No line is wanted any more, and nothing stays held. The brain waits
    /// for none of the answers.
    pub fn stop(&self) {
        self.lines.borrow_mut().clear();
        self.lets_go.set(true);
        self.stopped.notify_waiters();
        self.news.notify_one();
    }

    /// Nobody needs the pages any more that only the agent read. Their tab closes
    /// once no line waits.
    pub fn has_read(&self) {
        if self.reads.get() {
            self.has_read.set(true);
            self.news.notify_one();
        }
    }

    pub fn is_idle(&self) -> bool {
        self.lines.borrow().is_empty()
    }

    pub fn last(&self) -> Option<String> {
        self.last.borrow().clone()
    }

    pub async fn work(&self) -> Infallible {
        loop {
            let stopped = self.stopped.notified();
            if self.lets_go.take() {
                self.hands.let_go().await;
                continue;
            }
            let line = self.lines.borrow().front().cloned();
            if let Some(line) = line {
                if unless(stopped, self.run(&line)).await.is_ok() {
                    self.lines.borrow_mut().pop_front();
                    if self.is_idle() {
                        self.through.notify_one();
                    }
                }
            } else if self.has_read.take() {
                let closes = self.hands.run(Order::HasRead, self.scope(self.mode.get()));
                match unless(stopped, closes).await {
                    // When the user has stopped it, there is a next time.
                    Ok(done) => self.reads.set(done.is_err()),
                    // The brain comes to rest at the same time, and that does, too.
                    Err(()) => self.has_read.set(true),
                }
            } else {
                self.news.notified().await;
            }
        }
    }

    async fn run(&self, line: &WireCommand) {
        let wanted = {
            let (frames, tables) = (self.screen.frames.borrow(), self.screen.tables.borrow());
            Wanted::read(line, self.mode.get(), &frames, &tables)
        };
        // One that types can have a password in it.
        let told = wanted.as_ref().ok().map(|wanted| (&wanted.line, wanted.mode));
        let told = told.filter(|(line, _)| line.typed().is_none());
        let told = told.map(|(line, mode)| (line.clone(), mode));
        let done = match wanted {
            Ok(wanted) => self.carry_out(wanted).await,
            Err(refusal) => Err(refusal),
        };
        self.answer(line, &done);
        self.last.replace(Some(line.cmd_id.clone()));
        if let Err(Refusal { note: Some(note), .. }) = &done {
            self.tell(Told::Blocked(note.clone()));
        }
        if let Some((command, mode)) = told.filter(|_| done.is_ok()) {
            if let Some(picture) = self.copied(&command, line).filter(|_| mode != Mode::DryRun) {
                self.tell(Told::Copied(picture));
            }
            self.tell(Told::Ran(Box::new(command)));
        }
    }

    /// The picture of the screen that the line has put into the clipboard.
    fn copied(&self, command: &Command, line: &WireCommand) -> Option<Vec<u8>> {
        // Else the pictures show less than there is on the screen.
        let sees_all = self.only_app.is_none() && self.screen.hides.get().is_none();
        let picture = match &command.verb {
            Verb::Press(keys) if sees_all && copies_the_screen(keys) => self.screen.last.borrow().clone(),
            Verb::Copy(_) => copied(line),
            _ => return None,
        };
        (!picture.is_empty()).then_some(picture)
    }

    /// The app of that name, if this session may open it.
    pub async fn finds(&self, name: String) -> Option<String> {
        self.hands.finds(name, self.scope(self.mode.get())).await
    }

    /// A tab or a window of a terminal, if this session may see it.
    pub async fn watch(&self, wanted: Option<Tab>) -> Result<Watched, Refusal> {
        self.hands.watch(wanted, self.scope(self.mode.get())).await
    }

    fn scope(&self, mode: Mode) -> Scope {
        let only = |name: &String| Target {
            name: name.clone(),
            shared: self.screen.shared.get(),
        };
        Scope {
            mode,
            app: self.only_app.as_ref().map(only),
            own: false,
        }
    }

    async fn carry_out(&self, wanted: Wanted) -> Result<Done, Refusal> {
        let at = now();
        match wanted.what {
            What::Nothing => {}
            What::Rest(time) => sleep(time).await,
            // To say what it would do shows nothing of it.
            What::Report | What::ShowWhatIsNew | What::ShowToDo if wanted.mode == Mode::DryRun => {}
            What::Report => self.tell(Told::Reports),
            What::ShowWhatIsNew => self.tell(Told::ShowsWhatIsNew),
            What::ShowToDo => self.tell(Told::ShowsToDo),
            What::Show(on) => {
                if let Some((element, as_it_was)) = on.element.clone() {
                    off_thread(move || unchanged(&element, &as_it_was)).await?;
                }
                let (done, shown) = oneshot::channel();
                let line = wanted.line;
                self.tell(Told::Shows(Box::new(Showing { line, on: *on, done })));
                shown
                    .await
                    .unwrap_or_else(|_| Err(Refusal::new(NotDone::Interrupted)))?;
            }
            What::Do { order, at } => {
                if let Some(place) = at {
                    self.tell(Told::Acts(place));
                }
                if let Order::Read(_) = order {
                    self.reads.set(true);
                }
                let text = match &order {
                    Order::Act(Action::Type(text)) => Some(text.clone()),
                    _ => None,
                };
                let types = wanted.line.typed().is_some();
                let hides = || types && self.screen.hides_typing();
                let hid = hides();
                let scope = Scope {
                    own: wanted.own,
                    ..self.scope(wanted.mode)
                };
                let done = match wanted.sends {
                    true => self.hands.run_to_send(order, scope).await?,
                    false => self.hands.run(order, scope).await?,
                };
                // The text can bring its own Return, and a password field.
                let is_secret = done.secret || hid || hides();
                if let Some(text) = text.filter(|_| !is_secret) {
                    self.tell(Told::Types(text));
                }
                return Ok(done);
            }
        }
        Ok(Done::since(at))
    }

    fn answer(&self, line: &WireCommand, done: &Result<Done, Refusal>) {
        let (began, error) = match done {
            Ok(done) => (Some(done.at), None),
            Err(refusal) => (refusal.at, Some(refusal.error.to_string())),
        };
        let seen = |done: &Done| {
            let opened = done.opened.as_ref().map(|app| ("opened_app".into(), json!(app)));
            let unread = done.unread.then(|| ("unread".into(), json!(true)));
            let behind = done.stayed_behind.then(|| ("stayed_behind".into(), json!(true)));
            let was_open = done.was_open.then(|| ("was_open".into(), json!(true)));
            let chosen = done.chosen.as_ref().map(|says| ("chosen".into(), json!(says)));
            let seen = opened.into_iter().chain(unread).chain(behind).chain(was_open);
            seen.chain(chosen).collect::<Map<_, _>>()
        };
        let observed = done.as_ref().ok().map(seen).filter(|seen| !seen.is_empty());
        let result = CommandResult {
            cmd_id: line.cmd_id.clone(),
            ok: done.is_ok(),
            at: began.map_or(self.wire.clock.now(), |began| self.wire.clock.at(began.into())),
            error,
            observed,
        };
        self.wire
            .tell(ev::COMMAND_RESULTS, &CommandResults { results: vec![result] });
    }

    fn tell(&self, news: Told) {
        // The app that let go of its session wants to hear nothing more.
        let _ = self.told.send(news);
    }
}

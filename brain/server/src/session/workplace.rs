//! What every run of lines shares, whoever wrote them: the app and its
//! screen, the task list, the keyboard and the one turn to act.

use std::cell::{Cell, RefCell};
use std::pin::pin;
use std::rc::Rc;

use dardo_gate::Gate;
use dardo_gate::acting::{self, Acting};
use dardo_instant::Last;
use dardo_kernel::clock::seconds;
use dardo_kernel::job::unless;
use dardo_kernel::model::Space;
use dardo_kernel::{Config, Decider, SessionClock};
use dardo_language::{Texts, Written};
use dardo_lines::keys::{is_media, is_screenshot};
use dardo_lines::{Command, Effect, Grammar, Verb, quote};
use dardo_live::Failure;
use dardo_planner::{ElementStore, Ended, Forecast, Journal, Parts, Runner, Settings};
use dardo_protocol::brain::Speaker;
use dardo_protocol::{ErrorEvent, Label, Mode, WireCommand, ev};
use dardo_text::tongue::Tongue;
use tokio::sync::{oneshot, watch};
use tokio::task::spawn_local;

use super::Shared;
use super::asked::{Asked, Cause, Payments, Pressing};
use super::asker::Heard;
use super::board::Board;
use super::client::Client;
use super::floor::{Floor, Stop, Turn};
use super::hands::RunHands;
use super::refusal::Refusal;
use super::reported::name;
use super::screen::Screen;
use super::terms::Terms;
use super::trace::{Came, Trace, Traced, Traces};
use super::watching::Watches;
use super::wire::Wire;
use crate::services::{Judge, Services};

/// Why a run ended that somebody stopped.
pub const INTERRUPTED: &str = "interrupted";
/// Of the error that says that nothing was paid.
const GONE: &str = "gone";

pub struct Workplace {
    pub config: Rc<Config>,
    pub services: Rc<dyn Services>,
    pub clock: SessionClock,
    pub terms: Rc<Terms>,
    pub client: Rc<Client>,
    pub screen: Screen,
    pub board: Board,
    pub floor: Rc<Floor>,
    pub journal: Rc<dyn Journal>,
    /// What the user orders here, for the record and for an app that shows it.
    pub traces: Rc<Traces>,
    /// The tabs of a terminal that they want to hear of.
    pub watches: Watches,
    /// What was pressed to pay here and may be paid already, whoever pressed it.
    pub payments: Rc<Payments>,
    /// The user was told why nothing comes to the front in Background.
    pub knows_behind: Cell<bool>,
    forecast: Rc<RefCell<Forecast>>,
    /// The app knows where a line of Live worked. In Background the next one goes
    /// there when it says no place. A task goes on from nobody's.
    worked: Cell<bool>,
}

impl Workplace {
    pub fn new(shared: &Shared, clock: SessionClock, terms: Terms, wire: Rc<Wire>) -> Workplace {
        let (config, services) = (shared.config.clone(), shared.services.clone());
        let client = Client::new(wire.clone(), config.asked.clone(), config.tongue.clone());
        let client = Rc::new(client);
        let resting = client.clone();
        let elements = match terms.lists_elements() {
            true => ElementStore::expecting(),
            false => ElementStore::default(),
        };
        let screen = Screen::new(config.ring_size, elements, clock);
        let reacts_within = seconds(config.app_response_timeout_s);
        let shows_orders = terms.can("orders").then(|| wire.clone());
        Workplace {
            journal: services.journal(wire.session()),
            traces: Traces::new(
                services.record(),
                shows_orders,
                clock,
                screen.ring.clone(),
                screen.hold.clone(),
                reacts_within,
            ),
            payments: Rc::default(),
            screen,
            board: Board::new(shared.ids.clone(), wire),
            floor: Rc::new(Floor::new(move || resting.rest(Label::Listening))),
            watches: Watches::default(),
            knows_behind: Cell::default(),
            forecast: Rc::new(RefCell::new(Forecast::new(terms.platform))),
            worked: Cell::default(),
            terms: Rc::new(terms),
            config,
            services,
            clock,
            client,
        }
    }

    /// The one that input goes to, when it is known.
    pub fn app(&self) -> Option<String> {
        self.terms.app(&self.client.reported)
    }

    /// The user orders this. `said`: in their words, when anybody knows them.
    pub fn orders(&self, said: &str, by: dardo_data::By, came: Came) -> Trace {
        self.client.tongue.hears(said);
        self.traces.begins(said, by, self.app(), came)
    }

    /// Another program asks for this. `said`: in its words.
    pub fn asks(&self, who: &str, said: &str) -> (Trace, watch::Receiver<Heard>) {
        self.traces.asks(who, said, self.app())
    }

    /// Of what they said last, or chose since. One word often does not tell.
    pub fn tongue(&self) -> Tongue {
        self.client.tongue.now()
    }

    /// What they are told in that.
    pub fn texts(&self) -> &'static Texts {
        self.tongue().texts()
    }

    /// For what stands in the windows of the app: they look for it by the name that it has there.
    /// Where nobody says what those are in, it is called as they speak.
    pub fn windows(&self) -> &'static Texts {
        let shown = *self.config.shown.lock();
        shown.map_or_else(|| self.texts(), Written::texts)
    }

    pub fn show(&self, label: Label) {
        self.client.wire.show(label);
    }

    pub fn error(&self, code: &str, message: impl Into<String>) {
        self.client.wire.error(code, message);
    }

    /// A few words for the user.
    pub fn says(&self, text: String) {
        self.client.says(text);
        self.client.did(Last::said(self.clock.now()));
    }

    /// What they sent can wait in the queue of a program for minutes. They were told
    /// so, and now that it is through.
    pub async fn tells_what_was_read(&self) {
        loop {
            self.client.is_read_at_last().await;
            self.says(self.texts().meanwhile.gone.into());
        }
    }

    /// What the user asked for did not work, and nobody goes on with it. The app
    /// shows that until they close it.
    pub fn failed(&self, code: &str, Failure { what, tried }: Failure) {
        let error = ErrorEvent {
            code: code.into(),
            message: what,
            speech_fallback: None,
            tried: Some(tried),
        };
        self.client.wire.tell(ev::ERROR, &error);
        self.stays();
    }

    /// The app shows them something until they close it.
    pub fn stays(&self) {
        self.client.did(Last::stays(self.clock.now()));
        self.client.talks_on();
    }

    /// They were asked to pay, and it is no longer there. They may have been away, so it
    /// stays until they have read it.
    pub fn paid_nothing(&self) {
        match self.terms.can("payments") {
            // The payment has ended so.
            true => self.stays(),
            false => self.failed(GONE, Failure::because(self.texts().asks.nothing_paid)),
        }
    }

    /// A line of Live that needs an app is next.
    pub fn works(&self) {
        self.worked.set(true);
    }

    /// The user says something new to Live. The app forgets where the last line
    /// worked when it hears of an agent that nobody cut off and that has nothing left
    /// to do.
    pub fn begins(&self) {
        self.worked.set(false);
        self.client.wire.talks(Speaker::Agent, false);
        self.client.app_questions.begin();
    }

    /// What an app asks because of the last line of Live or of a task, once there is
    /// something that the model does not know. `is_task`: who wants to know it. As
    /// long as a task is at work, it is for that.
    pub async fn app_asks(&self, is_task: bool) -> String {
        let is_ours = || self.worked.get() && self.board.current().is_some() == is_task;
        self.client.app_questions.next(is_ours).await
    }

    /// The app forgot it, so the next keys go elsewhere: what is known to have
    /// them was there. The only app keeps them, and so does the one in front.
    pub fn forgot(&self) {
        if self.worked.take() && self.terms.mode() == Mode::Background && self.terms.target_app.is_none() {
            let client = &self.client;
            client.reported.focus_moved(self.clock.now(), client.last_line());
            self.forecast.replace(Forecast::new(self.terms.platform));
        }
    }

    /// The decider of the user's settings.
    pub fn decider(&self) -> Judge {
        self.services.decider(&self.config.decider)
    }

    /// Get ready to run lines, in the mode the session is in now. `space`: how
    /// they write X Y.
    pub fn run(
        &self,
        turn: Rc<Turn>,
        asked: Rc<Asked>,
        space: Space,
        decider: Option<Rc<dyn Decider>>,
    ) -> Result<Run, Refusal> {
        let mode = self.terms.mode();
        let acting = match mode.posts_nothing() {
            true => None,
            false => Some(acting::lock(&self.config.env.home())?),
        };
        let Cause { task, blind, .. } = asked.cause();
        let pressing = Pressing::begin(&self.payments, &asked);
        let trace = turn.trace().clone();
        let (client, terms) = (self.client.clone(), self.terms.clone());
        let hands = Rc::new(RunHands::new(client, terms, self.clock, asked, trace.clone()));
        let gate = Gate::new(decider, hands.clone(), self.safety(mode), self.client.keyboard.clone());
        let parts = Parts {
            settings: Settings {
                blind,
                ..self.settings(mode, space)
            },
            gate: Rc::new(gate),
            hands,
            ring: self.screen.ring.clone(),
            hold: self.screen.hold.clone(),
            elements: self.screen.elements.clone(),
            tasks: self.board.tasks.clone(),
            journal: Rc::new(Traced::new(self.journal.clone(), trace, !mode.posts_nothing())),
            forecast: self.forecast.clone(),
            clock: self.clock,
        };
        Ok(Run {
            runner: Rc::new(Runner::new(task, parts)),
            _pressing: pressing,
            turn,
            _acting: acting,
        })
    }

    /// Run lines nobody planned: the user's own or a voice model's. The answer is
    /// which ones ran and how they ended. They run by themselves: dropping the
    /// answer stops them, and then they still let go of the mouse.
    pub fn act(
        self: &Rc<Self>,
        turn: Rc<Turn>,
        asked: Rc<Asked>,
        lines: Vec<String>,
    ) -> impl Future<Output = Result<Vec<Ended>, Refusal>> + use<> {
        let place = self.clone();
        let (mut answer, ended) = oneshot::channel();
        spawn_local(async move {
            let ended = place.run_lines(turn, asked, &lines, answer.closed()).await;
            let _ = answer.send(ended);
        });
        async { ended.await.unwrap_or_else(|_| Err("the lines broke off".into())) }
    }

    async fn run_lines(
        &self,
        turn: Rc<Turn>,
        asked: Rc<Asked>,
        lines: &[String],
        unwanted: impl Future<Output = ()>,
    ) -> Result<Vec<Ended>, Refusal> {
        let trace = turn.trace().clone();
        // The run notes only what it had.
        let never_began = |why: &str| lines.iter().for_each(|line| trace.refused(line, why));
        let ready = self.get_ready(turn, asked).await;
        let run = ready.inspect_err(|refusal| never_began(&refusal.to_string()))?;
        match run.finish(unwanted, run.runner.act(lines)).await {
            (_, Some(_)) => Err(INTERRUPTED.into()),
            (ended, None) => Ok(ended.inspect_err(|why| never_began(why))?),
        }
    }

    async fn get_ready(&self, turn: Rc<Turn>, asked: Rc<Asked>) -> Result<Run, Refusal> {
        if !asked.cause().blind {
            unless(turn.stopped(), self.screen.fresh())
                .await
                .map_err(|_| INTERRUPTED)??;
        }
        self.run(turn, asked, Space::Pixels, self.decider()?)
    }

    /// Words on a card of an app that can `draw`: to read and to copy. The user
    /// gets it whether the screen can be seen or not.
    pub fn show_card(&self, words: &str) {
        let card = WireCommand {
            cmd_id: name(self.client.begin_line()),
            line: format!("answer {}", quote(words)),
            ..WireCommand::default()
        };
        // It is on its way, and nobody waits until it is there.
        drop(self.client.run(card));
        self.client.did(Last::said(self.clock.now()));
    }

    /// Stop whatever acts, and wait until it has let go of everything.
    pub async fn halt(&self, why: &'static str) {
        self.screen.hold.stopped(self.clock.now());
        self.client.app_questions.end();
        let stops = self.floor.is_busy();
        self.floor.clear(why).await;
        self.client.rest(if stops { Label::Paused } else { Label::Listening });
    }

    /// The user asks for something now: whoever acts stops for that, and lets go
    /// of everything first.
    pub async fn make_room(&self) {
        if self.floor.is_busy() {
            self.floor.clear(Stop::MadeRoom).await;
            // The app drops the line that still runs there.
            self.client.rest(Label::Listening);
        }
    }

    fn safety(&self, mode: Mode) -> dardo_gate::Settings {
        let config = &self.config;
        dardo_gate::Settings {
            platform: self.terms.platform,
            live: mode != Mode::DryRun,
            asks: self.terms.asks(),
            may: self.terms.may(),
            risk_check: config.risk_check,
            fast_path: config.risk_fast_path,
            threshold: config.risk_threshold,
            timeout: seconds(config.risk_timeout_s),
        }
    }

    fn settings(&self, mode: Mode, space: Space) -> Settings {
        let (config, terms) = (&self.config, &self.terms);
        Settings {
            mode,
            private: terms.private,
            platform: terms.platform,
            space,
            language: config.stt_language.clone(),
            draw: terms.can("draw"),
            draw_visible: terms.can("draw.visible"),
            frames_per_turn: config.frames_per_turn,
            max_tokens: config.max_tokens,
            max_turns: config.most_turns(),
            max_time: config.most_time(),
            reaction: seconds(config.app_response_timeout_s),
            blind: false,
        }
    }
}

/// It does more than to show something, to copy it, to turn the sound up or to
/// take a picture of the screen.
pub fn needs_an_app(line: &str) -> bool {
    let cmd = Grammar::default().read(line).and_then(Result::ok);
    cmd.is_some_and(|cmd| acts_on_an_app(&cmd))
}

pub fn acts_on_an_app(cmd: &Command) -> bool {
    let acts = matches!(cmd.effect(), Effect::Acts | Effect::Prepares);
    let is_for_the_mac = cmd.keys().iter().any(|key| is_media(key)) || is_screenshot(cmd.keys());
    acts && !is_for_the_mac && !matches!(cmd.verb, Verb::Copy(_))
}

/// Lines that may run now. Nothing else acts until it is dropped: not in this
/// session, and in a mode that acts not on this computer.
pub struct Run {
    pub runner: Rc<Runner>,
    /// It ends before the turn does: whoever has that next knows what was pressed.
    _pressing: Pressing,
    turn: Rc<Turn>,
    _acting: Option<Acting>,
}

/// What ended a run before its own end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    /// Somebody wants the turn, or everything to stop.
    Stopped,
    Late,
}

/// Ends when somebody wants the turn back, or it is `too_late`. The answer
/// says why.
pub async fn cut(turn: &Turn, too_late: impl Future<Output = ()>) -> (Cut, &'static str) {
    match unless(turn.stopped(), too_late).await {
        Err(stop) => (Cut::Stopped, stop.as_str()),
        Ok(()) => (Cut::Late, "its time was up"),
    }
}

impl Run {
    /// Do `work`, and end it when it has to stop or it is `too_late`. It ends
    /// by itself even then, because it lets go of the mouse first.
    pub async fn finish<T>(
        &self,
        too_late: impl Future<Output = ()>,
        work: impl Future<Output = T>,
    ) -> (T, Option<Cut>) {
        let mut work = pin!(work);
        match unless(cut(&self.turn, too_late), work.as_mut()).await {
            Ok(done) => (done, None),
            Err((cut, why)) => {
                self.runner.stop(why);
                (work.await, Some(cut))
            }
        }
    }
}

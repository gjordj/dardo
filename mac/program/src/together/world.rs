//! Dardo from what they say or type to the hands, and back. Of the way in between only the ear and the model are
//! played. The clock stands still while there is anything to do.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use dardo::{Installed, Outside};
use dardo_app::testing::{FakeSound, home};
use dardo_app::{Brain, Mac as _, Provider, Settings, SpeechModel, Talk, View, Wish};
use dardo_hands::{Hands, Input, Scope, Takeover, Twice};
use dardo_http::Http;
use dardo_kernel::config::ConfigError;
use dardo_kernel::connection::Connection;
use dardo_kernel::job::unless;
use dardo_kernel::testing::{Reply, ScriptedModel};
use dardo_kernel::{Config, Conversation, Job, Model, Recognizer};
use dardo_protocol::Mode;
use dardo_protocol::brain::End;
use dardo_speech::find;
use dardo_stage::testing::Read;
use futures_util::future::{LocalBoxFuture, ready};
use tokio::sync::{Notify, oneshot};
use tokio::task::spawn_blocking;
use tokio::time::{advance, sleep, timeout};

use super::voice::{MOMENT, Voice};
use super::{App, NOTES, now};
use crate::brains::Brains;

/// Something that takes a model.
pub(super) const NOTE: &str = "Quiero escribir una nota nueva.";

/// Longer than anything takes here, on a clock that no busy Mac slows down.
const MINUTE: Duration = Duration::from_secs(60);

pub(super) struct World {
    app: App,
    pub voice: Rc<Voice>,
    pub model: Rc<ScriptedModel>,
    /// Told, the connection between the app and its brain ends.
    pub breaks: Rc<Notify>,
    _microphone: Job<()>,
    clock: RefCell<Option<Job<()>>>,
}

impl Deref for World {
    type Target = App;

    fn deref(&self) -> &App {
        &self.app
    }
}

impl World {
    /// An editor with this button is in front, and Live hears them if it is on. The model answers with `replies`.
    pub async fn new(settings: Settings, button: &str, replies: impl IntoIterator<Item = Reply>) -> World {
        // The hands have a clock of their own, and nobody can stop that. All that they do is before the session begins,
        // so nothing here depends on how long it took them.
        advance(MINUTE * 60).await;
        let (voice, model, breaks) = (
            Rc::<Voice>::default(),
            ScriptedModel::new(replies),
            Rc::<Notify>::default(),
        );
        let hears_them = settings.live;
        // One on their computer, for those who chose it. Nobody is there: the model is played.
        let theirs = home(&[("DARDO_VLLM_BASE_URL", "http://127.0.0.1:1/v1")]);
        let brains = Equipped {
            brains: Brains::new(theirs.1.clone(), Rc::new(Played(voice.clone(), model.clone()))),
            breaks: breaks.clone(),
        };
        let app = App::start(settings, button, Rc::new(brains), theirs).await;
        let world = World {
            _microphone: Job::spawn(microphone(app.sound.clone(), voice.clone())),
            clock: Some(Job::spawn(waits_for(app.mac.hands()))).into(),
            app,
            voice,
            model,
            breaks,
        };
        match hears_them {
            true => world.hears_them().await,
            // Nobody types so soon that the brain has not seen the screen.
            false => world.pass(1.0).await,
        }
        world
    }

    pub async fn hears_them(&self) {
        self.comes(|| matches!(self.view.borrow().talk, Talk::Live { .. }))
            .await;
    }

    /// This is on the screen from now on.
    pub fn films(&self, film: Job<()>) {
        // The one before ends with it.
        drop(self.app.film.replace(film));
    }

    /// They say it, and have said it when this is over.
    pub async fn says(&self, words: &str) {
        self.voice.says(words);
        self.comes(|| self.voice.is_silent()).await;
    }

    pub fn types(&self, words: &str) {
        self.wishes.send(Wish::Ask(words.into())).unwrap();
    }

    /// An app comes to the front that has something to read, and the brain hears of it.
    pub async fn reads_notes(&self) {
        self.brings(NOTES, "Notes", "com.apple.Notes", "AXTextArea");
        self.pass(1.0).await;
    }

    /// The keys that mute and unmute.
    pub fn control_twice(&self) {
        self.mac.touch(Takeover::Control(Twice::Down));
        self.mac.touch(Takeover::Control(Twice::Up));
    }

    pub async fn pass(&self, seconds: f64) {
        sleep(Duration::from_secs_f64(seconds)).await;
    }

    /// It comes to that.
    pub async fn comes(&self, mut is_so: impl FnMut() -> bool) {
        in_time(async {
            while !is_so() {
                sleep(MOMENT).await;
            }
        })
        .await;
    }

    pub async fn until(&self, is_so: impl FnMut(&View) -> bool) -> View {
        in_time(self.app.until(is_so)).await
    }

    pub async fn sees(&self, that: fn(&Read) -> bool) {
        in_time(self.app.sees(that)).await;
    }

    pub async fn is_asked(&self) {
        in_time(self.app.is_asked()).await;
    }

    pub async fn is_told(&self) {
        in_time(self.app.is_told()).await;
    }

    /// What it did to the screen since the last look: "click", the keys, the text. A wheel turns in many small steps.
    pub fn did(&self) -> Vec<String> {
        let sent = self.mac.sent.sent().into_iter();
        let did = sent.filter_map(|(input, _)| match input {
            Input::Down { .. } => Some("click".into()),
            Input::KeyDown(key) => Some(key.into()),
            Input::Text(text) => Some(text),
            Input::Scroll { .. } => Some("scroll".into()),
            _ => None,
        });
        let mut did: Vec<String> = did.collect();
        did.dedup_by(|a, b| a == b && a == "scroll");
        did
    }

    /// What it does next.
    pub async fn does(&self) -> Vec<String> {
        let mut did = vec![];
        self.comes(|| {
            did = self.did();
            !did.is_empty()
        })
        .await;
        did
    }

    /// So many of the things they asked for are over, whatever came of them.
    pub async fn ends(&self, orders: usize) -> View {
        self.until(|view| view.orders.len() == orders).await
    }

    /// What came of each, the last one first.
    pub fn orders(&self) -> Vec<(String, End)> {
        let orders = &self.view.borrow().orders;
        orders.iter().map(|order| (order.said.clone(), order.ended)).collect()
    }

    pub fn says_to_them(&self, words: &str) -> bool {
        self.scene.borrow().read(now()).bubble.as_deref() == Some(words)
    }

    /// All that the hands were told until now is over.
    pub async fn hands_are_through(&self) {
        have_done_it(&self.mac.hands()).await;
    }

    /// They say this, and the hands stand still in the middle of the drag that comes of it until what this gives is
    /// dropped. The clock goes on all the same.
    pub async fn stands_still_in_a_drag(&self, words: &str) -> Sender<()> {
        let (told, are_there) = oneshot::channel();
        let (go_on, wait) = channel();
        let mut told = Some(told);
        self.mac.sent.after(3, move || {
            let _ = told.take().map(|told| told.send(()));
            let _ = wait.recv();
        });
        self.says(words).await;
        in_time(are_there).await.unwrap();
        self.clock.take();
        go_on
    }
}

/// What never comes fails the test that waits for it. Without this it would wait for ever, and say nothing.
async fn in_time<T>(what: impl Future<Output = T>) -> T {
    timeout(MINUTE, what).await.expect("it comes to that")
}

/// Claude writes one line after another: the first one so many seconds after it was asked.
pub fn lines<const N: usize>(first: f64, between: f64, lines: [&str; N]) -> Reply {
    Reply {
        deltas: lines.iter().map(|line| format!("{line}\n")).collect(),
        before_first: Duration::from_secs_f64(first),
        between: Duration::from_secs_f64(between),
        ..Reply::default()
    }
}

/// The ear and the model of the user, whichever they chose.
struct Played(Rc<Voice>, Rc<ScriptedModel>);

impl Outside for Played {
    fn model(&self, spec: &str, config: &Config, http: &Http) -> Result<Rc<dyn Model>, ConfigError> {
        match spec.starts_with("fake:") {
            // The demo is a part of the program.
            true => Installed.model(spec, config, http),
            false => Ok(self.1.clone()),
        }
    }

    fn claude(&self, _: &Config, _: &str, _: Box<dyn Fn() -> String>) -> Box<dyn Conversation> {
        // One that begins has heard nothing yet.
        self.1.forgot.set(true);
        Box::new(self.1.clone())
    }

    fn ask_limits<'a>(&self, _: &'a Config) -> LocalBoxFuture<'a, ()> {
        Box::pin(ready(()))
    }

    fn ear(&self, _: &Config) -> Result<Rc<dyn Recognizer>, String> {
        Ok(self.0.clone())
    }
}

/// The brains of the program, on a Mac where both are there as far as the app can tell.
struct Equipped {
    brains: Brains,
    breaks: Rc<Notify>,
}

impl dardo_app::Brains for Equipped {
    fn start(&self, config: Rc<Config>) -> Result<Rc<dyn Brain>, String> {
        let brain = self.brains.start(config)?;
        Ok(Rc::new(Connected(brain, self.breaks.clone())))
    }

    fn providers(&self, _: Rc<Config>) -> LocalBoxFuture<'static, Vec<Provider>> {
        let claude = Provider {
            vendor: "claude-code".into(),
            name: "Claude".into(),
            problem: None,
            missing: None,
        };
        Box::pin(ready(vec![claude]))
    }

    fn speech_models(&self) -> Vec<SpeechModel> {
        let ear = find("cohere:transcribe-2-nano").unwrap();
        vec![SpeechModel {
            spec: ear.spec.into(),
            is_here: true,
            hears: ear.hears().collect(),
        }]
    }

    fn download(&self, _: &str, _: Box<dyn Fn(f64)>) -> LocalBoxFuture<'static, Result<(), String>> {
        unreachable!("it is there")
    }

    fn install_claude(&self) -> LocalBoxFuture<'static, Result<(), String>> {
        unreachable!("it is there")
    }

    fn sign_in_to_claude(&self) -> LocalBoxFuture<'static, Result<(), String>> {
        unreachable!("they are")
    }

    fn add_to_claude(&self) -> LocalBoxFuture<'static, Result<(), String>> {
        unreachable!("no other program asks for anything")
    }
}

struct Connected(Rc<dyn Brain>, Rc<Notify>);

impl Brain for Connected {
    fn attend(&self, app: Connection) -> LocalBoxFuture<'static, Result<(), String>> {
        let (attends, breaks) = (self.0.attend(app), self.1.clone());
        Box::pin(async move { unless(breaks.notified(), attends).await.unwrap_or(Ok(())) })
    }

    fn let_programs_ask(&self, on: bool) {
        self.0.let_programs_ask(on);
    }
}

/// It hears the room, too, for as long as the app has it open.
async fn microphone(sound: Rc<FakeSound>, voice: Rc<Voice>) {
    loop {
        sleep(MOMENT).await;
        let heard = voice.next();
        if sound.is_open() && !voice.is_lost.get() {
            sound.speak(&heard);
        }
    }
}

/// The clock goes on when nobody has anything to do, and knows nothing of the thread of the hands. It waits for them
/// here, a moment later at most.
async fn waits_for(hands: Rc<Hands>) {
    loop {
        sleep(MOMENT).await;
        let (told, are_through) = channel::<()>();
        let clock = spawn_blocking(move || are_through.recv());
        have_done_it(&hands).await;
        drop(told);
        let _ = clock.await;
    }
}

/// All that they were told until now.
async fn have_done_it(hands: &Hands) {
    let anywhere = Scope {
        mode: Mode::Drive,
        app: None,
        own: false,
    };
    hands.finds(String::new(), anywhere).await;
}

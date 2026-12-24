//! What the tests of this crate and of the two programs share.

use std::collections::VecDeque;
use std::env::consts::EXE_SUFFIX;
use std::fs;
use std::mem;
use std::path::{Path, PathBuf};

use dardo::Settings;
use dardo_kernel::Config;
use dardo_kernel::config::Env;
use dardo_kernel::connection::{Connection, Message};
use dardo_picture::Picture;
use dardo_protocol::media::decode;
use dardo_protocol::{Label, Mode};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::args::Args;
use crate::link::Link;
use crate::runner::{System, run};
use crate::terminal::Terminal;

/// The environment of somebody without any settings, whose files are in
/// `home`.
pub fn env(home: &Path, more: &[(&str, &str)]) -> Env {
    let home = home.to_str().expect("a folder with a plain name");
    let homes = ["HOME", "USERPROFILE"].map(|name| (name, home));
    let all = homes.iter().chain(more);
    all.map(|(name, value)| (name.to_string(), value.to_string())).collect()
}

/// Of a brain that works without a model, a key or the network.
pub fn quiet(home: &Path) -> Config {
    let settings = Settings::default()
        .with("provider", "fake:demo")
        .with("decider", "local");
    let settings = settings.with("stt", "off").with("live_provider", "off");
    settings.load(env(home, &[])).expect("these settings are right")
}

/// The other end of a [`Link`]: it says what a test says, and tells what the
/// session told it.
pub struct FakeBrain(Connection);

impl FakeBrain {
    pub fn start() -> (Link, FakeBrain) {
        let (ours, its) = Connection::pair();
        (Link::to(ours).expect("a runtime"), FakeBrain(its))
    }

    pub fn say(&self, kind: &str, data: Value) {
        let event = json!({"type": kind, "id": "e", "session": "s", "ts": 0.0, "data": data});
        self.0
            .told
            .send(Message::Text(event.to_string()))
            .expect("a session that listens");
    }

    /// Lines about the picture with that number.
    pub fn ask_for(&self, lines: &[&str], picture: u32) {
        let lines: Vec<Value> = lines
            .iter()
            .enumerate()
            .map(|(n, line)| json!({"cmd_id": n.to_string(), "line": line, "frame_seq": picture}))
            .collect();
        self.say("computer.commands", json!({ "cmds": lines }));
    }

    pub fn label(&self, label: Label) {
        self.say("computer.label.updated", json!({"label": label.as_str()}));
    }

    /// What it was told since it was last asked: the name of the event and
    /// its data, and `picture` with its number.
    pub fn heard(&mut self) -> Vec<(String, Value)> {
        let mut all = vec![];
        while let Ok(message) = self.0.heard.try_recv() {
            all.push(match message {
                Message::Text(text) => {
                    let mut event: Value = serde_json::from_str(&text).expect("an event");
                    let kind = event["type"].as_str().expect("its name").to_owned();
                    (kind, event["data"].take())
                }
                Message::Media(bytes) => {
                    let (_, _, number, _) = decode(&bytes).expect("a picture");
                    ("picture".into(), number.into())
                }
            });
        }
        all
    }

    /// The pictures that it was sent since it was last asked, as it sees them.
    pub fn sees(&mut self) -> Vec<Picture> {
        let mut all = vec![];
        while let Ok(message) = self.0.heard.try_recv() {
            if let Message::Media(bytes) = message {
                let (_, _, _, jpeg) = decode(&bytes).expect("a picture");
                all.push(Picture::from_jpeg(jpeg).expect("one that can be read"));
            }
        }
        all
    }

    /// The data of the events with that name among what it was told since it
    /// was last asked.
    pub fn told(&mut self, kind: &str) -> Vec<Value> {
        let all = self.heard().into_iter();
        all.filter(|(name, _)| name == kind).map(|(_, data)| data).collect()
    }
}

/// Somebody at a terminal who gives these answers, one after another, and
/// then is gone.
pub struct Script {
    answers: VecDeque<String>,
    is_there: bool,
    /// What was typed before anybody asked.
    pub waiting: VecDeque<String>,
    /// What they type once a question stands, one for each.
    pub replies: VecDeque<String>,
    /// They have read what stands there now.
    reads: bool,
    pub asked: Vec<String>,
    pub told: Vec<String>,
    /// What stood there for a moment.
    pub shown: Vec<String>,
}

impl Script {
    pub fn new<'a>(answers: impl IntoIterator<Item = &'a str>) -> Script {
        let answers: VecDeque<String> = answers.into_iter().map(String::from).collect();
        Script {
            is_there: !answers.is_empty(),
            answers,
            waiting: VecDeque::new(),
            replies: VecDeque::new(),
            reads: false,
            asked: vec![],
            told: vec![],
            shown: vec![],
        }
    }

    /// Who types these, one for each question that stands while the agent works.
    pub fn replying<'a>(self, replies: impl IntoIterator<Item = &'a str>) -> Script {
        Script {
            is_there: true,
            replies: replies.into_iter().map(String::from).collect(),
            ..self
        }
    }
}

impl Terminal for Script {
    fn is_there(&self) -> bool {
        self.is_there
    }

    fn forget(&mut self) {
        self.waiting.clear();
    }

    fn read(&mut self, prompt: &str) -> Option<String> {
        self.asked.push(prompt.into());
        self.waiting.pop_front().or_else(|| self.answers.pop_front())
    }

    fn typed(&mut self) -> Option<String> {
        let reply = |script: &mut Script| mem::take(&mut script.reads).then(|| script.replies.pop_front())?;
        self.waiting.pop_front().or_else(|| reply(self))
    }

    fn tell(&mut self, words: &str) {
        self.told.push(words.into());
    }

    fn show(&mut self, now: &str) {
        self.shown.push(now.into());
        self.reads = true;
    }
}

/// A computer with no settings, where the whole program runs with its real
/// brain and a model that gives these replies, one after another, for every
/// task.
pub struct Computer {
    pub home: TempDir,
}

impl Computer {
    pub fn new(replies: &[&str]) -> Computer {
        let home = tempfile::tempdir().expect("a folder");
        fs::write(home.path().join("script"), replies.join("\n---\n")).expect("a file in it");
        Computer { home }
    }

    pub fn run(&self, system: &System, given: &[&str], user: &mut Script) -> Result<(), String> {
        let offline = ["--decider", "local", "--provider", "fake:script"];
        let args: Vec<String> = offline.iter().chain(given).map(|arg| arg.to_string()).collect();
        let script = self.home.path().join("script");
        let script = script.to_str().expect("a folder with a plain name");
        let env = env(self.home.path(), &[("DARDO_FAKE_SCRIPT_FILE", script)]);
        run(system, Args::read(&args)?, &env, user)
    }
}

/// Of a company whose model nobody asked for.
pub const KEY: &str = "sk-test-not-real";

/// Somebody with a Claude Code of the test's own, and the whole program at work for
/// them. The model of a [`Computer`] never gets the mouse.
pub struct Home {
    /// Where its own installer puts it.
    pub claude: PathBuf,
    folder: TempDir,
}

impl Home {
    /// `stand_in`: the program of `fixtures/claude.rs`. It gives these replies, one
    /// for each turn.
    pub fn new(stand_in: &str, replies: &[&str]) -> Home {
        let folder = tempfile::tempdir().expect("a folder");
        let bin = folder.path().join(".local").join("bin");
        fs::create_dir_all(&bin).expect("a folder in it");
        let claude = bin.join(format!("claude{EXE_SUFFIX}"));
        fs::copy(stand_in, &claude).expect("the program");
        fs::write(claude.with_extension("script"), replies.join("\n---\n")).expect("a file beside it");
        Home { claude, folder }
    }

    /// What it was told, and how it ended.
    pub fn run(&self, system: &System, mode: Mode, given: &[&str]) -> (Vec<String>, Result<(), String>) {
        let given = [&["--text", "try it"][..], given].concat();
        let mut nobody = Script::new([]);
        let end = self.start(system, mode, &given, &mut nobody);
        (nobody.told, end)
    }

    /// What `user` asks for in these words, with their mouse and keyboard.
    pub fn does(&self, system: &System, words: &str, user: &mut Script) -> Result<(), String> {
        self.start(system, Mode::Drive, &["--text", words], user)
    }

    /// The words that the model was given, turn by turn.
    pub fn heard(&self) -> Vec<String> {
        let all = fs::read_to_string(self.claude.with_extension("heard")).unwrap_or_default();
        let words = |message: &str| {
            let message: Value = serde_json::from_str(message).expect("a message");
            let parts = message["message"]["content"].as_array().cloned().unwrap_or_default();
            let words: Vec<&str> = parts.iter().filter_map(|part| part["text"].as_str()).collect();
            words.join("\n")
        };
        all.lines().map(words).collect()
    }

    fn start(&self, system: &System, mode: Mode, given: &[&str], user: &mut Script) -> Result<(), String> {
        let mut vars = vec![("ANTHROPIC_API_KEY", KEY)];
        let windows = std::env::var("SystemRoot").ok();
        vars.extend(windows.as_deref().map(|folder| ("SystemRoot", folder)));
        let env = env(self.folder.path(), &vars);
        let always = ["--yes", "--decider", "local"];
        let given: Vec<String> = always.iter().chain(given).map(|arg| arg.to_string()).collect();
        let mut args = Args::read(&given).expect("what the program takes");
        args.mode = mode;
        run(system, args, &env, user)
    }
}

//! The brain for what the user chose. When they choose something else, it is
//! another one.

use std::future::pending;
use std::rc::Rc;

use dardo_kernel::Config;
use dardo_kernel::config::{Env, Remembered, SpokenShortcut, SpokenShortcuts, ToDo, Words};
use dardo_kernel::online::Online;
use dardo_kernel::phrases::Phrases;
use dardo_kernel::shared::Shared;
use dardo_language::Written;
use dardo_text::tongue::Tongue;

use crate::choice::Choice;
use crate::ports::{Brain, Brains};
use crate::settings::Settings;

pub struct Mind {
    brains: Rc<dyn Brains>,
    env: Env,
    choice: Choice,
    /// Where every brain tells what the user says.
    pub phrases: Phrases,
    /// The names of the apps on this Mac, for every brain.
    pub apps: Words,
    /// And of what was open when they last began to talk.
    pub open: Words,
    /// Whether there is internet: every brain waits for it.
    pub online: Online,
    /// Every brain has them, and they change while it runs.
    words: Words,
    shortcuts: SpokenShortcuts,
    to_do: ToDo,
    remembered: Remembered,
    /// What the user is told things in now.
    pub tongue: Shared<Tongue>,
    /// And what the windows are in.
    pub shown: Shared<Option<Written>>,
    /// What they were at the last choice.
    chosen: Learned,
    /// Nothing is left to do for this choice.
    is_done: bool,
}

/// What the user tells it to keep.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Learned {
    pub words: Vec<String>,
    pub shortcuts: Vec<SpokenShortcut>,
    pub to_do: Vec<String>,
    /// `None`: they want no memory.
    pub remembered: Option<Vec<String>>,
}

/// What thinks now.
pub struct Thinker {
    /// An error is why it cannot with these settings.
    pub brain: Result<Rc<dyn Brain>, String>,
    pub config: Rc<Config>,
}

impl Mind {
    pub fn new(brains: Rc<dyn Brains>, env: Env) -> Mind {
        Mind {
            brains,
            env,
            choice: Choice::default(),
            phrases: Phrases::default(),
            apps: Words::default(),
            open: Words::default(),
            online: Online::default(),
            words: Words::default(),
            shortcuts: SpokenShortcuts::default(),
            to_do: ToDo::default(),
            remembered: Remembered::default(),
            tongue: Shared::default(),
            shown: Shared::default(),
            chosen: Learned::default(),
            is_done: false,
        }
    }

    /// All of it, when they told the brain something since the last choice.
    pub fn learned(&self) -> Option<Learned> {
        let now = Learned {
            words: self.words.list(),
            shortcuts: self.shortcuts.list(),
            to_do: self.to_do.list(),
            remembered: self.remembered.list(),
        };
        (now != self.chosen).then_some(now)
    }

    /// They had all deleted that it knows of them: also what the brain was told to
    /// remember since the last choice.
    pub fn forget(&mut self) {
        self.remembered.change(Vec::clear);
        self.chosen.remembered = self.remembered.list();
    }

    /// `remembered`: all of it. `None`: they want no memory.
    pub fn choose(&mut self, settings: &Settings, remembered: Option<Vec<String>>) {
        self.chosen = Learned {
            words: settings.words.clone(),
            shortcuts: settings.shortcuts.clone(),
            to_do: settings.to_do.clone(),
            remembered: remembered.clone(),
        };
        self.words.set(settings.words.clone());
        self.shortcuts.set(settings.shortcuts.clone(), settings.numbers);
        self.to_do.set(settings.to_do.clone());
        self.remembered.set(remembered);
        let choice = Choice {
            model: settings.model.clone(),
            speech: settings.speech.clone(),
            language: settings.language.clone(),
        };
        if choice != self.choice {
            self.choice = choice;
            self.again();
        }
    }

    /// From the start, whatever came of it before.
    pub fn again(&mut self) {
        self.is_done = false;
    }

    /// Waits until there has to be another one. An error is what is wrong with
    /// the user's own settings file.
    pub async fn next(&mut self) -> Result<Thinker, String> {
        if self.is_done {
            return pending().await;
        }
        self.is_done = true;
        let mut config = self.choice.config(&self.env)?;
        config.words = self.words.clone();
        config.shortcuts = self.shortcuts.clone();
        config.to_do = self.to_do.clone();
        config.remembered = self.remembered.clone();
        config.phrases = self.phrases.clone();
        config.apps = self.apps.clone();
        config.open = self.open.clone();
        config.online = self.online.clone();
        config.tongue = self.tongue.clone();
        config.shown = self.shown.clone();
        let config = Rc::new(config);
        Ok(Thinker {
            brain: self.brains.start(config.clone()),
            config,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeBrains, home, is_waiting, soon};

    const CLAUDE: &str = "claude-code:claude-opus-5-6";
    const OLLAMA: &str = "ollama:qwen3-vl:4b";

    struct World {
        mind: Mind,
        brains: Rc<FakeBrains>,
        settings: Settings,
        remembered: Option<Vec<String>>,
        _home: tempfile::TempDir,
    }

    impl World {
        fn new() -> World {
            let (home, env) = home(&[]);
            let brains = Rc::new(FakeBrains::default());
            World {
                mind: Mind::new(brains.clone(), env),
                brains,
                settings: Settings::default(),
                remembered: None,
                _home: home,
            }
        }

        fn choose(&mut self, model: Option<&str>) {
            self.settings.model = model.map(String::from);
            self.mind.choose(&self.settings, self.remembered.clone());
        }

        async fn thinker(&mut self) -> Thinker {
            soon(self.mind.next()).await.expect("the file is fine")
        }

        async fn thinks(&mut self) -> Rc<Config> {
            let thinker = self.thinker().await;
            assert_eq!(thinker.brain.err(), None);
            thinker.config
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_starts_with_what_the_user_chose_and_once() {
        let mut world = World::new();
        world.choose(Some(CLAUDE));
        assert_eq!(world.thinks().await.provider, CLAUDE);
        world.choose(Some(CLAUDE));
        assert!(is_waiting(world.mind.next()).await, "it is there");
        world.choose(Some(OLLAMA));
        assert_eq!(world.thinks().await.provider, OLLAMA);
        world.choose(None);
        assert_eq!(world.thinks().await.provider, Config::default().provider);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn another_speech_model_or_language_needs_another_brain() {
        let mut world = World::new();
        world.choose(Some(CLAUDE));
        world.thinks().await;
        world.settings.speech = Some("parakeet:v3".into());
        world.choose(Some(CLAUDE));
        assert_eq!(world.thinks().await.local_stt, "parakeet:v3");
        world.settings.language = "es".into();
        world.choose(Some(CLAUDE));
        assert_eq!(world.thinks().await.stt_language, "es");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_new_word_needs_no_other_brain() {
        let mut world = World::new();
        world.settings.words = vec!["STAGE".into()];
        world.choose(Some(CLAUDE));
        let config = world.thinks().await;
        assert_eq!(config.words.list(), ["STAGE"]);
        world.settings.words.push("Supabase".into());
        world.choose(Some(CLAUDE));
        assert!(is_waiting(world.mind.next()).await, "the same one goes on");
        assert_eq!(config.words.list(), ["STAGE", "Supabase"]);
        assert_eq!(world.mind.learned(), None);
        config.words.learn("STAGE", false).unwrap();
        assert_eq!(world.mind.learned().unwrap().words, ["Supabase"]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_new_shortcut_needs_no_other_brain() {
        let one = |says: &str| SpokenShortcut {
            says: says.into(),
            means: "abre Gmail".into(),
        };
        let mut world = World::new();
        world.choose(Some(CLAUDE));
        let config = world.thinks().await;
        assert!(config.shortcuts.numbers());
        world.settings.shortcuts = vec![one("correo")];
        world.settings.numbers = false;
        world.choose(Some(CLAUDE));
        assert!(is_waiting(world.mind.next()).await, "the same one goes on");
        assert_eq!(
            (config.shortcuts.list(), config.shortcuts.numbers()),
            (vec![one("correo")], false)
        );
        assert_eq!(world.mind.learned(), None);
        config.shortcuts.change(|own| own.push(one("mail")));
        assert_eq!(world.mind.learned().unwrap().shortcuts, [one("correo"), one("mail")]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_they_have_to_do_needs_no_other_brain() {
        let mut world = World::new();
        world.settings.to_do = vec!["Buy milk".into()];
        world.choose(Some(CLAUDE));
        let config = world.thinks().await;
        assert_eq!(
            (config.to_do.list(), world.mind.learned()),
            (vec!["Buy milk".into()], None)
        );
        config.to_do.change(|all| all.push("Call Ana".into()));
        assert_eq!(world.mind.learned().unwrap().to_do, ["Buy milk", "Call Ana"]);
        world.settings.to_do = vec!["Call Ana".into()];
        world.choose(Some(CLAUDE));
        assert!(is_waiting(world.mind.next()).await, "the same one goes on");
        assert_eq!(
            (config.to_do.list(), world.mind.learned()),
            (vec!["Call Ana".into()], None)
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_they_want_remembered_needs_no_other_brain() {
        let mut world = World::new();
        world.choose(Some(CLAUDE));
        let config = world.thinks().await;
        assert_eq!(
            config.remembered.change(|all| all.push("I walk".into())),
            None,
            "no memory"
        );
        world.remembered = Some(vec!["I take the train".into()]);
        world.choose(Some(CLAUDE));
        assert!(is_waiting(world.mind.next()).await, "the same one goes on");
        assert_eq!(
            (config.remembered.list(), world.mind.learned()),
            (world.remembered, None)
        );
        config.remembered.change(|all| all.push("I walk".into()));
        let learned = world.mind.learned().unwrap().remembered.unwrap();
        assert_eq!(learned, ["I take the train", "I walk"]);
        // Nobody had picked that up yet.
        world.mind.forget();
        assert_eq!((config.remembered.list(), world.mind.learned()), (Some(vec![]), None));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_says_why_there_is_none_and_tries_again() {
        let mut world = World::new();
        world.brains.break_with(Some("no room"));
        world.choose(Some(CLAUDE));
        assert_eq!(world.thinker().await.brain.err().as_deref(), Some("no room"));
        assert!(is_waiting(world.mind.next()).await, "nothing changes by itself");
        world.brains.break_with(None);
        world.mind.again();
        assert_eq!(world.thinks().await.provider, CLAUDE);
    }
}

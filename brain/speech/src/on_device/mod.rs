//! Speech models that run on this computer.

mod catalog;
#[cfg(feature = "engine")]
mod engine;
#[cfg(not(feature = "engine"))]
#[path = "no_engine.rs"]
mod engine;
mod language;
mod spelling;
mod store;
mod titles;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dardo_kernel::config::{SpokenShortcuts, Words};
use dardo_kernel::speech::Samples;
use dardo_kernel::{Config, Recognizer, SpeechError};
use futures_util::FutureExt;
use futures_util::future::LocalBoxFuture;

pub use catalog::{HOW_TO_GET_ONE, MODELS, NoSuchModel, SpeechModel, find};
use language::Spoken;
pub use language::tongue_of;
use spelling::as_the_user_writes;
pub use store::{Store, StoreError};
use titles::said_of;

/// Speech-to-text by a model on this computer.
pub struct OnDevice {
    model: &'static SpeechModel,
    store: Store,
    spoken: Spoken,
    words: Words,
    shortcuts: SpokenShortcuts,
    apps: Words,
    open: Words,
    asked: Arc<AtomicBool>,
    is_open: bool,
}

/// What is known of the user before they talk.
#[derive(Clone, Default)]
#[cfg_attr(not(feature = "engine"), expect(dead_code, reason = "nothing hears them"))]
struct Hints {
    /// Codes of the languages they may be speaking. Empty: the model has to
    /// find out.
    languages: Vec<&'static str>,
    /// What they may say: their own words, and the names of what is open.
    words: Vec<String>,
    /// Each of these does something when it is all they say.
    shortcuts: Vec<String>,
    /// So does a number.
    numbers: bool,
    /// The names of the apps on this computer.
    apps: Vec<String>,
    /// And those of the tabs and windows that are open.
    open: Vec<String>,
    /// A line waits for their yes.
    asked: bool,
    /// The microphone is always open, so what it hears may be nobody.
    is_open: bool,
}

impl OnDevice {
    /// For a microphone that is always open.
    pub fn new(model: &'static SpeechModel, config: &Config) -> OnDevice {
        OnDevice {
            model,
            store: Store::new(&config.env),
            spoken: Spoken::new(model, config),
            words: config.words.clone(),
            shortcuts: config.shortcuts.clone(),
            apps: config.apps.clone(),
            open: config.open.clone(),
            asked: config.asked.clone(),
            is_open: true,
        }
    }

    /// For one that is open while they hold a key: who does that means to say something.
    pub fn with_a_key_held(self) -> OnDevice {
        OnDevice { is_open: false, ..self }
    }

    fn hints(&self) -> Hints {
        let open = said_of(&self.open.list());
        let shortcuts = self.shortcuts.list().into_iter().map(|shortcut| shortcut.says);
        Hints {
            languages: self.spoken.now(),
            words: [&self.words.list()[..], &open].concat(),
            shortcuts: shortcuts.collect(),
            numbers: self.shortcuts.numbers(),
            apps: self.apps.list(),
            open,
            asked: self.asked.load(Ordering::Relaxed),
            is_open: self.is_open,
        }
    }
}

impl Recognizer for OnDevice {
    fn name(&self) -> &str {
        self.model.spec
    }

    fn warm(&self) -> LocalBoxFuture<'_, Result<(), SpeechError>> {
        engine::warm(self.model, &self.store, self.hints()).boxed_local()
    }

    fn transcribe(&self, samples: Samples, rate: u32) -> LocalBoxFuture<'_, Result<String, SpeechError>> {
        let (hints, words) = (self.hints(), self.words.list());
        async move {
            let text = engine::transcribe(self.model, &self.store, samples, rate, hints).await?;
            Ok(as_the_user_writes(&text, &words))
        }
        .boxed_local()
    }
}

#[cfg(all(test, feature = "engine"))]
mod tests {
    use dardo_kernel::config::{Env, SpokenShortcut};
    use dardo_text::tongue::Tongue;

    use super::*;
    use crate::testing::recorded;

    #[test]
    fn what_is_open_when_they_begin_to_talk_is_listened_for() {
        let config = Config {
            words: Words::from(vec!["RevenueCat".to_owned()]),
            ..Config::default()
        };
        let speech = OnDevice::new(&MODELS[0], &config);
        assert_eq!(speech.hints().words, ["RevenueCat"]);
        config.open.set(vec!["Invoices – Notes".into()]);
        assert_eq!(speech.hints().words, ["RevenueCat", "Invoices", "Notes"]);
        let mail = SpokenShortcut {
            says: "correo".into(),
            means: "abre Gmail".into(),
        };
        config.shortcuts.change(|own| own.push(mail));
        let hints = speech.hints();
        assert_eq!(hints.words, ["RevenueCat", "Invoices", "Notes"]);
        assert_eq!(hints.open, ["Invoices", "Notes"], "nobody goes to a word");
        assert_eq!(hints.shortcuts, ["correo"]);
    }

    #[test]
    fn numbers_are_expected_until_they_turn_that_off() {
        let config = Config::default();
        let speech = OnDevice::new(&MODELS[0], &config);
        for numbers in [true, false] {
            config.shortcuts.set(vec![], numbers);
            assert_eq!(speech.hints().numbers, numbers);
        }
    }

    #[test]
    fn a_yes_is_listened_for_when_a_line_waited_as_they_began_to_talk() {
        let config = Config::default();
        let speech = OnDevice::new(&MODELS[0], &config);
        for asked in [false, true, false] {
            config.asked.store(asked, Ordering::Relaxed);
            assert_eq!(speech.hints().asked, asked);
        }
    }

    #[test]
    fn only_an_open_microphone_may_hear_nobody() {
        let speech = OnDevice::new(&MODELS[0], &Config::default());
        assert!(speech.hints().is_open);
        assert!(!speech.with_a_key_held().hints().is_open);
    }

    #[test]
    fn a_language_that_they_choose_meanwhile_is_heard_from_then_on() {
        let config = Config::default();
        let speech = OnDevice::new(&MODELS[0], &config);
        let of_this_computer = speech.hints().languages;
        *config.tongue.lock() = Tongue::chosen("el", &[]);
        assert!(speech.hints().languages.contains(&"el"));
        *config.tongue.lock() = Tongue::UNKNOWN;
        assert_eq!(speech.hints().languages, of_this_computer);
    }

    /// `cargo test -p dardo-speech -- --ignored`
    #[tokio::test]
    #[ignore = "needs a downloaded speech model"]
    async fn the_downloaded_models_understand_recorded_speech() {
        let config = Config {
            env: Env::from_process(),
            ..Config::default()
        };
        let store = Store::new(&config.env);
        let models: Vec<_> = MODELS.iter().filter(|model| store.has(model)).collect();
        assert!(!models.is_empty(), "there is none in {store:?}");
        for model in models {
            for (clip, language, said) in [
                ("en_open_type", "en", "Open the notes fixture and type hello."),
                ("fr_open_type", "fr", "Ouvre les notes et tape bonjour."),
                ("cough", "en", ""),
            ] {
                for languages in [vec![language], vec!["fr", "en"]] {
                    let mut speech = OnDevice::new(model, &config);
                    speech.spoken = Spoken::only(model, languages.clone());
                    let text = speech.transcribe(recorded(clip).into(), 16_000).await.unwrap();
                    assert_eq!(text, said, "{}, {clip}, in {languages:?}", model.spec);
                }
            }
        }
    }
}

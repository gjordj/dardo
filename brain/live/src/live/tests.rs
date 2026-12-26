mod jobs;
mod kept;
mod noises;
mod orders;
mod past;
mod questions;
mod requests;
mod stops;
mod theirs;
mod thinks;
mod waiting;

use dardo_gate::Reply as Says;
use dardo_kernel::config::SpokenShortcut;
use dardo_kernel::testing::{Reply, ScriptedModel, ScriptedRecognizer};
use dardo_language::ENGLISH;
use dardo_text::tongue::Tongue;
use tokio::task::LocalSet;

use super::*;
use crate::desk::{NOT_UNDERSTOOD, Ordered};
use crate::failure::Failure;
use crate::history::LATE;
use crate::mind::{ASKED, MORE, WAITED};
use crate::plan::{Plan, plan};
use crate::testing::{World, quiet, speech};

const PRESS: &str = "press tab\nDONE All set.";

struct Call {
    world: World,
    model: Rc<ScriptedModel>,
    phrases: Phrases,
    past: Past,
    live: Live,
}

impl Call {
    /// A conversation in which the user says `words`, one after another,
    /// and the model answers `replies`.
    async fn start<R: Into<Reply>>(
        words: impl IntoIterator<Item = Result<String, SpeechError>>,
        replies: impl IntoIterator<Item = R>,
    ) -> Call {
        Call::with(ScriptedRecognizer::new(words), replies).await
    }

    async fn with<R: Into<Reply>>(speech: Rc<ScriptedRecognizer>, replies: impl IntoIterator<Item = R>) -> Call {
        Call::told_in(Tongue::default(), speech, replies).await
    }

    async fn told_in<R: Into<Reply>>(
        tongue: Tongue,
        speech: Rc<ScriptedRecognizer>,
        replies: impl IntoIterator<Item = R>,
    ) -> Call {
        Call::after(Past::default(), tongue, speech, replies).await
    }

    async fn after<R: Into<Reply>>(
        past: Past,
        tongue: Tongue,
        speech: Rc<ScriptedRecognizer>,
        replies: impl IntoIterator<Item = R>,
    ) -> Call {
        let world = World::new();
        world.desk.tongue.set(tongue);
        let model = ScriptedModel::new(replies);
        let phrases = Phrases::default();
        let parts = Parts {
            model: Box::new(model.clone()),
            online: world.online.clone(),
            speech,
            phrases: phrases.clone(),
            silence: Duration::from_millis(500),
            finder: world.finder(),
            past: past.clone(),
        };
        let live = Live::start(parts).await.unwrap();
        Call {
            world,
            model,
            phrases,
            past,
            live,
        }
    }

    /// Sound as it comes from a microphone, 20 ms at a time.
    async fn hear(&self, sound: Vec<i16>) {
        for chunk in sound.chunks(480) {
            self.live.hear(chunk.into());
            sleep(Duration::from_millis(20)).await;
        }
    }

    /// One thing said, and the silence after it. The screen is another one
    /// than the time before.
    async fn say(&self) {
        self.hear(speech(300)).await;
        self.world.show_another();
        self.hear(speech(300)).await;
        self.hear(quiet(700)).await;
    }

    /// For good, as far as anybody knows.
    async fn loses_internet(&self) {
        self.world.online.set(false);
        self.hear(quiet(2000)).await;
    }

    fn lines(&self) -> Vec<String> {
        self.world.desk.lines.borrow().clone()
    }

    fn news(&self) -> Vec<News> {
        self.world.desk.news.take()
    }
}

/// A line waits for the user's yes: what comes of what they say then.
async fn asked_and_said(said: &[&str], sounds: &[Vec<i16>]) -> Call {
    let call = Call::start(
        ok(&["write to Ana"]).into_iter().chain(ok(said)),
        [PRESS, "DONE All right."],
    );
    let call = call.await;
    call.world.desk.ask("may I?");
    call.say().await;
    assert!(call.world.desk.is_acting() && call.model.turns() == 1);
    for sound in sounds {
        call.hear(sound.clone()).await;
    }
    call
}

fn ok(words: &[&str]) -> Vec<Result<String, SpeechError>> {
    words.iter().map(|words| Ok(words.to_string())).collect()
}

fn heard(words: &str, complete: bool) -> News {
    News::Heard {
        words: words.into(),
        means: None,
        complete,
        goes_on: false,
        stops: is_stop(words),
    }
}

fn says(words: &str) -> News {
    News::Says(words.into())
}

#[tokio::test(start_paused = true)]
async fn a_model_that_does_not_answer_is_a_failure_and_the_next_one_works() {
    LocalSet::new()
        .run_until(async {
            let replies = [Reply::from(ModelError::other("no network")), "Hi!".into()];
            let call = Call::start(ok(&["hello", "hello"]), replies).await;
            call.say().await;
            let failure = Failure::because("The model failed: no network");
            assert_eq!(call.news().last(), Some(&News::Failed(failure)));
            call.say().await;
            assert_eq!(call.news().last(), Some(&says("Hi!")));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_failed_transcription_is_told_and_the_next_one_works() {
    LocalSet::new()
        .run_until(async {
            let words = [Err(SpeechError::Status(500)), Ok("hello".into())];
            let call = Call::start(words, ["Hi!"]).await;
            call.say().await;
            assert_eq!(call.news().last(), Some(&says("Transcription failed (HTTP 500).")));
            assert_eq!(
                call.world.desk.notes.borrow()[1],
                "NotHeard(\"speech-to-text failed: HTTP 500\")"
            );
            call.say().await;
            assert_eq!(call.news().last(), Some(&says("Hi!")));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn ends_with_its_handle() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["type hello"]), [PRESS]).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert!(call.world.desk.is_acting());
            drop(call.live);
            sleep(Duration::from_millis(1)).await;
            assert!(!call.world.desk.is_acting());
        })
        .await;
}

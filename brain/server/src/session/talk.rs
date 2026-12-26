//! Push to talk: the user holds the keys, speaks and lets go.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::Question;
use dardo_kernel::phrases::Phrases;
use dardo_kernel::redact::redact;
use dardo_kernel::{Job, Recognizer, SpeechError};
use dardo_protocol::brain::{Point, Speaker};
use dardo_protocol::media::RATE;
use dardo_speech::{EarlyTranscriber, OnePhrase};
use tokio::time::Instant;

use super::client::Client;
use super::unheard::Unheard;

const LONGEST: Duration = Duration::from_secs(120);
const MAX_SAMPLES: usize = RATE as usize * LONGEST.as_secs() as usize;

pub struct Talk {
    speech: Rc<dyn Recognizer>,
    /// Where all that they say goes.
    phrases: Phrases,
    /// Transcribe in the pause before the keys are let go.
    early: bool,
    client: Rc<Client>,
    /// Gets the words, which are none when nobody spoke.
    said: Rc<dyn Fn(String)>,
    unread: Unread,
    recording: RefCell<Recording>,
    transcribing: RefCell<Option<Job<()>>>,
    about: RefCell<Option<About>>,
}

/// Hears when the user was through, and why nobody could read what they said.
pub type Unread = Rc<dyn Fn(Instant, Unheard)>;

/// What the user can mean by what they said.
#[derive(Debug, Default)]
pub struct About {
    /// The line that waited for them when they began.
    pub question: Option<Question>,
    /// Whether something was at work then.
    pub was_busy: bool,
    /// Where they pointed at the end.
    pub pointer: Option<Point>,
    /// When that was.
    pub ended: Option<Instant>,
}

#[derive(Default)]
struct Recording {
    samples: Vec<i16>,
    /// Who hears it, from the first sound.
    speech: Option<Rc<dyn Recognizer>>,
    early: Option<EarlyTranscriber>,
    /// The user went on for too long, so nothing of it is kept.
    too_long: bool,
    asked: Option<Question>,
    was_busy: bool,
}

impl Talk {
    pub fn new(
        speech: Rc<dyn Recognizer>,
        phrases: Phrases,
        early: bool,
        client: Rc<Client>,
        said: Rc<dyn Fn(String)>,
        unread: Unread,
    ) -> Talk {
        Talk {
            speech,
            phrases,
            early,
            client,
            said,
            unread,
            recording: RefCell::default(),
            transcribing: RefCell::default(),
            about: RefCell::default(),
        }
    }

    /// What the microphone hears while the keys are down.
    pub fn hear(&self, samples: &[i16]) {
        let recording = &mut *self.recording.borrow_mut();
        if recording.too_long {
            return;
        }
        if recording.samples.len() + samples.len() > MAX_SAMPLES {
            *recording = Recording {
                too_long: true,
                ..Recording::default()
            };
            return;
        }
        if recording.samples.is_empty() {
            recording.asked = self.client.begins();
            recording.was_busy = !self.client.wire.label().is_rest();
        }
        recording.samples.extend_from_slice(samples);
        let one_phrase = || OnePhrase::new(self.speech.clone(), self.phrases.clone(), [].into());
        let speech = recording.speech.get_or_insert_with(|| Rc::new(one_phrase()));
        if self.early {
            let start = || EarlyTranscriber::new(speech.clone(), RATE);
            recording.early.get_or_insert_with(start).feed(samples);
        }
    }

    /// The user let the keys go. `pointer`: where they pointed then.
    pub fn end(&self, pointer: Option<Point>) {
        let mut recording = self.recording.take();
        let ended = Instant::now();
        let nobody_heard = |why| {
            self.client.misheard();
            (self.unread)(ended, why);
        };
        if recording.too_long {
            return nobody_heard(Unheard::Failed(SpeechError::TooLong {
                service: "push to talk".into(),
                seconds: LONGEST.as_secs_f64(),
                limit: LONGEST.as_secs_f64(),
            }));
        }
        // A second request can end while the first is still transcribed, and a
        // short press ends before the microphone has started.
        let mut transcribing = self.transcribing.borrow_mut();
        if transcribing.as_ref().is_some_and(|job| !job.is_finished()) {
            self.client.misses_it();
            return (self.unread)(ended, Unheard::StillBusy);
        }
        if recording.samples.is_empty() {
            return nobody_heard(Unheard::NoSound);
        }
        let question = recording.asked.take();
        self.about.replace(Some(About {
            question,
            was_busy: recording.was_busy,
            pointer,
            ended: Some(ended),
        }));
        self.client.falls_silent();
        let client = self.client.clone();
        let (said, unread) = (self.said.clone(), self.unread.clone());
        *transcribing = Some(Job::spawn(async move {
            match words(recording).await {
                Ok(words) => said(words),
                Err(error) => {
                    crate::log(&format!("push to talk: {}", redact(&error.to_string())));
                    let why = Unheard::Failed(error);
                    if !why.can_be_tried_again() {
                        client.misheard();
                    }
                    unread(ended, why);
                }
            }
        }));
    }

    /// For whoever gets what the user said last. `None`: nobody here heard it.
    pub fn about(&self) -> Option<About> {
        self.about.take()
    }

    /// The microphone is for somebody else now.
    pub fn forget(&self) {
        if !self.recording.take().samples.is_empty() {
            self.client.is_understood();
        }
    }

    /// The user stopped everything: also what they said and is not done.
    pub fn cancel(&self) {
        self.forget();
        self.about.take();
        if self.transcribing.take().is_some() {
            self.client.wire.talks(Speaker::User, false);
            self.client.is_understood();
        }
    }
}

async fn words(recording: Recording) -> Result<String, SpeechError> {
    if let Some(early) = recording.early
        && let Some(words) = early.take().await
    {
        return Ok(words);
    }
    match recording.speech {
        Some(speech) => speech.transcribe(recording.samples.into(), RATE).await,
        None => Ok(String::new()),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_gate::Reply;
    use dardo_kernel::SessionClock;
    use dardo_kernel::shared::Shared;
    use dardo_kernel::testing::ScriptedRecognizer;
    use dardo_live::NOT_UNDERSTOOD;
    use futures_util::future::join;
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::time::sleep;

    use super::*;
    use crate::session::wire::Wire;

    struct World {
        talk: Talk,
        client: Rc<Client>,
        said: Rc<RefCell<Vec<String>>>,
        /// Why nobody could read it.
        unread: Rc<RefCell<Vec<Unheard>>>,
        phrases: Phrases,
    }

    fn world(speech: &Rc<ScriptedRecognizer>, early: bool) -> World {
        let wire = Wire::new("s".into(), SessionClock::start(), unbounded_channel().0);
        let client = Rc::new(Client::new(wire.into(), Arc::default(), Shared::default()));
        let said = Rc::<RefCell<Vec<String>>>::default();
        let unread = Rc::<RefCell<Vec<Unheard>>>::default();
        let (words, whys) = (said.clone(), unread.clone());
        let phrases = Phrases::default();
        World {
            talk: Talk::new(
                speech.clone(),
                phrases.clone(),
                early,
                client.clone(),
                Rc::new(move |text| words.borrow_mut().push(text)),
                Rc::new(move |_, why| whys.borrow_mut().push(why)),
            ),
            client,
            said,
            unread,
            phrases,
        }
    }

    /// A voice, or silence.
    fn sound(ms: u32, loud: bool) -> Vec<i16> {
        let level = if loud { 6000.0 } else { 0.0 };
        let wave = |i: u32| (i as f64 * 0.05).sin() * level;
        (0..RATE * ms / 1000).map(|i| wave(i) as i16).collect()
    }

    /// 20 ms at a time, as a microphone gives it.
    async fn speak(talk: &Talk, sounds: &[Vec<i16>]) {
        for chunk in sounds.concat().chunks(480) {
            talk.hear(chunk);
            sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_words_arrive_after_the_keys_are_let_go() {
        for early in [false, true] {
            let speech = ScriptedRecognizer::saying(["open Notes"]);
            let world = world(&speech, early);
            speak(&world.talk, &[sound(500, true), sound(500, false)]).await;
            assert!(world.said.borrow().is_empty());
            world.talk.end(None);
            sleep(Duration::from_millis(1)).await;
            assert_eq!(*world.said.borrow(), ["open Notes"]);
            let heard = speech.heard.borrow();
            assert_eq!(heard.len(), 1);
            assert_eq!(heard[0] < 24_000, early, "in the pause, without the rest of it");
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn silence_is_never_transcribed() {
        let speech = ScriptedRecognizer::saying(["thanks for watching"]);
        let world = world(&speech, true);
        speak(&world.talk, &[sound(900, false)]).await;
        world.talk.end(None);
        sleep(Duration::from_secs(1)).await;
        assert_eq!(*world.said.borrow(), [""]);
        assert!(speech.heard.borrow().is_empty());
    }

    /// It may have been transcribed until a pause, and then they went on.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn whoever_records_it_gets_it_once_and_whole() {
        for (early, texts) in [(false, &["open Notes"][..]), (true, &["open", "open Notes"])] {
            let speech = ScriptedRecognizer::saying(texts.iter().copied());
            let world = world(&speech, early);
            let mut phrases = world.phrases.follow();
            let sounds = [sound(500, true), sound(300, false), sound(500, true), sound(300, false)];
            speak(&world.talk, &sounds).await;
            assert!(phrases.try_recv().is_err());
            world.talk.end(None);
            sleep(Duration::from_millis(1)).await;
            let phrase = phrases.try_recv().unwrap();
            assert_eq!(phrase.words.unwrap(), "open Notes");
            assert_eq!(speech.heard.borrow().last(), Some(&phrase.sound.len()));
            assert!(phrase.before.is_empty(), "nobody heard them before they held the keys");
            assert!(phrases.try_recv().is_err());
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn one_recording_at_a_time() {
        let speech = ScriptedRecognizer::saying(["one", "two"]);
        speech.delay.set(Duration::from_secs(2));
        let world = world(&speech, false);
        world.talk.end(None);
        assert_eq!(world.unread.take(), [Unheard::NoSound]);
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        assert_eq!(world.unread.take(), [Unheard::StillBusy]);
        assert!(world.client.they_talk().is_some(), "the first one is still read");
        sleep(Duration::from_secs(9)).await;
        assert_eq!(*world.said.borrow(), ["one"]);
        // What was said meanwhile is not put before the next request.
        world.talk.end(None);
        assert_eq!(world.unread.take(), [Unheard::NoSound]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_recording_without_end_is_dropped_whole() {
        let speech = ScriptedRecognizer::saying(["one"]);
        let world = world(&speech, true);
        for _ in 0..13 {
            world.talk.hear(&sound(10_000, true));
        }
        world.talk.end(None);
        let is_too_long = |why: &Unheard| matches!(why, Unheard::Failed(SpeechError::TooLong { .. }));
        assert!(matches!(&world.unread.take()[..], [why] if is_too_long(why)));
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        sleep(Duration::from_millis(1)).await;
        assert_eq!(*world.said.borrow(), ["one"]);
    }

    /// It may have been a no.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_nobody_understands_is_no_yes_to_a_line() {
        let too_long = SpeechError::TooLong {
            service: "DeepSeek".into(),
            seconds: 130.2,
            limit: 120.0,
        };
        let (long, short) = (sound(130_000, true), sound(500, true));
        // The last one while the one before it is still written down.
        for (said, by_itself) in [
            (&[&long][..], true),
            (&[&short], true),
            (&[&short, &short], true),
            (&[&long], false),
        ] {
            let speech = ScriptedRecognizer::new([Err(too_long.clone())]);
            let world = world(&speech, false);
            let line = world.client.confirm(Some(7), "Send it".into(), by_itself);
            let (reply, ()) = join(line, async {
                for samples in said {
                    samples.chunks(480).for_each(|chunk| world.talk.hear(chunk));
                    world.talk.end(None);
                }
            })
            .await;
            let stops = Reply::Else(NOT_UNDERSTOOD.into());
            assert_eq!(reply, if by_itself { stops } else { Reply::Nothing });
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nothing_is_heard_after_a_stop() {
        let speech = ScriptedRecognizer::saying(["one"]);
        speech.delay.set(Duration::from_secs(2));
        let world = world(&speech, false);
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        world.talk.hear(&sound(500, true));
        world.talk.cancel();
        sleep(Duration::from_secs(9)).await;
        assert!(world.said.borrow().is_empty() && world.unread.borrow().is_empty());
        world.talk.end(None);
        assert_eq!(world.unread.take(), [Unheard::NoSound]);
    }

    /// A message that is about to go out waits for what they say, unless nobody will know it.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn they_talk_until_it_is_known_what_they_said() {
        let speech = ScriptedRecognizer::saying(["one"]);
        speech.delay.set(Duration::from_secs(2));
        let world = world(&speech, false);
        let they_talk = || world.client.they_talk().is_some();
        assert!(!they_talk());
        world.talk.hear(&sound(500, true));
        assert!(they_talk());
        world.talk.forget();
        assert!(!they_talk(), "the microphone is for somebody else");
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        sleep(Duration::from_secs(1)).await;
        assert!(they_talk(), "it is still written down");
        world.talk.cancel();
        assert!(!they_talk());
        world.talk.end(None);
        assert!(!they_talk(), "it was a short press");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_model_that_fails_says_why() {
        let failed = SpeechError::Status(503);
        let world = world(&ScriptedRecognizer::new([Err(failed.clone())]), false);
        world.talk.hear(&sound(500, true));
        world.talk.end(None);
        sleep(Duration::from_millis(1)).await;
        assert_eq!(world.unread.take(), [Unheard::Failed(failed)]);
        assert!(world.said.borrow().is_empty());
    }
}

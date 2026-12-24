//! The user's voice, and an ear that knows it. The sound of what they say is as loud as its number, so the ear hears
//! what came through the app and the brain, and nothing else.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::Duration;

use freefall_kernel::speech::Samples;
use freefall_kernel::{Recognizer, SpeechError};
use freefall_protocol::media::RATE;
use futures_util::future::LocalBoxFuture;
use tokio::time::sleep;

/// A microphone gives so much at once.
pub const MOMENT: Duration = Duration::from_millis(20);
const SAMPLES: usize = RATE as usize / 50;

const LOUD: i16 = 4000;
/// Of one word.
const TAKES: Duration = Duration::from_millis(300);
/// They stop for breath: it may be all that they say, and it is not.
const BREATH: Duration = Duration::from_millis(160);
/// The speech model on this computer hears a request in so much (BENCHMARKS.md).
const HEARS_WITHIN: Duration = Duration::from_millis(58);

#[derive(Default)]
pub struct Voice {
    said: RefCell<Vec<Said>>,
    /// What is still to be heard, a moment at a time.
    air: RefCell<VecDeque<i16>>,
    /// No sound comes out of the microphone any more.
    pub is_lost: Cell<bool>,
}

struct Said {
    words: String,
    /// With this, all that they said until now is heard as `words`.
    is_all: bool,
}

impl Voice {
    /// They say these words.
    pub fn says(&self, words: &str) {
        self.utters(words, false);
    }

    /// They go on after a breath, and all of it is heard as these words.
    pub fn goes_on(&self, all: &str) {
        self.rests(BREATH);
        self.utters(all, true);
    }

    pub fn rests(&self, time: Duration) {
        self.sounds(time, 0);
    }

    fn utters(&self, words: &str, is_all: bool) {
        let mut said = self.said.borrow_mut();
        said.push(Said {
            words: words.into(),
            is_all,
        });
        let number = i16::try_from(said.len()).unwrap();
        self.sounds(TAKES * words.split(' ').count() as u32, LOUD + number);
    }

    fn sounds(&self, time: Duration, loud: i16) {
        let moments = time.as_millis() / MOMENT.as_millis();
        self.air.borrow_mut().extend((0..moments).map(|_| loud));
    }

    /// They have said it.
    pub fn is_silent(&self) -> bool {
        self.air.borrow().is_empty()
    }

    /// What a microphone hears next: the room, when they say nothing.
    pub fn next(&self) -> Vec<i16> {
        vec![self.air.borrow_mut().pop_front().unwrap_or_default(); SAMPLES]
    }

    fn words_in(&self, samples: &[i16]) -> String {
        let mut numbers: Vec<i16> = samples.iter().map(|it| it - LOUD).filter(|n| *n > 0).collect();
        numbers.dedup();
        let said = self.said.borrow();
        let mut words = vec![];
        for number in numbers {
            let said = &said[number as usize - 1];
            if said.is_all {
                words.clear();
            }
            words.push(&*said.words);
        }
        words.join(" ")
    }
}

impl Recognizer for Voice {
    fn name(&self) -> &str {
        "cohere:transcribe-2-nano"
    }

    fn transcribe(&self, samples: Samples, _rate: u32) -> LocalBoxFuture<'_, Result<String, SpeechError>> {
        Box::pin(async move {
            sleep(HEARS_WITHIN).await;
            Ok(self.words_in(&samples))
        })
    }
}

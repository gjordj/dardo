//! Why nobody could read what they said while they held the talk keys.

use dardo_kernel::SpeechError;
use dardo_language::hearing;
use dardo_protocol::ErrorEvent;

/// Of an error the app shows as one about speech.
pub const CODE: &str = "audio";

#[derive(Debug, Clone, PartialEq)]
pub enum Unheard {
    /// The keys were up again before the microphone had begun.
    NoSound,
    /// What they said before that is not written down yet.
    StillBusy,
    Failed(SpeechError),
}

impl Unheard {
    pub fn told(&self, says: &hearing::Texts) -> String {
        match self {
            Unheard::NoSound => says.no_sound.into(),
            Unheard::StillBusy => says.still_busy.into(),
            Unheard::Failed(error) => error.told(says),
        }
    }

    /// The app may try again with the speech model of the system.
    pub fn can_be_tried_again(&self) -> bool {
        matches!(self, Unheard::Failed(error) if !matches!(error, SpeechError::TooLong { .. }))
    }

    pub fn event(&self, says: &hearing::Texts) -> ErrorEvent {
        let code = match self {
            Unheard::NoSound => "audio_empty",
            Unheard::StillBusy => "audio_busy",
            Unheard::Failed(_) => CODE,
        };
        ErrorEvent {
            code: code.into(),
            message: self.told(says),
            speech_fallback: self.can_be_tried_again().then_some(true),
            tried: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;

    use super::*;

    #[test]
    fn the_app_hears_what_it_was_and_whether_it_can_try_by_itself() {
        let long = SpeechError::TooLong {
            service: "DeepSeek".into(),
            seconds: 130.2,
            limit: 120.0,
        };
        for (unheard, code, message, again) in [
            (Unheard::NoSound, "audio_empty", "No audio: hold the talk keys", None),
            (Unheard::StillBusy, "audio_busy", "Still transcribing, try again", None),
            (Unheard::Failed(long), CODE, "Too long (131 s). Say it in parts.", None),
            (
                Unheard::Failed(SpeechError::TimedOut),
                CODE,
                "Speech service timed out. Try again.",
                Some(true),
            ),
        ] {
            let event = unheard.event(&ENGLISH.hearing);
            assert_eq!((&*event.code, &*event.message), (code, message));
            assert_eq!(event.speech_fallback, again, "{message}");
        }
    }
}

//! What the user said, so that they can find out what the speech model made of
//! it: a sound for each phrase, and a line about it in a list. They are there
//! for some days, or until the user deletes them.

use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use dardo_kernel::phrases::Phrase;
use dardo_kernel::wav;
use serde::Serialize;

use crate::dated::Dated;
use crate::{Lately, Moment};

const DAYS: u32 = 7;
/// Of all sounds together, in bytes: almost six hours.
const MOST: u64 = 1_000_000_000;
/// Of a second, as the microphone gives it: 24,000 samples of two bytes.
const A_SECOND: u64 = 48_000;

const LIST: &str = "voice.jsonl";

#[derive(Clone)]
pub struct Recordings {
    sounds: Dated,
    list: Lately,
    most: u64,
    /// One change after the other, whoever has a copy of this.
    turn: Arc<Mutex<()>>,
}

#[derive(Serialize)]
struct Line<'a> {
    /// When they began, on the clock of this computer.
    at: &'a Moment,
    file: &'a str,
    heard: &'a str,
    /// Why nothing was.
    #[serde(skip_serializing_if = "Option::is_none")]
    failed: Option<String>,
    microphone: &'a str,
    /// How long the sound is.
    seconds: f64,
    /// Where the part of it begins that the speech model got.
    model_from: f64,
    /// How long the model took.
    ms: u64,
}

impl Recordings {
    pub fn in_folder(folder: PathBuf) -> Recordings {
        Recordings {
            list: Lately::new(folder.join(LIST), DAYS.into()),
            sounds: Dated::in_folder(folder, ".wav"),
            most: MOST,
            turn: Arc::default(),
        }
    }

    /// The answer is how much there is then. It takes its time: not on the
    /// thread that hears the user.
    pub fn keep(&self, phrase: &Phrase, now: SystemTime) -> io::Result<Duration> {
        let _turn = self.turn();
        let mut sound = vec![];
        wav::write(&mut sound, &[&*phrase.before, &*phrase.sound].concat(), phrase.rate);
        let (at, file) = self.sounds.add(phrase.began, &sound)?;
        let seconds = |samples: usize| (1000 * samples / phrase.rate as usize) as f64 / 1000.0;
        let line = Line {
            at: &at,
            file: &file,
            heard: phrase.words.as_deref().unwrap_or_default(),
            failed: phrase.words.as_ref().err().map(|why| why.reason()),
            microphone: &phrase.microphone,
            seconds: seconds(phrase.before.len() + phrase.sound.len()),
            model_from: seconds(phrase.before.len()),
            ms: phrase.took.as_millis() as u64,
        };
        self.list.add(&line)?;
        self.throw_away(now)
    }

    /// Those that are too old go. The answer is how much is left.
    pub fn tidy(&self, now: SystemTime) -> io::Result<Duration> {
        let _turn = self.turn();
        self.throw_away(now)
    }

    /// All of them.
    pub fn delete(&self) -> io::Result<()> {
        let _turn = self.turn();
        self.list.delete()?;
        self.sounds.delete_all()
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn throw_away(&self, now: SystemTime) -> io::Result<Duration> {
        let mut sounds = self.sounds.of_the_last(DAYS, now)?;
        let mut bytes: u64 = sounds.values().sum();
        while let Some(first) = sounds.first_entry()
            && bytes > self.most
        {
            self.sounds.delete(first.key())?;
            bytes -= first.remove();
        }
        match sounds.is_empty() {
            // Who has no recordings is not asked whether to delete them.
            true => self.list.delete()?,
            false => self.list.drop_the_old(&now.into())?,
        }
        // With the few bytes at the head of each: nobody counts so exactly.
        Ok(Duration::from_millis(1000 * bytes / A_SECOND))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::UNIX_EPOCH;

    use dardo_kernel::SpeechError;
    use serde_json::{Value, json};
    use tempfile::TempDir;

    use super::*;

    struct Home {
        home: TempDir,
        recordings: Recordings,
    }

    impl Home {
        fn new() -> Home {
            let home = tempfile::tempdir().unwrap();
            Home {
                recordings: Recordings::in_folder(home.path().join("voice")),
                home,
            }
        }

        fn at(&self, name: &str) -> PathBuf {
            self.home.path().join("voice").join(name)
        }

        fn names(&self) -> Vec<String> {
            let files = fs::read_dir(self.at("")).into_iter().flatten().flatten();
            let mut names: Vec<_> = files.map(|file| file.file_name().into_string().unwrap()).collect();
            names.sort();
            names
        }

        fn lines(&self) -> Vec<Value> {
            let list = fs::read_to_string(self.at(LIST)).unwrap_or_default();
            list.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
        }

        /// The words of those that are left.
        fn heard(&self) -> Vec<String> {
            let words = |line: &Value| line["heard"].as_str().unwrap().to_owned();
            self.lines().iter().map(words).collect()
        }

        /// The answer is how many seconds there are then.
        fn keep(&self, phrase: &Phrase) -> u64 {
            self.recordings.keep(phrase, phrase.began).unwrap().as_secs()
        }
    }

    /// Hours after a moment in December 2026.
    fn after(hours: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(1_797_951_840 + 3600 * hours) + Duration::from_millis(412)
    }

    fn file(began: SystemTime) -> String {
        let at = Moment::from(began).to_string();
        format!("{} {}.wav", &at[..10], at[11..23].replace(':', "."))
    }

    /// What is there of a recording while it is written.
    fn half(began: SystemTime) -> String {
        format!("{}.x7.tmp", file(began))
    }

    /// Two seconds, with one second before them.
    fn phrase(words: &str, began: SystemTime) -> Phrase {
        Phrase {
            began,
            before: vec![1; 24_000].into(),
            sound: vec![-2; 48_000].into(),
            rate: 24_000,
            words: Ok(words.into()),
            took: Duration::from_millis(132),
            microphone: "AirPods".into(),
        }
    }

    #[test]
    fn a_phrase_is_a_sound_and_a_line() {
        let home = Home::new();
        assert_eq!(home.keep(&phrase("tierra WhatsApp", after(0))), 3);
        let file = file(after(0));
        assert_eq!(home.names(), [&*file, LIST]);
        assert_eq!(
            home.lines(),
            [json!({
                "at": Moment::from(after(0)),
                "file": file,
                "heard": "tierra WhatsApp",
                "microphone": "AirPods",
                "seconds": 3.0,
                "model_from": 1.0,
                "ms": 132,
            })]
        );
        let sound = fs::read(home.at(&file)).unwrap();
        assert_eq!(
            (&sound[..4], &sound[24..28]),
            (&b"RIFF"[..], &24_000u32.to_le_bytes()[..])
        );
        let (before, heard) = sound[44..].split_at(48_000);
        assert!(before.chunks(2).all(|sample| sample == 1i16.to_le_bytes()));
        assert!(heard.len() == 96_000 && heard.chunks(2).all(|sample| sample == (-2i16).to_le_bytes()));
    }

    #[cfg(unix)]
    #[test]
    fn nobody_else_can_hear_or_read_them() {
        use std::os::unix::fs::PermissionsExt;
        let home = Home::new();
        home.keep(&phrase("one", after(0)));
        let mode = |name: &str| fs::metadata(home.at(name)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(""), 0o700);
        assert!(home.names().iter().all(|name| mode(name) == 0o600));
    }

    #[test]
    fn what_nobody_understood_is_kept_too() {
        let home = Home::new();
        home.keep(&phrase("", after(0)));
        let words = Err(SpeechError::TimedOut);
        // At the same moment, which cannot be.
        home.keep(&Phrase {
            words,
            ..phrase("", after(0))
        });
        let lines = home.lines();
        assert_eq!((&lines[0]["heard"], &lines[0]["failed"]), (&json!(""), &Value::Null));
        assert_eq!(
            (&lines[1]["heard"], &lines[1]["failed"]),
            (&json!(""), &json!("timed out"))
        );
        assert_eq!(home.names().len(), 3);
    }

    #[test]
    fn each_goes_after_seven_days() {
        let home = Home::new();
        for (words, hours) in [("one", 0), ("two", 5), ("three", 30)] {
            home.keep(&phrase(words, after(hours)));
        }
        let left = |hours, seconds| {
            let left = home.recordings.tidy(after(hours)).unwrap();
            assert_eq!(left.as_secs(), seconds);
            home.heard()
        };
        assert_eq!(left(7 * 24, 9), ["one", "two", "three"]);
        assert_eq!(left(7 * 24 + 1, 6), ["two", "three"]);
        // With the next phrase, too.
        assert_eq!(home.keep(&phrase("four", after(7 * 24 + 6))), 6);
        assert_eq!(home.heard(), ["three", "four"]);
        assert_eq!(left(30 * 24, 0), [""; 0]);
        assert_eq!(home.names(), [""; 0], "nor are the words left");
    }

    /// What was understood of them takes no room.
    #[test]
    fn the_oldest_sounds_go_when_they_are_too_many() {
        let mut home = Home::new();
        home.recordings.most = 2 * (44 + 3 * A_SECOND);
        for (hours, words) in ["one", "two", "three"].into_iter().enumerate() {
            home.keep(&phrase(words, after(hours as u64)));
        }
        let is_there = |line: &Value| home.at(line["file"].as_str().unwrap()).exists();
        let there: Vec<_> = home.lines().iter().map(is_there).collect();
        assert_eq!(there, [false, true, true]);
    }

    #[test]
    fn what_is_not_ours_stays_whatever_goes() {
        let mut home = Home::new();
        home.recordings.delete().unwrap();
        home.keep(&phrase("one", after(0)));
        fs::write(home.at(&half(after(0))), "RIFF").unwrap();
        home.recordings.delete().unwrap();
        assert!(!home.at("").exists());

        home.keep(&phrase("two", after(1)));
        // By name some of them come before every recording, and some after.
        let theirs = [
            "01 my song.wav",
            "2026-12-23.wav",
            "notes.tmp",
            "song.wav",
            "what I said.txt",
        ];
        for name in theirs {
            fs::write(home.at(name), "RIFF of somebody else").unwrap();
        }
        home.recordings.most = 0;
        assert_eq!(home.recordings.tidy(after(99 * 24)).unwrap(), Duration::ZERO);
        assert_eq!(home.names(), theirs);
        home.recordings.delete().unwrap();
        assert_eq!(home.names(), theirs);
    }

    #[test]
    fn what_a_crash_left_goes_and_what_the_user_took_does_not_count() {
        let home = Home::new();
        home.keep(&phrase("one", after(0)));
        home.keep(&phrase("two", after(1)));
        fs::remove_file(home.at(&home.names()[0])).unwrap();
        fs::write(home.at(&half(after(1))), "RIFF").unwrap();
        assert_eq!(home.recordings.tidy(after(2)).unwrap().as_secs(), 3);
        assert_eq!(home.names().len(), 2);
        fs::remove_file(home.at(&home.names()[0])).unwrap();
        assert!(home.recordings.tidy(after(3)).unwrap().is_zero());
        assert_eq!(home.names(), [""; 0], "no words stay that nobody can delete");
    }
}

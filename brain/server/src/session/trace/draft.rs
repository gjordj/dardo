//! What is known of an order while somebody works for it.

use std::mem::{replace, take};
use std::rc::Rc;

use dardo_data::{By, Did, End, Entry, MAX_SAID, Moment, began, counted, without_texts};
use dardo_kernel::redact::{names_a_secret, without_all_numbers, without_codes};
use dardo_lines::drawing::Shape;
use dardo_lines::{Command, Verb};
use dardo_planner::Ended;
use dardo_protocol::ev;
use dardo_text::text::len;

use super::came::{ACTION, Came, WORDS};
use super::told::Told;
use crate::session::asker::Asker;

/// What is known of it so far. It is over when this goes: somebody may still look
/// whether its last line changed something.
pub struct Draft {
    pub told: Rc<Told>,
    pub at: Moment,
    pub came: Came,
    pub said: String,
    /// What they had said before that, when the two are one order, and the words
    /// of this one alone.
    pub along: Option<(String, String)>,
    /// They may have said a password.
    pub is_secret: bool,
    /// Something of it went into a field for a card or for a code.
    pub has_a_code: bool,
    pub by: By,
    /// The other program that asked. `None`: they did.
    pub asker: Option<Asker>,
    pub app: Option<String>,
    pub did: Vec<Did>,
    /// The lines as they were written, for no longer than the order takes.
    pub written: Vec<String>,
    /// The next one, when it names something by its words.
    pub names: Option<String>,
    /// The last of them that the app did.
    pub last: Option<usize>,
    /// `None`: nobody said it yet.
    pub ended: Option<End>,
    pub why: Option<String>,
}

/// One order in the words of both, unless they are so many that somebody only
/// talks in the room.
fn both(before: &str, more: &str) -> String {
    let all = format!("{before} {more}");
    if len(&all) <= MAX_SAID { all } else { more.into() }
}

/// Its words are.
fn is_for_the_user(cmd: &Command) -> bool {
    match &cmd.verb {
        Verb::Say(_) | Verb::Done(_) => true,
        Verb::Draw(drawing) => drawing.shape == Shape::Answer,
        _ => false,
    }
}

impl Draft {
    pub fn says(&mut self, words: &str, now: f64) {
        self.said = words.into();
        self.came.marks(WORDS, now);
        self.goes_on();
    }

    pub fn takes_along(&mut self, before: &str) {
        let all = both(before, &self.said);
        self.along = Some((before.into(), replace(&mut self.said, all)));
        self.goes_on();
    }

    pub fn is_alone(&mut self) -> Option<String> {
        let (before, alone) = self.along.take()?;
        self.said = alone;
        self.goes_on();
        Some(before)
    }

    pub fn hides_words(&mut self) {
        if !replace(&mut self.is_secret, true) {
            self.goes_on();
        }
    }

    pub fn hides_numbers(&mut self) {
        if !replace(&mut self.has_a_code, true) {
            self.goes_on();
        }
    }

    /// Tells the app, unless nobody knows yet what they said.
    pub fn goes_on(&self) {
        if let Some(wire) = self.told.wire.as_ref().filter(|_| !self.said.is_empty()) {
            wire.tell(ev::ORDER_BEGAN, &began(&self.at, &self.words(), self.who()));
        }
    }

    fn who(&self) -> Option<&str> {
        self.asker.as_ref().map(|asker| &*asker.name)
    }

    pub fn tells(&self, words: &str) {
        if let Some(asker) = &self.asker {
            asker.says(words);
        }
    }

    /// Theirs, for whoever shows or keeps them.
    fn words(&self) -> String {
        match () {
            () if self.is_secret => counted(&self.said),
            () if self.has_a_code => without_all_numbers(&self.said),
            () => without_codes(&self.said),
        }
    }

    /// A line had its turn.
    pub fn does(&mut self, cmd: &Command, line: &Ended, now: f64) {
        let at = line.posted.map_or(now, |posted| posted.at);
        let ms = self.came.until(at);
        if line.posted.is_some() {
            self.last = Some(self.did.len());
            if cmd.acts() {
                self.came.marks(ACTION, at);
            }
        }
        let did = match line.ran() {
            true => Did::ran(&line.line, line.on.as_deref(), ms),
            false => Did::did_not_run(&line.line, &line.how.to_string(), ms),
        };
        let names = self.names.take();
        self.adds(&line.line, did.written_as(names.as_deref()));
        if line.ran() && is_for_the_user(cmd) {
            self.tells(cmd.text());
        }
    }

    pub fn adds(&mut self, written: &str, did: Did) {
        if let Some(asker) = &self.asker {
            asker.did(&did);
        }
        self.written.push(written.into());
        self.did.push(did);
    }

    /// The last one to say it is right, but a stop stays one, and a failure is
    /// none that went well. The answer is whether this one counts.
    pub fn ends(&mut self, how: End) -> bool {
        let weight = |end: End| (end.is_stop(), end == End::Failed);
        let counts = self
            .ended
            .is_none_or(|before| !before.is_stop() && weight(how) >= weight(before));
        if counts {
            // What it had asked is no reason for that.
            self.why.take_if(|_| self.ended == Some(End::Asked));
            self.ended = Some(how);
        }
        counts
    }

    pub fn ends_asking(&mut self, question: &str) {
        if self.ends(End::Asked) {
            self.why = Some(question.into());
        }
    }

    /// Who says only the start of the reason that is there adds nothing to it.
    pub fn fails(&mut self, why: &str) {
        let counts = self.ends(End::Failed);
        let is_known = self.why.as_ref().is_some_and(|known| known.starts_with(why));
        if counts && !is_known {
            self.why = Some(why.into());
        }
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        // Where somebody signs in is nothing to keep a picture of.
        if self.is_secret || names_a_secret(&self.said) || self.words() != self.said {
            self.told.shows_nothing();
        }
        let entry = Entry {
            at: self.at.clone(),
            said: self.words(),
            by: self.by,
            who: self.who().map(str::to_owned),
            app: self.app.take(),
            did: take(&mut self.did),
            ended: self.ended.unwrap_or(End::Stopped),
            why: self.why.take().map(|why| without_texts(&why, &self.written)),
            ms: self.came.ms,
            talk_ms: self.came.talk.as_ref().and_then(|talk| talk.ms),
            changed: self.came.talk.as_ref().and_then(|talk| talk.changed),
        };
        // Another program does not wait for pictures.
        if let Some(asker) = &self.asker {
            asker.over(&entry);
        }
        self.told.is_over(entry);
    }
}

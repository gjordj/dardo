//! The user, as far as the microphone tells: what they say, to what, and what they
//! want with it.

use std::mem::{replace, take};
use std::rc::Rc;

use dardo_gate::{Matter, Question, is_an_answer, to_pay};
use dardo_kernel::SpeechError;
use dardo_speech::{is_mute, is_stop, may_be_for_dardo};
use dardo_text::answers::ToSay;
use dardo_text::text::lower;
use dardo_text::tongue::Tongue;

use crate::desk::{Desk, NOT_UNDERSTOOD, News, Note};

/// What the user asks for. It may take them more than one breath: until something
/// came of it, what they say next is a part of it.
pub struct Request {
    pub words: String,
    /// It is about what was under way, or was asked.
    pub goes_on: bool,
    /// They began it while the model was at work: what it is told then.
    pub interrupted: Option<&'static str>,
}

pub struct User {
    desk: Rc<dyn Desk>,
    pub talking: bool,
    /// They said something, or only made a noise, and nobody is through with
    /// that.
    waits: bool,
    /// Until now; they may go on.
    said: Result<String, SpeechError>,
    /// What they want with it, when it is a shortcut of theirs.
    means: Option<String>,
    /// They had finished, and began to talk again before anything came of it.
    pub unanswered: Option<Request>,
    /// They began to talk while the model was at work: what it is told then.
    pub interrupted: Option<&'static str>,
    /// What they said is about what was under way, or was asked.
    goes_on: bool,
    /// All that they said is an order to stop.
    pub stops: bool,
    /// The line that waited for them when they began to talk.
    pub asked: Option<Question>,
    /// What they said, or only a noise, is for that line and not for the model.
    answer: Option<String>,
}

impl User {
    pub fn new(desk: Rc<dyn Desk>) -> User {
        User {
            desk,
            talking: false,
            waits: false,
            said: Ok(String::new()),
            means: None,
            unanswered: None,
            interrupted: None,
            goes_on: false,
            stops: false,
            asked: None,
            answer: None,
        }
    }

    /// `goes_on`: about what is under way, or was asked.
    pub fn talks(&mut self, goes_on: bool) {
        if !replace(&mut self.talking, true) {
            self.waits = true;
            let asked = self.desk.question().or_else(|| self.desk.just_done());
            (self.said, self.means, self.asked) = (Ok(String::new()), None, asked);
            self.stops = false;
            if !goes_on {
                self.desk.begins();
            }
            self.desk.tell(News::Talking(true));
        }
    }

    /// They began to talk when something waited that only they can do, or a moment later. There
    /// can be more to it than that it is done: "ya está, pero no lo envíes".
    pub fn is_at_theirs(&self) -> bool {
        self.asked.as_ref().is_some_and(|line| line.matter == Matter::Theirs)
    }

    /// It is for the model, and answers no question about a line. `goes_on`: it is
    /// about what is under way, or was asked. `may_say_for_whom`: so "para Dardo" is
    /// no stop.
    pub fn pauses(&mut self, said: Result<String, SpeechError>, goes_on: bool, may_say_for_whom: bool) {
        let means = said.as_ref().ok().and_then(|words| self.desk.means(words));
        (self.said, self.means, self.answer) = (said, means, None);
        self.goes_on = goes_on;
        let words = self.words();
        self.stops = is_stop(words) && !(may_say_for_whom && may_be_for_dardo(words));
        self.show_words(false);
    }

    /// `tongue`: what they are told in.
    pub fn finishes(&mut self, tongue: Tongue) {
        (self.talking, self.interrupted) = (false, None);
        self.desk.tell(News::Talking(false));
        let (asked, answer) = (self.asked.take(), self.answer.take());
        if let Some(words) = answer {
            // As it was when they said that: a yes that it cannot be sure of makes it ask
            // again by itself.
            let line = self.desk.question();
            self.desk.answer(&words, asked.as_ref());
            if !words.is_empty() {
                let is_there = |line: &Question| self.desk.question().is_some_and(|now| now.is_same(line));
                let still_waits = line.filter(|line| asked.is_some_and(|asked| asked.is_same(line)) && is_there(line));
                let again = still_waits.and_then(|line| not_that(&line, &words, tongue));
                self.desk.tell(News::Answered(words));
                if let Some(again) = again {
                    self.desk.tell(News::NotThat(again));
                }
            }
            return;
        }
        self.show_words(true);
        if let Err(problem) = &self.said {
            let problem = problem.to_string();
            self.desk.note(Note::NotHeard(&problem));
            self.desk.tell(News::Says(problem));
        }
        // What the model hears is no yes to the line of a job, so it does not go
        // by itself any more. A stop ends all.
        let goes = self.desk.question().is_some_and(|line| line.by_itself);
        if goes && !self.stops {
            let words = self.said.as_ref().map_or(NOT_UNDERSTOOD, |_| self.words());
            self.desk.answer(words, None);
        }
    }

    /// What they said so far is for nobody.
    pub fn takes_back(&mut self, tongue: Tongue) {
        (self.said, self.means, self.answer) = (Ok(String::new()), None, None);
        self.stops = false;
        if self.talking {
            self.finishes(tongue);
        }
    }

    /// Nothing is under way any more.
    pub fn rests(&mut self) {
        if !self.talking && take(&mut self.waits) {
            self.desk.tell(News::Through);
        }
    }

    /// What they want, in words: a shortcut is what it stands for.
    pub fn words(&self) -> &str {
        let said = self.said.as_deref().unwrap_or_default();
        self.means.as_deref().unwrap_or(said)
    }

    /// The one that they said, and what it stands for.
    pub fn shortcut(&self) -> Option<(&str, &str)> {
        self.said.as_deref().ok().zip(self.means.as_deref())
    }

    /// All that they ask for, as far as anybody knows.
    pub fn request(&self) -> Request {
        match &self.unanswered {
            None => Request {
                words: self.words().into(),
                goes_on: self.goes_on,
                interrupted: self.interrupted,
            },
            Some(first) => Request {
                words: format!("{} {}", first.words, self.words()).trim_end().into(),
                ..*first
            },
        }
    }

    fn show_words(&self, complete: bool) {
        let words = self.said.clone().unwrap_or_default();
        if !words.is_empty() {
            self.desk.tell(News::Heard {
                words,
                means: self.means.clone(),
                complete,
                goes_on: self.goes_on,
                stops: self.stops,
            });
        }
    }

    /// Whether that may be all they say to what they were asked. A cough is no
    /// answer, and takes nothing back. Nor does a word that was not understood:
    /// "sí" alone can come out as "Step.".
    pub fn answers(&mut self, said: &Result<String, SpeechError>, is_answer: impl Fn(&str) -> bool) -> bool {
        let is_lost = |words: &str| {
            let waits = self.asked.as_ref().is_some_and(|line| may_be_to(line, words));
            waits && is_a_word_for_nobody(words) && self.desk.order(words).is_none()
        };
        let says = said.as_ref().ok();
        let says = says.map(|words| self.desk.means(words).unwrap_or_else(|| words.clone()));
        let says = says.filter(|words| words.is_empty() || is_answer(words) || is_lost(words));
        self.answer = says.filter(|_| self.asked.is_some());
        self.answer.is_some()
    }
}

/// One alone that answers nothing and asks for nothing.
fn is_a_word_for_nobody(words: &str) -> bool {
    let is_one = words.split_whitespace().nth(1).is_none() && !words.contains(char::is_numeric);
    is_one && !is_an_answer(words) && !is_stop(words) && !is_mute(words)
}

/// Whether one word that nobody understood may have been an answer to that. A list of
/// messages waits while they do something else, and "how many?" is a question.
fn may_be_to(line: &Question, words: &str) -> bool {
    match line.matter {
        Matter::Messages { talked_since } => !talked_since && !words.contains('?'),
        Matter::Line | Matter::Money | Matter::Theirs => !line.by_itself,
    }
}

/// What the `line` asks still waits after that. `None`: whoever said yes and not to what
/// reads in the question itself what to say, and what goes by itself needs nothing.
fn not_that(line: &Question, words: &str, tongue: Tongue) -> Option<String> {
    let is_money = line.matter == Matter::Money;
    if line.says_too_little(words) || is_money && line.by_itself {
        return None;
    }
    let heard = tongue.quote(words.trim_matches(|c: char| !c.is_alphanumeric()));
    let &ToSay {
        yes, no, done, leave, ..
    } = tongue.to_say();
    let or = |yes: &str, no: &str| {
        let no = lower(no);
        tongue.pick([format!("{yes} or {no}?"), format!("¿{yes} o {no}?")])
    };
    let which = match line.matter {
        Matter::Money => to_pay(tongue),
        Matter::Theirs => or(done, leave),
        Matter::Line | Matter::Messages { .. } => or(yes, no),
    };
    Some(format!("{} {heard}. {which}", tongue.pick(["I heard", "He oído"])))
}

//! What was said and done so far, as the model is told it.
//!
//! A model that remembers is told what is new. One that has just started,
//! because the last one was let go, is told all of it.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt::Display;
use std::mem::take;
use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::model::{Message, Role};
use dardo_text::tongue::Tongue;
use tokio::time::Instant;

const KEPT: usize = 24;
/// What was before counts for so long: after that it is about something else.
pub const PAST_LASTS: Duration = Duration::from_mins(30);
/// What the model is told of the time between two conversations.
const PAUSED: &str = "[Dardo note] Then the conversation was off for a while. The screen may be another one by now, \
                      and what you had delegated may have ended. What they say next may be about all that or about \
                      something else: do what they ask for now.";
/// Nothing runs before they have finished, a first step that the model was told
/// of neither.
const CORRECTION: &str = "[Dardo note] The user was still talking: what you were told last was only the start, and \
                          nothing has run for it. This is all of it.";
/// The model never answered to that.
pub const LATE: &str = "[Dardo note] You did not answer to what you were told last, and nothing has run for it. This \
                        is all of it.";

/// Before the words of the user.
pub const SAID: &str = "[the user said]";

/// So that the model says and writes nothing in the other language, not in a
/// list either. It goes after these words, which are the first that the model
/// reads of theirs.
pub fn they_speak(words: &str, tongue: Tongue) -> String {
    let language = tongue.of_the_first(words);
    language.map_or(String::new(), |language| format!("\n[they speak {language}]"))
}

#[derive(Debug, Default)]
pub struct History {
    messages: VecDeque<Message>,
    /// So many of the last ones are new to the model.
    new: usize,
    /// Where that begins which it was asked last.
    asked: usize,
    /// So many of the last ones stand only if the user had finished talking.
    supposed: Option<usize>,
    /// The model was told something that does not stand as it was. What it is
    /// told of that.
    misled: Option<&'static str>,
    /// They asked for something, and the model cannot be told now. Nothing is
    /// forgotten until it is.
    pub waits: bool,
    /// The last words of the model were a question, so what the user says next is
    /// for it.
    pub asks: bool,
}

/// Where a conversation leaves what was said and done in it, for the one after
/// it.
#[derive(Clone, Default)]
pub struct Past(Rc<RefCell<Option<(Instant, History)>>>);

impl Past {
    pub fn forget(&self) {
        self.0.take();
    }

    pub(crate) fn leave(&self, history: History) {
        self.0.replace(Some((Instant::now(), history)));
    }

    /// What there is to go on from.
    pub(crate) fn take(&self) -> History {
        let left = self.0.take().filter(|(at, _)| at.elapsed() <= PAST_LASTS);
        let mut history = left.map(|(_, history)| history).unwrap_or_default();
        if !history.messages.is_empty() {
            history.tell(PAUSED);
        }
        history
    }
}

impl History {
    /// Something for the model to read: words of the user, what came of its
    /// commands, a note.
    pub fn tell(&mut self, news: impl Into<String>) {
        self.add(Role::User, news.into());
        self.new += 1;
    }

    /// What nobody said, and the model has to know.
    pub fn note(&mut self, what: impl Display) {
        self.tell(format!("[Dardo note] {what}"));
    }

    /// `tongue`: what they are told things in.
    pub fn hears(&mut self, words: &str, tongue: Tongue) {
        let is_first = !self.messages.iter().any(|message| message.content.contains(SAID));
        let speak = if is_first {
            they_speak(words, tongue)
        } else {
            String::new()
        };
        self.tell(format!("{SAID} {words}{speak}"));
    }

    /// What the model answered to all it was told.
    pub fn wrote(&mut self, reply: &str) {
        debug_assert_eq!(self.new, 0, "it answers what it has read");
        self.add(Role::Assistant, reply.trim().to_owned());
    }

    fn add(&mut self, role: Role, text: String) {
        self.messages.push_back(Message::new(role, text));
        self.supposed = self.supposed.map(|n| n + 1);
        if !self.waits {
            let old = self.messages.len().saturating_sub(KEPT);
            self.messages.drain(..old);
            self.asked = self.asked.saturating_sub(old);
        }
    }

    /// What is added from now on stands only if the user had finished talking.
    pub fn suppose(&mut self) {
        self.supposed = Some(0);
    }

    /// They had.
    pub fn settle(&mut self) {
        self.supposed = None;
    }

    /// They had not.
    pub fn take_back(&mut self) {
        let wrong = self.supposed.take().unwrap_or(0);
        if wrong > self.new {
            self.misled = Some(CORRECTION);
        }
        self.new = self.new.saturating_sub(wrong);
        self.messages.truncate(self.messages.len().saturating_sub(wrong));
    }

    /// The model did not answer to that. It waits until it can be told again.
    pub fn is_late(&mut self) {
        self.new = self.messages.len().saturating_sub(self.asked);
        (self.misled, self.waits) = (Some(LATE), true);
    }

    /// The model does not answer to that. While it stands in the conversation it
    /// would answer to nothing else.
    pub fn forget(&mut self) {
        self.messages.truncate(self.asked);
        self.new = 0;
    }

    /// What to tell the model now. `all`: it remembers nothing.
    pub fn next_message(&mut self, all: bool) -> String {
        let new = take(&mut self.new);
        (self.asked, self.waits) = (self.messages.len().saturating_sub(new), false);
        if all {
            self.misled = None;
            return self.whole();
        }
        // It comes with the words that set it right.
        let misled = if new > 0 { self.misled.take() } else { None };
        let new = self.messages.iter().rev().take(new).rev().map(|m| m.content.as_str());
        misled.into_iter().chain(new).collect::<Vec<_>>().join("\n\n")
    }

    fn whole(&self) -> String {
        if self.messages.len() < 2 {
            return self.messages.iter().map(|m| m.content.as_str()).collect();
        }
        let messages = self
            .messages
            .iter()
            .map(|m| format!("\n\n[{}]\n{}", m.role.as_str(), m.content));
        format!("Earlier in this conversation:{}", messages.collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_their_first_words_it_says_what_they_speak_and_once() {
        let mut history = History::default();
        history.note("A file is open.");
        history.hears("Slack.", Tongue::Spanish);
        assert_eq!(
            history.next_message(false),
            "[Dardo note] A file is open.\n\n[the user said] Slack.\n[they speak Spanish]"
        );
        history.wrote("DONE");
        history.hears("Safari.", Tongue::Spanish);
        assert_eq!(history.next_message(false), "[the user said] Safari.");
    }

    #[test]
    fn a_model_that_remembers_hears_only_what_is_new() {
        let mut history = History::default();
        assert_eq!(history.next_message(true), "");
        history.tell("open Slack");
        assert_eq!(history.next_message(true), "open Slack");
        history.wrote("press tab\n");
        history.tell("it is open");
        history.tell("now close it");
        assert_eq!(history.next_message(false), "it is open\n\nnow close it");
        assert_eq!(history.next_message(false), "");
        assert_eq!(
            history.next_message(true),
            "Earlier in this conversation:\n\n[user]\nopen Slack\n\n[assistant]\npress tab\n\n[user]\nit is \
             open\n\n[user]\nnow close it"
        );
    }

    #[test]
    fn words_that_were_only_the_start_are_taken_back() {
        let mut history = History::default();
        history.tell("hello");
        // The model never heard them: nothing to correct.
        history.suppose();
        history.tell("open");
        history.take_back();
        assert_eq!(history.next_message(false), "hello");
        history.wrote("Hi");
        // It heard them, and answered.
        history.suppose();
        history.tell("open the");
        assert_eq!(history.next_message(false), "open the");
        history.wrote("LOOK");
        history.take_back();
        assert_eq!(history.next_message(false), "", "they still talk");
        history.suppose();
        history.tell("open the mail");
        history.settle();
        history.take_back();
        assert_eq!(history.next_message(false), format!("{CORRECTION}\n\nopen the mail"));
        assert_eq!(history.next_message(false), "", "it is told once");
        // One that starts now hears it as it was.
        assert!(
            history
                .next_message(true)
                .ends_with("[assistant]\nHi\n\n[user]\nopen the mail")
        );
    }

    #[test]
    fn what_the_model_never_answered_is_told_again() {
        let mut history = History::default();
        history.tell("hello");
        assert_eq!(history.next_message(false), "hello");
        history.wrote("Hi");
        history.tell("open the mail");
        history.tell("what came of it");
        history.next_message(false);
        history.is_late();
        assert!(history.waits);
        history.tell("louder");
        let all = "open the mail\n\nwhat came of it\n\nlouder";
        assert_eq!(history.next_message(false), format!("{LATE}\n\n{all}"));
        assert!(!history.waits);
        // Again, and by then the model remembers nothing.
        history.is_late();
        let whole = history.next_message(true);
        assert!(
            whole.ends_with("[user]\nopen the mail\n\n[user]\nwhat came of it\n\n[user]\nlouder"),
            "{whole}"
        );
        assert_eq!(history.next_message(false), "");
    }

    /// With that in its conversation the model would refuse what follows, too.
    #[test]
    fn what_it_refused_to_answer_is_forgotten() {
        let mut history = History::default();
        history.tell("hello");
        history.next_message(true);
        history.wrote("Hi");
        for _ in 0..2 {
            history.tell("[a note]");
            history.tell("what nobody should ask");
            history.next_message(false);
            history.wrote("It beg");
            history.tell("[what came of your commands]");
            history.forget();
            assert_eq!(history.next_message(false), "");
        }
        history.tell("open the mail");
        assert_eq!(
            history.next_message(true),
            "Earlier in this conversation:\n\n[user]\nhello\n\n[assistant]\nHi\n\n[user]\nopen the mail"
        );
        // The oldest go meanwhile.
        for _ in 0..KEPT {
            history.wrote("Hi");
        }
        history.forget();
        history.tell("louder");
        assert_eq!(history.next_message(true), "louder");
    }

    #[test]
    fn keeps_the_last_messages() {
        let mut history = History::default();
        for i in 0..KEPT + 5 {
            history.tell(format!("message {i}"));
        }
        assert!(history.next_message(false).starts_with("message 5\n\nmessage 6"));
        assert!(!history.next_message(true).contains("message 4\n"));
    }

    #[test]
    fn forgets_nothing_that_the_model_waits_for() {
        let mut history = History::default();
        history.tell("open the mail");
        history.waits = true;
        for i in 0..5 * KEPT {
            history.tell(format!("message {i}"));
        }
        assert!(history.next_message(false).starts_with("open the mail\n\nmessage 0\n"));
        history.wrote("press tab");
        assert!(!history.next_message(true).contains("open the mail"), "it was told");
    }
}

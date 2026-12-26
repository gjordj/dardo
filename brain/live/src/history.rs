//! What was said and done so far, as the model is told it.
//!
//! A model that remembers is told what is new. One that has just started,
//! because the last one was let go, is told the last of it whole, and of what was
//! before that only what was said.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fmt::Display;
use std::mem::{replace, take};
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::is_yes_or_no;
use dardo_kernel::model::{Message, Role};
use dardo_language::Texts;
use dardo_text::text::{len, on_one_line, prefix};
use dardo_text::tongue::Tongue;
use tokio::time::Instant;

use crate::desk::Since;
use crate::plan::BrokenOff;
use crate::request::only_goes_on;

/// So much of the last messages stays whole, in characters, and always what the
/// model has not answered to.
const KEPT: usize = 12_000;
/// One that is longer counts as this much, and is cut to it once it was told. Else
/// no other would stay.
const LONGEST: usize = 5_000;
/// Of all that was said before those, and of each time, in characters.
const SAID_BEFORE: usize = 8_000;
const LINE: usize = 200;
/// A model that remembers is told so many of the new ones, and more only when it
/// could not be reached.
const NEWS: usize = 24;
/// What it is told of what was said before.
const BEFORE: &str = "What was said longer ago in this conversation, cut to a line each time. It is over, so do none \
                      of it again by yourself, but what they say now can be about it.";
/// What was before counts for so long: after that it is about something else.
pub const PAST_LASTS: Duration = Duration::from_mins(30);
/// A list of theirs waits longer: a limit of the model can last for hours, and a night can
/// come before they go on.
pub const LIST_LASTS: Duration = Duration::from_hours(24);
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

#[derive(Debug)]
struct Told {
    message: Message,
    /// What the user said there, or was told, on one line. It stays when the rest is
    /// forgotten.
    said: String,
}

impl Told {
    fn size(&self) -> usize {
        len(&self.message.content).min(LONGEST)
    }
}

#[derive(Debug, Default)]
pub struct History {
    /// The last ones.
    messages: VecDeque<Told>,
    /// So many were before them. A place below counts from the first of those.
    gone: usize,
    /// What was said in those, the oldest first.
    said: VecDeque<String>,
    /// Where that begins which is new to the model.
    new: usize,
    /// Where that begins which it was asked last.
    asked: usize,
    /// What is there from here on stands only if the user had finished talking.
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
pub struct Past(Rc<Before>);

#[derive(Default)]
struct Before {
    talk: RefCell<Option<(Instant, History)>>,
    /// The last procedure that was not done to its end.
    list: RefCell<Option<Left>>,
}

/// A list that nobody is at.
struct Left {
    list: BrokenOff,
    since: Instant,
    /// They have asked for nothing else since then.
    is_last: bool,
}

impl Past {
    pub fn forget(&self) {
        self.0.talk.take();
        self.0.list.take();
    }

    pub(crate) fn leave(&self, history: History) {
        self.0.talk.replace(Some((Instant::now(), history)));
    }

    /// In place of the one that was left before. `is_last`: they want nothing else now.
    pub(crate) fn leave_list(&self, list: BrokenOff, is_last: bool) {
        let since = Instant::now();
        self.0.list.replace(Some(Left { list, since, is_last }));
    }

    pub(crate) fn list(&self) -> Option<BrokenOff> {
        let left = self.0.list.borrow();
        let left = left.as_ref().filter(|left| left.since.elapsed() <= LIST_LASTS)?;
        Some(left.list.clone())
    }

    /// It was left not long ago: they still know what was on it.
    pub(crate) fn is_fresh(&self) -> bool {
        let left = self.0.list.borrow();
        left.as_ref().is_some_and(|left| left.since.elapsed() <= PAST_LASTS)
    }

    /// The same list. What they ask for now can be a change of its messages.
    pub(crate) fn fresh_list(&self) -> Option<BrokenOff> {
        self.list().filter(|_| self.is_fresh())
    }

    /// Another list begins, with a message for each of these. See [`BrokenOff::gives_way_to`]: who
    /// of the others had none yet, when somebody is on both.
    pub(crate) fn gives_way_to(&self, readers: &[String]) -> Vec<String> {
        let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
        let mut left = self.0.list.borrow_mut();
        let have_none = left.as_mut().and_then(|left| left.list.gives_way_to(&readers));
        // Nothing is left that anybody could go on with.
        left.take_if(|left| have_none.is_some() && left.list.plan.is_over());
        have_none.unwrap_or_default()
    }

    /// What they are told of a list that was broken off since `then`. `None`: none was.
    pub fn left_since(&self, then: Instant, texts: &Texts) -> Option<String> {
        let is_new = self.0.list.borrow().as_ref().is_some_and(|left| left.since >= then);
        let list = self.list().filter(|_| is_new)?;
        Some(list.told(texts))
    }

    /// Somebody is at it again.
    pub(crate) fn take_list(&self) {
        self.0.list.take();
    }

    /// They say this now, to whomever.
    pub fn hears(&self, words: &str) {
        let mut left = self.0.list.borrow_mut();
        if let Some(left) = left.as_mut().filter(|_| !words.trim().is_empty()) {
            left.is_last &= is_yes_or_no(words);
            left.list.since += &format!("\n{words}");
            // These may only be the rest of what they said before.
            let since = Since {
                said: left.list.since.clone(),
                ..Since::default()
            };
            left.list.hears(&since);
        }
    }

    /// These words can only be about that list: "sigue", and there was nothing else since.
    pub(crate) fn goes_on_with(&self, words: &str) -> bool {
        let is_last = self.0.list.borrow().as_ref().is_some_and(|left| left.is_last);
        is_last && self.list().is_some_and(|list| !list.plan.is_over()) && only_goes_on(words)
    }

    /// What there is to go on from.
    pub(crate) fn take(&self) -> History {
        let left = self.0.talk.take().filter(|(at, _)| at.elapsed() <= PAST_LASTS);
        let mut history = left.map(|(_, history)| history).unwrap_or_default();
        if !(history.messages.is_empty() && history.said.is_empty()) {
            history.tell(PAUSED);
        }
        history
    }
}

impl History {
    /// Something for the model to read: words of the user, what came of its
    /// commands, a note.
    pub fn tell(&mut self, news: impl Into<String>) {
        let news = news.into();
        let words = news.strip_prefix(SAID).and_then(|words| words.lines().next());
        let said = words.map_or(String::new(), |words| on_a_line("They said", words));
        self.add(Role::User, news, said);
    }

    /// What nobody said, and the model has to know.
    pub fn note(&mut self, what: impl Display) {
        self.tell(format!("[Dardo note] {what}"));
    }

    /// `tongue`: what they are told things in.
    pub fn hears(&mut self, words: &str, tongue: Tongue) {
        let has_words = |told: &Told| told.message.content.contains(SAID);
        let is_first = self.said.is_empty() && !self.messages.iter().any(has_words);
        let speak = if is_first {
            they_speak(words, tongue)
        } else {
            String::new()
        };
        self.tell(format!("{SAID} {words}{speak}"));
    }

    /// What the model answered to all it was told.
    pub fn wrote(&mut self, reply: &str) {
        debug_assert_eq!(self.new, self.end(), "it answers what it has read");
        self.add(Role::Assistant, reply.trim().to_owned(), String::new());
        self.new = self.end();
    }

    /// The user was told these words of its last reply.
    pub fn told_them(&mut self, words: &str) {
        let is_reply = |told: &&mut Told| told.message.role == Role::Assistant;
        if let Some(reply) = self.messages.iter_mut().rfind(is_reply)
            && !words.is_empty()
        {
            reply.said = on_a_line("You said", words);
        }
    }

    fn add(&mut self, role: Role, text: String, said: String) {
        let message = Message::new(role, text);
        self.messages.push_back(Told { message, said });
        if !self.waits {
            self.make_room();
        }
    }

    /// The oldest go, and what was said in them stays longer.
    fn make_room(&mut self) {
        let mut size: usize = self.messages.iter().map(Told::size).sum();
        // Also what is new, when the model was not asked for that long.
        while size > KEPT
            && (self.gone < self.asked || self.messages.len() > NEWS)
            && let Some(oldest) = self.messages.pop_front()
        {
            size -= oldest.size();
            self.gone += 1;
            self.said.extend(Some(oldest.said).filter(|said| !said.is_empty()));
        }
        let mut size: usize = self.said.iter().map(|said| len(said)).sum();
        while size > SAID_BEFORE
            && let Some(oldest) = self.said.pop_front()
        {
            size -= len(&oldest);
        }
    }

    /// The place of the next one.
    fn end(&self) -> usize {
        self.gone + self.messages.len()
    }

    /// What is added from now on stands only if the user had finished talking.
    pub fn suppose(&mut self) {
        self.supposed = Some(self.end());
    }

    /// They had.
    pub fn settle(&mut self) {
        self.supposed = None;
    }

    /// They had not.
    pub fn take_back(&mut self) {
        let Some(wrong) = self.supposed.take() else {
            return;
        };
        if wrong < self.new {
            self.misled = Some(CORRECTION);
        }
        self.drop_from(wrong);
    }

    /// The model did not answer to that. It waits until it can be told again.
    pub fn is_late(&mut self) {
        self.new = self.asked;
        (self.misled, self.waits) = (Some(LATE), true);
    }

    /// The model does not answer to that. While it stands in the conversation it
    /// would answer to nothing else.
    pub fn forget(&mut self) {
        self.drop_from(self.asked);
    }

    fn drop_from(&mut self, place: usize) {
        self.messages.truncate(place.saturating_sub(self.gone));
        (self.new, self.asked) = (self.new.min(place), self.asked.min(place));
    }

    /// What to tell the model now. `all`: it remembers nothing.
    pub fn next_message(&mut self, all: bool) -> String {
        let end = self.end();
        self.asked = replace(&mut self.new, end);
        let most = if take(&mut self.waits) { usize::MAX } else { NEWS };
        if all {
            self.misled = None;
            return self.whole();
        }
        let new = end - self.asked.max(self.gone);
        // It comes with the words that set it right.
        let misled = if new > 0 { self.misled.take() } else { None };
        let new = self.messages.iter().rev().take(new.min(most)).rev();
        let new = new.map(|told| told.message.content.as_str());
        misled.into_iter().chain(new).collect::<Vec<_>>().join("\n\n")
    }

    fn whole(&self) -> String {
        if self.messages.len() < 2 && self.said.is_empty() {
            return self.messages.iter().map(|told| told.message.content.as_str()).collect();
        }
        let said: String = self.said.iter().map(|said| format!("\n{said}")).collect();
        let before = match self.said.is_empty() {
            true => said,
            false => format!("{BEFORE}{said}\n\n"),
        };
        let messages = (self.gone..).zip(&self.messages).map(|(place, Told { message, .. })| {
            let most = if place < self.asked { LONGEST } else { usize::MAX };
            format!("\n\n[{}]\n{}", message.role.as_str(), prefix(&message.content, most))
        });
        format!("{before}Earlier in this conversation:{}", messages.collect::<String>())
    }
}

/// `who`: said that.
fn on_a_line(who: &str, words: &str) -> String {
    on_one_line(&format!("{who}: {words}"), LINE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_their_first_words_it_says_what_they_speak_and_once() {
        let mut history = History::default();
        history.note("A file is open.");
        history.hears("Slack.", Tongue::SPANISH);
        assert_eq!(
            history.next_message(false),
            "[Dardo note] A file is open.\n\n[the user said] Slack.\n[they speak Spanish]"
        );
        history.wrote("DONE");
        history.hears("Safari.", Tongue::SPANISH);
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
        for _ in 0..3 {
            history.wrote(&"x".repeat(LONGEST));
        }
        history.forget();
        history.tell("louder");
        assert_eq!(history.next_message(true), "louder");
    }

    /// A thousand characters.
    fn message(n: usize) -> String {
        format!("message {n:02} {}", "x".repeat(989))
    }

    #[test]
    fn keeps_the_last_messages() {
        let mut history = History::default();
        for n in 0..20 {
            history.tell(message(n));
            assert_eq!(history.next_message(false), message(n));
        }
        let told = history.next_message(true);
        assert!(
            told.starts_with("Earlier in this conversation:\n\n[user]\nmessage 08 "),
            "{told}"
        );
        assert!(told.ends_with(&message(19)));
    }

    #[test]
    fn a_model_that_remembers_is_told_the_last_of_what_is_new() {
        let mut history = History::default();
        for n in 0..NEWS + 5 {
            history.tell(format!("message {n}"));
        }
        assert!(history.next_message(false).starts_with("message 5\n\nmessage 6\n"));
        for n in 0..2 * NEWS {
            history.tell(message(n));
        }
        let told = history.next_message(false);
        assert!(told.starts_with(&message(NEWS)) && told.ends_with(&message(2 * NEWS - 1)));
    }

    #[test]
    fn forgets_nothing_that_the_model_waits_for() {
        let mut history = History::default();
        history.tell("open the mail");
        history.waits = true;
        for n in 0..5 * NEWS {
            history.tell(message(n));
        }
        assert!(history.next_message(false).starts_with("open the mail\n\nmessage 00 "));
        history.wrote("press tab");
        assert!(!history.next_message(true).contains("open the mail"), "it was told");
    }

    #[test]
    fn a_very_long_message_is_told_whole_once_and_leaves_room_for_others() {
        let mut history = History::default();
        history.tell("open the mail");
        history.next_message(false);
        let long = "x".repeat(3 * KEPT);
        for remembers_nothing in [false, true] {
            history.wrote("LOOK");
            history.tell(long.clone());
            assert!(history.next_message(remembers_nothing).ends_with(&long));
        }
        history.wrote("LOOK");
        history.tell("louder");
        let told = history.next_message(true);
        assert!(told.contains("open the mail") && told.contains("louder"));
        let cut = format!("\n\n[user]\n{}\n\n[assistant]", "x".repeat(LONGEST));
        assert_eq!(told.matches(&cut).count(), 2);
    }

    /// They ask for page after page, and each fills some of what is kept.
    fn turn_pages(history: &mut History, pages: usize) {
        for n in 0..pages {
            history.hears(&format!("Page {n}."), Tongue::ENGLISH);
            history.next_message(false);
            history.wrote(&message(n));
            history.told_them(&format!("Page {n} is open."));
            history.tell("[what came of your commands]\nclick 1 1 (ok)");
        }
    }

    #[test]
    fn what_was_said_stays_longer_than_what_was_done() {
        let mut history = History::default();
        history.hears("Write to the station about my umbrella.", Tongue::ENGLISH);
        history.next_message(false);
        history.wrote("press cmd+n\ntype \"Dear station\"\nDONE It is in your drafts.\nShall I send it?");
        history.told_them("It is in your drafts.\nShall I send it?");
        history.tell("[what came of your commands]\npress cmd+n (ok)");
        history.note("The screen changed.");
        turn_pages(&mut history, 40);
        history.hears("Send it now.", Tongue::ENGLISH);
        let told = history.next_message(true);
        let start = format!(
            "{BEFORE}\nThey said: Write to the station about my umbrella.\nYou said: It is in your drafts. Shall I send \
             it?\nThey said: Page 0.\nYou said: Page 0 is open.\nThey said: Page 1.\n"
        );
        assert!(told.starts_with(&start), "{told}");
        assert!(
            told.contains("\n\nEarlier in this conversation:\n\n[") && told.ends_with("[the user said] Send it now.")
        );
        assert!(
            !told.contains("cmd+n") && !told.contains("The screen changed"),
            "that was done"
        );
        assert_eq!(told.matches("Page 39.").count(), 1, "it is there whole");
    }

    #[test]
    fn what_was_said_is_forgotten_in_the_end() {
        let mut history = History::default();
        let words = "and so on ".repeat(LINE);
        for n in 0..100 {
            history.hears(&format!("{n}: {words}"), Tongue::ENGLISH);
            history.next_message(false);
            history.wrote(&message(n));
        }
        let told = history.next_message(true);
        let (before, _) = told.split_once("\n\nEarlier in this conversation:").unwrap();
        let said: Vec<&str> = before.lines().skip(1).collect();
        assert_eq!(said.len(), SAID_BEFORE / LINE);
        assert!(
            said.iter()
                .all(|line| line.starts_with("They said: ") && len(line) <= LINE)
        );
        assert!(!before.contains("They said: 0: ") && !before.contains("They said: 99: "));
    }
}

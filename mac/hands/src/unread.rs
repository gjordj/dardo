//! Claude Code keeps what comes while it is busy, and reads it later. So it is with an answer to a question of its own
//! when the Mac is short of memory. The key has gone out as well as any other: only the screen tells.

use std::time::{Duration, Instant};

use dardo_protocol::NotDone;
use dardo_protocol::brain::Unread;
use dardo_system::{Desk, Handle};

use crate::keys::flags_of;
use crate::order::Refusal;
use crate::plan::{Event, Input};

/// Over the box and under it.
const LINE: char = '─';
/// Before what is in the box, and before what was sent.
const PROMPT: char = '❯';
const ANSWER: char = '⏺';
/// What it shows in an empty box while something waits. More may stand after it.
const EMPTY: &str = "Pressuptoeditqueuedmessages";
/// There a Return sends what waits.
const RETURN_HURRIES: &str = "Entertosendthemnow";
/// Under the last text that waits. One that is long has lost its end there.
const QUEUED: &str = "⎿Queued";
/// Under that, while it does so.
const COMPACTS: &str = "Compactingconversation";
/// A question that still stands so long after its answer never got it.
const LOST_AFTER: Duration = Duration::from_secs(10);

/// A text at the moment when a key sends it.
#[derive(Clone)]
pub struct Sent {
    field: Handle,
    was: Was,
    at: Instant,
}

#[derive(Clone)]
enum Was {
    /// This was in the box.
    Written(String),
    /// Nothing was, and a text waited already. A Return does nothing for it.
    Waiting,
    /// The same, and the key hurries it.
    Hurried,
    /// This question stood in place of the box, and the key answers it.
    Asked(String),
}

impl Sent {
    /// Before these keys go to that terminal. `last`: what keys sent there before. `None`: they send nothing. The error:
    /// they would do nothing now, or not what they are for.
    pub fn by(keys: &[Event], desk: &dyn Desk, terminal: i32, last: Option<&Sent>) -> Result<Option<Sent>, Refusal> {
        let control = flags_of(["control"]);
        let has = |key, flags| {
            let mut keys = keys.iter();
            keys.any(|event| event.input == Input::KeyDown(key) && event.flags == flags)
        };
        let returns = has("return", 0) || has("enter", 0);
        // One shortcut of two.
        let hurries = has("x", control) || has("s", control);
        let answers = returns || keys.iter().any(chooses);
        let field = (answers || hurries).then(|| desk.elements(terminal).focused());
        let shows = |field: Handle| shown(&field).map(|shown| (field, shown));
        let Some((field, shown)) = field.flatten().and_then(shows) else {
            return Ok(None);
        };
        let was = match (boxed(&shown), waits(&shown)) {
            (Some(text), _) if returns && !text.is_empty() => Was::Written(text.into()),
            (None, _) if answers => match asked(&shown) {
                // The program would take a second answer for what it shows next.
                Some(_) if last.is_some_and(Sent::is_on_its_way) => return Err(Refusal::new(NotDone::Asking)),
                Some(question) => Was::Asked(question.into()),
                None => return Ok(None),
            },
            (_, None) => return Ok(None),
            _ if !returns && !hurries => return Ok(None),
            // Nothing hurries what waits until that is done, so no key is pressed for it.
            (_, Some(Unread::Compacting)) => return Err(Refusal::new(NotDone::Compacting)),
            _ if returns && !shown.contains(RETURN_HURRIES) => Was::Waiting,
            _ => Was::Hurried,
        };
        let at = Instant::now();
        Ok(Some(Sent { field, was, at }))
    }

    /// `None`: it was read, or nobody can say.
    pub fn now(&self) -> Option<Unread> {
        self.waits_in(&shown(&self.field)?)
    }

    /// Whether the program is there to see, and has read it.
    pub fn is_read(&self) -> bool {
        shown(&self.field).is_some_and(|shown| {
            let is_there = boxed(&shown).is_some() || asked(&shown).is_some();
            is_there && self.waits_in(&shown).is_none()
        })
    }

    fn waits_in(&self, shown: &str) -> Option<Unread> {
        match (&self.was, waits(shown)) {
            (Was::Asked(question), _) => (asked(shown) == Some(question)).then_some(Unread::Asking),
            (Was::Written(text), _) if boxed(shown) == Some(text) => Some(Unread::Sending),
            (Was::Hurried, Some(Unread::Queued)) => Some(Unread::Sending),
            (_, waits) => waits,
        }
    }

    /// An answer that the program there may read yet.
    fn is_on_its_way(&self) -> bool {
        self.at.elapsed() < LOST_AFTER && self.now() == Some(Unread::Asking)
    }
}

/// The key of a number, which picks one of the answers to a question.
pub fn chooses(event: &Event) -> bool {
    let key = match &event.input {
        Input::KeyDown(key) => key,
        Input::Text(text) => text.as_str(),
        _ => return false,
    };
    event.flags == 0 && key.len() == 1 && key.bytes().all(|letter| letter.is_ascii_digit())
}

/// Without white space: a program breaks its lines where its window ends.
fn shown(field: &Handle) -> Option<String> {
    Some(field.value()?.split_whitespace().collect())
}

/// What is written in its box. `None`: there is no box.
fn boxed(shown: &str) -> Option<&str> {
    let (above, _) = shown.rsplit_once(LINE)?;
    let (_, written) = above.trim_end_matches(LINE).rsplit_once(LINE)?;
    let text = written.strip_prefix(PROMPT)?;
    Some(if text.starts_with(EMPTY) { "" } else { text })
}

/// The question that stands in place of its box, with the mark at what is chosen in it.
fn asked(shown: &str) -> Option<&str> {
    let (before, chosen) = shown.rsplit_once(PROMPT)?;
    let (number, _) = chosen.split_once('.')?;
    let is_number = !number.is_empty() && number.bytes().all(|letter| letter.is_ascii_digit());
    let start = before.rfind(LINE).map_or(0, |line| line + LINE.len_utf8());
    is_number.then(|| &shown[start..])
}

/// Whether something waits over its box, and for what.
fn waits(shown: &str) -> Option<Unread> {
    let (_, under) = shown.rsplit_once(QUEUED)?;
    let (over_the_box, _) = under.split_once(LINE)?;
    if over_the_box.contains([PROMPT, ANSWER]) {
        // The conversation went on: it is an old one.
        return None;
    }
    Some(match over_the_box.contains(COMPACTS) {
        true => Unread::Compacting,
        false => Unread::Queued,
    })
}

#[cfg(test)]
mod tests {
    use dardo_system::testing::{FakeDesk, FakeElement};
    use dardo_system::{Attribute, Element as _};

    use super::*;

    const TERMINAL: i32 = 700;

    // As Claude Code 2.1.356 and 2.1.358 show them, in a narrow window.
    const AT_REST: &str = "
✻ Cooked for 0s · done 11:43 PM
────────────────────────────────────────
❯\u{a0}and now say hello
────────────────────────────────────────
  ⏸ manual mode on";
    const READ: &str = "
✻ Cooked for 0s · done 11:43 PM
❯ and now say hello
✻ Moonwalking…
────────────────────────────────────────
❯\u{a0}
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    const WAITS: &str = "
⏺ 1
  2
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
────────────────────────────────────────
❯\u{a0}Press up to edit queued messages
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    const ONE_MORE: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
────────────────────────────────────────
❯\u{a0}and the second
────────────────────────────────────────
  ⏸ manual mode on";
    const SPEAKS_OF_IT: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
────────────────────────────────────────
❯\u{a0}what is \"Compacting conversation\"?
────────────────────────────────────────
  ⏸ manual mode on";
    /// The second one is long.
    const TWO_WAIT: &str = "
❯ and now say hello
❯ word0 word1 word2 word3 word4 word5
  word6 word7 word8 word9 word10 word11
  … +3 lines
  ⎿  Queued · ctrl+x ctrl+s to send now
────────────────────────────────────────
❯\u{a0}
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    const COMPACTS: &str = "
❯ /compact
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
✽ Compacting conversation… (4s)
  ⎿  Tip: Run tasks in the cloud while
     you keep coding locally
────────────────────────────────────────
❯\u{a0}Press up to edit queued messages
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    const COMPACTS_AND_MORE: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
✽ Compacting conversation… (4s)
────────────────────────────────────────
❯\u{a0}and the second
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    /// What scrolled away before it was read is still there in Terminal.
    const READ_LATER: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
❯ and now say hello
⏺ Hello!
────────────────────────────────────────
❯\u{a0}
────────────────────────────────────────
  ⏸ manual mode on";
    const ANSWERED: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
⏺ Hello!
────────────────────────────────────────
❯\u{a0}
────────────────────────────────────────
  ⏸ manual mode on";
    const ASKS: &str = "
⏺ Bash(touch hello.txt)
  ⎿  Waiting…
────────────────────────────────────────
 Bash command
 Create an empty file
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 touch hello.txt
╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 tab to amend · esc to cancel";
    const RUNS: &str = "
⏺ Bash(touch hello.txt)
  ⎿  Running…
────────────────────────────────────────
❯\u{a0}
────────────────────────────────────────
  ⏸ manual mode on · esc to interrupt";
    const ASKS_WHILE_IT_WAITS: &str = "
❯ and now say hello
  ⎿  Queued · ctrl+x ctrl+s to send now
────────────────────────────────────────
 Do you want to proceed?
 ❯ 1. Yes
   2. No
────────────────────────────────────────
 Esc to cancel";
    const SHELL: &str = "$ git status";

    fn press(modifier: Option<&'static str>, key: &'static str) -> Vec<Event> {
        let event = |key| Event {
            input: Input::KeyDown(key),
            flags: flags_of(modifier),
        };
        modifier.into_iter().chain([key]).map(event).collect()
    }

    fn choose(letter: &str) -> Vec<Event> {
        let input = Input::Text(letter.into());
        vec![Event { input, flags: 0 }]
    }

    /// Its program has these words, too.
    fn says_that_a_return_hurries(shown: &str) -> String {
        shown.replace("queued messages", "queued messages, Enter to send them now")
    }

    fn control(key: &'static str) -> Vec<Event> {
        press(Some("control"), key)
    }

    /// What is known before the key, and then once the terminal shows `after`.
    fn sent(keys: &[Event], before: &str, after: &str) -> Result<Option<[Option<Unread>; 2]>, Refusal> {
        let (desk, field) = (
            FakeDesk::new(),
            FakeElement::new("AXTextArea").holding(before).writing(),
        );
        let root = FakeElement::new("AXApplication").of(TERMINAL);
        desk.describe(
            TERMINAL,
            root.with("AXFocusedUIElement", Attribute::Element(field.clone())),
        );
        Ok(Sent::by(keys, &desk, TERMINAL, None)?.map(|sent| {
            let at_once = sent.now();
            field.set("AXValue", Attribute::Text(after.into()));
            [at_once, sent.now()]
        }))
    }

    #[test]
    fn a_return_is_followed_until_the_box_is_empty() {
        for (before, after, then) in [
            (AT_REST, READ, None),
            (AT_REST, WAITS, Some(Unread::Queued)),
            (AT_REST, COMPACTS, Some(Unread::Compacting)),
            (ONE_MORE, TWO_WAIT, Some(Unread::Queued)),
            (COMPACTS_AND_MORE, COMPACTS, Some(Unread::Compacting)),
            (AT_REST, SPEAKS_OF_IT, Some(Unread::Queued)),
            (AT_REST, READ_LATER, None),
            (AT_REST, ANSWERED, None),
            (AT_REST, "", None),
        ] {
            for name in ["return", "enter"] {
                let came = sent(&press(None, name), before, after);
                assert_eq!(came, Ok(Some([Some(Unread::Sending), then])), "{after}");
            }
        }
    }

    /// The user hears that it was, minutes later, so nobody may guess.
    #[test]
    fn it_was_read_when_the_program_is_there_and_no_longer_has_it() {
        let field = FakeElement::new("AXTextArea").holding(AT_REST).writing();
        let root = FakeElement::new("AXApplication").of(TERMINAL);
        let desk = FakeDesk::new();
        let caret = Attribute::Element(field.clone());
        desk.describe(TERMINAL, root.with("AXFocusedUIElement", caret));
        let sent = Sent::by(&press(None, "return"), &desk, TERMINAL, None)
            .unwrap()
            .unwrap();
        for (shown, is_read) in [
            (AT_REST, false),
            (WAITS, false),
            (COMPACTS, false),
            (READ, true),
            (READ_LATER, true),
            // It waits for the answer, and has read all that came before.
            (ASKS, true),
            // Another tab, or the program has ended.
            (SHELL, false),
            ("", false),
        ] {
            field.set("AXValue", Attribute::Text(shown.into()));
            assert_eq!(sent.is_read(), is_read, "{shown}");
        }
    }

    #[test]
    fn what_waits_already_goes_on_waiting_unless_it_is_hurried() {
        const SENDING: Option<Unread> = Some(Unread::Sending);
        let hurries = &says_that_a_return_hurries(WAITS);
        for (keys, before, at_once, after, then) in [
            (control("x"), WAITS, SENDING, WAITS, SENDING),
            (control("s"), WAITS, SENDING, WAITS, SENDING),
            (control("s"), WAITS, SENDING, READ, None),
            // There is nothing in the box.
            (
                press(None, "return"),
                WAITS,
                Some(Unread::Queued),
                WAITS,
                Some(Unread::Queued),
            ),
            (press(None, "return"), hurries, SENDING, hurries, SENDING),
            (press(None, "return"), hurries, SENDING, READ, None),
        ] {
            let came = sent(&keys, before, after);
            assert_eq!(came, Ok(Some([at_once, then])), "{keys:?} {before} {after}");
        }
    }

    #[test]
    fn nothing_hurries_what_waits_until_it_has_compacted() {
        let says_so = &says_that_a_return_hurries(COMPACTS);
        for (keys, shown) in [
            (control("x"), COMPACTS),
            (control("s"), COMPACTS),
            (press(None, "return"), COMPACTS),
            (press(None, "return"), says_so),
            (press(None, "enter"), COMPACTS),
            // That sends another one.
            (control("s"), COMPACTS_AND_MORE),
        ] {
            assert_eq!(
                sent(&keys, shown, shown),
                Err(Refusal::new(NotDone::Compacting)),
                "{keys:?}"
            );
        }
    }

    #[test]
    fn an_answer_is_followed_until_the_question_has_gone() {
        const ASKING: Option<Unread> = Some(Unread::Asking);
        let at_no = &ASKS.replace("❯ 1. Yes\n   2. No", "  1. Yes\n ❯ 2. No");
        let more = &ASKS_WHILE_IT_WAITS.replace("hello", "goodbye");
        for keys in [
            press(None, "return"),
            press(None, "enter"),
            press(None, "1"),
            choose("1"),
        ] {
            for (before, after, then) in [
                (ASKS, ASKS, ASKING),
                (ASKS, RUNS, None),
                // Another one, or the mark has moved: it has read the key.
                (ASKS, more, None),
                (ASKS, at_no, None),
                (at_no, at_no, ASKING),
                // What waits is another text.
                (ASKS_WHILE_IT_WAITS, ASKS_WHILE_IT_WAITS, ASKING),
                (ASKS_WHILE_IT_WAITS, WAITS, None),
            ] {
                let came = sent(&keys, before, after);
                assert_eq!(came, Ok(Some([ASKING, then])), "{keys:?} {before} {after}");
            }
        }
    }

    /// The second key would be for what the program shows after it.
    #[test]
    fn a_question_that_stands_is_not_answered_twice() {
        let field = FakeElement::new("AXTextArea").holding(ASKS).writing();
        let root = FakeElement::new("AXApplication").of(TERMINAL);
        let desk = FakeDesk::new();
        desk.describe(
            TERMINAL,
            root.with("AXFocusedUIElement", Attribute::Element(field.clone())),
        );
        let answer =
            |keys: &[Event], last: &Sent| Sent::by(keys, &desk, TERMINAL, Some(last)).map(|sent| sent.is_some());
        let mut last = Sent::by(&press(None, "return"), &desk, TERMINAL, None)
            .unwrap()
            .unwrap();
        for keys in [press(None, "return"), choose("1")] {
            assert_eq!(answer(&keys, &last), Err(Refusal::new(NotDone::Asking)), "{keys:?}");
        }
        assert_eq!(answer(&press(None, "escape"), &last), Ok(false), "it gets them out");
        // It never came to the program.
        last.at = Instant::now().checked_sub(LOST_AFTER).unwrap();
        assert_eq!(answer(&press(None, "return"), &last), Ok(true));
        last.at = Instant::now();
        field.set("AXValue", Attribute::Text(ASKS.replace("hello", "goodbye")));
        assert_eq!(
            answer(&press(None, "return"), &last),
            Ok(true),
            "it is another question"
        );
    }

    #[test]
    fn other_keys_and_other_programs_send_nothing_that_could_wait() {
        for (keys, before) in [
            (press(None, "return"), SHELL),
            (press(None, "return"), READ),
            (press(None, "down"), ASKS),
            (press(None, "escape"), ASKS),
            (choose("y"), ASKS),
            // A number in the box, and one in another program.
            (choose("1"), AT_REST),
            (choose("1"), COMPACTS),
            (press(None, "1"), READ),
            (choose("1"), SHELL),
            // A new line in the box.
            (press(Some("shift"), "return"), AT_REST),
            (control("s"), AT_REST),
            (control("x"), READ_LATER),
            (press(None, "s"), WAITS),
            (control("c"), COMPACTS),
        ] {
            assert_eq!(sent(&keys, before, READ), Ok(None), "{keys:?} {before}");
        }
    }
}

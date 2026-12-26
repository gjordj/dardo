//! One yes to several messages: the question, and what their yes is good for. It is for one
//! message to each of the people on the list that they saw, whatever the model writes.

use std::mem::take;
use std::slice::from_ref;

use dardo_gate::{AskedFor, Effect, Others, asks_first, is_a_bare_no, says_yes_to, what_of_the_others};
use dardo_kernel::job::unless;
use dardo_language::Texts;
use dardo_live::{Since, not_to, speaks_of, who_is};
use dardo_text::text::len;

use super::floor::Turn;
use super::workplace::Workplace;

/// Whoever writes to more people than that at once can look like somebody who sells something.
const MANY: usize = 10;
/// When so few are left the question says who they are, as long as their names have no more
/// letters than that together. "Not to Theo" can be said in words that nobody here understands,
/// and whoever only listens would not know that he is one of them.
const FEW: usize = 3;
const LETTERS: usize = 40;

/// What the model is told when nobody has said yes to a list.
pub const NOT_AGREED: &str = "they did not say yes to that, so send none of them";
/// The same when it was no question any more: they had typed something else, for one.
pub const NO_ANSWER: &str = "something else came before they said yes or no to that, so send none of them now. If they come \
                         back to it, write the line again";

/// Whether they let a message go out to each of these, whom they see on their list. `turn`:
/// whoever has it may ask them. `is_left`: they had said yes to those and others. The error is
/// for the model.
pub async fn asks(place: &Workplace, turn: &Turn, to: &[String], is_left: bool) -> Result<(), &'static str> {
    let since = place.clock.now();
    let texts = place.texts();
    let question = question(to, is_left, texts);
    let again = still_wait(to.len(), texts).to_owned();
    let reply = unless(turn.stopped(), place.client.agrees(question, again)).await;
    turn.trace().waited(place.clock.now() - since);
    match reply {
        Ok(reply) if reply.is_a_yes() => Ok(()),
        Ok(_) => Err(NOT_AGREED),
        Err(_) => Err(NO_ANSWER),
    }
}

fn question(to: &[String], is_left: bool, texts: &Texts) -> String {
    let (says, messages) = (&texts.messages, to.len());
    let letters: usize = to.iter().map(|who| len(who)).sum();
    let count = messages as u64;
    let asks = match is_left {
        false => says.send(count),
        true if messages <= FEW && letters <= LETTERS => says.left_to(count, &texts.writing.and(to)),
        true => says.left(count),
    };
    match messages > MANY {
        true => texts.writing.sentences(says.to_many, &asks),
        false => asks,
    }
}

/// What they are asked once they say yes after something else was talked of. That can have
/// been "not to Theo", so it does not say how many there are.
fn still_wait(messages: usize, texts: &Texts) -> &'static str {
    match messages {
        1 => texts.messages.still_waits,
        _ => texts.messages.still_wait,
    }
}

/// Their yes to a list of messages. Without anybody on it, it is good for none.
#[derive(Debug, Default)]
pub struct Agreed {
    /// They said yes to one message for each of these.
    to: Vec<String>,
    /// Who has no message yet, in the order of the list at hand. That can be another one.
    open: Vec<String>,
    /// To these one went out, and the list does not say so yet. In the order in which they
    /// went.
    went_to: Vec<String>,
    /// Those of them where no field said who reads it: see [`Since::unnamed`].
    unnamed: Vec<String>,
    /// These got one, by this list or one before it, and nobody has asked for another one.
    had: Vec<String>,
    /// This one may have theirs already, and the model has to look.
    look_at: Option<String>,
    /// Who gets what is written now, when its field says so.
    reader: Option<String>,
    /// Who was next when something was written that has not gone out.
    written_for: Option<String>,
    /// The model was about to write to this one, who was not next, and heard so.
    told_of: Option<String>,
    /// All that they said since.
    since: String,
    /// Where in that the next list came up.
    begins_at: usize,
    /// What that means for whoever is not named in it.
    others: Others,
    /// It holds these back, and the model has looked at each of them a second time.
    looked_twice: Vec<String>,
    /// They want to be asked about each.
    asks_first: bool,
}

impl Agreed {
    /// Another list comes up. What they say from now on is about that one, too.
    pub fn begins(&mut self) {
        self.begins_at = self.since.len();
    }

    /// They want a message to go out to each of these. `is_left`: they are what is left of a
    /// list, and the first one may have theirs already.
    pub fn yes(&mut self, to: Vec<String>, is_left: bool) {
        *self = Agreed {
            open: to.clone(),
            look_at: to.first().filter(|_| is_left).cloned(),
            to,
            had: take(&mut self.had),
            since: self.since.split_off(self.begins_at),
            ..Agreed::default()
        };
    }

    /// These are left of a list that they had said yes to, and it goes on. So does all that
    /// they said `since`, also to whoever was at it before. `asks_first`: they want to be asked
    /// about each.
    pub fn goes_on(&mut self, to: Vec<String>, since: &str, asks_first: bool) {
        self.begins_at = 0;
        self.yes(to, true);
        self.since = format!("{since}\n{}", self.since);
        self.asks_first = asks_first;
    }

    /// For whoever has the list.
    pub fn since(&self) -> Since {
        Since {
            said: self.since.clone(),
            went_to: self.went_to.clone(),
            unnamed: self.unnamed.clone(),
        }
    }

    /// One of these has theirs. The model may only have written its list again.
    pub fn had_one(&self, to: &[String]) -> bool {
        let is_one_of = |who: &[String], all: &[String]| {
            let all: Vec<&str> = all.iter().map(String::as_str).collect();
            who.iter().any(|who| who_is(who, &all).is_some())
        };
        // Either list can have more of a name.
        is_one_of(to, &self.had) || is_one_of(&self.had, to)
    }

    /// They ask for this now, and whoever is named in it can get another one.
    pub fn asks_for(&mut self, asked: &AskedFor) {
        self.had.retain(|who| !asked.sends_to(from_ref(who)));
    }

    /// They said since that they want to be asked about each.
    pub fn asks_first(&self) -> bool {
        self.asks_first
    }

    /// These are through without a message, and then the list will `stand` with these open. Where nothing
    /// said who read a message it counted as that of whoever was next. If that one got none it was for
    /// somebody else, and for the next one now, as far as anybody knows.
    pub fn skips(&mut self, got_none: &[String], open: &[String]) {
        let was_for_another: Vec<String> = self.unnamed.extract_if(.., |who| got_none.contains(who)).collect();
        for who in was_for_another {
            let next = open.iter().find(|open| !self.went_to.contains(open));
            let Some(next) = next else { continue };
            for got in [&mut self.went_to, &mut self.had] {
                let last = got.iter_mut().rfind(|got| **got == who);
                last.into_iter().for_each(|got| got.clone_from(next));
            }
            self.unnamed.push(next.clone());
            self.look_at = Some(next.clone());
        }
    }

    /// The list as it is now. `open`: who has none yet, and nobody when it is another list.
    pub fn stands(&mut self, open: Vec<String>) {
        self.went_to.retain(|who| open.contains(who));
        self.unnamed.retain(|who| open.contains(who));
        self.look_at.take_if(|who| !open.contains(who));
        // It was put away in the middle of a message, for all that anybody knows.
        if self.open.is_empty() {
            self.look_at = open.first().cloned();
        }
        self.open = open;
        (self.reader, self.told_of) = (None, None);
    }

    /// They said this, to whomever. The one of whom they speak is on no list any more.
    pub fn hears(&mut self, words: &str) {
        self.since = format!("{}\n{words}", self.since);
        self.asks_first |= asks_first(words);
        let all = self.all();
        let of_the_others = what_of_the_others(words, &all);
        // Of whom they speak again it has to look at once more.
        let is_not_of = |who: &&String| of_the_others == Others::GoOn && !speaks_of(words, who, &all);
        let looked_twice = self.looked_twice.iter().filter(is_not_of).cloned().collect();
        self.looked_twice = looked_twice;
        let means = self.others.max(of_the_others);
        // "Wait", and then "go on". After "only to Ada" that says nothing of the others.
        let goes_on = says_yes_to(words, &[Effect::Sends].into()) && means < Others::GetNone;
        self.others = if goes_on { Others::GoOn } else { means };
    }

    /// They said this `no` to the message that is next. When it says no more than that it is as if
    /// they had said "not to him" with his name, and the answer is true: the others go on. "No,
    /// espera" is about all of them. A message for nobody on the list, or for one who has theirs,
    /// says nothing of the list.
    pub fn refuses(&mut self, no: &str) -> bool {
        if !is_a_bare_no(no) {
            self.hears(no);
            self.others = self.others.max(Others::Wait);
            return false;
        }
        let next = self.next().filter(|who| !self.went_to.contains(who)).cloned();
        let Some(who) = next else {
            return false;
        };
        self.since = format!("{}\n{}", self.since, not_to(&who));
        // The list says so in a moment.
        self.stands(self.open.iter().filter(|open| **open != who).cloned().collect());
        // It is still in that chat, also when it has no words, and it is for nobody now.
        self.written_for = Some(who);
        true
    }

    /// Whoever writes the messages has to hear these words, whomever they were said to: the others
    /// get none by them, or they speak of somebody who has none yet. A question asks for nothing.
    pub fn is_about_the_rest(&self, words: &str) -> bool {
        let all = self.all();
        let has_none = |who: &&String| !self.went_to.contains(who);
        let is_named = || self.open.iter().filter(has_none).any(|who| speaks_of(words, who, &all));
        what_of_the_others(words, &all) == Others::GetNone || !words.contains('?') && is_named()
    }

    /// Whoever writes the messages has heard it, or they said yes to one since. What only could
    /// have been about the others holds nobody back any more.
    pub fn is_clear(&mut self) {
        if self.others == Others::MayWait {
            self.others = Others::GoOn;
        }
    }

    /// Somebody on the list at hand has none yet.
    pub fn is_open(&self) -> bool {
        !self.open.is_empty()
    }

    /// Something is written, and nobody has said for whom.
    pub fn writes(&mut self) {
        self.reader = None;
        self.written_for = self.open.first().cloned();
    }

    /// It is for this one. Whether the model may write it: they are next on the list, or it
    /// was told that they are not and has looked since. `None`: nobody is left on the list.
    pub fn is_for(&mut self, who: &str) -> Option<bool> {
        let is_next = who_is(who, &self.all()) == Some(self.open.first()?.as_str());
        let was_told = self.told_of.as_deref() == Some(who);
        self.told_of = (!is_next).then(|| who.into());
        self.reader = Some(who.into());
        Some(is_next || was_told)
    }

    /// Whether their yes is good for the message that goes out next.
    pub fn covers(&self) -> bool {
        self.goes_to().is_some()
    }

    /// Who gets the next one by their yes. `None`: it needs a yes of its own.
    pub fn goes_to(&self) -> Option<&String> {
        self.next().filter(|who| self.is_due(who))
    }

    /// Whether somebody on the list gets one by their yes after the one that went out last,
    /// also when nobody has ticked that yet.
    pub fn has_a_next(&self) -> bool {
        self.open.iter().any(|who| self.is_due(who))
    }

    /// This one has none, and gets it by their yes as far as they have said.
    fn is_due(&self, who: &String) -> bool {
        self.is_to_get_one(who) && !self.asks_first && !self.is_in_doubt(who)
    }

    /// They said yes to one for them, and it has not gone out.
    fn is_to_get_one(&self, who: &String) -> bool {
        self.to.contains(who) && !self.went_to.contains(who)
    }

    /// They have spoken of this one since, or of all whom they did not name.
    fn is_in_doubt(&self, who: &str) -> bool {
        let all = self.all();
        self.others != Others::GoOn || self.since.lines().any(|line| speaks_of(line, who, &all))
    }

    /// Who gets the next message had their yes, and what they said since holds it back. Where they
    /// are not asked about it the model looks at it a second time.
    pub fn is_held_back(&self) -> bool {
        let who = self.stands_there().filter(|who| !self.looked_twice.contains(who));
        who.is_some_and(|who| self.is_to_get_one(who) && self.is_in_doubt(who))
    }

    /// It does that now. The one after them gets a look of their own.
    pub fn is_looked_at(&mut self) {
        let who = self.stands_there().cloned();
        self.looked_twice.extend(who);
    }

    /// Whose message goes out next, also when they have taken them off the list since it was
    /// written, and no field says whose chat that is.
    fn stands_there(&self) -> Option<&String> {
        let is_off = |who: &&String| self.reader.is_none() && !self.open.contains(who);
        self.next().or_else(|| self.written_for.as_ref().filter(is_off))
    }

    /// Who on the list gets that one: the first who has none, when no field says it. What was
    /// written for somebody who is off the list since is for nobody.
    fn next(&self) -> Option<&String> {
        match &self.reader {
            Some(reader) => {
                let who = who_is(reader, &self.all())?;
                self.open.iter().find(|open| *open == who)
            }
            None => {
                let is_theirs = |who: &&String| self.written_for.as_ref().is_none_or(|other| other == *who);
                self.open.first().filter(is_theirs)
            }
        }
    }

    /// Everybody on the list, also whoever has theirs.
    fn all(&self) -> Vec<&str> {
        let mut all: Vec<&str> = vec![];
        for who in self.to.iter().chain(&self.open).chain(&self.had) {
            if !all.contains(&who.as_str()) {
                all.push(who);
            }
        }
        all
    }

    /// A message goes out, by that yes or by one of its own. Whether it is for somebody on
    /// the list.
    pub fn goes_out(&mut self) -> bool {
        let Some(who) = self.next().cloned() else {
            return false;
        };
        self.went_to.push(who.clone());
        self.had.push(who.clone());
        if self.reader.is_none() {
            self.unnamed.push(who.clone());
        }
        self.look_at = Some(who);
        self.written_for = None;
        true
    }

    /// That one did not go out after all.
    pub fn stays(&mut self) {
        self.written_for = self.went_to.pop();
        self.unnamed.pop_if(|last| self.written_for.as_ref() == Some(&*last));
        self.had.pop();
        self.look_at = None;
    }

    /// Who may have theirs already. The model is told that once.
    pub fn may_have_theirs(&mut self) -> Option<String> {
        self.look_at.take()
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;
    use dardo_text::tongue::Tongue;

    use super::*;

    fn to(who: &[&str]) -> Vec<String> {
        who.iter().map(|who| who.to_string()).collect()
    }

    /// They have just said yes to these.
    fn yes_to(who: &[&str]) -> Agreed {
        let mut agreed = Agreed::default();
        agreed.yes(to(who), false);
        agreed
    }

    /// The next message, in a field that says who reads it, or in one that does not:
    /// whether it goes out by their yes.
    fn sends(agreed: &mut Agreed, who: Option<&str>) -> bool {
        agreed.writes();
        let is_known = who.is_none_or(|who| agreed.is_for(who) == Some(true));
        is_known && agreed.covers() && agreed.goes_out()
    }

    /// In English and in Spanish.
    fn both(to: &[String], is_left: bool) -> [String; 2] {
        [ENGLISH, Tongue::SPANISH.texts()].map(|texts| question(to, is_left, texts))
    }

    #[test]
    fn the_question_says_how_many_they_are() {
        for (messages, is_left, english, spanish) in [
            (
                4,
                true,
                "4 messages are left. Shall I send them?",
                "Quedan 4 mensajes. ¿Los envío?",
            ),
            (1, false, "1 message. Shall I send it?", "Es 1 mensaje. ¿Lo envío?"),
            (
                4,
                false,
                "4 messages. Shall I send them?",
                "Son 4 mensajes. ¿Los envío?",
            ),
            (
                10,
                false,
                "10 messages. Shall I send them?",
                "Son 10 mensajes. ¿Los envío?",
            ),
            (
                12,
                false,
                "An account can be limited for writing nearly the same to many strangers. 12 messages. Shall I send \
                 them?",
                "Por escribir casi lo mismo a muchos desconocidos te pueden limitar la cuenta. Son 12 mensajes. ¿Los \
                 envío?",
            ),
        ] {
            let to: Vec<String> = (1..=messages).map(|n| format!("Nora {n}")).collect();
            assert_eq!(both(&to, is_left), [english, spanish]);
        }
    }

    /// Everybody whom the model has on its list, whatever they said to take somebody off it.
    #[test]
    fn it_says_who_is_left_when_they_are_few() {
        for (who, english, spanish) in [
            (
                &["Ada"][..],
                "1 message is left, to Ada. Shall I send it?",
                "Queda 1 mensaje, para Ada. ¿Lo envío?",
            ),
            (
                &["Theo", "Ada"],
                "2 messages are left, to Theo and Ada. Shall I send them?",
                "Quedan 2 mensajes, para Theo y Ada. ¿Los envío?",
            ),
            (
                &["Nora Blum", "Theo", "Ida"],
                "3 messages are left, to Nora Blum, Theo and Ida. Shall I send them?",
                "Quedan 3 mensajes, para Nora Blum, Theo e Ida. ¿Los envío?",
            ),
            (
                &["Parents of the third class", "Neighbours of number 12"],
                "2 messages are left. Shall I send them?",
                "Quedan 2 mensajes. ¿Los envío?",
            ),
        ] {
            assert_eq!(both(&to(who), true), [english, spanish]);
        }
    }

    #[test]
    fn it_is_good_for_one_message_to_each_of_them() {
        for says_who in [true, false] {
            let who = |who| Some(who).filter(|_| says_who);
            let mut agreed = yes_to(&["Nora", "Theo Lind", "Ada"]);
            assert!(sends(&mut agreed, who("Nora Blum")), "the field has all of her name");
            assert!(!sends(&mut agreed, who("Nora Blum")), "nobody gets two");
            agreed.stands(to(&["Theo Lind", "Ada"]));
            assert!(sends(&mut agreed, who("Theo Lind")));
            agreed.stays();
            assert!(sends(&mut agreed, who("Theo Lind")), "it had not gone out");
            agreed.stands(to(&["Ada"]));
            assert!(sends(&mut agreed, who("Ada")));
            agreed.stands(vec![]);
            assert!(!agreed.covers(), "the list is through");
        }
        assert!(!Agreed::default().covers(), "they have not said yes");
    }

    /// A click for the next chat came to nothing, or went to another one.
    #[test]
    fn what_is_for_the_next_one_goes_to_nobody_else() {
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(sends(&mut agreed, Some("Nora")));
        agreed.stands(to(&["Theo", "Ada"]));
        for who in ["Nora", "Ada", "Bob"] {
            assert_eq!(agreed.is_for(who), Some(false), "{who}");
        }
        assert_eq!(agreed.is_for("Bob"), Some(true), "the model has looked");
        assert!(!agreed.covers(), "and it is on no list");
        for known in [false, true] {
            assert_eq!(agreed.is_for("Ada"), Some(known));
        }
        assert!(agreed.covers(), "she is on it");
        agreed.stands(vec![]);
        assert_eq!(agreed.is_for("Ada"), None);
    }

    /// The way to the next chat begins before anybody has ticked the one before.
    #[test]
    fn somebody_is_next_as_long_as_the_list_goes_on() {
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(sends(&mut agreed, None));
        assert!(!agreed.covers() && agreed.has_a_next(), "she has hers, and he has none");
        for (words, has_a_next) in [
            ("a Theo no le mandes nada", true),
            ("wait", false),
            ("go on", true),
            ("only to Nora", false),
        ] {
            agreed.hears(words);
            assert_eq!(agreed.has_a_next(), has_a_next, "{words}");
        }
        let mut agreed = yes_to(&["Nora"]);
        assert!(agreed.has_a_next() && sends(&mut agreed, None));
        assert!(!agreed.has_a_next(), "she was the last one");
        assert!(!Agreed::default().has_a_next());
    }

    /// In an app whose fields say nothing. He is off the list, and his text still stands there.
    #[test]
    fn what_was_written_for_somebody_who_is_off_the_list_is_for_nobody() {
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(sends(&mut agreed, None));
        agreed.stands(to(&["Theo", "Ada"]));
        assert!(agreed.covers(), "a photo has no text");
        agreed.writes();
        assert!(agreed.covers());
        agreed.stands(to(&["Ada"]));
        assert!(!agreed.covers() && !agreed.goes_out());
        assert!(sends(&mut agreed, None), "and that is hers");
        // It did not go out, and then he is taken off.
        let mut agreed = yes_to(&["Theo", "Ada"]);
        assert!(sends(&mut agreed, None));
        agreed.stays();
        assert!(agreed.covers(), "once more");
        agreed.stands(to(&["Ada"]));
        assert!(!agreed.covers());
    }

    /// "Send the message to “Theo”?" "No." The others get theirs.
    #[test]
    fn a_no_to_the_message_that_is_next_takes_that_one_off() {
        for says_who in [true, false] {
            let who = |who| Some(who).filter(|_| says_who);
            for has_words in [true, false] {
                let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
                assert!(sends(&mut agreed, who("Nora")));
                assert!(!agreed.refuses("No."), "she has hers");
                agreed.stands(to(&["Theo", "Ada"]));
                if has_words {
                    agreed.writes();
                    who("Theo")
                        .into_iter()
                        .for_each(|who| assert_eq!(agreed.is_for(who), Some(true)));
                }
                assert!(agreed.refuses("No."));
                assert_eq!(agreed.since().said, "\nnot to Theo");
                assert!(!agreed.covers() && agreed.has_a_next(), "it is still in his chat");
                assert!(!agreed.refuses("No."), "it is for nobody");
                assert!(sends(&mut agreed, who("Ada")));
            }
        }
        // Bob is on no list.
        let mut agreed = yes_to(&["Theo", "Ada"]);
        assert_eq!(agreed.is_for("Bob"), Some(false));
        assert!(!agreed.refuses("No."));
        assert_eq!(agreed.since(), Since::default());
        // Whatever says more than that can be about all of them, in any language.
        for words in [
            "No, espera.",
            "not yet",
            "todavía no",
            "wait",
            "no lo envíes",
            "Basta così.",
        ] {
            let mut agreed = yes_to(&["Theo", "Ada"]);
            assert!(!agreed.refuses(words), "{words}");
            assert!(!agreed.covers() && !agreed.has_a_next(), "{words}");
            agreed.hears("sigue");
            assert!(agreed.covers(), "{words}");
        }
    }

    /// Where they are not asked about it, the model has to look whether that one is still to get it.
    #[test]
    fn whoever_is_held_back_is_looked_at_twice_and_the_next_one_as_well() {
        for (words, held_back) in [
            ("solo a Nora", &["Theo", "Ada"][..]),
            ("a nadie más", &["Theo", "Ada"]),
            ("espera", &["Theo", "Ada"]),
            ("I told Theo myself", &["Theo"]),
            ("Wait with Theo's", &["Theo"]),
            ("deja a Theo para mañana", &["Theo"]),
            ("gracias", &[]),
        ] {
            let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
            assert!(sends(&mut agreed, Some("Nora")));
            agreed.hears(words);
            assert!(!agreed.is_held_back(), "{words}: she has hers");
            agreed.stands(to(&["Theo", "Ada"]));
            for who in ["Theo", "Ada"] {
                agreed.is_for(who);
                assert_eq!(agreed.is_held_back(), held_back.contains(&who), "{words}: {who}");
                agreed.is_looked_at();
                assert!(!agreed.is_held_back(), "{words}: {who}");
                assert!(agreed.goes_out());
                agreed.stands(to(&["Ada"]));
            }
        }
        // They speak of him again, or of nobody.
        let mut agreed = yes_to(&["Theo", "Ada"]);
        agreed.hears("I told Theo myself");
        agreed.is_looked_at();
        for (words, is_held_back) in [("gracias", false), ("I will call Theo", true)] {
            agreed.hears(words);
            assert_eq!(agreed.is_held_back(), is_held_back, "{words}");
        }
        agreed.is_for("Bob");
        assert!(!agreed.is_held_back(), "he is on no list");
        // His text stands in a chat that does not say whose it is, and he is off the list by now.
        let mut agreed = yes_to(&["Theo", "Ada"]);
        agreed.writes();
        agreed.hears("a Theo no");
        agreed.stands(to(&["Ada"]));
        for is_held_back in [true, false] {
            assert_eq!(agreed.is_held_back(), is_held_back);
            agreed.is_looked_at();
        }
        agreed.writes();
        assert!(agreed.covers() && !agreed.is_held_back(), "that is hers");
    }

    /// Every chat has the same field. The model leaves Theo out in its head, and writes to Ada.
    #[test]
    fn what_no_field_named_is_for_the_next_one_when_they_skip_somebody() {
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(sends(&mut agreed, Some("Nora")));
        assert!(agreed.since().unnamed.is_empty(), "hers said it");
        agreed.stands(to(&["Theo", "Ada"]));
        assert!(sends(&mut agreed, None));
        assert_eq!(agreed.since().unnamed, ["Theo"]);
        agreed.stays();
        assert!(agreed.since().unnamed.is_empty(), "it had not gone out");
        assert!(sends(&mut agreed, None));
        agreed.skips(&to(&["Theo"]), &to(&["Ada"]));
        agreed.stands(to(&["Ada"]));
        let Since { went_to, unnamed, .. } = agreed.since();
        assert_eq!((went_to, unnamed), (to(&["Ada"]), to(&["Ada"])));
        assert!(!agreed.covers(), "she does not get two");
        assert_eq!(agreed.may_have_theirs().as_deref(), Some("Ada"));
        assert!(agreed.had_one(&to(&["Ada"])) && !agreed.had_one(&to(&["Theo"])));
        // Nobody is left who could have it.
        agreed.skips(&to(&["Theo", "Ada"]), &[]);
        agreed.stands(vec![]);
        assert!(agreed.since().went_to.is_empty());
        // A field that said it was his is right.
        let mut agreed = yes_to(&["Theo", "Ada"]);
        assert!(sends(&mut agreed, Some("Theo")));
        agreed.skips(&to(&["Theo"]), &to(&["Ada"]));
        agreed.stands(to(&["Ada"]));
        assert!(agreed.covers(), "and she has none");
    }

    /// It was said to somebody else, and it asks for nothing.
    #[test]
    fn whoever_writes_them_has_to_know_what_is_about_one_who_has_none() {
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(sends(&mut agreed, Some("Nora")));
        for (words, is) in [
            ("solo a Nora", true),
            ("nobody else", true),
            ("I told Theo myself", true),
            ("I told Nora myself", false),
            ("did Theo call?", false),
            ("gracias", false),
        ] {
            assert_eq!(agreed.is_about_the_rest(words), is, "{words}");
        }
    }

    #[test]
    fn whoever_may_have_theirs_is_looked_at_once() {
        let mut agreed = yes_to(&["Nora", "Theo"]);
        assert_eq!(agreed.may_have_theirs(), None, "nobody has one");
        assert!(agreed.goes_out());
        agreed.stands(to(&["Theo"]));
        assert_eq!(agreed.may_have_theirs(), None, "the list says so by now");
        assert!(agreed.goes_out());
        assert_eq!(agreed.may_have_theirs().as_deref(), Some("Theo"));
        assert_eq!(agreed.may_have_theirs(), None, "once is enough");
        assert!(!agreed.covers(), "a second one is for them to say");
        // Another list was at hand, or it was broken off and goes on.
        let mut goes_on = Agreed::default();
        goes_on.goes_on(to(&["Theo", "Ada"]), "", false);
        assert_eq!(goes_on.may_have_theirs().as_deref(), Some("Theo"));
        for mut agreed in [yes_to(&["Theo", "Ada"]), goes_on] {
            agreed.stands(vec![]);
            assert!(!agreed.covers());
            agreed.stands(to(&["Theo", "Ada"]));
            assert_eq!(agreed.may_have_theirs().as_deref(), Some("Theo"));
            assert!(agreed.covers(), "and then it goes on");
            agreed.stands(vec![]);
            agreed.stands(to(&["Theo", "Ada"]));
            agreed.stands(to(&["Ada"]));
            assert_eq!(agreed.may_have_theirs(), None, "it has looked");
        }
    }

    /// A list can be there again that they said yes to in another conversation, or never.
    #[test]
    fn it_is_for_nobody_whom_they_have_not_said_yes_to() {
        let mut agreed = Agreed::default();
        agreed.stands(to(&["Nora", "Theo"]));
        assert!(!agreed.covers(), "nobody has asked them");
        agreed.yes(to(&["Theo"]), true);
        for (open, covers) in [(&["Nora", "Theo"][..], false), (&["Theo"], true)] {
            agreed.stands(to(open));
            assert_eq!(agreed.covers(), covers, "{open:?}");
        }
    }

    /// What they said before that was about other messages. Of a list that goes on it counts.
    #[test]
    fn what_they_say_while_they_are_asked_is_about_that_list() {
        for (said, meanwhile, goes_on, covers) in [
            ("a Nora no", "", false, true),
            ("", "a Nora no", false, false),
            ("", "espera", false, true),
            ("a Nora no", "", true, false),
            ("espera", "", true, true),
        ] {
            let mut agreed = yes_to(&["Bob"]);
            agreed.hears(said);
            agreed.begins();
            agreed.hears(meanwhile);
            match goes_on {
                true => agreed.goes_on(to(&["Nora", "Theo"]), "", false),
                false => agreed.yes(to(&["Nora", "Theo"]), false),
            }
            assert_eq!(agreed.covers(), covers, "{said:?}, {meanwhile:?}, {goes_on}");
            agreed.stands(to(&["Theo"]));
            assert!(agreed.covers(), "the others get theirs");
        }
    }

    /// The model writes its list again, and she is on it by mistake, or because they want so.
    #[test]
    fn it_knows_who_had_one_before_this_list() {
        let all = to(&["Nora", "Theo", "Ada"]);
        let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
        assert!(!agreed.had_one(&all));
        assert!(sends(&mut agreed, Some("Nora")));
        agreed.stays();
        assert!(!agreed.had_one(&all), "it had not gone out");
        assert!(sends(&mut agreed, Some("Nora")));
        agreed.stands(to(&["Theo", "Ada"]));
        agreed.begins();
        assert!(agreed.had_one(&all) && agreed.had_one(&to(&["Nora Blum"])));
        let mut other = yes_to(&["Nora Blum"]);
        assert!(sends(&mut other, None) && other.had_one(&all), "that is her, too");
        assert!(!agreed.had_one(&all[1..]), "these have none");
        agreed.yes(all[1..].to_vec(), false);
        assert!(agreed.had_one(&all), "also after another yes");
        assert_eq!(agreed.is_for("Nora"), Some(false), "and it is her chat that is open");
        for words in ["tell her that it is by the station", "don't send another one to Nora"] {
            agreed.asks_for(&AskedFor::in_words(words));
            assert!(agreed.had_one(&all), "{words}");
        }
        agreed.asks_for(&AskedFor::in_words("send another one to Nora"));
        assert!(!agreed.had_one(&all));
    }

    /// It was another conversation, or another request, and he is to get none all the same.
    #[test]
    fn what_they_said_before_a_list_was_broken_off_goes_on_with_it() {
        let mut agreed = Agreed::default();
        agreed.goes_on(to(&["Theo", "Ada"]), "tell him later\nno se lo mandes a Theo", false);
        assert!(!agreed.covers(), "he is on it by mistake");
        agreed.hears("gracias");
        let since = "tell him later\nno se lo mandes a Theo\n\ngracias";
        assert_eq!(agreed.since().said, since);
        agreed.stands(to(&["Ada"]));
        assert!(agreed.covers() && agreed.goes_out());
        assert_eq!(agreed.since().went_to, ["Ada"]);
        agreed.begins();
        agreed.yes(to(&["Theo", "Ada"]), true);
        assert_eq!(agreed.since(), Since::default(), "they have thought again");
        assert!(agreed.covers());
    }

    #[test]
    fn a_group_with_their_name_is_somebody_else() {
        for group in [
            "Cumple Ana",
            "Ana Theo",
            "Ana och Bob",
            "Ana cumple 30",
            "Ana family",
            "Ana 2",
        ] {
            let mut only_ana = yes_to(&["Ana", "Theo"]);
            for has_looked in [false, true] {
                assert_eq!(only_ana.is_for(group), Some(has_looked), "{group}");
                assert!(!only_ana.covers(), "{group}");
            }
            let mut agreed = yes_to(&["Ana", "Theo", group]);
            assert_eq!(agreed.is_for(group), Some(false), "Ana is next: {group}");
            assert!(sends(&mut agreed, Some("Ana Gil")));
            agreed.stands(to(&[group]));
            assert_eq!(agreed.goes_to().map(String::as_str), Some(group));
            assert!(sends(&mut agreed, Some(group)));
        }
    }

    #[test]
    fn two_who_share_a_name_get_one_each() {
        let mut agreed = yes_to(&["Nora", "Nora Blum", "Nora Gil"]);
        assert_eq!(agreed.is_for("Nora Blum"), Some(false), "it is for the other one");
        assert!(sends(&mut agreed, Some("Nora")));
        agreed.stands(to(&["Nora Blum", "Nora Gil"]));
        assert!(!sends(&mut agreed, Some("Nora")), "she has hers");
        agreed.hears("a Nora Blum no");
        assert!(!sends(&mut agreed, Some("Nora Blum")));
        agreed.stands(to(&["Nora Gil"]));
        assert!(sends(&mut agreed, Some("Nora Gil")), "nobody spoke of her");
    }

    /// In a language in which nobody here knows what that means, or of something else.
    #[test]
    fn what_can_be_about_the_others_holds_them_back_until_somebody_knows() {
        for (words, is_clear) in [("nur an Ada", true), ("solo a Ada", false), ("espera", false)] {
            let mut agreed = yes_to(&["Nora", "Theo", "Ada"]);
            agreed.hears(words);
            assert!(!agreed.covers(), "{words}");
            agreed.is_clear();
            assert_eq!(agreed.covers(), is_clear, "{words}");
        }
    }

    /// They say no to it, and the one from before goes on.
    #[test]
    fn a_no_to_another_list_leaves_it_as_it_was() {
        let mut agreed = yes_to(&["Nora", "Theo"]);
        agreed.begins();
        agreed.stands(vec![]);
        assert!(!agreed.covers(), "it waits");
        agreed.stands(to(&["Nora", "Theo"]));
        assert!(agreed.covers());
    }

    #[test]
    fn what_they_say_since_can_take_it_back() {
        for (words, covers) in [
            (&["qué tal va?"][..], [true, true]),
            (&["a Nora no"], [false, true]),
            (&["don't send one to Theo"], [true, false]),
            (&["espera"], [false, false]),
            (&["espera", "gracias"], [false, false]),
            (&["espera", "sigue"], [true, true]),
            (&["espera", "vale, envíalo"], [true, true]),
            (&["espera", "bórralos"], [false, false]),
            (&["no mandes más", "sigue"], [true, true]),
            (&["solo a Ada"], [false, false]),
            (&["only to Nora", "go on"], [false, false]),
            (&["go on, but not to the others"], [false, false]),
            (&["a Theo no", "vale, sigue"], [true, false]),
            (&["pregúntame antes"], [false, false]),
            (&["pregúntame antes de cada uno", "sigue"], [false, false]),
        ] {
            let mut agreed = yes_to(&["Nora", "Theo"]);
            words.iter().for_each(|words| agreed.hears(words));
            let mut is = vec![agreed.covers()];
            agreed.stands(to(&["Theo"]));
            is.push(agreed.covers());
            assert_eq!(is, covers, "{words:?}");
        }
    }
}

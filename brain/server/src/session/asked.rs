//! What the user asked for. The safety gate has to know it: what they said to
//! send is sent, and a click on something without a name is harmless or not by
//! what it is for.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dardo_gate::{
    AskedFor, Asks, Effects, Reply, approves, asks_first, is_for_the_rest, is_still, is_worth, is_yes_or_no, pays_for,
    reader, refers_back,
};
use dardo_lines::Element;
use dardo_live::{Since, names_it};
use dardo_text::text::{len, suffix};

use super::agreed::Agreed;
use super::paying::Paying;

/// Of what the user said, in characters. They see the end of it.
pub const MAX_WORDS: usize = 400;

/// What some lines are for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cause {
    /// In anybody's words.
    pub task: String,
    /// It is what they said or wrote, word for word.
    pub is_theirs: bool,
    /// By the user, in theirs.
    pub asked: AskedFor,
    /// They are about nothing that is on the screen: they run also while the
    /// app keeps it back, or is late with it.
    pub blind: bool,
}

impl Cause {
    /// The user's request, word for word.
    pub fn request(words: String) -> Cause {
        Cause {
            asked: AskedFor::in_words(&words),
            task: words,
            is_theirs: true,
            ..Cause::default()
        }
    }

    /// Their words are the line.
    pub fn this_line() -> Cause {
        Cause {
            asked: AskedFor::this_line(),
            ..Cause::default()
        }
    }

    /// Their words are a text, and that it is to be sent.
    pub fn this_message() -> Cause {
        Cause {
            asked: AskedFor::this_message(),
            ..Cause::default()
        }
    }

    /// Their words are a text, and they did not say to send it.
    pub fn this_text() -> Cause {
        Cause {
            asked: AskedFor::this_text(),
            ..Cause::default()
        }
    }
}

/// What they said themselves, word for word, each time on a line of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Theirs {
    /// Of late.
    pub all: String,
    /// What they want now, which ends that.
    pub now: String,
    /// What the model asked them, when they said yes to it and nothing else.
    pub yes_to: String,
}

impl Theirs {
    pub fn request(words: &str) -> Theirs {
        Theirs {
            all: words.into(),
            now: words.into(),
            yes_to: String::new(),
        }
    }
}

struct Said {
    words: String,
    complete: bool,
    /// It is about what was said before it.
    goes_on: bool,
    /// What the model had told them by then.
    to: String,
    /// What they had said against, and it is in the way no longer: see [`AskedFor::settles`].
    settled: Effects,
}

/// What was pressed to pay.
#[derive(Clone)]
struct Pressed {
    /// Those that came before it have a lower one.
    nth: usize,
    /// If anybody knows it.
    button: Option<Element>,
    /// What they were told that goes out by it, if anybody knew.
    sum: Option<String>,
    /// The model wanted to press it again, and has heard that it may be paid.
    is_told: bool,
    /// It looks like a step on the way to what came after it. Nobody knows that it was one.
    is_behind: bool,
    /// Nothing was paid by it, as the model has read on the page.
    is_refused: bool,
}

impl Pressed {
    /// It is the last one, as far as anybody knows, and what came of it is not known.
    fn may_be_it(&self) -> bool {
        !self.is_behind && !self.is_refused
    }

    /// This one is called the same, and it is where that one was.
    fn is(&self, button: &Element) -> bool {
        let then = self.button.as_ref();
        then.is_some_and(|then| is_still(then, button) && then.area.is_where(button.area))
    }

    /// It led to `last`, as "Buy now" does to "Place order". One that cost something else, or was for something else, was
    /// another payment, whose page is gone by now: "Pagar agua" and "Pagar gas".
    fn is_a_step_to(&self, last: &Pressed) -> bool {
        let what = |it: &Pressed| pays_for(it.button.as_ref()?.name());
        let is_another = match (&self.sum, &last.sum) {
            (Some(sum), Some(other)) => !is_worth(sum, other),
            _ => what(self).zip(what(last)).is_some_and(|(it, other)| it != other),
        };
        self.is_behind && !self.is_refused && !is_another
    }
}

#[derive(Default)]
pub struct Asked {
    /// Of one request, with what they said about it since.
    once: Option<RefCell<Cause>>,
    /// While it was carried out, each time on a line of its own.
    meanwhile: RefCell<String>,
    /// In a conversation: each time the user spoke, the last time last.
    said: RefCell<Vec<Said>>,
    /// What the model said last.
    told: RefCell<String>,
    /// The line that was announced last, and they let it go. Until something runs,
    /// or they say something.
    let_go: RefCell<Option<String>>,
    /// What the model wrote for their last request, line by line.
    wrote: RefCell<String>,
    /// Nothing came of that request yet: no line, and not even a question.
    is_new: Cell<bool>,
    /// Who gets the messages that are written where the model is, as far as
    /// anybody knows.
    reader: RefCell<Option<String>>,
    /// Their yes to a list of messages, once they were asked for one.
    agreed: RefCell<Option<Agreed>>,
    /// Since the model last saw the screen a line may have brought another chat.
    is_elsewhere: Cell<bool>,
    /// What was pressed to pay for their last request, and is not paid as far as anybody knows.
    pressed: RefCell<Vec<Pressed>>,
    /// The sum that they were told last.
    sum: RefCell<Option<String>>,
    /// The payment that they were asked about last, for an app that shows what comes of it.
    paying: RefCell<Option<Rc<Paying>>>,
}

impl Asked {
    pub fn once(cause: Cause) -> Rc<Asked> {
        Rc::new(Asked {
            once: Some(cause.into()),
            ..Asked::default()
        })
    }

    /// What they said to a line of it that waited for them. Unless it was a
    /// yes, nothing goes by itself until they ask for it again. Who is only told (`asks`)
    /// has to say no for that: whatever else they say is no reason to ask them line by line.
    pub fn answered(&self, reply: &Reply, asks: Asks) {
        match reply {
            Reply::Yes | Reply::YesToAll(_) => self.is_clear(),
            Reply::Else(words) => self.says_of_the_list(words, &AskedFor::in_words(words)),
            _ => {}
        }
        let words = match reply {
            Reply::Yes | Reply::Nothing | Reply::Gone => return,
            Reply::No => "not yet",
            Reply::YesToAll(words) => words,
            Reply::Else(words) if asks.only_tells() => words,
            Reply::Else(words) => &format!("not yet\n{words}"),
        };
        match &self.once {
            Some(cause) => cause.borrow_mut().asked.hears(words),
            None => self.notes(words, true, true),
        }
    }

    /// They said yes to what does this, or the model looks twice at it: see
    /// [`AskedFor::settles`].
    pub fn settles(&self, does: &Effects) {
        match &self.once {
            Some(cause) => cause.borrow_mut().asked.settles(does),
            None => {
                let mut said = self.said.borrow_mut();
                said.iter_mut().for_each(|said| said.settled.extend(does));
            }
        }
    }

    /// There is a list of messages to several people. From now on none goes out without a yes
    /// to it or to that list, whatever they had asked for.
    pub fn begins_a_list(&self) {
        self.agreed.borrow_mut().get_or_insert_default().begins();
    }

    /// See [`Agreed::had_one`].
    pub fn had_one(&self, to: &[String]) -> bool {
        self.agreed.borrow().as_ref().is_some_and(|agreed| agreed.had_one(to))
    }

    /// They want a message to go out to each of these: see [`Agreed::yes`].
    pub fn agrees(&self, to: Vec<String>, is_left: bool) {
        self.agreed.borrow_mut().get_or_insert_default().yes(to, is_left);
    }

    /// The same of those who are left on a list that goes on as it was. `since`: see
    /// [`Since::said`].
    pub fn goes_on_with(&self, to: Vec<String>, since: &str) {
        let asks_first = self.asks_first(since);
        let mut agreed = self.agreed.borrow_mut();
        agreed.get_or_insert_default().goes_on(to, since, asks_first);
    }

    /// They said of late, or `since` they said yes to a list, that they want to be asked first.
    /// A yes since then was to one thing.
    pub fn asks_first(&self, since: &str) -> bool {
        let of_the_list = self.agreed.borrow().as_ref().is_some_and(Agreed::asks_first);
        let of_late = self.said.borrow().iter().any(|said| asks_first(&said.words));
        of_the_list || of_late || since.lines().any(asks_first) || self.cause().asked.asks_first()
    }

    /// See [`dardo_live::Desk::since_their_yes`]. What they had asked for in the first place the
    /// model has read before it writes its list.
    pub fn since_their_yes(&self) -> Since {
        if let Some(agreed) = self.agreed.borrow().as_ref() {
            return agreed.since();
        }
        let said = self.said.borrow();
        let later = request(&said).get(1..).unwrap_or_default();
        Since {
            said: format!("{}{}", self.meanwhile.borrow(), lines(later)),
            went_to: vec![],
        }
    }

    /// The list of the model, each time that it changes. `open`: who has no message yet, of
    /// one that they said yes to, and nobody when it is another list. What they wanted since
    /// can have ended that yes, and it does not come back by itself.
    pub fn list(&self, open: Vec<String>) {
        let mut agreed = self.agreed.borrow_mut();
        if agreed.is_some() || !open.is_empty() {
            agreed.get_or_insert_default().stands(open);
        }
    }

    /// Whether they said yes to the message that goes out next, with others on a list.
    /// `None`: there is no such list.
    pub fn is_on_their_list(&self) -> Option<bool> {
        self.agreed.borrow().as_ref().map(Agreed::covers)
    }

    /// Whether somebody else on that list gets one by their yes.
    pub fn has_a_next(&self) -> bool {
        self.agreed.borrow().as_ref().is_some_and(Agreed::has_a_next)
    }

    /// A message goes out to somebody. Whether it is one of that list.
    pub fn goes_out(&self) -> bool {
        self.agreed.borrow_mut().as_mut().is_some_and(Agreed::goes_out)
    }

    /// That one did not after all.
    pub fn stays(&self) {
        self.agreed.borrow_mut().iter_mut().for_each(Agreed::stays);
    }

    /// Who on that list may have theirs already, for the model to look. Once.
    pub fn may_have_theirs(&self) -> Option<String> {
        self.agreed.borrow_mut().as_mut()?.may_have_theirs()
    }

    /// Who gets the next one by that yes, when nobody has seen whether it is their chat that
    /// is open now.
    pub fn unseen_chat_of(&self) -> Option<String> {
        let agreed = self.agreed.borrow();
        let goes_to = agreed.as_ref().filter(|_| self.is_elsewhere.get())?.goes_to();
        goes_to.cloned()
    }

    /// A line may bring the chat of somebody else.
    pub fn moves_on(&self) {
        self.is_elsewhere.set(true);
    }

    /// The model sees what its lines did.
    pub fn looks(&self) {
        self.is_elsewhere.set(false);
        if let Some(paying) = self.paying() {
            paying.is_seen();
        }
    }

    /// They are asked about another payment, or about the same one at another price. `sum`: what goes out by it.
    pub fn pays(&self, paying: Option<Rc<Paying>>, sum: Option<String>) {
        self.sum.replace(sum);
        if let Some(before) = self.paying.replace(paying) {
            before.is_followed();
        }
    }

    pub fn paying(&self) -> Option<Rc<Paying>> {
        self.paying.borrow().clone()
    }

    /// Nobody works for what they asked for any more, nor looks what came of it.
    pub fn is_over(&self) {
        self.paying.take();
    }

    /// The same: it is done, and nobody was asked to look what came of a payment.
    pub fn is_done(&self) {
        if let Some(paying) = self.paying.take() {
            paying.is_left();
        }
    }

    /// The same, and the model has said to them what there is to say.
    pub fn is_told(&self) {
        if let Some(paying) = self.paying.take() {
            paying.is_told();
        }
    }

    /// This is pressed now, and money goes out by it.
    pub fn presses_to_pay(&self, button: Option<&Element>) {
        let mut pressed = self.pressed.borrow_mut();
        let nth = pressed.iter().map(|it| it.nth + 1).max().unwrap_or(0);
        pressed.push(Pressed {
            nth,
            button: button.cloned(),
            sum: self.sum.borrow().clone(),
            is_told: false,
            is_behind: false,
            is_refused: false,
        });
    }

    /// That one was not after all.
    pub fn was_not_pressed(&self) {
        self.pressed.borrow_mut().pop();
    }

    /// Of a window that shows all of this the model wants to press `button` next. When nothing is
    /// there that was pressed before, that was a step on the way to it, as "Buy now" is to
    /// "Place order".
    pub fn goes_on_to(&self, button: &Element, listed: &[Element]) {
        let shows = |it: &Element| listed.iter().any(|one| is_still(it, one));
        let mut pressed = self.pressed.borrow_mut();
        let mut last = pressed.iter().filter(|it| it.may_be_it()).map(|it| it.button.as_ref());
        let is_behind = last.all(|it| it.is_some_and(|it| !is_still(it, button) && !shows(it)));
        if is_behind && shows(button) {
            pressed.iter_mut().for_each(|it| it.is_behind = true);
        }
    }

    /// The model wants to use `button` next, and it was pressed to pay before: that was no step on the way to anything.
    /// The page has gone back to the basket, or they are at it for the second time, and all of it may be paid.
    pub fn comes_back_to(&self, button: &Element) {
        let mut pressed = self.pressed.borrow_mut();
        let is_it = |it: &Pressed| !it.is_refused && it.button.as_ref().is_some_and(|it| is_still(it, button));
        if pressed.iter().any(is_it) {
            pressed.iter_mut().for_each(|it| it.is_behind = false);
            // It is the one that they hear of.
            pressed.sort_by_key(is_it);
        }
    }

    /// The page has said what came of the last one that was pressed, and so of each step on the way to it. Of all others
    /// that says nothing: one was refused before, and of another nobody knows anything to this day.
    pub fn is_answered(&self, is_paid: bool) {
        let mut pressed = self.pressed.borrow_mut();
        // They may have come back to one before it since.
        let newest = |is_one: fn(&Pressed) -> bool| pressed.iter().filter(|it| is_one(it)).max_by_key(|it| it.nth);
        let Some(last) = newest(Pressed::may_be_it)
            .or_else(|| newest(|it| !it.is_refused))
            .cloned()
        else {
            return;
        };
        let is_about = |it: &Pressed| it.nth == last.nth || it.is_a_step_to(&last);
        match is_paid {
            true => pressed.retain(|it| !is_about(it)),
            false => pressed
                .iter_mut()
                .filter(|it| is_about(it))
                .for_each(|it| it.is_refused = true),
        }
    }

    /// See [`AskedFor::with_a_payment`].
    pub fn may_be_paid(&self) -> Option<String> {
        let pressed = self.pressed.borrow();
        let last = pressed.iter().rfind(|it| it.may_be_it())?;
        Some(last.button.as_ref().map_or("", Element::name).into())
    }

    /// See [`AskedFor::with_another_try`].
    pub fn was_refused(&self) -> bool {
        self.pressed.borrow().iter().any(|it| it.is_refused)
    }

    /// Whether this was pressed to pay already, for the model to look. Once.
    pub fn may_be_paid_by(&self, button: &Element) -> bool {
        let mut all = self.pressed.borrow_mut();
        let Some(pressed) = all.iter_mut().find(|it| !it.is_told && !it.is_refused && it.is(button)) else {
            return false;
        };
        pressed.is_told = true;
        true
    }

    /// `asked`: what they asked for with these words, which can be those of a model.
    fn says_of_the_list(&self, words: &str, asked: &AskedFor) {
        if let Some(agreed) = self.agreed.borrow_mut().as_mut() {
            agreed.hears(words);
            agreed.asks_for(asked);
        }
    }

    /// See [`Agreed::is_open`].
    pub fn is_at_a_list(&self) -> bool {
        self.agreed.borrow().as_ref().is_some_and(Agreed::is_open)
    }

    /// See [`Agreed::is_clear`].
    pub fn is_clear(&self) {
        self.agreed.borrow_mut().iter_mut().for_each(Agreed::is_clear);
    }

    /// Something comes of their last request, and they may say yes to that.
    pub fn begins(&self) {
        self.is_new.set(false);
    }

    /// The model says this. What they say next may be the answer.
    pub fn told(&self, words: &str) {
        self.begins();
        self.told.replace(words.into());
    }

    /// The model writes this line.
    pub fn writes(&self, line: &str) {
        self.begins();
        let mut wrote = self.wrote.borrow_mut();
        wrote.push_str(line);
        wrote.push('\n');
    }

    /// The model sees the screen now, and this has the keys there.
    pub fn sees(&self, keys: Option<&Element>) {
        if let Some(who) = keys.and_then(reader) {
            self.reader.replace(Some(who.into()));
        }
    }

    /// Something is written now, and nobody has said for whom.
    pub fn types(&self) {
        self.agreed.borrow_mut().iter_mut().for_each(Agreed::writes);
    }

    /// Whether the model may write to them. It was at their chat already, or the
    /// user or one of its lines named them. If not, it hears who that is, and may
    /// once it has looked. Of a list that they said yes to all are named, and what
    /// is written is for the next one.
    pub fn knows(&self, who: &str) -> bool {
        // Its field says whose chat it is.
        self.is_elsewhere.set(false);
        let before = self.reader.replace(Some(who.into()));
        let of_the_list = self.agreed.borrow_mut().as_mut().and_then(|agreed| agreed.is_for(who));
        if let Some(is_known) = of_the_list {
            return is_known;
        }
        // One request begins where the user is.
        let was_there = before.map_or(self.once.is_some(), |before| before == who);
        was_there || names_it(&self.cause().task, who) || names_it(&self.wrote.borrow(), who)
    }

    /// They were told that this line runs now, and did not stop it.
    pub fn lets_go(&self, line: String) {
        self.let_go.replace(Some(line));
    }

    /// They have just let that go, and it did not run: its place had changed. Only
    /// the next one that has to be announced can be that.
    pub fn has_let_go(&self, line: &str) -> bool {
        self.let_go.take().is_some_and(|let_go| let_go == line)
    }

    /// A line did what it says.
    pub fn ran(&self) {
        self.let_go.take();
    }

    /// They said this while one request is carried out, and to somebody else.
    pub fn overhear(&self, words: &str) {
        self.let_go.take();
        self.says_of_the_list(words, &AskedFor::in_words(words));
        if let Some(cause) = &self.once {
            cause.borrow_mut().asked.overhears(words);
            *self.meanwhile.borrow_mut() += &format!("{words}\n");
        }
    }

    /// They want `more` of whoever carries that one request out, and `asked` for it.
    pub fn adds(&self, more: &str, asked: AskedFor) {
        self.says_of_the_list(more, &asked);
        self.is_clear();
        if let Some(cause) = &self.once {
            let mut cause = cause.borrow_mut();
            cause.task = format!("{}\n{more}", cause.task);
            // A model may have put that in words.
            cause.is_theirs = false;
            cause.asked.adds(asked);
            *self.meanwhile.borrow_mut() += &format!("{more}\n");
        }
    }

    pub fn hear(&self, words: &str, complete: bool, goes_on: bool) {
        if complete {
            if !goes_on && !is_yes_or_no(words) {
                // They want something else now.
                self.agreed.take();
                if !refers_back(words) && !is_for_the_rest(words) {
                    self.pressed.take();
                }
            }
            self.says_of_the_list(words, &AskedFor::in_words(words));
            self.is_clear();
        }
        self.notes(words, complete, goes_on);
    }

    fn notes(&self, words: &str, complete: bool, goes_on: bool) {
        self.let_go.take();
        if complete && !goes_on {
            self.wrote.take();
            self.is_new.set(true);
        }
        let mut said = self.said.borrow_mut();
        said.pop_if(|last| !last.complete);
        if goes_on && self.is_new.get() && approves(words) {
            // Nobody can agree to what is still to come.
            return;
        }
        said.push(Said {
            words: words.into(),
            complete,
            goes_on: goes_on || refers_back(words),
            to: self.told.borrow().clone(),
            settled: Effects::new(),
        });
        let too_old = said.iter().rev().scan(0, |length, said| {
            *length += len(&said.words);
            (*length <= MAX_WORDS).then_some(())
        });
        // The last one stays, however long it is.
        let kept = too_old.count().max(1);
        let old = said.len() - kept;
        said.drain(..old);
    }

    /// `None`: somebody else put in words what this is for.
    pub fn in_their_words(&self) -> Option<Theirs> {
        let Some(cause) = &self.once else {
            let said = self.said.borrow();
            let yes = said.last().filter(|said| approves(&said.words));
            return Some(Theirs {
                all: lines(&said),
                now: lines(request(&said)),
                yes_to: yes.map(|said| said.to.clone()).unwrap_or_default(),
            });
        };
        let cause = cause.borrow();
        cause.is_theirs.then(|| Theirs::request(&cause.task))
    }

    pub fn cause(&self) -> Cause {
        if let Some(cause) = &self.once {
            return cause.borrow().clone();
        }
        let said = self.said.borrow();
        let told = said.last().map_or("", |said| &said.to);
        let turns = request(&said).iter().map(|said| (&*said.words, &said.settled));
        Cause {
            task: end(&lines(&said)).trim().into(),
            is_theirs: true,
            asked: AskedFor::in_turns(&turns.collect::<Vec<_>>())
                .to(told)
                .in_the_tongue_of(&lines(&said)),
            ..Cause::default()
        }
    }
}

/// The last one, with what they said about it since.
fn request(said: &[Said]) -> &[Said] {
    let begins = said.iter().rposition(|said| !said.goes_on);
    &said[begins.unwrap_or(0)..]
}

/// Each time they spoke on a line of its own.
fn lines(said: &[Said]) -> String {
    let words: Vec<_> = said.iter().map(|said| said.words.as_str()).collect();
    words.join("\n")
}

/// The last of it, when it is long.
pub fn end(words: &str) -> &str {
    suffix(words, len(words).saturating_sub(MAX_WORDS))
}

#[cfg(test)]
mod tests {
    use std::slice;

    use dardo_gate::Effect;
    use dardo_lines::Area;
    use dardo_lines::testing::element;

    use super::*;

    #[test]
    fn knows_what_was_said_and_what_is_being_said() {
        let asked = Asked::default();
        assert_eq!(asked.cause(), Cause::request(String::new()));
        asked.hear("write to", false, false);
        assert_eq!(asked.cause().task, "write to");
        asked.hear("write to Ana", true, false);
        asked.hear("and", false, false);
        asked.hear("and send it", false, false);
        assert_eq!(asked.cause().task, "write to Ana\nand send it");
        asked.hear("and send it", true, false);
        assert_eq!(asked.cause().task, "write to Ana\nand send it", "once");
    }

    /// Until the model that writes to them has heard it, or they say yes to one of them.
    #[test]
    fn what_can_be_about_the_others_waits_for_somebody_who_knows() {
        let hears: fn(&Asked, &str) = |asked, words| asked.adds(words, AskedFor::in_words(words));
        for (words, covers) in [("nur an Ada", true), ("solo a Ada", false)] {
            let list = |asked: &Asked| asked.agrees(["Nora", "Theo", "Ada"].map(str::to_owned).to_vec(), false);
            let once = Asked::once(Cause::request("tell each of them that I moved".into()));
            list(&once);
            assert_eq!(once.is_on_their_list(), Some(true));
            once.overhear(words);
            assert_eq!(once.is_on_their_list(), Some(false), "{words}");
            hears(&once, words);
            assert_eq!(once.is_on_their_list(), Some(covers), "{words}");
            once.overhear(words);
            once.answered(&Reply::Yes, Asks::First);
            assert_eq!(once.is_on_their_list(), Some(covers), "{words}");
            let conversation = Asked::default();
            conversation.hear("tell each of them that I moved", true, false);
            list(&conversation);
            conversation.hear(words, true, true);
            assert_eq!(conversation.is_on_their_list(), Some(covers), "{words}");
        }
    }

    /// Who is only told of things has to say no. Whatever else they say to one of them is no
    /// reason to ask them line by line from there on.
    #[test]
    fn only_a_no_holds_back_what_they_are_told_of() {
        let begins: [fn() -> Rc<Asked>; 2] = [
            || Asked::once(Cause::request("tidy up".into())),
            || {
                let asked = Asked::default();
                asked.hear("tidy up", true, false);
                asked.into()
            },
        ];
        let lets_send = |asked: &Asked| asked.cause().asked.lets_send();
        let to = |words: &str| Reply::Else(words.into());
        for begin in begins {
            for (reply, first, told) in [
                (Reply::Yes, true, true),
                (Reply::Nothing, true, true),
                (Reply::No, false, false),
                (to("cinco"), false, true),
                (to("and the desk as well"), false, true),
                (to("no, wait"), false, false),
            ] {
                for (asks, goes) in [(Asks::First, first), (Asks::Announces, told), (Asks::AtOnce, told)] {
                    let asked = begin();
                    asked.answered(&reply, asks);
                    assert_eq!(lets_send(&asked), goes, "{reply:?}, {asks:?}");
                    // One yes, or one more look, and that is over. Until they say it again.
                    asked.settles(&Effects::from([Effect::Deletes]));
                    assert!(lets_send(&asked), "{reply:?}, {asks:?}");
                    asked.answered(&Reply::No, asks);
                    assert!(!lets_send(&asked), "{reply:?}, {asks:?}");
                }
            }
            let asked = begin();
            asked.answered(&Reply::No, Asks::First);
            asked.answered(&Reply::YesToAll("sí a todo".into()), Asks::First);
            assert!(asked.cause().asked.asks_nothing() && lets_send(&asked));
        }
    }

    /// Nor are the words of that one in it: a password can be among them.
    #[test]
    fn a_new_request_asks_for_nothing_of_the_one_before() {
        let asks_for = |said: &[(&str, bool)], request: &str| {
            let asked = Asked::default();
            for (words, goes_on) in said {
                asked.hear(words, true, *goes_on);
            }
            let all: Vec<&str> = said.iter().map(|(words, _)| *words).collect();
            let wants = AskedFor::in_words(request).in_the_tongue_of(&all.join("\n"));
            assert_eq!(asked.cause().asked, wants, "{said:?}");
        };
        asks_for(
            &[("send it to Ana", false), ("open the calendar", false)],
            "open the calendar",
        );
        // It was still under way, or the model asked something.
        asks_for(
            &[("send it to Ana", false), ("the one from work", true)],
            "send it to Ana\nthe one from work",
        );
        asks_for(
            &[("send it to Ana", false), ("no, wait", true)],
            "send it to Ana\nno, wait",
        );
        // The words say so themselves.
        asks_for(
            &[("mándaselo a Ana", false), ("y a Juan también", false)],
            "mándaselo a Ana\ny a Juan también",
        );
        asks_for(
            &[("borra la nota", false), ("abre el correo", false), ("otra vez", false)],
            "abre el correo\notra vez",
        );
    }

    #[test]
    fn a_yes_is_for_what_came_of_their_request() {
        let nothing: fn(&Asked) = |_| {};
        for (comes, means) in [
            (nothing, "press that"),
            (|asked| asked.writes("click 40 20"), "press that\nyes"),
            (|asked| asked.told("Really?"), "press that\nyes"),
        ] {
            let asked = Asked::default();
            asked.hear("open the settings", true, false);
            asked.writes("open \"Settings\"");
            asked.hear("press that", true, false);
            comes(&asked);
            for complete in [false, true] {
                asked.hear("yes", complete, true);
                assert_eq!(asked.cause().asked, AskedFor::in_words(means));
            }
        }
        // It is about the screen when it is all that they say.
        let asked = Asked::default();
        asked.hear("yes", true, false);
        assert_eq!(asked.cause().asked, AskedFor::in_words("yes"));
    }

    #[test]
    fn a_model_writes_to_whom_it_sees_or_somebody_names() {
        let field = |name: &str| element("AXTextArea", name);
        for (seen, said, wrote, who, knows) in [
            ("Type a message to Ana", "", "", "Ana", true),
            ("Type a message to Ana", "tell her at six", "press cmd+a", "Bob", false),
            ("Type a message to Ana", "tell Bob", "", "Bob Ruiz", true),
            ("Type a message to Ana", "tell my mum", "type \"Mum\"", "Mum", true),
            // Nobody knows where it was.
            ("Search", "answer the first one", "click 200 90", "Bob", false),
            ("Search", "answer Bob", "click 200 90", "Bob", true),
        ] {
            let asked = Asked::default();
            asked.sees(Some(&field(seen)));
            asked.hear(said, true, false);
            asked.writes(wrote);
            // What has the keys now takes no message, or nobody can say.
            asked.sees(Some(&field("Search")));
            asked.sees(None);
            assert_eq!(asked.knows(who), knows, "{who} after {seen}, {said:?}, {wrote:?}");
            assert!(asked.knows(who), "it looks before it writes again");
        }
        // They are at that chat, and send what is written there.
        assert!(Asked::once(Cause::request("send it".into())).knows("Bob"));
    }

    /// "Pay" is there for each of the bills in a list. What was pressed is known until they
    /// want something else.
    #[test]
    fn knows_what_it_has_pressed_to_pay() {
        let pay = |y| Element {
            area: Area { x: 10, y, w: 80, h: 20 },
            ..element("AXButton", "Pay")
        };
        let asked = Asked::default();
        asked.hear("pay both bills", true, false);
        assert_eq!((asked.may_be_paid(), asked.may_be_paid_by(&pay(100))), (None, false));
        asked.presses_to_pay(Some(&pay(100)));
        assert_eq!(asked.may_be_paid().as_deref(), Some("Pay"));
        assert!(!asked.may_be_paid_by(&pay(140)), "it is the other bill");
        assert!(asked.may_be_paid_by(&pay(104)), "it has moved a bit");
        assert!(!asked.may_be_paid_by(&pay(104)), "the model hears that once");
        asked.presses_to_pay(None);
        asked.was_not_pressed();
        assert_eq!(asked.may_be_paid().as_deref(), Some("Pay"), "the first one was");
        for (words, goes_on, is_known) in [
            ("yes", false, true),
            ("and the letters as well", false, true),
            ("only the first one", true, true),
            ("read my mail", false, false),
        ] {
            asked.hear(words, true, goes_on);
            assert_eq!(asked.may_be_paid().is_some(), is_known, "{words}");
        }
    }

    #[test]
    fn a_step_on_the_way_is_behind_them_once_its_button_is_gone() {
        let [buy, order, search] = ["Buy now", "Place order", "Search"].map(|name| element("AXButton", name));
        for (pressed, next, listed, is_known) in [
            (Some(&buy), &order, &[&search, &order][..], false),
            // It is there still, or it is the same one.
            (Some(&buy), &order, &[&order, &buy], true),
            (Some(&buy), &buy, &[&search], true),
            // They have another window in front.
            (Some(&buy), &order, &[&search], true),
            // Nobody knows what it was.
            (None, &order, &[&order], true),
        ] {
            let asked = Asked::default();
            asked.presses_to_pay(pressed);
            let listed: Vec<Element> = listed.iter().map(|&it| it.clone()).collect();
            asked.goes_on_to(next, &listed);
            assert_eq!(asked.may_be_paid().is_some(), is_known, "{pressed:?}, {listed:?}");
        }
    }

    /// The page fell back to the basket, or says for a while that it is at work, and the model clicks on something else
    /// there. Nobody has said that it is paid, or that it is not.
    #[test]
    fn what_they_come_back_to_was_no_step_on_the_way() {
        let named = |name: &str| element("AXButton", name);
        let [pay, shop, buy] = ["Pagar 18,40 €", "Volver a la tienda", "Comprar ya"].map(named);
        let asked = Asked::default();
        let goes_to = |button: &Element| {
            asked.comes_back_to(button);
            asked.goes_on_to(button, slice::from_ref(button));
            asked.may_be_paid()
        };
        asked.presses_to_pay(Some(&pay));
        assert_eq!(goes_to(&shop), None);
        // In a second round "Buy now" comes first, and it wipes out nothing.
        assert_eq!(goes_to(&buy), None);
        asked.presses_to_pay(Some(&buy));
        assert_eq!(goes_to(&shop), None);
        // By now there are two of them in the basket.
        for again in ["Pagar 36,80 €", "Pagar 18,40 €"] {
            assert_eq!(goes_to(&named(again)).as_deref(), Some("Pagar 18,40 €"), "{again}");
        }
        assert!(asked.may_be_paid_by(&pay), "the model looks at the page first");
        // It says that it is paid. Two were pressed, and nobody knows of which one that is true.
        asked.is_answered(true);
        assert_eq!(goes_to(&pay).as_deref(), Some("Pagar 18,40 €"));
        asked.is_answered(true);
        assert_eq!((goes_to(&pay), asked.was_refused()), (None, false));
    }

    /// The model has read that, and it can be wrong. So it is not forgotten, but nothing may be paid by it either.
    #[test]
    fn what_was_refused_is_no_payment_and_the_next_one_is_another_try() {
        let [pay, confirm] = ["Pagar 18,40 €", "Confirmar"].map(|name| element("AXButton", name));
        let asked = Asked::default();
        asked.hear("paga la factura", true, false);
        assert!(!asked.was_refused());
        asked.presses_to_pay(Some(&pay));
        asked.is_answered(false);
        asked.comes_back_to(&pay);
        assert_eq!((asked.may_be_paid(), asked.may_be_paid_by(&pay)), (None, false));
        assert!(asked.was_refused());
        // Of the second one nobody has read anything yet.
        asked.presses_to_pay(Some(&pay));
        asked.goes_on_to(&confirm, &[pay.clone(), confirm.clone()]);
        assert_eq!(asked.may_be_paid().as_deref(), Some("Pagar 18,40 €"));
        assert!(asked.may_be_paid_by(&pay));
        asked.goes_on_to(&confirm, slice::from_ref(&confirm));
        assert_eq!((asked.may_be_paid(), asked.was_refused()), (None, true));
        asked.hear("lee mi correo", true, false);
        assert!(!asked.was_refused(), "they want something else");
    }

    /// "Paga las tres facturas". What one page says is about the one that was pressed there.
    #[test]
    fn what_the_page_says_of_one_payment_says_nothing_of_the_others() {
        let named = |name: &str| element("AXButton", name);
        let [water, gas, buy, order] = ["Pagar agua", "Pagar gas", "Comprar ya", "Hacer el pedido"].map(named);
        let begins = || {
            let asked = Asked::default();
            asked.hear("paga las tres facturas", true, false);
            asked
        };
        let presses = |asked: &Asked, button: &Element, sum: Option<&str>| {
            asked.comes_back_to(button);
            asked.goes_on_to(button, slice::from_ref(button));
            asked.pays(None, sum.map(str::to_owned));
            asked.presses_to_pay(Some(button));
        };
        let goes_to = |asked: &Asked, button: &Element| {
            asked.comes_back_to(button);
            asked.goes_on_to(button, slice::from_ref(button));
            asked.may_be_paid()
        };
        // The water was refused, as the model has read, and it can be wrong. The gas is paid.
        let asked = begins();
        presses(&asked, &water, None);
        asked.is_answered(false);
        presses(&asked, &gas, None);
        asked.is_answered(true);
        assert_eq!((goes_to(&asked, &water), asked.was_refused()), (None, true));
        // Nobody knows anything of the water, and its page is gone, as if it had been a step on the way to the gas.
        let pay = named("Pagar");
        for (first, second, sums) in [
            (&water, &gas, [None, None]),
            (&pay, &order, [Some("23,10 €"), Some("45,00 €")]),
        ] {
            let asked = begins();
            presses(&asked, first, sums[0]);
            presses(&asked, second, sums[1]);
            asked.is_answered(true);
            assert_eq!(goes_to(&asked, second), None);
            assert_eq!(goes_to(&asked, first).as_deref(), Some(first.name()));
        }
        // The model goes back to the water before it says that the gas is paid.
        let asked = begins();
        presses(&asked, &water, None);
        presses(&asked, &gas, None);
        assert_eq!(goes_to(&asked, &water).as_deref(), Some("Pagar agua"));
        asked.is_answered(true);
        assert_eq!(asked.may_be_paid().as_deref(), Some("Pagar agua"));
        // They hear that nobody knows it, and want the others.
        for (words, stays) in [
            ("paga las que faltan", true),
            ("pay the rest", true),
            ("busca un café", false),
        ] {
            asked.hear(words, true, false);
            assert_eq!(asked.may_be_paid().is_some(), stays, "{words}");
        }
        // The page hung, and the same one was pressed again. The second one is refused.
        let asked = begins();
        presses(&asked, &water, Some("23,10 €"));
        presses(&asked, &water, Some("23,10 €"));
        asked.is_answered(false);
        assert_eq!(
            asked.may_be_paid().as_deref(),
            Some("Pagar agua"),
            "that may have been the first one"
        );
        assert!(asked.was_refused());
        // What was a step on the way is paid with it, or refused.
        for (first, sum) in [
            (None, Some("18,40 €")),
            (Some("18,40 €"), Some("18,40\u{a0}€")),
            (Some("18,40 €"), Some("€18.40")),
            (Some("18,40 €"), None),
        ] {
            for is_paid in [true, false] {
                let asked = begins();
                presses(&asked, &buy, first);
                presses(&asked, &order, sum);
                asked.is_answered(is_paid);
                assert_eq!(
                    (goes_to(&asked, &buy), asked.was_refused()),
                    (None, !is_paid),
                    "{first:?}, {sum:?}"
                );
            }
        }
        // The model had clicked on something else before it read that it was paid.
        let asked = begins();
        presses(&asked, &order, Some("18,40 €"));
        assert_eq!(goes_to(&asked, &named("Volver a la tienda")), None);
        asked.is_answered(true);
        assert_eq!(goes_to(&asked, &order), None);
    }

    #[test]
    fn what_a_model_put_in_words_is_not_in_theirs() {
        let asked = Asked::default();
        asked.hear("find the invoice", true, false);
        asked.hear("read me that page", true, false);
        asked.hear("only the end", true, true);
        let said = asked.in_their_words().unwrap();
        assert_eq!(said.all, "find the invoice\nread me that page\nonly the end");
        assert_eq!(said.now, "read me that page\nonly the end");
        assert_eq!(said.yes_to, "");
        asked.told("Shall I remember that?");
        asked.hear("yes", true, true);
        assert_eq!(asked.in_their_words().unwrap().yes_to, "Shall I remember that?");
        asked.hear(&"and the letter ".repeat(MAX_WORDS), true, true);
        let said = asked.in_their_words().unwrap();
        assert!(
            said.all.starts_with("and the letter ") && said.now.len() > MAX_WORDS,
            "all of the last"
        );
        let asked = Asked::once(Cause::request("find the invoice".into()));
        assert_eq!(asked.in_their_words(), Some(Theirs::request("find the invoice")));
        asked.adds("and the letter of Ana", AskedFor::in_words("that one too"));
        assert_eq!(asked.in_their_words(), None);
        let job = Cause {
            task: "find the invoice".into(),
            ..Cause::default()
        };
        assert_eq!(Asked::once(job).in_their_words(), None);
    }

    #[test]
    fn forgets_what_was_said_long_ago_and_nothing_of_a_request_in_writing() {
        let asked = Asked::default();
        asked.hear("send it", true, false);
        asked.hear(&"é".repeat(MAX_WORDS), true, true);
        assert_eq!(asked.cause(), Cause::request("é".repeat(MAX_WORDS)));
        asked.hear(&"a".repeat(2 * MAX_WORDS), true, true);
        assert_eq!(asked.cause().task, "a".repeat(MAX_WORDS));
        let task = Cause::request("send it ".repeat(100));
        assert_eq!(Asked::once(task.clone()).cause(), task);
    }
}

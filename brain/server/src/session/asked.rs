//! What the user asked for. The safety gate has to know it: what they said to
//! send is sent, and a click on something without a name is harmless or not by
//! what it is for.

mod open;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dardo_gate::{
    AskedFor, Asks, Effect, Effects, Reply, approves, asks_first, is_a_bare_no, is_another_try, is_still, is_worth,
    is_yes_or_no, pays_for, reader, refers_back, says_how_it_pays,
};
use dardo_lines::Element;
use dardo_live::{Since, names_it};
use dardo_text::text::{len, suffix};

pub use self::open::{Open, Payments, Pressing};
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
    /// No model writes them, so none can look at the page first.
    pub needs_no_model: bool,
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
    /// For which request of the session: see [`Open::request`].
    request: usize,
    /// If anybody knows it.
    button: Option<Element>,
    /// What they were told that goes out by it, if anybody knew.
    sum: Option<String>,
    /// The model wanted to press it again, and has heard that it may be paid.
    is_told: bool,
    /// It looks like a step on the way to what came after it. Nobody knows that it was one.
    is_behind: bool,
    /// Nothing was paid by it, as the model has read on the page. It read that of the one with this number, to which it
    /// was a step, or which it is.
    refused: Option<usize>,
    /// What was refused before, up to the one that this is another try of. They said yes to it.
    tries_again: Vec<Pressed>,
}

impl Pressed {
    /// It is the last one, as far as anybody knows, and what came of it is not known.
    fn may_be_it(&self) -> bool {
        !self.is_behind && !self.is_refused()
    }

    fn is_refused(&self) -> bool {
        self.refused.is_some()
    }

    /// Its own, and those of what it is another try of.
    fn numbers(&self) -> Vec<usize> {
        let before = self.tries_again.iter().flat_map(Pressed::numbers);
        before.chain([self.nth]).collect()
    }

    /// This one is called the same.
    fn is_called(&self, button: &Element) -> bool {
        self.button.as_ref().is_some_and(|then| is_still(then, button))
    }

    /// This one is, or one that it is another try of.
    fn knows(&self, button: &Element) -> bool {
        self.is_called(button) || self.tries_again.iter().any(|it| it.knows(button))
    }

    /// The same, and it is where that one was.
    fn is(&self, button: &Element) -> bool {
        let then = self.button.as_ref();
        self.is_called(button) && then.is_some_and(|then| then.area.is_where(button.area))
    }

    /// `None`: nobody knows both sums.
    fn costs_as_much(&self, other: &Pressed) -> Option<bool> {
        let sums = self.sum.as_deref().zip(other.sum.as_deref());
        sums.map(|(sum, other)| is_worth(sum, other))
    }

    /// What for, as its name says it: "Pagar agua".
    fn what(&self) -> Option<String> {
        pays_for(self.button.as_ref()?.name())
    }

    /// Their names say that they are for two things.
    fn is_for_another(&self, other: &Pressed) -> bool {
        self.what().zip(other.what()).is_some_and(|(it, other)| it != other)
    }

    /// It led to `last`, as "Buy now" does to "Place order". One that cost something else, or was for something else, was
    /// another payment, whose page is gone by now.
    fn is_a_step_to(&self, last: &Pressed) -> bool {
        let is_the_same = || !self.is_for_another(last);
        self.is_behind && !self.is_refused() && self.costs_as_much(last).unwrap_or_else(is_the_same)
    }
}

/// See [`is_another_try`].
fn tries_again(button: &Element) -> bool {
    button.names().into_iter().any(is_another_try)
}

/// The one that was refused, if `next` is another try of it. A name such as "Reintentar" says that of the last one that was
/// pressed, whatever came of that.
fn tried_again_by<'a>(pressed: &'a [Pressed], next: &Pressed) -> Option<&'a Pressed> {
    let button = next.button.as_ref()?;
    let says_so = tries_again(button);
    let is_it = |it: &&Pressed| match it.costs_as_much(next) {
        Some(false) => false,
        _ if says_so => true,
        Some(true) => it.is_refused() && !it.is_for_another(next),
        // "Pagar con PayPal", after a card that was declined.
        None => it.is_refused() && (it.knows(button) || says_how_it_pays(button.name()) && it.what().is_none()),
    };
    // Of two steps at the same price it is the one with that name.
    let it = pressed.iter().filter(is_it);
    let it = it.max_by_key(|it| (!says_so && it.knows(button), it.nth));
    it.filter(|it| it.is_refused())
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
    /// They were asked about the message that is next. A conversation drops that line as soon as they
    /// say something, and hears what it was a moment later.
    asks_of_the_next: Cell<bool>,
    /// Since the model last saw the screen a line may have brought another chat.
    is_elsewhere: Cell<bool>,
    /// What was pressed to pay and may be paid already, as whoever carries this out knows it.
    open: RefCell<Open>,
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

    /// They are asked about the message that is next, or no longer.
    pub fn asks_of_the_next(&self, yes: bool) {
        self.asks_of_the_next.set(yes);
    }

    /// They said this `no` to that message: see [`Agreed::refuses`].
    pub fn refuses_the_next(&self, no: &str) -> bool {
        self.agreed
            .borrow_mut()
            .as_mut()
            .is_some_and(|agreed| agreed.refuses(no))
    }

    /// They said yes to what does this, or the model looks twice at it: see
    /// [`AskedFor::settles`].
    pub fn settles(&self, does: &Effects) {
        if *does == Effects::from([Effect::Sends]) {
            self.agreed.borrow_mut().iter_mut().for_each(Agreed::is_looked_at);
        }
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
            ..Since::default()
        }
    }

    /// The list of the model, each time that it changes. `open`: who has no message yet, of
    /// one that they said yes to, and nobody when it is another list. `skipped`: who gets none on
    /// that. What they wanted since can have ended that yes, and it does not come back by itself.
    pub fn list(&self, open: Vec<String>, skipped: &[String]) {
        let mut agreed = self.agreed.borrow_mut();
        if agreed.is_some() || !open.is_empty() {
            let agreed = agreed.get_or_insert_default();
            agreed.skips(skipped, &open);
            agreed.stands(open);
        }
    }

    /// Whether they said yes to the message that goes out next, with others on a list.
    /// `None`: there is no such list.
    pub fn is_on_their_list(&self) -> Option<bool> {
        self.agreed.borrow().as_ref().map(Agreed::covers)
    }

    /// See [`Agreed::is_held_back`].
    pub fn is_held_back(&self) -> bool {
        self.agreed.borrow().as_ref().is_some_and(Agreed::is_held_back)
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

    /// This is pressed now, and money goes out by it. Where that is another try of one that was refused, they have said
    /// yes to it, and the payment that comes after it is a first one again.
    pub fn presses_to_pay(&self, button: Option<&Element>) {
        let mut open = self.open.borrow_mut();
        let Open {
            pressed,
            count,
            request,
            ..
        } = &mut *open;
        let mut next = Pressed {
            nth: *count,
            request: *request,
            button: button.cloned(),
            sum: self.sum.borrow().clone(),
            is_told: false,
            is_behind: false,
            refused: None,
            tries_again: vec![],
        };
        *count += 1;
        if let Some((nth, refused)) = tried_again_by(pressed, &next).map(|it| (it.nth, it.refused)) {
            let all = pressed.extract_if(.., |it| it.refused == refused);
            // What came after that one is still to come this time.
            next.tries_again = all.filter(|it| it.nth <= nth).collect();
        }
        pressed.push(next);
    }

    /// That one was not after all.
    pub fn was_not_pressed(&self) {
        let mut open = self.open.borrow_mut();
        let Open { pressed, over, .. } = &mut *open;
        let last = pressed.pop();
        over.extend(last.iter().map(|it| it.nth));
        pressed.extend(last.into_iter().flat_map(|it| it.tries_again));
    }

    /// Something was pressed to pay for this, and is not paid as far as anybody knows.
    pub fn was_pressed(&self) -> bool {
        !self.open.borrow().pressed.is_empty()
    }

    /// "Reintentar" can be about a payment. That was for this, or for what they wanted before it: "prueba con PayPal".
    pub fn can_be_tried_again(&self) -> bool {
        self.was_pressed() || !self.open.borrow().before.is_empty()
    }

    /// A line goes out that does something in an app.
    pub fn acts(&self) {
        self.open.borrow_mut().acts();
    }

    /// What may be paid already, as far as whoever carries this out knows.
    pub fn leaves_open(&self) -> Open {
        self.open.borrow().clone()
    }

    /// From now on whoever carries this out knows of that, too.
    pub fn takes_up(&self, open: &Open) {
        self.open.borrow_mut().takes_up(open);
    }

    /// This is a new request, in these words. Theirs can say that they want something else now. Those of another program
    /// say nothing of that.
    pub fn asks_anew(&self, words: &str) {
        let is_theirs = |cause: &RefCell<Cause>| cause.borrow().asked.program().is_none();
        let is_theirs = self.once.as_ref().is_none_or(is_theirs);
        let mut open = self.open.borrow_mut();
        match is_theirs {
            true => open.hears(words),
            false => open.is_for_another(),
        }
    }

    /// Of a window that shows all of this the model wants to press `button` next. When nothing is
    /// there that was pressed before, that was a step on the way to it, as "Buy now" is to
    /// "Place order". Where any of it is there again, all of it may be paid: PayPal hung, and they
    /// are back in the shop. What was pressed for another request was a payment of its own, whatever
    /// this window shows.
    pub fn goes_on_to(&self, button: &Element, listed: &[Element]) {
        let mut open = self.open.borrow_mut();
        let Open { pressed, request, .. } = &mut *open;
        let is_there = |it: &Pressed| !it.is_refused() && listed.iter().any(|one| it.knows(one));
        let is_unknown = |it: &Pressed| it.may_be_it() && it.button.is_none();
        let is_shown = listed.iter().any(|one| is_still(button, one));
        if pressed.iter().any(is_there) {
            pressed.iter_mut().for_each(|it| it.is_behind = false);
        } else if is_shown && !pressed.iter().any(is_unknown) && !tries_again(button) {
            let own = pressed.iter_mut().filter(|it| it.request == *request);
            own.for_each(|it| it.is_behind = true);
        }
    }

    /// The model wants to use `button` next, and it was pressed to pay before, or it says "Try again": that was no step on
    /// the way to anything. The page has gone back to the basket, or they are at it for the second time, and all of it may
    /// be paid.
    pub fn comes_back_to(&self, button: &Element) {
        let mut open = self.open.borrow_mut();
        let is_again = tries_again(button);
        if is_again {
            // Also after something else that they asked for: the button says itself what it is about.
            open.goes_back();
        }
        let pressed = &mut open.pressed;
        let is_it = |it: &Pressed| !it.is_refused() && it.knows(button);
        if is_again || pressed.iter().any(is_it) {
            pressed.iter_mut().for_each(|it| it.is_behind = false);
            // It is the one that they hear of.
            pressed.sort_by_key(is_it);
        }
    }

    /// The page has said what came of the last one that was pressed, and so of each step on the way to it. Of all others
    /// that says nothing: one was refused before, and of another nobody knows anything to this day.
    pub fn is_answered(&self, is_paid: bool) {
        let mut open = self.open.borrow_mut();
        let Open { pressed, over, .. } = &mut *open;
        // They may have come back to one before it since.
        let newest = |is_one: fn(&Pressed) -> bool| pressed.iter().filter(|it| is_one(it)).max_by_key(|it| it.nth);
        let Some(last) = newest(Pressed::may_be_it)
            .or_else(|| newest(|it| !it.is_refused()))
            .cloned()
        else {
            return;
        };
        let is_about = |it: &Pressed| it.nth == last.nth || it.is_a_step_to(&last);
        match is_paid {
            true => {
                let paid = pressed.extract_if(.., |it| is_about(it));
                over.extend(paid.flat_map(|it| it.numbers()));
            }
            false => pressed
                .iter_mut()
                .filter(|it| is_about(it))
                .for_each(|it| it.refused = Some(last.nth)),
        }
    }

    /// See [`AskedFor::with_a_payment`]. That one looked like a step on the way is a guess for its own request. For any other
    /// it may be paid, unless something that came after it stands for both.
    pub fn may_be_paid(&self) -> Option<String> {
        let open = self.open.borrow();
        let is_of_another = |it: &&Pressed| !it.is_refused() && it.request != open.request;
        let last = open.pressed.iter().rfind(|it| it.may_be_it());
        let last = last.or_else(|| open.pressed.iter().rfind(is_of_another))?;
        Some(last.button.as_ref().map_or("", Element::name).into())
    }

    /// See [`AskedFor::with_another_try`].
    pub fn was_refused(&self) -> bool {
        self.open.borrow().pressed.iter().any(Pressed::is_refused)
    }

    /// Whether this was pressed to pay already, for the model to look. Once. Where there is none they are asked at once.
    pub fn may_be_paid_by(&self, button: &Element) -> bool {
        if self.once.as_ref().is_some_and(|cause| cause.borrow().needs_no_model) {
            return false;
        }
        let mut open = self.open.borrow_mut();
        let Some(pressed) = open
            .pressed
            .iter_mut()
            .find(|it| !it.is_told && !it.is_refused() && it.is(button))
        else {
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

    /// See [`Agreed::is_about_the_rest`].
    pub fn is_about_the_rest(&self, words: &str) -> bool {
        let agreed = self.agreed.borrow();
        agreed.as_ref().is_some_and(|agreed| agreed.is_about_the_rest(words))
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
        self.asks_of_the_next.set(false);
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
                self.open.borrow_mut().hears(words);
            }
            let is_to_the_next = self.asks_of_the_next.take() && is_a_bare_no(words);
            if !(is_to_the_next && self.refuses_the_next(words)) {
                self.says_of_the_list(words, &AskedFor::in_words(words));
            }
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

    /// A conversation drops the line that asks as soon as they talk, and hears the words after that.
    #[test]
    fn a_no_is_for_the_message_that_they_were_asked_about() {
        let nothing: fn(&Asked) = |_| {};
        for (comes, words, is_off) in [
            (nothing, "No.", true),
            (nothing, "No, espera.", false),
            // The model has asked them something since, and it is to that.
            (|asked| asked.told("Is there anybody else?"), "No.", false),
            (|asked| asked.asks_of_the_next(false), "No.", false),
        ] {
            let asked = Asked::default();
            asked.hear("tell each of them that I moved", true, false);
            asked.agrees(["Theo", "Ada"].map(str::to_owned).to_vec(), false);
            asked.asks_of_the_next(true);
            comes(&asked);
            asked.hear(words, true, true);
            let since = asked.since_their_yes().said;
            assert_eq!(since.contains("not to Theo"), is_off, "{words}: {since}");
            assert!(!is_off || asked.has_a_next(), "she gets hers");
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
            for to_all in ["sí a todo", "Ja zu allem.", "Ne me demande plus.", "全部OK"] {
                let asked = begin();
                asked.answered(&Reply::No, Asks::First);
                asked.answered(&Reply::YesToAll(to_all.into()), Asks::First);
                assert!(asked.cause().asked.asks_nothing() && lets_send(&asked), "{to_all}");
            }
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
            ("retry", false, true),
            ("Vuelve a intentarlo.", false, true),
            ("Reinténtalo.", false, true),
            ("Pues inténtalo.", false, true),
            ("Try it with the blue card.", false, true),
            ("read my mail", false, false),
        ] {
            asked.hear(words, true, goes_on);
            assert_eq!(asked.may_be_paid().is_some(), is_known, "{words}");
        }
    }

    /// Nobody can write down all the ways to say that. So what they want next can be about the payment before it, too.
    #[test]
    fn a_payment_can_be_tried_again_in_other_words() {
        for came in [None, Some(false), Some(true)] {
            let asked = Asked::default();
            asked.hear("compra el café", true, false);
            assert!(!asked.can_be_tried_again());
            asked.presses_to_pay(None);
            if let Some(is_paid) = came {
                asked.is_answered(is_paid);
            }
            asked.hear("usa PayPal", true, false);
            assert_eq!((asked.was_pressed(), asked.may_be_paid()), (false, None));
            assert_eq!(asked.can_be_tried_again(), came != Some(true), "{came:?}");
            // That was done.
            asked.acts();
            asked.hear("lee mi correo", true, false);
            assert!(!asked.can_be_tried_again(), "{came:?}");
        }
        // They only ask what the page says, and nothing was done since.
        let asked = Asked::default();
        asked.hear("paga la factura", true, false);
        asked.presses_to_pay(None);
        for (words, is_about_it) in [
            ("¿qué pone?", false),
            ("¿y cuánto era?", false),
            ("pues inténtalo", true),
        ] {
            asked.hear(words, true, false);
            assert!(asked.can_be_tried_again(), "{words}");
            assert_eq!(asked.was_pressed(), is_about_it, "{words}");
        }
        // The gas is paid by now, and of the water nobody knows anything.
        let asked = Asked::default();
        asked.presses_to_pay(None);
        asked.hear("paga el gas y mira qué ha pasado con el agua", true, false);
        asked.presses_to_pay(None);
        asked.is_answered(true);
        assert!(asked.can_be_tried_again());
    }

    /// What may be paid already when the model wants to pay with `button` in a window that shows all of this: see
    /// `RunHands::may_be_paid_by`.
    fn goes_to(asked: &Asked, button: &Element, listed: &[Element]) -> Option<String> {
        asked.comes_back_to(button);
        asked.goes_on_to(button, listed);
        asked.may_be_paid()
    }

    /// It is all that is there, and they were told that this goes out.
    fn presses(asked: &Asked, button: &Element, sum: Option<&str>) {
        goes_to(asked, button, slice::from_ref(button));
        asked.pays(None, sum.map(str::to_owned));
        asked.presses_to_pay(Some(button));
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
            let known = goes_to(&asked, next, &listed);
            assert_eq!(known.is_some(), is_known, "{pressed:?}, {listed:?}");
        }
    }

    /// The shop answers on a page of its own that it did not work, or it says nothing yet. What is there pays once more.
    #[test]
    fn another_try_is_no_step_on_the_way() {
        let named = |name: &str| element("AXButton", name);
        let [buy, pay, order] = ["Comprar ya", "Pagar 18,40 €", "Realizar pedido"].map(named);
        for (name, is_known) in [
            ("Reintentar", true),
            ("Volver a intentarlo con otra tarjeta", true),
            ("Volver a pagar 18,40 €", true),
            ("Pay again", true),
            ("Confirmar pago", false),
        ] {
            let asked = Asked::default();
            asked.presses_to_pay(Some(&buy));
            assert_eq!(goes_to(&asked, &pay, slice::from_ref(&pay)), None);
            asked.presses_to_pay(Some(&pay));
            let again = named(name);
            let known = goes_to(&asked, &again, slice::from_ref(&again));
            assert_eq!(known.as_deref(), is_known.then_some("Pagar 18,40 €"), "{name}");
            // Also when they had gone on from there, and are back.
            assert_eq!(goes_to(&asked, &order, slice::from_ref(&order)), None);
            assert_eq!(goes_to(&asked, &again, slice::from_ref(&again)).is_some(), is_known);
        }
    }

    /// PayPal says nothing, and they go back to the shop. There they can pay with a card.
    #[test]
    fn where_any_of_it_is_there_again_all_of_it_may_be_paid() {
        let named = |name: &str| element("AXButton", name);
        let [paypal, sign_in, card] = ["Pagar con PayPal", "Pagar ahora", "Pagar con tarjeta"].map(named);
        let asked = Asked::default();
        asked.presses_to_pay(Some(&paypal));
        assert_eq!(goes_to(&asked, &sign_in, slice::from_ref(&sign_in)), None);
        asked.presses_to_pay(Some(&sign_in));
        let known = goes_to(&asked, &card, &[paypal, card.clone()]);
        assert_eq!(known.as_deref(), Some("Pagar ahora"));
        assert_eq!(
            goes_to(&asked, &card, slice::from_ref(&card)),
            None,
            "on a page of its own"
        );
    }

    /// "Paga las dos facturas", and the card was declined for the first one. They say yes to the other try.
    #[test]
    fn what_was_refused_is_over_with_the_next_try_of_it() {
        let named = |name: &str| element("AXButton", name);
        let [buy, order, gas] = ["Comprar ya", "Hacer el pedido", "Pagar gas"].map(named);
        for (again, is_it) in [
            ("Hacer el pedido", true),
            ("Comprar ya", true),
            ("Reintentar", true),
            ("Pagar gas", false),
        ] {
            let asked = Asked::default();
            asked.presses_to_pay(Some(&buy));
            asked.goes_on_to(&order, slice::from_ref(&order));
            asked.presses_to_pay(Some(&order));
            asked.is_answered(false);
            asked.presses_to_pay(Some(&named(again)));
            assert_eq!(asked.was_refused(), !is_it, "{again}");
            // The app did not press it.
            asked.was_not_pressed();
            assert_eq!((asked.was_refused(), asked.may_be_paid()), (true, None), "{again}");
            asked.presses_to_pay(Some(&named(again)));
            asked.is_answered(true);
            assert_eq!(asked.was_pressed(), !is_it, "{again}");
            assert_eq!(
                (goes_to(&asked, &gas, slice::from_ref(&gas)), asked.was_refused()),
                (None, !is_it)
            );
        }
        // It is refused once more, and so there is one more to wait for.
        let asked = Asked::default();
        for _ in 0..2 {
            asked.presses_to_pay(Some(&gas));
            asked.is_answered(false);
        }
        assert!(asked.was_refused());
        asked.presses_to_pay(Some(&gas));
        asked.is_answered(true);
        assert!(!asked.was_pressed());
    }

    /// The card was declined, and nobody knows what came of the other try. The page falls back to where they were.
    #[test]
    fn what_was_tried_again_is_known_by_the_buttons_of_the_first_time() {
        let named = |name: &str| element("AXButton", name);
        let [buy, order, again, confirm] = ["Comprar ya", "Hacer el pedido", "Reintentar", "Confirmar"].map(named);
        for (tries, next, is_known) in [
            (&again, &order, true),
            (&again, &buy, true),
            (&order, &buy, true),
            (&again, &confirm, false),
            // The second round goes as the first one did.
            (&buy, &order, false),
        ] {
            for sum in [None, Some("18,40 €")] {
                let asked = Asked::default();
                presses(&asked, &buy, sum);
                presses(&asked, &order, sum);
                asked.is_answered(false);
                presses(&asked, tries, sum);
                let known = goes_to(&asked, next, slice::from_ref(next));
                assert_eq!(
                    known.as_deref(),
                    is_known.then_some(tries.name()),
                    "{tries:?}, {next:?}, {sum:?}"
                );
            }
        }
    }

    /// "Paga las dos facturas", and the first one was refused. Their yes to the other one is none to another try of that.
    #[test]
    fn what_was_refused_waits_until_they_say_yes_to_that_one() {
        let named = |name: &str| element("AXButton", name);
        let [forty, thirty] = [Some("40,00 €"), Some("30,00 €")];
        for (first, sum, next, costs, is_it) in [
            ("Pagar", forty, "Pagar", thirty, false),
            ("Pagar", forty, "Pagar", Some("€40.00"), true),
            ("Pagar", forty, "Pagar", None, true),
            ("Pagar con tarjeta", forty, "Pagar con PayPal", forty, true),
            ("Pagar con tarjeta", None, "Pagar con PayPal", None, true),
            ("Pagar", forty, "Pagar con PayPal", None, true),
            ("Pagar agua", None, "Pagar con PayPal", None, false),
            ("Pagar con tarjeta", None, "Comprar ya", None, false),
            ("Pagar agua", forty, "Pagar gas", forty, false),
            ("Pagar agua", forty, "Volver a pagar", None, true),
            ("Pagar agua", forty, "Volver a pagar", thirty, false),
        ] {
            let asked = Asked::default();
            presses(&asked, &named(first), sum);
            asked.is_answered(false);
            presses(&asked, &named(next), costs);
            asked.is_answered(true);
            assert_eq!(asked.was_refused(), !is_it, "{first} {sum:?}, {next} {costs:?}");
        }
        // The page of the gas says nothing, and there they try it again.
        let asked = Asked::default();
        presses(&asked, &named("Pagar agua"), None);
        asked.is_answered(false);
        presses(&asked, &named("Pagar gas"), None);
        presses(&asked, &named("Reintentar"), None);
        asked.is_answered(true);
        assert!(asked.was_refused());
    }

    /// The page fell back to the basket, or says for a while that it is at work, and the model clicks on something else
    /// there. Nobody has said that it is paid, or that it is not.
    #[test]
    fn what_they_come_back_to_was_no_step_on_the_way() {
        let named = |name: &str| element("AXButton", name);
        let [pay, buy] = ["Pagar 18,40 €", "Comprar ya"].map(named);
        let asked = Asked::default();
        let goes_to = |button: &Element| goes_to(&asked, button, slice::from_ref(button));
        asked.presses_to_pay(Some(&pay));
        // In a second round "Buy now" comes first, and it wipes out nothing.
        assert_eq!(goes_to(&buy), None);
        asked.presses_to_pay(Some(&buy));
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
        // They said yes to that one, and it goes on as a first one does.
        asked.goes_on_to(&confirm, slice::from_ref(&confirm));
        assert_eq!((asked.may_be_paid(), asked.was_refused()), (None, false));
        asked.presses_to_pay(Some(&confirm));
        asked.is_answered(false);
        assert!(asked.was_refused());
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
        let goes_to = |asked: &Asked, button: &Element| goes_to(asked, button, slice::from_ref(button));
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
            ("paga la que falta", true),
            ("paga la otra", true),
            ("y el otro", true),
            ("pay the rest", true),
            ("pay the last one", true),
            ("pay the one that's left", true),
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

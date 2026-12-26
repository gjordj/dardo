//! What was pressed to pay and may be paid already, from one request of a session to the next, whoever carries them out.
//! A job and the conversation can be at work side by side, and "what time is it?" said to the one takes nothing away from
//! the other. So each has a copy, and the copies are brought together by the number of each payment: no two have the same,
//! because only whoever has the floor presses anything.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::mem::swap;
use std::rc::Rc;

use dardo_gate::{is_for_the_rest, is_yes_or_no, refers_back};

use super::{Asked, Pressed};

/// As whoever carries out a request knows it.
#[derive(Clone, Default)]
pub struct Open {
    /// What was pressed to pay for what they want now, and is not paid as far as anybody knows.
    pub(super) pressed: Vec<Pressed>,
    /// The same, for what they wanted before that.
    pub(super) before: Vec<Pressed>,
    /// How many were pressed, with all that is over.
    pub(super) count: usize,
    /// The numbers of those that are over: paid, or not pressed after all. Another copy can still have one.
    pub(super) over: BTreeSet<usize>,
    /// How many requests there were in the session.
    requests: usize,
    /// Which of them this copy is for. One that has none yet goes on with that of the first copy that it takes up.
    pub(super) request: usize,
    /// How many there were when something was done in an app, the last time.
    acted: usize,
}

impl Open {
    /// They ask for something, with these words. An answer asks for nothing.
    pub(super) fn hears(&mut self, words: &str) {
        if is_yes_or_no(words) {
            return;
        }
        let has_acted = self.begins();
        if !refers_back(words) && !is_for_the_rest(words) {
            if has_acted {
                self.before.clear();
            }
            self.before.append(&mut self.pressed);
        } else if !has_acted {
            // All that they wanted since was to know what the page says.
            self.goes_back();
        }
    }

    /// Another program asks for something. What they want themselves stays as it is, and so does whether that was done.
    pub(super) fn is_for_another(&mut self) {
        if self.begins() {
            self.acts();
        }
    }

    /// A request of its own. The answer is whether something was done since the one before.
    fn begins(&mut self) -> bool {
        let has_acted = self.acted == self.requests;
        self.requests += 1;
        self.request = self.requests;
        has_acted
    }

    /// What they wanted before is what this is about, too.
    pub(super) fn goes_back(&mut self) {
        self.before.append(&mut self.pressed);
        swap(&mut self.before, &mut self.pressed);
    }

    /// Something is done in an app for what they want now.
    pub(super) fn acts(&mut self) {
        self.acted = self.requests;
    }

    /// What is known there is known here, too. Of a payment that both have, that copy is the newer one. But what the page
    /// said of it stays said, and the model here has heard what it has heard: the one there is another.
    pub(super) fn takes_up(&mut self, open: &Open) {
        if self.request == 0 {
            self.request = open.request;
        }
        self.over.extend(&open.over);
        for (own, others) in [(&mut self.pressed, &open.pressed), (&mut self.before, &open.before)] {
            for newer in others {
                let known = own.iter().position(|it| it.nth == newer.nth);
                let known = known.map(|at| own.remove(at));
                own.push(Pressed {
                    is_told: known.as_ref().is_some_and(|it| it.is_told),
                    refused: newer.refused.or(known.and_then(|it| it.refused)),
                    ..newer.clone()
                });
            }
            own.retain(|it| !self.over.contains(&it.nth));
            own.sort_by_key(|it| it.nth);
        }
        // What was tried again is known by the one that tries it.
        let tries = self.pressed.iter().chain(&self.before);
        let again: BTreeSet<usize> = tries
            .flat_map(|it| &it.tries_again)
            .flat_map(Pressed::numbers)
            .collect();
        self.pressed.retain(|it| !again.contains(&it.nth));
        let now = &self.pressed;
        self.before
            .retain(|it| !again.contains(&it.nth) && now.iter().all(|own| own.nth != it.nth));
        self.count = self.count.max(open.count);
        self.requests = self.requests.max(open.requests);
        self.acted = self.acted.max(open.acted);
    }
}

/// The newest of a session. Whoever begins has it from here.
#[derive(Default)]
pub struct Payments(RefCell<Open>);

impl Payments {
    /// Something begins for what they `asked`, and `hears` what they said with it. Whatever begins next knows that, too.
    pub fn begin(&self, asked: &Asked, hears: impl FnOnce()) {
        self.known_to(asked);
        hears();
        self.0.replace(asked.leaves_open());
    }

    /// Whoever carries this out knows them now, whoever pressed them.
    pub fn known_to(&self, asked: &Asked) {
        asked.takes_up(&self.0.borrow());
    }

    /// Whoever carries this out knows more of them, and from now on so does whatever begins next.
    pub fn left_by(&self, asked: &Asked) {
        self.0.borrow_mut().takes_up(&asked.leaves_open());
    }
}

/// Lines run for what they `asked` until this is dropped, also when they break off in the middle. Then whatever begins next
/// knows what they have pressed.
pub struct Pressing {
    payments: Rc<Payments>,
    asked: Rc<Asked>,
}

impl Pressing {
    /// Whoever wrote the lines knows first what was pressed before them.
    pub fn begin(payments: &Rc<Payments>, asked: &Rc<Asked>) -> Pressing {
        payments.known_to(asked);
        Pressing {
            payments: payments.clone(),
            asked: asked.clone(),
        }
    }
}

impl Drop for Pressing {
    fn drop(&mut self) {
        self.payments.left_by(&self.asked);
    }
}

#[cfg(test)]
mod tests;

//! The parts of a longer request, as the model wrote them down, and how each of
//! them ended. The user sees them as a list, and which they asked for meanwhile.
//! None leaves it while the work goes on, so each keeps its number.
//!
//! Parts with numbers of their own are the steps of a written procedure, and all of
//! those are on the list. Or they are messages, each to somebody else, and the user
//! says yes to all of them at once.

use std::collections::VecDeque;
use std::iter::{once, successors};
use std::mem::replace;

use dardo_gate::{Others, takes_off_the_list, what_of_the_others};
use dardo_language::Texts;
use dardo_protocol::brain::{SEEN_AT_ONCE, numbered};
use dardo_text::text::{len, on_one_line, prefix};

use crate::desk::Since;
use crate::matching::{are_alike, has_all, is_same_name, names_it, parts, speaks_of, who_is};

/// The card has room for so many.
const MOST: usize = 40;
/// Of a part, and of why nobody did it, in characters.
const LONGEST: usize = 80;
/// Of the words of a message. The model is told 80, and does not count them.
const MESSAGE: usize = 100;

/// Around a name these say that theirs is to go out after all: "a Theo sí", "to Theo, too". One of
/// the first has to be there, and nothing but the second ones beside it: a whole request is
/// about another message, or about something else.
#[rustfmt::skip]
const AFTER_ALL: &[&str] = &[
    "yes", "too", "also", "well", "send",
    "si", "tambien", "mandaselo", "enviaselo", "mandale", "enviale", "escribele", "escribeselo",
];
#[rustfmt::skip]
const AROUND_IT: &[&str] = &[
    "ok", "okay", "to", "and", "as", "it", "his", "hers", "theirs", "him", "her", "please", "after", "all", "then",
    "vale", "a", "al", "y", "el", "la", "de", "lo", "suyo", "por", "favor", "pues", "bueno", "entonces", "final", "venga",
];

/// What the model reads of the parts that are left.
pub fn still_on_it(left: &[String]) -> String {
    let left: Vec<String> = left.iter().map(|step| format!("\"{step}\"")).collect();
    format!("Still on the list: {}.", left.join(", "))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub steps: Vec<Step>,
    /// The next one waits for a word of theirs.
    pub waits: bool,
    /// They are messages, and the user said yes to all of them at once.
    pub is_agreed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// With its number first, when it has one.
    pub says: String,
    /// It came on the list later, mostly because they asked for more. The others
    /// keep their numbers, and it has none.
    pub is_added: bool,
    /// `None`: it is still to do.
    pub end: Option<End>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Done,
    /// Nobody does it. Why, for the user, unless nobody has said it.
    Skipped(String),
    /// It did not work. What was tried, for the user.
    Failed(String),
}

impl Step {
    /// As the model writes it, with a + before what was added.
    fn read(written: &str) -> Step {
        Step::up_to(LONGEST, written)
    }

    fn up_to(longest: usize, written: &str) -> Step {
        let bare = written.trim_start();
        Step {
            says: on_one_line(bare.strip_prefix('+').unwrap_or(bare), longest),
            is_added: bare.starts_with('+'),
            end: None,
        }
    }

    fn number(&self) -> Option<&str> {
        numbered(&self.says).map(|(number, _)| number)
    }

    /// The same without what follows a dot: 11 of "11.3".
    fn whole_number(&self) -> Option<u32> {
        self.number()?.split('.').next()?.parse().ok()
    }

    fn words(&self) -> &str {
        numbered(&self.says).map_or(&self.says, |(_, words)| words)
    }

    /// Who gets what, of a message: "Nora" and "Loved your talk!" of "1. Nora: Loved your
    /// talk!".
    fn message(&self) -> Option<(&str, &str)> {
        let (who, what) = self.words().split_once(':')?;
        let (who, what) = (who.trim(), what.trim());
        (!who.is_empty() && !what.is_empty()).then_some((who, what))
    }

    fn who(&self) -> Option<&str> {
        self.message().map(|(who, _)| who)
    }

    /// The other one is only another way to write it.
    fn is(&self, other: &Step) -> bool {
        match (self.number(), other.number()) {
            (Some(this), Some(that)) => this == that,
            _ => self.words() == other.words(),
        }
    }

    /// What it is called in a sentence.
    fn name(&self) -> String {
        self.number()
            .map_or_else(|| format!("\"{}\"", self.says), str::to_owned)
    }
}

/// What they would say so that this one gets none. For whoever knows it without a word of theirs: it
/// is understood whatever the name is.
pub fn not_to(who: &str) -> String {
    format!("not to {who}")
}

/// What they said last of whether this one of `all` gets a message. `None`: nothing. To name them
/// says nothing of that: "look for Theo's mail". `is_over`: nobody on the list is without one.
fn gets_none(who: &str, all: &[&str], said: &str, is_over: bool) -> Option<bool> {
    let not_to_them = not_to(who);
    let is_of_them = |line: &&str| *line == not_to_them || !line.contains('?') && speaks_of(line, who, all);
    let mut last: Option<(&str, bool)> = None;
    for line in said.lines().filter(is_of_them) {
        let is_off = line == not_to_them || takes_off_the_list(line, who, all);
        // They were still talking: "a Theo no", and then "a Theo no le ha llegado".
        let goes_on = || last.is_some_and(|(before, _)| parts(line).starts_with(&parts(before)));
        if is_off || goes_on() || !is_over && is_after_all(line, who) {
            last = Some((line, is_off));
        }
    }
    last.map(|(_, is_off)| is_off)
}

/// Theirs is to go out, and that is all that they say.
fn is_after_all(line: &str, who: &str) -> bool {
    let name = parts(who);
    let words: Vec<String> = parts(line).into_iter().filter(|word| !name.contains(word)).collect();
    // "No, a Theo sí."
    let words = match words.split_first() {
        Some((first, others)) if first == "no" => others,
        _ => &words,
    };
    let is_one_of = |these: &[&str], word: &String| these.contains(&word.as_str());
    words.iter().any(|word| is_one_of(AFTER_ALL, word))
        && words
            .iter()
            .all(|word| is_one_of(AFTER_ALL, word) || is_one_of(AROUND_IT, word))
}

/// Each of these parts is about somebody of those who get a message.
pub fn are_about<'a>(steps: impl IntoIterator<Item = &'a Step>, readers: &[String]) -> bool {
    let is_about = |step: &Step| readers.iter().any(|who| names_it(step.words(), who));
    steps.into_iter().all(is_about)
}

/// The parts that the model wrote.
pub fn read(steps: &[String]) -> Vec<Step> {
    let steps = steps.iter().map(|step| Step::read(step));
    steps.filter(|step| !step.says.is_empty()).collect()
}

pub fn has_numbers(steps: &[Step]) -> bool {
    steps.iter().any(|step| step.number().is_some())
}

/// Only digits, with dots between them as in "11.3".
pub fn is_number(text: &str) -> bool {
    let is_whole = |part: &str| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit());
    text.split('.').all(is_whole)
}

impl Plan {
    /// Messages, for the user to say yes to: each says who gets it, and then the words that go
    /// out, or what a long one is about. An error is for the model.
    pub fn of_messages(to: &[String]) -> Result<Plan, String> {
        let mut steps: Vec<Step> = vec![];
        let written = to.iter().map(|message| Step::up_to(usize::MAX, message));
        for message in written.filter(|message| !message.says.is_empty()) {
            let (who, what) = message.message().ok_or_else(|| {
                format!(
                    "\"{}\" does not say who gets what: write \"Ana: See you on Friday\", with the name of her chat first",
                    prefix(message.words(), LONGEST)
                )
            })?;
            if steps
                .iter()
                .filter_map(Step::who)
                .any(|before| is_same_name(before, who))
            {
                return Err(format!(
                    "{who} is on it twice: each of them gets one message, and two who share a name need the whole of it"
                ));
            }
            let what = match len(what) > MESSAGE {
                // They see that there is more of it.
                true => format!("{}…", prefix(what, MESSAGE).trim_end()),
                false => what.to_owned(),
            };
            let who = on_one_line(who, LONGEST);
            steps.push(Step {
                says: format!("{}. {who}: {what}", steps.len() + 1),
                is_added: false,
                end: None,
            });
        }
        if steps.len() > SEEN_AT_ONCE {
            return Err(format!(
                "the list has room for {SEEN_AT_ONCE}: write as many as fit, and the rest once those are over"
            ));
        }
        Ok(Plan {
            steps,
            ..Plan::default()
        })
    }

    /// Who has no message yet, in the order of the list. What was added to it later is for
    /// nobody who said yes to it.
    pub fn readers(&self) -> Vec<String> {
        let open = self.left().filter(|step| !step.is_added);
        open.filter_map(Step::who).map(str::to_owned).collect()
    }

    /// The same of a list that they said yes to, and nobody of any other.
    pub fn agreed(&self) -> Vec<String> {
        if self.is_agreed { self.readers() } else { vec![] }
    }

    /// Only those messages, as they see them when they are asked.
    pub fn unsent(&self) -> Plan {
        Plan::to_agree_to(self.left().filter(|step| !step.is_added))
    }

    /// They wait for a yes.
    fn to_agree_to<'a>(messages: impl Iterator<Item = &'a Step>) -> Plan {
        Plan {
            steps: messages.cloned().collect(),
            waits: true,
            is_agreed: false,
        }
    }

    /// Who has theirs, of a list that they said yes to.
    pub fn have_theirs(&self) -> impl Iterator<Item = &str> {
        let steps = if self.is_agreed { &self.steps[..] } else { &[] };
        let done = steps.iter().filter(|step| step.end == Some(End::Done));
        done.filter_map(Step::who)
    }

    /// Who is through without a message, of a list that they said yes to: skipped, or it did not work.
    pub fn got_none(&self) -> Vec<String> {
        let steps = if self.is_agreed { &self.steps[..] } else { &[] };
        let has_none = |step: &&Step| matches!(step.end, Some(End::Skipped(_) | End::Failed(_)));
        let without = steps.iter().filter(has_none);
        without.filter_map(Step::who).map(str::to_owned).collect()
    }

    /// Others are written to now. What is over of these still counts, also when somebody has
    /// theirs and no tick yet: see [`Since::went_to`]. Who has none.
    pub fn gives_way(&mut self, went_to: &[String]) -> Vec<String> {
        for step in &mut self.steps {
            if step.who().is_some_and(|who| went_to.iter().any(|had| had == who)) {
                step.end.get_or_insert(End::Done);
            }
        }
        let have_none = self.agreed();
        self.steps.retain(|step| step.end.is_some());
        have_none
    }

    /// Whoever is to get none by the last that they said of that is skipped, unless theirs is
    /// out. Only of messages that they said yes to. Whether that changes the list.
    pub fn hears(&mut self, since: &Since) -> bool {
        if !self.is_agreed {
            return false;
        }
        let before = self.steps.clone();
        let all: Vec<&str> = before.iter().filter_map(Step::who).collect();
        // "To Theo, too" is about another message by then.
        let is_over = self.is_over();
        let gets_none = |who: &str| gets_none(who, &all, &since.said, is_over);
        // The model has to say why when it is the one that skips.
        let by_them = End::Skipped(String::new());
        for step in &mut self.steps {
            let has_none = |who: &&str| !since.went_to.iter().any(|had| had == who);
            let is_out = step.who().filter(has_none).and_then(gets_none);
            if is_out == Some(true) && step.end.is_none() {
                step.end = Some(by_them.clone());
            } else if is_out == Some(false) && step.end.as_ref() == Some(&by_them) {
                step.end = None;
            }
        }
        self.steps != before
    }

    /// Its parts are the steps of a procedure.
    pub fn has_numbers(&self) -> bool {
        has_numbers(&self.steps)
    }

    /// These steps are none of this procedure. Those of another one begin with the
    /// same number, and most of them are about something else. Without numbers
    /// they are a list for something new, unless one is known or was added. `alike`: whether
    /// the words of two steps are about the same.
    pub fn is_another(&self, steps: &[Step], alike: fn(&str, &str) -> bool) -> bool {
        let known = steps
            .iter()
            .filter_map(|step| Some((step, &self.steps[place_of(&self.steps, step)?])));
        let known: Vec<(&Step, &Step)> = known.collect();
        if !has_numbers(steps) {
            return known.is_empty() && !steps.iter().any(|step| step.is_added);
        }
        let begins = self.steps.first().is_some_and(|first| place_of(steps, first).is_some());
        let is_alike = |(step, known): &&(&Step, &Step)| alike(known.words(), step.words());
        begins && 2 * known.iter().filter(is_alike).count() < known.len()
    }

    /// These are left to do. What is on the list stays there. The answer is what the
    /// model leaves out of a list of its own. An error is for the model, too, and
    /// then nothing has changed.
    pub fn go_on_with(&mut self, steps: Vec<Step>) -> Result<Vec<String>, String> {
        let before = if self.makes_way_for(&steps) {
            Plan::default()
        } else {
            self.clone()
        };
        let (all, left_out) = match self.has_numbers() || has_numbers(&steps) {
            true => (before.with(steps)?, vec![]),
            false => before.changed_to(steps),
        };
        if all.len() > MOST {
            return Err(format!(
                "the list has room for {MOST}, and that makes {}: write as many as fit, and the rest once those \
                 are over",
                all.len()
            ));
        }
        self.steps = all;
        // They said it to those.
        self.is_agreed = before.is_agreed;
        Ok(left_out)
    }

    /// These are the rest of a very long one, and the first of it are over.
    pub fn makes_way_for(&self, steps: &[Step]) -> bool {
        self.is_over() && self.steps.len() + steps.len() > MOST
    }

    /// A list of the model's own, which it may write anew at any time: what is left
    /// of it is done in this order. What it leaves out is skipped, unless it only
    /// adds something.
    fn changed_to(&self, mut steps: Vec<Step>) -> (Vec<Step>, Vec<String>) {
        let only_adds = steps.iter().all(|step| step.is_added);
        let places = self.places_of(&steps);
        // What comes before one with a number takes none.
        let mut has_one_after = false;
        for (step, place) in steps.iter_mut().zip(&places).rev() {
            match place.map(|at| &self.steps[at]) {
                Some(known) => {
                    step.is_added = known.is_added;
                    step.end = known.end.clone().filter(|end| *end == End::Done);
                    has_one_after |= !known.is_added;
                }
                None => step.is_added |= has_one_after,
            }
        }
        let mut written: VecDeque<(Step, Option<usize>)> = steps.into_iter().zip(places.iter().copied()).collect();
        let (mut all, mut left_out) = (vec![], vec![]);
        for (at, known) in self.steps.iter().enumerate() {
            match written.iter().position(|(_, place)| *place == Some(at)) {
                Some(n) => all.extend(written.drain(..=n).map(|(step, _)| step)),
                // It comes before another one now.
                None if places.contains(&Some(at)) => {}
                None if known.end.is_some() || only_adds => all.push(known.clone()),
                None => {
                    left_out.push(known.says.clone());
                    all.push(Step {
                        end: Some(End::Skipped(String::new())),
                        ..known.clone()
                    });
                }
            }
        }
        all.extend(written.into_iter().map(|(step, _)| step));
        (all, left_out)
    }

    /// Where each of these parts is by now, if it is on the list. The model may say
    /// what is not done in more words than before, and what it adds is new.
    fn places_of(&self, parts: &[Step]) -> Vec<Option<usize>> {
        let is_under_way = self.left().next().is_some();
        let is_same = |known: &Step, part: &Step| {
            let counts = known.end != Some(End::Done) || is_under_way && !part.is_added;
            counts && known.says == part.says
        };
        let is_like = |known: &Step, part: &Step| {
            known.end != Some(End::Done) && !part.is_added && are_alike(&known.says, &part.says)
        };
        let mut places: Vec<Option<usize>> = vec![None; parts.len()];
        for is_it in [&is_same as &dyn Fn(&Step, &Step) -> bool, &is_like] {
            for (n, part) in parts.iter().enumerate() {
                if places[n].is_none() {
                    let mut known = self.steps.iter().enumerate();
                    let known = known.find(|(at, known)| !places.contains(&Some(*at)) && is_it(known, part));
                    places[n] = known.map(|(at, _)| at);
                }
            }
        }
        places
    }

    /// Nobody goes on with these.
    pub fn leave_out(&mut self, parts: &[String]) {
        let is_one = |step: &&mut Step| step.end.is_none() && parts.contains(&step.says);
        for step in self.steps.iter_mut().filter(is_one) {
            step.end = Some(End::Skipped(String::new()));
        }
    }

    /// All of a procedure, with what is new in these steps. That goes to its number,
    /// and without one to where it is written: before a step, or to the end. No yes from
    /// before it is for that.
    fn with(&self, steps: Vec<Step>) -> Result<Vec<Step>, String> {
        let is_twice = |(n, step): (usize, &Step)| step.number().is_some() && place_of(&steps[..n], step).is_some();
        if steps.iter().enumerate().any(is_twice) {
            return Err(THROUGH.into());
        }
        // What stood there before the procedure was read was no part of it.
        let mut all = if self.has_numbers() { self.steps.clone() } else { vec![] };
        let mut at = steps.iter().find_map(|step| place_of(&all, step)).unwrap_or(all.len());
        for step in steps {
            if let Some(known) = place_of(&all, &step) {
                at = known + 1;
                continue;
            }
            if step.number().is_none() && !step.is_added {
                return Err(format!(
                    "\"{}\" has no number: write each step with its own and a dot behind that, one to a line, and a + \
                     before what they added",
                    step.says
                ));
            }
            if let Some(number) = step.whole_number() {
                let is_before = |known: &Step| known.whole_number().is_some_and(|known| known <= number);
                at = all.iter().rposition(is_before).map_or(0, |last| last + 1);
            }
            let is_added = step.is_added || self.is_agreed;
            all.insert(at, Step { is_added, ..step });
            at += 1;
        }
        has_no_gap(&all)?;
        Ok(all)
    }

    /// The step that this names: by its number, by its words, or by who gets it.
    fn named(&self, which: &str) -> Option<usize> {
        let which = Step::read(which);
        let is_it = |step: &Step| step.is(&which) || step.number() == Some(which.says.trim_end_matches('.'));
        let who = which.who().unwrap_or(&which.says);
        // Of two who share a name it can be either.
        let only_one = |is_called: fn(&str, &str) -> bool| {
            let is_for_them = |step: &Step| self.is_agreed && step.who().is_some_and(|name| is_called(name, who));
            let steps = self.steps.iter().enumerate();
            let mut theirs = steps.filter(|(_, step)| is_for_them(step)).map(|(at, _)| at);
            theirs.next().filter(|_| theirs.next().is_none())
        };
        let at = self.steps.iter().position(is_it);
        at.or_else(|| only_one(is_same_name)).or_else(|| only_one(has_all))
    }

    /// This is a step of a procedure, or somebody who gets a message.
    pub fn has(&self, which: &str) -> bool {
        self.has_numbers() && self.named(which).is_some()
    }

    /// That one ended so, and it is the next one when none is named: by its
    /// number, or by its words. False: there is none left. An error is for the
    /// model, and then nothing has changed.
    pub fn end(&mut self, which: Option<&str>, end: End) -> Result<bool, String> {
        if let (None, End::Skipped(why) | End::Failed(why)) = (which, &end)
            && let Some(at) = self.named(why)
        {
            let name = self.steps[at].name();
            return Err(format!(
                "that is {name} of the list, and not why: write {name} first, and then why"
            ));
        }
        let next = self.steps.iter().position(|step| step.end.is_none());
        let at = match which {
            Some(which) => {
                let at = self.named(which);
                at.ok_or("that one is not on the list: name it as it stands there")?
            }
            None => match next {
                Some(next) => next,
                None => return Ok(false),
            },
        };
        // Only one that nobody does is over before its turn.
        if !matches!(end, End::Skipped(_))
            && let Some(before) = next.filter(|&next| next < at)
        {
            let which = self.steps[before].number().unwrap_or("the one before it");
            return Err(format!("{which} comes first and is still open: say how that one ended"));
        }
        let end = match end {
            End::Done => End::Done,
            End::Skipped(why) => End::Skipped(said(&why)?),
            End::Failed(tried) => End::Failed(said(&tried)?),
        };
        self.steps[at].end = Some(end);
        Ok(true)
    }

    /// What is still to do.
    pub fn left(&self) -> impl Iterator<Item = &Step> {
        self.steps.iter().filter(|step| step.end.is_none())
    }

    /// So many are over, from the first one. One after those can be, too.
    pub fn over(&self) -> usize {
        self.steps.iter().take_while(|step| step.end.is_some()).count()
    }

    /// Nothing of it is still to do.
    pub fn is_over(&self) -> bool {
        self.left().next().is_none()
    }

    /// It has no room for more, and the request may have more.
    pub fn is_full(&self) -> bool {
        self.steps.len() >= if self.is_agreed { SEEN_AT_ONCE } else { MOST }
    }

    /// For the model: how far it is, and what comes next. `is_last`: no other list goes on
    /// once this one is over.
    pub fn progress(&self, is_last: bool) -> String {
        let (all, left) = (self.steps.len(), self.left().count());
        let over = format!("{} of {all} are over", all - left);
        match (self.left().next(), self.is_full()) {
            (Some(next), _) => format!("{over}. Next: \"{}\"", next.says),
            (None, true) if is_last => format!("{over}. {IF_MORE}. Else end with DONE"),
            (None, true) => format!("{over}. {IF_MORE}"),
            (None, false) if is_last => format!("{over}. End with DONE"),
            (None, false) => over,
        }
    }

    /// For a model that has not seen it, or has forgotten it: all of it, and how
    /// it stands.
    pub fn whole(&self) -> String {
        let agreed = if self.is_agreed { ", and these may go out" } else { "" };
        format!("{}. All of it{agreed}:{}", self.progress(true), self.with_ends())
    }

    /// Each step on a line of its own, and how it ended.
    pub fn with_ends(&self) -> String {
        let ended = |end: &Option<End>| match end {
            None => String::new(),
            Some(End::Done) => " (done)".into(),
            Some(End::Skipped(why)) if why.is_empty() => " (skipped: they want none to go there)".into(),
            Some(End::Skipped(why)) => format!(" (skipped: {why})"),
            Some(End::Failed(tried)) => format!(" (did not work: {tried})"),
        };
        let step = |step: &Step| format!("\n{}{}", step.says, ended(&step.end));
        self.steps.iter().map(step).collect()
    }

    /// For the user: how many are done, were skipped or did not work. Once nobody goes on with
    /// it, also which those are and why, and which are open.
    fn count(&self, texts: &Texts, is_over: bool) -> String {
        let mut done = 0;
        let (mut skipped, mut failed, mut open) = (Named::default(), Named::default(), Named::default());
        for step in &self.steps {
            let who = step.who().filter(|_| self.is_agreed);
            let name = who.map_or_else(|| step.name(), str::to_owned);
            match &step.end {
                Some(End::Done) => done += 1,
                Some(End::Skipped(why)) => skipped.add(name, why),
                Some(End::Failed(tried)) => failed.add(name, tried),
                None if is_over => open.add(name, ""),
                None => {}
            }
        }
        let (says, all, done) = (&texts.counts, self.steps.len() as u64, done.to_string());
        let (done, are_open) = match self.is_agreed {
            true => (says.messages(all, &done), says.not_sent(open.count)),
            false => (says.steps(all, &done), says.not_done(open.count)),
        };
        let mut parts = vec![done];
        for (named, how_many) in [
            (&skipped, says.skipped(skipped.count)),
            (&failed, says.failed(failed.count)),
            (&open, are_open),
        ] {
            match named.told(texts) {
                Some(which) if is_over => parts.push(says.which(&how_many, &which)),
                Some(_) => parts.push(how_many),
                None => {}
            }
        }
        says.all(&texts.writing.commas(&parts))
    }
}

/// Those of one request are counted as one list of steps and one of messages, also when they
/// had to be written in two halves. Nobody counts parts without numbers.
fn together(lists: &[Plan]) -> Vec<Plan> {
    let of = |is_agreed: bool| {
        let lists = lists
            .iter()
            .filter(|list| list.is_agreed == is_agreed && list.has_numbers());
        Plan {
            steps: lists.flat_map(|list| list.steps.iter().cloned()).collect(),
            is_agreed,
            ..Plan::default()
        }
    };
    let all = [false, true].map(of);
    all.into_iter().filter(|list| !list.steps.is_empty()).collect()
}

/// For the user: how all of these ended, which were for one request. `None`: there is nothing
/// to count.
pub fn count(lists: &[Plan], texts: &Texts) -> Option<String> {
    let counts = together(lists).into_iter().map(|list| list.count(texts, true));
    counts.reduce(|all, more| texts.writing.sentences(&all, &more))
}

/// For the model: the messages on these lists, which are over. They can have been one step of what
/// is at hand now, and nobody has ticked that one.
pub fn messages(over: &[Plan]) -> String {
    let sent = over.iter().filter(|list| list.is_agreed);
    let all: String = sent.map(Plan::with_ends).collect();
    match all.is_empty() {
        true => all,
        false => {
            format!("\nThese messages are over, and nobody gets another one. A step that is about them is done:{all}")
        }
    }
}

/// What a model does when the list that is over had no room for more.
const IF_MORE: &str = "If there are more, write those now";
/// What a model does that found the same number twice in a procedure.
const THROUGH: &str = "number all of its steps through, from the first to the last, each number once";

fn place_of(steps: &[Step], step: &Step) -> Option<usize> {
    steps.iter().position(|known| known.is(step))
}

/// No step is missing between two others.
fn has_no_gap(steps: &[Step]) -> Result<(), String> {
    let numbers: Vec<u32> = steps.iter().filter_map(Step::whole_number).collect();
    let missing = numbers.windows(2).flat_map(|next| next[0] + 1..next[1]);
    let missing: Vec<String> = missing.map(|number| number.to_string()).collect();
    match missing.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "not on the list: {}. Read the procedure to its end, and write every step of it with its number",
            missing.join(", ")
        )),
    }
}

/// A procedure that nobody is at now, for whoever takes it up again.
#[derive(Clone)]
pub struct BrokenOff {
    /// What they had asked for.
    pub asked: String,
    pub plan: Plan,
    /// What they said since they said yes to its messages, each time on a line of its own.
    pub since: String,
    /// Who had theirs by then, and it does not say so: see [`Since::went_to`].
    pub went_to: Vec<String>,
    /// The one that made room for it, and goes on after it.
    pub before: Option<Box<BrokenOff>>,
    /// Others that were for the same, and are over: they count at the end.
    pub over: Vec<Plan>,
}

impl BrokenOff {
    /// See [`Plan::hears`]. When nobody is left on it, what it was a part of goes on, and it
    /// counts at the end.
    pub fn hears(&mut self, since: &Since) {
        self.before.iter_mut().for_each(|before| before.hears(since));
        self.plan.hears(since);
        self.goes_back();
    }

    fn goes_back(&mut self) {
        if self.plan.is_over()
            && let Some(before) = self.before.take()
        {
            let BrokenOff {
                asked,
                plan,
                before,
                over,
                ..
            } = *before;
            self.over.push(replace(&mut self.plan, plan));
            self.over.extend(over);
            (self.asked, self.before) = (asked, before);
        }
    }

    /// The lists of messages that they said yes to, here and on what goes on after it, also those
    /// that are over.
    fn messages(&self) -> impl Iterator<Item = &Plan> {
        let all = successors(Some(self), |list| list.before.as_deref());
        let lists = all.flat_map(|list| once(&list.plan).chain(&list.over));
        lists.filter(|plan| plan.is_agreed)
    }

    /// Everybody on those, each of them once.
    fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .messages()
            .flat_map(|plan| &plan.steps)
            .filter_map(Step::who)
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// This one has theirs by it. Whoever writes another list can know more of the name, or less.
    pub fn has_theirs(&self, who: &str) -> bool {
        let is_it = |name: &str| {
            let had = self.went_to.iter().map(String::as_str);
            had.chain(self.messages().flat_map(Plan::have_theirs))
                .any(|had| had == name)
        };
        who_is(who, &self.names()).is_some_and(is_it)
    }

    /// They said yes to a message for this one, and it has not gone out.
    pub fn waits_for(&self, who: &str) -> bool {
        let is_it = |name: &str| self.messages().flat_map(Plan::agreed).any(|open| open == name);
        who_is(who, &self.names()).is_some_and(is_it)
    }

    /// They have taken this one off these messages themselves.
    pub fn is_off(&self, who: &str) -> bool {
        let steps = || self.messages().flat_map(|plan| &plan.steps);
        // The model says why when it is the one that skips: see [`Plan::hears`].
        let by_them = |step: &&Step| step.end == Some(End::Skipped(String::new()));
        let is_it = |name: &str| steps().filter(by_them).filter_map(Step::who).any(|off| off == name);
        who_is(who, &self.names()).is_some_and(is_it)
    }

    /// These get a message by another list now. If one of them is on the messages here, nobody goes
    /// on with those, and what they were a part of stays. Who else had none yet. `None`: nobody is on
    /// both.
    pub fn gives_way_to(&mut self, readers: &[&str]) -> Option<Vec<String>> {
        let is_one = |who: &str| who_is(who, readers).is_some();
        let is_shared = self.plan.is_agreed && self.plan.steps.iter().filter_map(Step::who).any(is_one);
        let mut have_none = is_shared.then(|| self.plan.gives_way(&self.went_to));
        let of_before = self.before.as_mut().and_then(|before| before.gives_way_to(readers));
        if let Some(more) = of_before {
            have_none.get_or_insert_default().extend(more);
        }
        if let Some(before) = self.before.take_if(|before| before.plan.is_over()) {
            let BrokenOff { plan, over, .. } = *before;
            self.over.push(plan);
            self.over.extend(over);
        }
        self.goes_back();
        have_none.iter_mut().for_each(|all| all.retain(|who| !is_one(who)));
        have_none
    }

    /// They have said since that the others get none, or it can have been that: "only to Nora",
    /// "a los demás no". Then nobody knows whether these messages are still to go out.
    pub fn is_limited(&self) -> bool {
        let names = self.names();
        let is_limit = |line| matches!(what_of_the_others(line, &names), Others::MayWait | Others::GetNone);
        self.since.lines().any(is_limit)
    }

    /// For the user: how far all of it got, and how it goes on.
    pub fn told(&self, texts: &Texts) -> String {
        let at_hand = successors(Some(self), |list| list.before.as_deref()).map(|list| &list.plan);
        let all: Vec<Plan> = self.over.iter().chain(at_hand).cloned().collect();
        let counts = together(&all).into_iter().map(|list| list.count(texts, false));
        let all = counts.chain([texts.counts.go_on.to_owned()]);
        all.reduce(|all, more| texts.writing.sentences(&all, &more))
            .unwrap_or_default()
    }

    /// The messages that they had said yes to and nobody has yet, here and on what goes on
    /// after it. `None`: there are none.
    pub fn unsent(&self) -> Option<Plan> {
        let all = successors(Some(self), |list| list.before.as_deref()).map(|list| &list.plan);
        let agreed = all.filter(|plan| plan.is_agreed);
        let unsent: Vec<Plan> = agreed.map(Plan::unsent).collect();
        let all = Plan::to_agree_to(unsent.iter().flat_map(|plan| &plan.steps));
        (!all.steps.is_empty()).then_some(all)
    }
}

/// A few words for the user.
fn said(why: &str) -> Result<String, String> {
    let why = on_one_line(why, LONGEST);
    let why = why.trim_end_matches('.');
    match why.is_empty() {
        true => Err("say why in a few words, in quotes".into()),
        false => Ok(why.into()),
    }
}

/// Steps by their names, with why they are not done. Those with the same reason
/// stand together.
#[derive(Default)]
struct Named {
    count: u64,
    by_reason: Vec<(String, Vec<String>)>,
}

impl Named {
    fn add(&mut self, name: String, why: &str) {
        self.count += 1;
        match self.by_reason.iter_mut().find(|(reason, _)| reason == why) {
            Some((_, names)) => names.push(name),
            None => self.by_reason.push((why.into(), vec![name])),
        }
    }

    /// "5 (you said no) and 13 (it was so already)". `None`: there are none.
    fn told(&self, texts: &Texts) -> Option<String> {
        let named = |(why, names): &(String, Vec<String>)| {
            let names = texts.writing.and(names);
            match why.is_empty() {
                true => names,
                false => texts.counts.because(&names, why),
            }
        };
        let all: Vec<String> = self.by_reason.iter().map(named).collect();
        (!all.is_empty()).then(|| texts.writing.and(&all))
    }
}

/// `+`: they asked for that one while the agent was at something else.
#[cfg(test)]
pub fn plan(steps: &[&str], done: usize) -> Plan {
    let step = |(n, step): (usize, &&str)| Step {
        end: (n < done).then_some(End::Done),
        ..Step::read(step)
    };
    Plan {
        steps: steps.iter().enumerate().map(step).collect(),
        ..Plan::default()
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::ENGLISH;
    use dardo_text::tongue::Tongue;

    use super::*;
    use crate::matching::{names_it, share_most};

    /// In English and in Spanish.
    fn both() -> [&'static Texts; 2] {
        [ENGLISH, Tongue::SPANISH.texts()]
    }

    fn write(list: &mut Plan, steps: &[&str]) -> Result<Vec<String>, String> {
        let steps: Vec<String> = steps.iter().map(|&step| step.into()).collect();
        list.go_on_with(read(&steps))
    }

    fn tick(list: &mut Plan) -> bool {
        list.end(None, End::Done).unwrap()
    }

    fn says(list: &Plan) -> Vec<&str> {
        list.steps.iter().map(|step| &*step.says).collect()
    }

    /// To close a shop, in so many steps.
    fn closing(steps: usize) -> Vec<String> {
        (1..=steps).map(|n| format!("{n}. Lock door {n}")).collect()
    }

    fn procedure(steps: usize, done: usize) -> Plan {
        let steps = closing(steps);
        plan(&steps.iter().map(|step| &**step).collect::<Vec<_>>(), done)
    }

    #[test]
    fn its_parts_are_crossed_off_one_after_another() {
        let mut list = Plan::default();
        assert!(!tick(&mut list) && list.left().next().is_none(), "there is none");
        write(&mut list, &["Look up the total", "", "Write\nit  to Ana"]).unwrap();
        assert_eq!(list, plan(&["Look up the total", "Write it to Ana"], 0));
        assert!(tick(&mut list));
        assert_eq!(list, plan(&["Look up the total", "Write it to Ana"], 1));
        assert!(tick(&mut list) && !tick(&mut list));
        assert!(list.over() == 2 && list.left().next().is_none());
    }

    /// These are no steps 10, 12 and 18 of something, with others missing between them.
    #[test]
    fn what_they_do_at_a_time_of_the_day_has_no_number() {
        let mut day = Plan::default();
        write(&mut day, &["10.30 dentist", "12.15 lunch with Ana", "18.00 train"]).unwrap();
        assert!(!day.has_numbers() && day.left().count() == 3);
        // The tenth part of a chapter looks like one, and then the model reads how to write it.
        let mut chapter = Plan::default();
        let why = write(&mut chapter, &["1.9 Lock it", "1.10 Go home"]).unwrap_err();
        assert!(
            why.starts_with("\"1.10 Go home\" has no number: ") && why.contains(" a dot behind that"),
            "{why}"
        );
        write(&mut chapter, &["1.9 Lock it", "1.10. Go home"]).unwrap();
        assert_eq!(chapter.left().count(), 2);
    }

    /// How it is seen: `+` came later, `/` is skipped and has no reason, `x` is done.
    fn seen(list: &Plan) -> Vec<String> {
        let sign = |step: &Step| match &step.end {
            Some(End::Done) => "x ",
            Some(End::Skipped(why)) if why.is_empty() => "/ ",
            Some(end) => panic!("{end:?}"),
            None => "",
        };
        let added = |step: &Step| if step.is_added { "+" } else { "" };
        let steps = list.steps.iter();
        steps
            .map(|step| format!("{}{}{}", sign(step), added(step), step.says))
            .collect()
    }

    /// So each keeps its number, whatever the model writes in the middle of the work.
    #[test]
    fn no_part_leaves_the_list() {
        for (steps, left_out, after) in [
            // It takes another way.
            (
                &["Ask for it"][..],
                &["Copy it", "Send it"][..],
                &["x Find it", "/ Copy it", "/ Send it", "Ask for it"][..],
            ),
            (
                &["Ask for it", "Send it"],
                &["Copy it"],
                &["x Find it", "/ Copy it", "+Ask for it", "Send it"],
            ),
            // What is left, or all of it, in other words and in another order.
            (
                &["Copy it with the number", "Send it"],
                &[],
                &["x Find it", "Copy it with the number", "Send it"],
            ),
            (
                &["Find it", "Copy it", "Send it"],
                &[],
                &["x Find it", "Copy it", "Send it"],
            ),
            (&["Send it", "Copy it"], &[], &["x Find it", "Send it", "Copy it"]),
            // They want more, and it writes that alone.
            (
                &["+Send it to Ben"],
                &[],
                &["x Find it", "Copy it", "Send it", "+Send it to Ben"],
            ),
            (
                &["Send it to Ben", "Send it", "Copy it"],
                &[],
                &["x Find it", "+Send it to Ben", "Send it", "Copy it"],
            ),
        ] {
            let mut list = plan(&["Find it", "Copy it", "Send it"], 1);
            assert_eq!(write(&mut list, steps).unwrap(), left_out, "{steps:?}");
            assert_eq!(seen(&list), after, "{steps:?}");
        }
        // It was still to do after all.
        let mut list = plan(&["Find it", "Copy it", "Send it"], 1);
        write(&mut list, &["Send it"]).unwrap();
        write(&mut list, &["Copy it", "Send it"]).unwrap();
        assert_eq!(seen(&list), ["x Find it", "Copy it", "Send it"]);
        // All of it is done, and it does the same for somebody else.
        let mut list = plan(&["Copy it", "Send it"], 2);
        write(&mut list, &["Copy it", "Send it"]).unwrap();
        assert_eq!(seen(&list), ["x Copy it", "x Send it", "Copy it", "Send it"]);
    }

    /// Nobody would do what is not on it, and nobody would know.
    #[test]
    fn a_list_that_is_too_long_is_not_cut() {
        let many = |n: usize| (0..n).map(|n| format!("part {n}")).collect::<Vec<_>>();
        let mut list = plan(&["Find it", "Copy it"], 1);
        let before = list.clone();
        let error = list.go_on_with(read(&many(MOST))).unwrap_err();
        assert!(
            error.starts_with("the list has room for 40, and that makes 42: "),
            "{error}"
        );
        assert_eq!(list, before);
        list.go_on_with(read(&many(MOST - 2))).unwrap();
        assert_eq!((list.steps.len(), list.over()), (MOST, 2));
        for step in &mut list.steps {
            step.end = Some(End::Done);
        }
        write(&mut list, &[&"é".repeat(LONGEST + 1)]).unwrap();
        assert_eq!(list, plan(&[&"é".repeat(LONGEST)], 0), "the rest, once those are over");
    }

    #[test]
    fn it_knows_what_they_asked_for_meanwhile() {
        // It wrote to Ana, which was no list.
        let mut list = Plan::default();
        write(&mut list, &["Write to Ana", "+Book the court"]).unwrap();
        assert_eq!(list, plan(&["Write to Ana", "+Book the court"], 0));
        tick(&mut list);
        write(
            &mut list,
            &["+ Find the invoice", "Open the club", "Book the court", "+"],
        )
        .unwrap();
        let all = ["Write to Ana", "+Find the invoice", "Open the club", "+Book the court"];
        assert_eq!(list, plan(&all, 1), "it need not say so again");
    }

    #[test]
    fn a_procedure_has_a_line_for_each_of_its_steps() {
        let mut list = plan(&["Read it", "Do it"], 1);
        list.go_on_with(read(&closing(17))).unwrap();
        assert_eq!(list, procedure(17, 0), "what stood there before was no part of it");
        for (steps, why) in [
            (
                &["1. Lock up", "2. Lights off", "5. Go home"][..],
                "not on the list: 3, 4. ",
            ),
            (&["1. Lock up", "Lights off"], "\"Lights off\" has no number: "),
            // It has two parts, and each begins with 1.
            (&["1. Lock up", "2. Lights off", "1. Go home"], THROUGH),
        ] {
            let mut list = Plan::default();
            let error = write(&mut list, steps).unwrap_err();
            assert!(error.starts_with(why) && list == Plan::default(), "{error}");
        }
        // They want a part of it, or its steps have steps.
        for steps in [
            &["5. Lock up", "6. Lights off"][..],
            &["1. Lock up", "1.1 The front", "1.2 The back", "2. Go"],
        ] {
            assert_eq!(write(&mut Plan::default(), steps), Ok(vec![]), "{steps:?}");
        }
    }

    /// Not when the model writes only what is left of it, or less, or in other words.
    #[test]
    fn no_step_of_a_procedure_leaves_the_list() {
        for steps in [
            &["8. Doors", "+Water the plants", "9. The ninth"][..],
            &["+Water the plants", "9. The ninth"],
        ] {
            let mut list = procedure(17, 7);
            write(&mut list, steps).unwrap();
            let mut all = procedure(17, 7);
            all.steps.insert(8, Step::read("+Water the plants"));
            assert_eq!(list, all, "{steps:?}");
            write(&mut list, &["Water the plants", "10. Lock door 10"]).unwrap();
            assert_eq!(list, all, "once");
        }
        let mut list = procedure(9, 7);
        write(&mut list, &["+Water the plants"]).unwrap();
        assert_eq!(says(&list)[8..], ["9. Lock door 9", "Water the plants"]);
        // It had not seen the end of the page.
        let mut list = procedure(9, 0);
        write(&mut list, &["+Water the plants"]).unwrap();
        list.go_on_with(read(&closing(17)[9..])).unwrap();
        assert_eq!(list.steps.pop(), Some(Step::read("+Water the plants")));
        assert_eq!(list, procedure(17, 0));
    }

    #[test]
    fn another_procedure_is_not_mixed_with_it() {
        let list = procedure(17, 5);
        let steps = |steps: &[&str]| read(&steps.iter().map(|&step| step.into()).collect::<Vec<_>>());
        for alike in [names_it, share_most] {
            let is_another = |written: &[&str]| list.is_another(&steps(written), alike);
            assert!(is_another(&["1. Boil the water", "2. Warm the pot"]));
            assert!(is_another(&["1. Lock the window", "2. Warm the pot", "3. Pour it"]));
            assert!(is_another(&["Find a train", "Write to Ana"]));
            for written in [
                &["1. Lock the first door", "2. Lock the second one"][..],
                &["6. In other words"],
                &["Lock door 6", "Lock door 7"],
                &["+Water the plants"],
                &["18. Go home"],
            ] {
                assert!(!is_another(written), "{written:?}");
            }
        }
        // Every procedure on a computer opens and presses something.
        let list = plan(&["1. Abre Ajustes", "2. Pulsa General", "3. Pulsa Guardar"], 2);
        let other = steps(&["1. Abre Correo", "2. Pulsa Redactar", "3. Pulsa Enviar"]);
        assert!(list.is_another(&other, share_most));
        // In the middle of one the model may write it again, and shorter.
        let list = plan(&["1. Lock the back door", "2. Count the till", "3. Lock the front"], 1);
        assert!(!list.is_another(&steps(&["1. Lock up", "2. Do the till", "3. Front door"]), names_it));
    }

    #[test]
    fn a_step_is_done_or_skipped_or_did_not_work() {
        let mut list = procedure(17, 0);
        for n in 1..=4 {
            list.end(Some(&n.to_string()), End::Done).unwrap();
        }
        // They say so while it is at another one.
        list.end(Some("13"), End::Skipped("you said no.".into())).unwrap();
        assert_eq!((list.over(), list.left().count()), (4, 12));
        let mut same = |which: Option<&str>, end: End| {
            let before = list.clone();
            let why = list.end(which, end).unwrap_err();
            assert_eq!(list, before);
            why
        };
        assert_eq!(
            same(Some("7"), End::Done),
            "5 comes first and is still open: say how that one ended"
        );
        assert!(same(Some("9"), End::Failed("it hangs".into())).starts_with("5 comes first"));
        assert!(same(Some("18"), End::Done).starts_with("that one is not on the list"));
        assert_eq!(
            same(None, End::Skipped(" ".into())),
            "say why in a few words, in quotes"
        );
        list.end(Some("5"), End::Failed("the key does not turn".into()))
            .unwrap();
        assert_eq!(
            (list.over(), list.progress(true)),
            (5, "6 of 17 are over. Next: \"6. Lock door 6\"".into())
        );
        // It went well in the end.
        list.end(Some("5. Lock door 5"), End::Done).unwrap();
        assert_eq!(list.steps[4].end, Some(End::Done));
        list.end(Some("Lock door 6"), End::Done).unwrap();
        assert_eq!(list.over(), 6);
        // Without a number the next one would be skipped, for a reason that is none.
        for (says, name) in [("Lock door 9", "9"), ("13", "13")] {
            let why = list.end(None, End::Skipped(says.into())).unwrap_err();
            assert!(
                why.starts_with(&format!("that is {name} of the list, and not why: ")),
                "{why}"
            );
        }
        assert_eq!(list.over(), 6);
    }

    /// Of a message they are the name of who gets it, or a part of that.
    #[test]
    fn a_message_is_named_by_who_gets_it() {
        let agreed = Plan {
            is_agreed: true,
            ..messages(&["Nora Blum: her talk", "Theo: his photo", "Nora Lind: her boat"]).unwrap()
        };
        let mut list = agreed.clone();
        for why in ["Theo: his photo", "theo"] {
            let why = list.end(None, End::Skipped(why.into())).unwrap_err();
            assert_eq!(why, "that is 2 of the list, and not why: write 2 first, and then why");
        }
        let two = list.end(Some("Nora"), End::Skipped("no chat".into()));
        assert!(two.unwrap_err().starts_with("that one is not on the list"));
        assert_eq!(list, agreed);
        for (which, at) in [("Theo", 1), ("Lind", 2), ("Nora Blum: hello", 0)] {
            list.end(Some(which), End::Skipped("no chat".into())).unwrap();
            assert_eq!(list.steps[at].end, Some(End::Skipped("no chat".into())), "{which}");
        }
        // One of them is called just so.
        let mut two = messages(&["Nora Blum: her talk", "Nora: her boat"]).unwrap();
        two.is_agreed = true;
        two.end(Some("Nora"), End::Skipped("no chat".into())).unwrap();
        assert_eq!(two.readers(), ["Nora Blum"]);
        // What is said of somebody is why.
        list.clone_from(&agreed);
        list.end(None, End::Skipped("Nora wants none".into())).unwrap();
        assert_eq!(list.over(), 1);
    }

    #[test]
    fn the_user_hears_how_many_are_done_and_why_others_are_not() {
        let count = |list: &Plan| both().map(|texts| list.count(texts, true));
        assert_eq!(super::count(&[plan(&["Find it", "Send it"], 2)], ENGLISH), None);
        let mut list = procedure(17, 17);
        assert_eq!(count(&list), ["17 of 17 steps done.", "17 de 17 pasos hechos."]);
        for (which, why) in [("5", "you said no"), ("13", "it was so already"), ("6", "you said no")] {
            list.end(Some(which), End::Skipped(why.into())).unwrap();
        }
        assert_eq!(
            count(&list)[0],
            "14 of 17 steps done, 3 skipped: 5 and 6 (you said no) and 13 (it was so already)."
        );
        list.end(Some("9"), End::Failed("no abre".into())).unwrap();
        for step in &mut list.steps[14..] {
            step.end = None;
        }
        assert_eq!(
            count(&list)[1],
            "10 de 17 pasos hechos, 3 saltados: 5 y 6 (you said no) y 13 (it was so already), 1 no ha salido: 9 \
             (no abre), 3 sin hacer: 15, 16 y 17."
        );
    }

    fn messages(to: &[&str]) -> Result<Plan, String> {
        Plan::of_messages(&to.iter().map(|&one| one.into()).collect::<Vec<_>>())
    }

    #[test]
    fn each_message_says_who_gets_it() {
        let list = messages(&[
            "Nora: her talk",
            "7. Theo Lind: a photo: the bridge",
            "",
            "+Ada: her post",
        ])
        .unwrap();
        let all = [
            "1. Nora: her talk",
            "2. Theo Lind: a photo: the bridge",
            "3. Ada: her post",
        ];
        assert_eq!(list, plan(&all, 0));
        assert_eq!(list.readers(), ["Nora", "Theo Lind", "Ada"]);
        assert!(list.agreed().is_empty(), "they have not said yes to it");
        let thirteen: Vec<String> = (0..=SEEN_AT_ONCE).map(|n| format!("n{n}: hello")).collect();
        assert!(Plan::of_messages(&thirteen[1..]).is_ok(), "they see all of these");
        for (to, why) in [
            (
                messages(&["Nora: her talk", "her post"]),
                "\"her post\" does not say who gets what: ",
            ),
            (
                messages(&["Nora: her talk", ": her post"]),
                "\": her post\" does not say who gets what: ",
            ),
            (messages(&["Nora:"]), "\"Nora:\" does not say who gets what: "),
            // There are two messages for her, or two who are called just so.
            (
                messages(&["Nora: her talk", "nora ❤️: her post"]),
                "nora ❤️ is on it twice: ",
            ),
            (Plan::of_messages(&thirteen), "the list has room for 12: "),
        ] {
            let error = to.unwrap_err();
            assert!(error.starts_with(why), "{error}");
        }
    }

    /// They say yes to the words that they see.
    #[test]
    fn a_message_stands_there_word_for_word_unless_it_is_long() {
        let says = |to: &str| messages(&[to]).unwrap().steps.remove(0).says;
        let short =
            "the bus leaves at 10:30 from the square in front of the old station, and I have your tickets with me";
        assert_eq!(len(short), MESSAGE);
        for (who, written) in [
            ("Theo", "  the bus leaves  at 10:30\n"),
            ("The choir of the valley", short),
        ] {
            let words = written.split_whitespace().collect::<Vec<_>>().join(" ");
            assert_eq!(says(&format!("{who}: {written}")), format!("1. {who}: {words}"));
        }
        assert_eq!(
            says(&format!("Theo: {short}, and one for Ada")),
            format!("1. Theo: {short}…")
        );
    }

    #[test]
    fn their_yes_is_for_those_who_were_on_the_list_then() {
        let mut list = Plan {
            is_agreed: true,
            ..messages(&["Nora: her talk", "Theo: his photo", "Ada: her post"]).unwrap()
        };
        assert!(tick(&mut list));
        list.end(Some("3"), End::Skipped("you said no".into())).unwrap();
        write(&mut list, &["2. Bob: his photo", "4. Zoe: her boat"]).unwrap();
        assert_eq!(list.agreed(), ["Theo"], "nobody comes in for somebody else");
        assert_eq!(list.steps[3], Step::read("+4. Zoe: her boat"));
        assert!(list.whole().contains(". All of it, and these may go out:\n1. "));
        assert_eq!(
            both().map(|texts| list.count(texts, true)),
            [
                "1 of 4 messages sent, 1 skipped: Ada (you said no), 2 not sent: Theo and Zoe.",
                "1 de 4 mensajes enviados, 1 saltado: Ada (you said no), 2 sin enviar: Theo y Zoe.",
            ]
        );
    }

    fn agreed(to: &[&str]) -> Plan {
        Plan {
            is_agreed: true,
            ..messages(to).unwrap()
        }
    }

    /// They said these, one after another.
    fn since(said: &[&str]) -> Since {
        Since {
            said: said.join("\n"),
            ..Since::default()
        }
    }

    #[test]
    fn whoever_is_to_get_none_is_skipped() {
        for (said, left) in [
            (&["how is it going?", "thanks"][..], &["Nora", "Theo", "Ada"][..]),
            (&["not to Theo"], &["Nora", "Ada"]),
            (&["a Theo no", "vale, sigue"], &["Nora", "Ada"]),
            (&["ni a Theo ni a Ada"], &["Nora"]),
            (&["a Theo no", "¿le ha llegado a Theo?"], &["Nora", "Ada"]),
            // They were still talking, or think again.
            (&["a Theo no", "a Theo no le ha llegado"], &["Nora", "Theo", "Ada"]),
            (&["a Theo no.", "A Theo no le ha llegado."], &["Nora", "Theo", "Ada"]),
            (&["not to Theo", "to Theo, too"], &["Nora", "Theo", "Ada"]),
            (&["a Theo no", "No, a Theo sí."], &["Nora", "Theo", "Ada"]),
            (
                &["a Theo no", "vale, mándaselo también a Theo"],
                &["Nora", "Theo", "Ada"],
            ),
            (
                &["not to Theo", "okay, send it to Theo as well"],
                &["Nora", "Theo", "Ada"],
            ),
            (&["a Theo sí", "a Theo no"], &["Nora", "Ada"]),
            // To name him is not to want his after all.
            (&["a Theo no", "busca el correo de Theo"], &["Nora", "Ada"]),
            (&["a Theo no", "es que Theo vive conmigo"], &["Nora", "Ada"]),
            (&["a Theo no", "escríbele a Theo que llego tarde"], &["Nora", "Ada"]),
            (&["not to Theo", "send Theo the invoice"], &["Nora", "Ada"]),
            (
                &[
                    "don't send it to Theo",
                    "The user does not want Theo to get the message.",
                ],
                &["Nora", "Ada"],
            ),
            // Of these nobody knows more. The next message asks.
            (&["I told Theo myself"], &["Nora", "Theo", "Ada"]),
            // In a row they are named as one.
            (&["skip Nora, Theo and Ada"], &[]),
            (&["a Nora, a Theo y a Ada no", "a Theo sí"], &["Theo"]),
        ] {
            let mut list = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
            assert_eq!(list.hears(&since(said)), left.len() < 3, "{said:?}");
            assert_eq!(list.agreed(), left, "{said:?}");
            assert!(!list.hears(&since(said)), "it knows that by now: {said:?}");
        }
        let mut list = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
        assert!(list.hears(&since(&["a Theo no"])) && list.hears(&since(&["a Theo sí"])));
        assert_eq!(list.agreed(), ["Nora", "Theo", "Ada"]);
        // By now that is about another message, unless they were still talking.
        let mut list = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
        assert!(list.hears(&since(&["a Theo no"])) && tick(&mut list) && tick(&mut list));
        assert!(list.is_over());
        for later in ["busca el correo de Theo", "mándaselo también a Theo"] {
            assert!(!list.hears(&since(&["a Theo no", later])), "{later}");
        }
        assert!(list.hears(&since(&["a Theo no", "a Theo no le ha llegado"])));
        assert_eq!(list.agreed(), ["Theo"]);
        let mut list = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
        // His is out, and the list says so as soon as the model has seen it.
        let goes_out = Since {
            went_to: vec!["Theo".into()],
            ..since(&["not to Theo", "not to Ada"])
        };
        assert!(list.hears(&goes_out));
        assert_eq!(list.agreed(), ["Nora", "Theo"]);
        // For why he has none the model has its own words, and they stay.
        list.end(Some("2"), End::Skipped("no chat".into())).unwrap();
        assert!(!list.hears(&since(&["to Theo, too"])));
        assert!(
            list.whole()
                .ends_with("(skipped: no chat)\n3. Ada: her post (skipped: they want none to go there)")
        );
        // To another list they have not said yes.
        let mut steps = plan(&["1. Theo: his photo"], 0);
        assert!(!steps.hears(&since(&["not to Theo"])));
    }

    /// They said no to the question about his message. Nobody says such a name in words that are
    /// understood.
    #[test]
    fn not_to_him_takes_him_off_whatever_his_name_is() {
        for who in [
            "Theo Lind",
            "Baptiste",
            "Los de la uni",
            "Que no falte nadie",
            "¿Cenamos?",
            "❤️",
        ] {
            let mut list = agreed(&["Nora: her talk", &format!("{who}: his photo"), "Ada: her post"]);
            let him = list.agreed().remove(1);
            assert!(list.hears(&since(&["thanks", &not_to(&him)])), "{who}");
            assert_eq!(list.agreed(), ["Nora", "Ada"], "{who}");
        }
        let mut list = agreed(&["Nora: her talk", "Theo: his photo", "Theo Lind: his boat"]);
        assert!(list.hears(&since(&[&not_to("Theo")])));
        assert_eq!(list.agreed(), ["Nora", "Theo Lind"], "that is another one");
        assert!(list.hears(&since(&[&not_to("Theo"), "a Theo sí"])));
        assert_eq!(list.agreed(), ["Nora", "Theo", "Theo Lind"]);
    }

    /// "Nora" is the first name of the other one, too.
    #[test]
    fn who_shares_a_name_with_them_gets_theirs() {
        for (said, left) in [
            ("sigue, pero a Nora Blum no", &["Nora Gil", "Nora"][..]),
            ("not to Nora", &["Nora Blum", "Nora Gil"]),
            ("a Gil no", &["Nora Blum", "Nora"]),
        ] {
            let mut list = agreed(&["Nora Blum: her talk", "Nora Gil: her photo", "Nora: her post"]);
            assert!(list.hears(&since(&[said])));
            assert_eq!(list.agreed(), left, "{said}");
        }
    }

    /// `before`: what goes on after it.
    fn broken_off(plan: Plan, before: Option<BrokenOff>) -> BrokenOff {
        BrokenOff {
            asked: String::new(),
            since: String::new(),
            went_to: vec![],
            plan,
            before: before.map(Box::new),
            over: vec![],
        }
    }

    /// Nobody goes on with it by themselves, so they have to know how.
    #[test]
    fn of_one_that_was_broken_off_they_hear_how_far_it_got() {
        let mut steps = procedure(17, 4);
        steps.end(Some("9"), End::Skipped("you said no".into())).unwrap();
        let told = |list: &BrokenOff| both().map(|texts| list.told(texts));
        let list = broken_off(steps, None);
        let both = [
            "4 of 17 steps done, 1 skipped. Say “go on” and I go on from there.",
            "4 de 17 pasos hechos, 1 saltado. Di «sigue» y sigo por ahí.",
        ];
        assert_eq!(told(&list), both);
        let mut to_three = Plan {
            is_agreed: true,
            ..messages(&["Nora: her talk", "Theo: his photo", "Ada: her post"]).unwrap()
        };
        tick(&mut to_three);
        assert_eq!(
            told(&broken_off(to_three, Some(list)))[0],
            "4 of 17 steps done, 1 skipped. 1 of 3 messages sent. Say “go on” and I go on from there."
        );
    }

    /// Some were for a step of a procedure, which had come in the middle of others.
    #[test]
    fn all_the_messages_that_nobody_has_yet_are_one_list() {
        let mut first = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
        tick(&mut first);
        let list = broken_off(procedure(4, 1), Some(broken_off(first, None)));
        let list = broken_off(agreed(&["Zoe: her boat"]), Some(list));
        let unsent = list.unsent().unwrap();
        assert_eq!(unsent.readers(), ["Zoe", "Theo", "Ada"]);
        assert!(unsent.waits && !unsent.is_agreed);
        assert!(broken_off(procedure(4, 1), None).unsent().is_none());
    }

    /// The messages were its second step.
    #[test]
    fn a_procedure_goes_on_when_nobody_of_its_messages_is_left() {
        let mut to_two = agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]);
        tick(&mut to_two);
        let steps = BrokenOff {
            asked: "close the shop".into(),
            ..broken_off(procedure(3, 1), None)
        };
        let mut list = broken_off(to_two, Some(steps));
        list.hears(&since(&["not to Theo"]));
        assert_eq!(list.unsent().unwrap().readers(), ["Ada"]);
        assert!(list.over.is_empty());
        list.hears(&since(&["not to Ada"]));
        assert_eq!((list.asked.as_str(), &list.plan), ("close the shop", &procedure(3, 1)));
        assert!(list.before.is_none() && list.unsent().is_none());
        assert_eq!(
            list.told(ENGLISH),
            "1 of 3 steps done. 1 of 3 messages sent, 2 skipped. Say “go on” and I go on from there."
        );
    }

    /// They change something, and another model writes the messages again. It may know more of a
    /// name.
    #[test]
    fn a_list_for_one_of_them_takes_the_place_of_the_messages_and_of_nothing_else() {
        // They were a step of the procedure, or that came in the middle of them.
        for is_at_hand in [true, false] {
            let mut to_two = agreed(&["Nora Blum: her talk", "Theo: his photo", "Ada: her post"]);
            tick(&mut to_two);
            let mut list = match is_at_hand {
                true => broken_off(to_two, Some(broken_off(procedure(3, 1), None))),
                false => broken_off(procedure(3, 1), Some(broken_off(to_two, None))),
            };
            assert!(list.has_theirs("Nora") && list.has_theirs("Nora Blum") && !list.has_theirs("Theo"));
            assert!(list.waits_for("Ada") && list.waits_for("Theo Lind") && !list.waits_for("Nora"));
            assert!(!list.has_theirs("Zoe") && !list.waits_for("Zoe"));
            assert_eq!(list.gives_way_to(&["Zoe", "Bob"]), None);
            assert_eq!(list.unsent().unwrap().readers(), ["Theo", "Ada"]);
            assert_eq!(list.gives_way_to(&["Theo Lind", "Zoe"]), Some(vec!["Ada".into()]));
            assert_eq!((&list.plan, list.unsent()), (&procedure(3, 1), None));
            assert!(
                list.before.is_none() && list.has_theirs("Nora"),
                "hers counts at the end"
            );
        }
        // It went out, and nobody has ticked it.
        let mut list = BrokenOff {
            went_to: vec!["Theo".into()],
            ..broken_off(agreed(&["Nora: her talk", "Theo: his photo", "Ada: her post"]), None)
        };
        assert!(list.has_theirs("Theo") && !list.has_theirs("Nora"));
        assert_eq!(list.gives_way_to(&["Nora"]), Some(vec!["Ada".into()]));
        assert!(list.plan.is_over());
    }

    #[test]
    fn a_model_that_has_forgotten_it_is_told_all_of_it() {
        let mut list = procedure(4, 1);
        list.end(Some("2"), End::Failed("no key".into())).unwrap();
        list.end(Some("4"), End::Skipped("you said no".into())).unwrap();
        assert_eq!(
            list.whole(),
            "3 of 4 are over. Next: \"3. Lock door 3\". All of it:\n1. Lock door 1 (done)\n2. Lock door 2 (did not \
             work: no key)\n3. Lock door 3\n4. Lock door 4 (skipped: you said no)"
        );
    }

    /// It is written down in two halves.
    #[test]
    fn a_very_long_procedure_goes_on_with_its_second_half() {
        let all = closing(MOST + 5);
        let mut list = Plan::default();
        assert!(list.go_on_with(read(&all)).is_err());
        list.go_on_with(read(&all[..MOST])).unwrap();
        assert!(
            list.go_on_with(read(&all[MOST..])).is_err(),
            "the first half is not over"
        );
        for step in &mut list.steps {
            step.end = Some(End::Done);
        }
        list.go_on_with(read(&all[MOST..])).unwrap();
        assert_eq!((list.steps.len(), list.over()), (5, 0));
    }
}

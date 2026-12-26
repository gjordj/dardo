//! What a model can do in a live conversation: act on the screen, look for
//! something on it, say something and hand over a job.

use std::cell::{Cell, RefCell};
use std::future::pending;
use std::mem::replace;
use std::rc::Rc;
use std::time::Duration;

use dardo_gate::Reply;
use dardo_kernel::{Frame, Job};
use dardo_language::Texts;
use dardo_lines::{Grammar, quote};
use dardo_planner::{Ended, How, why_unread};
use dardo_text::text::prefix;
use futures_util::FutureExt;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::Instant;

use crate::desk::{ActingTurn, Adds, Before, Delegated, Desk, News, Note, Order, Since};
use crate::eyes::Eyes;
use crate::failure::Failure;
use crate::history::{LIST_LASTS, Past};
use crate::matching::{names_it, share_most};
use crate::plan::{self, BrokenOff, End, Plan, Step};
use crate::targets::{Targets, has_to_look};
use crate::theirs::{Became, shows};

/// Of a message in the bubble, in characters.
const MAX_SAID: usize = 400;
/// Of how a delegated task ended. What it found out is in that.
const MAX_NOTE: usize = 4000;
/// A list that nobody came back to for so long is not under way any more, unless it is one of
/// theirs.
const FORGOTTEN: Duration = Duration::from_secs(300);
/// Of what they asked for, when a procedure of it was broken off, in characters.
const MAX_ASKED: usize = 400;
/// How a list with numbers is done. The model reads it when it writes one down. With "tick 1" as an
/// example it began its next reply with that, before it had done anything.
const ONE_BY_ONE: &str = "Do them one after another, each to its end. Only once the screen shows that one worked, your next reply begins \
     with tick and its number. One that they do not want, or that was so already: skip 1 \"why\", in a few words of \
     their language. One that does not work in another way either: failed 1 \"what you tried\", and go on with the \
     next. Dardo tells them the count at the end, so leave it out";
/// More of that for a procedure.
const ITS_STEPS: &str = "One with steps of its own is done when all of those are. If the procedure has more steps than \
                         are on the list, read it to its end and write plan with the others first";
/// And for messages.
const THEIR_MESSAGES: &str = "These may go out, and no others: each word for word as it stands there. Where it only says \
                              what a long one is about, write that one. Write each in one go, send it once, and ask \
                              nothing before it. If they change something, write messages again for those who have \
                              none yet";
/// So many people are several. Fewer messages go out as they asked for them.
const SEVERAL: usize = 3;
const TOO_FEW: &str = "that is for three people or more: write to these without it";
/// After the names of some on it. They have asked for one thing, and it writes the whole list again.
const WITHOUT_THEM: &str = "Write the line again without them. If they are to get another one, write the same line \
                            once more";
/// They took everybody off it before they saw it.
const NOBODY: &str = "they said that nothing goes to any of these, so send none of them";
/// It wrote a tick alone.
const WHOSE: &str = "nothing there said who got that one: write tick and its number";
/// They said no when they were asked about one message. A skip would be for the next one by now.
const OFF_ALREADY: &str = "Whoever gets none by that is off the list already";
/// A list was at hand when this one began.
const AFTER_IT: &str = "After that the list from before goes on";
/// And now it does. It may have waited for a word of theirs, which can have been about
/// something else.
const GOES_ON: &str = "The list from before goes on, unless they want something else now";
/// What becomes of a list of the model's own, which it wrote beside one of messages.
const SAID_THERE: &str = "not kept: their list of messages says that already";
const COMES_AFTER: &str = "it goes on after their messages";
const ONE_WAITS: &str = "not kept: the list from before goes on after their messages";
/// What it does about parts that it has left out of its own list.
const SAY_WHY: &str = "The user sees that nobody does them. Tell them why: skip \"part\" \"why\". If they are still to \
                       do, write plan again with all that is left";
const NOTHING_LEFT: &str = "there is no list to go on with: write its parts in quotes";
/// It may have been in the middle of it.
const LOOK_FIRST: &str = "Part of the next one may be done: look before you do it";
/// The model would be gone in the middle of its work.
const LOSES_ITSELF: &str = "that signs Claude Code out on this computer. You run on it, so your work would end there. \
                            /login changes the account in one step, without signing out first. If they want to be \
                            signed out and nothing else, tell them that you stop with that, and write the line again";
/// What becomes of something that was to follow an action that did not go
/// well.
pub const AFTER_A_FAILURE: &str = "not run: the one before it did not finish";
/// No order to stop it: a model would, and the other action may be what the
/// user waits for.
pub const BUSY: &str = "busy: another action is running, and stop ends it";
/// What the model is told of a job that it handed over.
pub const UNDER_WAY: &str = "it is under way, and you get a note when it ends";
/// The same, of one that can be told of more.
pub const TAKES_MORE: &str = "it is under way, and you get a note when it ends. What they add to it or change about \
                              it meanwhile, delegate that alone: it goes to the same task";
/// And of what they added to it.
pub const GOES_ALONG: &str = "it is at work and has that now, too. You get one note, when all of it has ended";

pub struct Tools {
    desk: Rc<dyn Desk>,
    targets: Targets,
    /// Where the news of a delegated task goes.
    notes: UnboundedSender<String>,
    /// The last one is the one at work, if there is one.
    delegated: RefCell<Vec<HandedOver>>,
    /// The user has just asked for what the model does now, and it handed over
    /// no job for that.
    is_urgent: Cell<bool>,
    /// What they asked for now.
    asks: RefCell<String>,
    /// And when the list began.
    wanted: RefCell<String>,
    /// The last one it wrote.
    plan: RefCell<Plan>,
    /// The one that was at hand when it began, and goes on after it.
    before: RefCell<Option<Box<BrokenOff>>>,
    /// Others for the same request that are over: they count at its end, too.
    over: RefCell<Vec<Plan>>,
    /// When somebody was at it last.
    planned: Cell<Instant>,
    /// That is for what the model does now, and not for something before that.
    is_planned: Cell<bool>,
    /// The parts that were left when a request ended with a question the last time.
    asked: RefCell<Vec<String>>,
    /// They were asked about a list of messages, and have not said yes. The next one can
    /// be shorter.
    want_another: Cell<bool>,
    /// The model knows that these had a message already for what they asked.
    knows_who_has: RefCell<Vec<String>>,
    /// Something was done on the screen since they said yes to those, or since the last one
    /// of them was over.
    has_acted: Cell<bool>,
    /// They have not said yet what becomes of those.
    list_waits: Cell<bool>,
    /// Where a procedure is left that is not done to its end.
    past: Past,
    /// The model runs in Claude Code.
    in_claude_code: Cell<bool>,
    /// It knows what ends that.
    was_warned: Cell<bool>,
}

impl Drop for Tools {
    fn drop(&mut self) {
        self.leaves_the_procedure();
    }
}

impl Tools {
    pub fn new(desk: Rc<dyn Desk>, targets: Targets, notes: UnboundedSender<String>) -> Tools {
        Tools {
            desk,
            targets,
            notes,
            delegated: RefCell::default(),
            is_urgent: Cell::default(),
            asks: RefCell::default(),
            wanted: RefCell::default(),
            plan: RefCell::default(),
            before: RefCell::default(),
            over: RefCell::default(),
            planned: Cell::new(Instant::now()),
            is_planned: Cell::default(),
            asked: RefCell::default(),
            want_another: Cell::default(),
            knows_who_has: RefCell::default(),
            has_acted: Cell::default(),
            list_waits: Cell::default(),
            past: Past::default(),
            in_claude_code: Cell::default(),
            was_warned: Cell::default(),
        }
    }

    /// A procedure that was broken off in that can go on here.
    pub fn goes_on_from(mut self, past: Past) -> Tools {
        self.past = past;
        self
    }

    /// The model that writes the lines, by its name.
    pub fn are_for(&self, model: &str) {
        self.in_claude_code.set(model.starts_with("claude-code"));
    }

    /// What the model does from now on is for what the user said last. If not, it
    /// goes on by itself.
    pub fn serves_the_user(&self, yes: bool) {
        self.is_urgent.set(yes);
    }

    /// The control that a request names, when that is all of it.
    pub async fn named(&self, request: &str) -> Option<Order> {
        self.desk.named(request).await
    }

    /// What a request begins with, when that needs no model.
    pub async fn first_step(&self, request: &str) -> Option<String> {
        self.desk.first_step(request).await
    }

    /// Before it acts: what the user asks for now does not wait for a job from
    /// before that.
    pub async fn make_room(&self) {
        if self.is_urgent.get()
            && let Some(note) = self.desk.make_room().await
        {
            // When nobody reads it, the conversation is about to end.
            let _ = self.notes.send(note);
        }
    }

    /// The model writes its next lines with this screenshot in front of it.
    pub fn looks_at(&self, shown: Option<&Rc<Frame>>) {
        self.targets.looks_at(shown);
    }

    /// Nothing else acts until it is dropped.
    pub fn take_turn(&self) -> Result<Turn<'_>, String> {
        let turn = self.desk.take_turn().ok_or(BUSY)?;
        Ok(Turn { tools: self, turn })
    }

    pub fn note(&self, note: Note<'_>) {
        self.desk.note(note);
    }

    /// Look for something and show the user where it is. The answer is a name
    /// for it (`t1`, which a line writes as `@t1`) and what it is.
    pub async fn find(&self, target: &str) -> Option<(String, String)> {
        let (name, found) = self.targets.find(target).await?;
        self.desk.tell(News::Found(found.at));
        Some((name, found.label))
    }

    /// A message in the bubble.
    pub fn say(&self, text: &str) {
        self.desk.tell(News::Says(text.chars().take(MAX_SAID).collect()));
    }

    /// What the user asked for did not work.
    pub fn give_up(&self, failure: &Failure) {
        self.end_plan();
        self.desk.tell(News::Failed(failure.clone()));
    }

    /// See [`Desk::is_paying`].
    pub fn is_paying(&self) -> bool {
        self.desk.is_paying()
    }

    /// See [`Desk::paid`].
    pub fn paid(&self, why_not: Option<&str>) -> Result<String, String> {
        self.desk.paid(why_not)
    }

    /// What the model has to know before it says that something was sent.
    pub async fn unread(&self) -> Option<&'static str> {
        self.desk.unread().await.map(why_unread)
    }

    /// See [`Desk::is_in_a_terminal`].
    pub fn is_in_a_terminal(&self) -> bool {
        self.desk.is_in_a_terminal()
    }

    /// What an app asks by now that the model has not seen. Nobody waits for it.
    pub fn app_asks(&self) -> Option<String> {
        self.desk.app_asks().now_or_never()
    }

    /// The user said something, or `asked` is empty. That may go on with what they
    /// asked for before.
    pub fn begin(&self, asked: &str) {
        self.is_planned.set(false);
        if self.left().is_empty() {
            self.over.take();
        }
        if !asked.is_empty() {
            self.asks.replace(prefix(asked, MAX_ASKED).to_owned());
            self.shows_that_it_waits(false);
        }
    }

    /// They say this now, also when it needs no model. Whoever is to get none by that is off
    /// the lists.
    pub fn hears(&self, words: &str) {
        self.past.hears(words);
        let mut since = self.desk.since_their_yes();
        since.said += &format!("\n{words}");
        if self.tells_the_lists(&since) {
            let is_over = self.plan.borrow().is_over();
            if !(is_over && self.goes_back().is_some()) {
                self.show_plan();
            }
        }
    }

    /// Whether that changes the one at hand.
    fn tells_the_lists(&self, since: &Since) -> bool {
        self.before
            .borrow_mut()
            .iter_mut()
            .for_each(|before| before.hears(since));
        self.plan.borrow_mut().hears(since)
    }

    /// What the model did for that is over, and its last words may be a question.
    pub fn shows_whether_it_waits(&self) {
        self.shows_that_it_waits(self.list_waits());
    }

    /// The next part of the list waits for a word of theirs, or no longer.
    fn shows_that_it_waits(&self, yes: bool) {
        let did = replace(&mut self.plan.borrow_mut().waits, yes);
        if did != yes && !self.left().is_empty() {
            self.desk.tell(News::Plan(self.plan.borrow().clone()));
        }
    }

    /// What is left to do for the user, part by part. A list that is not
    /// through goes on, whatever they said since, and a procedure also when it was
    /// broken off: without parts, that one. The answer is for the model, when it has
    /// to know something of it, and so is the error: then nothing has changed.
    pub async fn plan(&self, steps: &[String]) -> Result<Option<String>, String> {
        let steps = plan::read(steps);
        if steps.is_empty() {
            return self.takes_up(Before::Agreed).await.map(Some);
        }
        if let Some(told) = self.stays_behind_the_messages(&steps)? {
            return Ok(Some(told.into()));
        }
        let has_numbers = plan::has_numbers(&steps);
        let is_open = self.is_planned.get() || !self.left().is_empty();
        let at_hand = self.plan.borrow().clone();
        // While the model is at it, it may write it again in other words.
        let alike = if self.is_planned.get() { names_it } else { share_most };
        let goes_on = match at_hand.has_numbers() {
            true => is_open && !at_hand.is_another(&steps, alike),
            // The model reads a procedure first, and that can be a part of its list.
            false => is_open && !has_numbers,
        };
        let is_of_it = |before: &BrokenOff| has_numbers && !goes_on && !before.plan.is_another(&steps, share_most);
        let before = self.past.list().filter(is_of_it);
        let mut plan = match &before {
            Some(before) => before.plan.clone(),
            None if goes_on => at_hand,
            None => Plan::default(),
        };
        let makes_way = plan.makes_way_for(&steps);
        let left_out = plan.go_on_with(steps)?;
        let _question = self.asks_again(before.as_ref(), Before::Agreed).await?;
        match goes_on {
            true if makes_way => self.keeps_the_count(),
            true => {}
            false => {
                if !self.plan.borrow().has_numbers() {
                    // The procedure takes its place.
                    self.plan.take();
                }
                self.begins_a_list(before.as_ref());
            }
        }
        self.begins_with(plan);
        self.show_plan();
        let plan = self.plan.borrow();
        Ok(match (goes_on, before) {
            _ if !plan.has_numbers() => {
                let which: Vec<String> = left_out.iter().map(|part| quote(part)).collect();
                (!which.is_empty()).then(|| format!("off the list: {}. {SAY_WHY}", which.join(", ")))
            }
            (true, _) => Some(plan.progress(true)),
            (false, Some(_)) => Some(self.all_of_it()),
            (false, None) => Some(format!("{}. {}", plan.progress(true), self.how_to_do())),
        })
    }

    /// Messages that they said yes to stay at hand until all of them are over: they see that list,
    /// and their yes is for it. Next to it the model writes one of its own, with the same in other
    /// words or with more. What it hears of that one. `None`: it is no such list.
    fn stays_behind_the_messages(&self, steps: &[Step]) -> Result<Option<&'static str>, String> {
        let readers = self.plan.borrow().agreed();
        if readers.is_empty() || !self.plan.borrow().is_another(steps, names_it) {
            return Ok(None);
        }
        if plan::are_about(steps, &readers) {
            return Ok(Some(SAID_THERE));
        }
        if !self.is_planned.get() {
            // They want something else now.
            return Ok(None);
        }
        let mut before = self.before.borrow_mut();
        if before.is_some() {
            return Ok(Some(ONE_WAITS));
        }
        let mut plan = Plan::default();
        plan.go_on_with(steps.to_vec())?;
        *before = Some(Box::new(BrokenOff {
            asked: self.wanted.borrow().clone(),
            plan,
            since: String::new(),
            went_to: vec![],
            before: None,
            over: vec![],
        }));
        Ok(Some(COMES_AFTER))
    }

    /// They see who gets a message and what each is about, and say yes to all of that at
    /// once. The answer is for the model, and so is the error.
    pub async fn messages(&self, to: &[String]) -> Result<String, String> {
        let mut plan = Plan::of_messages(to)?;
        let wait = self.plan.borrow().agreed();
        // What they type is a request of its own, also when it only changes those from before.
        let past = self.past.fresh_list();
        let waits = |who: &String| wait.contains(who) || past.as_ref().is_some_and(|past| past.waits_for(who));
        let are_left = plan.readers().iter().all(waits);
        if plan.steps.len() < SEVERAL && !self.want_another.get() && !self.is_the_rest() && !are_left {
            return Err(TOO_FEW.into());
        }
        // They can have said "not to Theo" before the model has written this.
        plan.is_agreed = true;
        let since = self.desk.since_their_yes();
        plan.hears(&since);
        if plan.is_over() {
            return Err(NOBODY.into());
        }
        self.want_another.set(true);
        let readers = plan.readers();
        self.says_who_gets_none(&readers, &since.went_to, past.as_ref())?;
        let _question = self.asks_for(plan.unsent(), Before::Unasked).await?;
        self.want_another.set(false);
        let mut forgotten = vec![];
        if !wait.is_empty() {
            // Nobody comes back to the messages that they wanted before these.
            let mut before = self.plan.take();
            forgotten = before.gives_way(&since.went_to);
            forgotten.retain(|who| !readers.contains(who));
            self.over.borrow_mut().push(before);
        }
        if past.is_some() {
            forgotten.extend(self.past.gives_way_to(&readers));
        }
        self.leaves_what_is_said_there(&readers);
        self.begins_a_list(None);
        self.begins_with(plan);
        let mut told = format!("{}. {}", self.plan.borrow().progress(true), self.how_to_do());
        if !forgotten.is_empty() {
            told += &format!(
                ". The list before this one is gone, and these had none yet: {}",
                forgotten.join(", ")
            );
        }
        Ok(told)
    }

    /// The model wrote down for itself to whom it writes, before it wrote the messages.
    fn leaves_what_is_said_there(&self, readers: &[String]) {
        let mut plan = self.plan.borrow_mut();
        if !plan.has_numbers() && plan::are_about(plan.left(), readers) {
            *plan = Plan::default();
        }
    }

    /// The model may write a whole list again because they changed something, and by that nobody is
    /// to get two, nor one whom they have taken off. `went_to`: see [`Since::went_to`]. `past`: the
    /// list that was broken off a moment ago. The error is for the model, once.
    fn says_who_gets_none(
        &self,
        readers: &[String],
        went_to: &[String],
        past: Option<&BrokenOff>,
    ) -> Result<(), String> {
        let (have_theirs, are_off): (Vec<String>, Vec<String>) = {
            let (at_hand, over) = (self.plan.borrow(), self.over.borrow());
            let is_for_this = self.is_planned.get() || !at_hand.is_over();
            let lists = over.iter().chain(Some(&*at_hand).filter(|_| is_for_this));
            let sent: Vec<&str> = lists.flat_map(Plan::have_theirs).collect();
            let by_the_past = |who: &str| past.is_some_and(|past| past.has_theirs(who));
            let has_theirs = |who: &&String| sent.contains(&who.as_str()) || went_to.contains(who) || by_the_past(who);
            let is_off = |who: &&String| past.is_some_and(|past| past.is_off(who));
            let (have_theirs, others): (Vec<&String>, Vec<&String>) = readers.iter().partition(has_theirs);
            let are_off = others.into_iter().filter(is_off).cloned();
            (have_theirs.into_iter().cloned().collect(), are_off.collect())
        };
        let all = [&have_theirs[..], &are_off].concat();
        let known = self.knows_who_has.replace(all.clone());
        if all.iter().all(|who| known.contains(who)) {
            return Ok(());
        }
        let told = [
            ("these had theirs already for what they asked", have_theirs),
            ("the user took these off the list", are_off),
        ];
        let told = told.iter().filter(|(_, who)| !who.is_empty());
        let told: Vec<String> = told.map(|(why, who)| format!("{why}: {}", who.join(", "))).collect();
        Err(format!("{}. {WITHOUT_THEM}", told.join("; ")))
    }

    /// Whether these messages may go out. If they are asked they see them, for as long as the
    /// answer is not dropped.
    async fn asks_for(&self, messages: Plan, before: Before) -> Result<Shows<'_>, String> {
        // With their next yes nobody remembers what they said to the last one.
        self.tells_the_lists(&self.desk.since_their_yes());
        let shows = Shows(self);
        self.desk.agrees(messages, before).await?;
        Ok(shows)
    }

    /// The same of those that are left on this list, which was broken off. `None`: there are
    /// none.
    async fn asks_again(
        &self,
        list: Option<&BrokenOff>,
        before: fn(String) -> Before,
    ) -> Result<Option<Shows<'_>>, String> {
        let since = list.map(|list| list.since.clone()).unwrap_or_default();
        match list.and_then(BrokenOff::unsent) {
            Some(messages) => self.asks_for(messages, before(since)).await.map(Some),
            None => Ok(None),
        }
    }

    /// This is the list at hand from now on. What they said while they were asked about it
    /// counts.
    fn begins_with(&self, plan: Plan) {
        self.plan.replace(plan);
        self.tells_the_lists(&self.desk.since_their_yes());
        self.goes_on_with_the_list();
        self.is_planned.set(true);
    }

    /// To go on with the list that was broken off, they may have to say yes to its messages.
    pub fn has_unsent(&self) -> bool {
        self.past.list().is_some_and(|list| list.unsent().is_some())
    }

    /// Those before them filled a list, so there can be one or two more.
    fn is_the_rest(&self) -> bool {
        let last = self.over.borrow().last().cloned();
        let last = self.through_a_full_one().or(last);
        last.is_some_and(|list| list.is_agreed && list.is_full())
    }

    /// Another one than that at hand, which goes on after it. `broken_off`: it was begun
    /// then, and takes the place of that at hand.
    fn begins_a_list(&self, broken_off: Option<&BrokenOff>) {
        self.keeps_the_count();
        self.asked.take();
        // That was perhaps in the middle of the next one.
        self.has_acted.set(broken_off.is_some());
        let Some(list) = broken_off else {
            let before = self.takes_away();
            self.before.replace(before);
            self.wanted.replace(self.asks.borrow().clone());
            return;
        };
        self.past.take_list();
        self.leaves_the_procedure();
        self.before.replace(list.before.clone());
        self.over.borrow_mut().extend(list.over.iter().cloned());
        self.wanted.replace(list.asked.clone());
    }

    /// The one at hand makes room for another one, or is through.
    fn keeps_the_count(&self) {
        let is_over = {
            let plan = self.plan.borrow();
            self.is_planned.get() && plan.has_numbers() && plan.is_over()
        };
        if is_over {
            self.over.borrow_mut().push(self.plan.take());
        }
    }

    /// The list at hand, when something of it is left, and what goes on after it.
    fn takes_away(&self) -> Option<Box<BrokenOff>> {
        let before = self.before.take();
        if self.left().is_empty() {
            return before;
        }
        Some(Box::new(BrokenOff {
            asked: self.wanted.borrow().clone(),
            plan: Plan {
                waits: self.list_waits(),
                ..self.plan.borrow().clone()
            },
            since: String::new(),
            went_to: vec![],
            before,
            over: vec![],
        }))
    }

    /// The list at hand is through, and the one from before it is there again. The answer is
    /// for the model.
    fn goes_back(&self) -> Option<String> {
        let list = *self.before.take()?;
        let through = self.plan.take();
        if through.has_numbers() {
            self.over.borrow_mut().push(through);
        }
        self.over.borrow_mut().extend(list.over);
        // Nobody can tell whether their last words were about it.
        self.list_waits.set(list.plan.waits);
        self.has_acted.set(true);
        self.before.replace(list.before);
        self.wanted.replace(list.asked);
        self.plan.replace(Plan {
            waits: false,
            ..list.plan
        });
        self.show_plan();
        Some(format!("{GOES_ON}: {}", self.plan.borrow().progress(true)))
    }

    /// These words only say to go on, and with the list that was broken off.
    pub fn is_to_go_on(&self, words: &str) -> bool {
        self.left().is_empty() && self.past.goes_on_with(words)
    }

    /// Then it is at hand before the model hears of it. What that hears of it: when it has to
    /// wait, it stays where it was.
    pub async fn takes_up_the_last(&self) -> Option<String> {
        let list = self.past.list()?;
        let before = match self.past.is_fresh() && !list.is_limited() {
            true => Before::GoesOn as fn(String) -> Before,
            false => Before::Agreed,
        };
        let BrokenOff { asked, plan, .. } = list;
        Some(match self.takes_up(before).await {
            Ok(all) => format!("A list of theirs goes on. They had asked: {asked:?}. {all}"),
            Err(why) => format!(
                "A list of theirs was broken off: {}. They had asked: {asked:?}. It does not go on now: {why}",
                plan.progress(true)
            ),
        })
    }

    /// The procedure at hand, or the one that was broken off. The answer is all of
    /// it, for a model that may not have seen it.
    async fn takes_up(&self, before: fn(String) -> Before) -> Result<String, String> {
        let list = match self.is_in_a_procedure() {
            true => None,
            false => Some(self.past.list().ok_or(NOTHING_LEFT)?),
        };
        let _question = self.asks_again(list.as_ref(), before).await?;
        if let Some(list) = &list {
            self.begins_a_list(Some(list));
        }
        self.begins_with(list.map_or_else(|| self.plan.take(), |list| list.plan));
        self.show_plan();
        Ok(self.all_of_it())
    }

    /// What is at hand, for a model that may not have seen it.
    fn all_of_it(&self) -> String {
        let (whole, messages) = (self.plan.borrow().whole(), plan::messages(&self.over.borrow()));
        format!("{whole}{messages}\n{LOOK_FIRST}. {}", self.how_to_do())
    }

    /// For the model.
    fn how_to_do(&self) -> String {
        let more = match self.plan.borrow().is_agreed {
            true => THEIR_MESSAGES,
            false => ITS_STEPS,
        };
        let after = match self.before.borrow().is_some() {
            true => format!(". {AFTER_IT}"),
            false => String::new(),
        };
        format!("{ONE_BY_ONE}. {more}{after}")
    }

    /// A part of the list ended so: the next one, when none is named. The answer
    /// and the error are for the model, as those of [`Tools::plan`].
    pub fn end(&self, which: Option<&str>, end: End) -> Result<Option<String>, String> {
        if which.is_none() && end == End::Done && self.nobody_knows_whose() {
            return Err(WHOSE.into());
        }
        let is_left = self.plan.borrow_mut().end(which, end)?;
        // Not before that: a tick without a name is for the first that is open.
        let is_left = self.tells_the_lists(&self.desk.since_their_yes()) || is_left;
        self.has_acted.set(false);
        self.goes_on_with_the_list();
        self.is_planned.set(true);
        if is_left {
            self.show_plan();
        }
        Ok(self.how_far())
    }

    /// How far the list is, for the model. When it is through, the one from before is there again.
    fn how_far(&self) -> Option<String> {
        let (is_over, told) = {
            let plan = self.plan.borrow();
            let is_last = self.before.borrow().is_none();
            (plan.is_over(), plan.has_numbers().then(|| plan.progress(is_last)))
        };
        let goes_on = if is_over { self.goes_back() } else { None };
        let told: Vec<String> = told.into_iter().chain(goes_on).collect();
        (!told.is_empty()).then(|| told.join(". "))
    }

    /// The next message of a list that they said yes to cannot have gone out: nothing was
    /// done for it. `is_named`: the model says which one it means. If it does not, that can
    /// be a part of a list of its own, and then one has to have gone out.
    pub fn is_not_out(&self, is_named: bool) -> bool {
        let agreed = self.plan.borrow().agreed();
        let went_out = |who: &String| self.desk.since_their_yes().went_to.contains(who);
        let next = agreed.first();
        next.is_some_and(|next| !(went_out(next) || is_named && self.has_acted.get()))
    }

    /// A message went out where nothing said who gets it. It counts as that of the next one on
    /// their list, and the model may have left that one out.
    fn nobody_knows_whose(&self) -> bool {
        let agreed = self.plan.borrow().agreed();
        let next = agreed.first();
        next.is_some_and(|next| self.desk.since_their_yes().unnamed.contains(next))
    }

    /// They said no to a line. If that was one of their messages, whom it was for is off the list
    /// by that, and they see it. `None`: nobody is. Else what the model has to know.
    fn takes_off_by_a_no(&self) -> Option<String> {
        if !self.tells_the_lists(&self.desk.since_their_yes()) {
            return None;
        }
        self.show_plan();
        Some(format!("{OFF_ALREADY}: {}", self.how_far()?))
    }

    /// Whether the list is of what the model does now.
    pub fn is_planned(&self) -> bool {
        self.is_planned.get()
    }

    /// The model was at what its list is of. A part can take longer than it takes to forget
    /// the others.
    pub fn was_at_the_list(&self) {
        if self.is_planned.get() {
            self.planned.set(Instant::now());
        }
    }

    /// A step of theirs is called so, or who gets one of their messages, and the list has
    /// something left.
    pub fn is_on_the_list(&self, what: &str) -> bool {
        !self.left().is_empty() && self.plan.borrow().has(what)
    }

    /// The parts of the list that are still to do.
    pub fn left(&self) -> Vec<String> {
        let plan = self.plan.borrow();
        let lasts = if plan.has_numbers() { LIST_LASTS } else { FORGOTTEN };
        match self.planned.get().elapsed() < lasts {
            true => plan.left().map(|step| step.says.clone()).collect(),
            false => vec![],
        }
    }

    /// The list at hand is a procedure, and something is left of it.
    pub fn is_in_a_procedure(&self) -> bool {
        self.plan.borrow().has_numbers() && !self.left().is_empty()
    }

    /// All of that, for the model.
    pub fn procedure(&self) -> Option<String> {
        self.is_in_a_procedure().then(|| self.plan.borrow().whole())
    }

    /// The list at hand is through, and it had no room for more, which there may be.
    pub fn through_a_full_one(&self) -> Option<Plan> {
        let plan = self.plan.borrow();
        let is_it = self.is_planned.get() && plan.is_over() && plan.is_full();
        is_it.then(|| plan.clone())
    }

    /// What the model has to know of a procedure that was broken off, before it does
    /// what they say now. A request that stopped another one is told so, and to do the
    /// rest of that one after it: here it reads how.
    pub fn broken_off(&self) -> Option<String> {
        let BrokenOff { asked, plan, .. } = self.past.list()?;
        if plan.is_over() {
            // They have just taken the last one off it.
            self.past.take_list();
            return Some(format!(
                "A list of theirs was broken off, and now nobody is left on it:{}\nThey had asked: {asked:?}. If \
                 these words are about that, say so in a few words. Else leave it.",
                plan.with_ends()
            ));
        }
        Some(format!(
            "A list of theirs was broken off: {}. They had asked: {asked:?}. If these words go on with it, your whole \
             reply is the one word plan, without any parts: you get all of it, and how each step ended. If this \
             request stopped it, do what they ask for now first, and then write that word. Else leave it.",
            plan.progress(true)
        ))
    }

    /// How the procedure and the messages of this request ended, for the user. `None`:
    /// there were none.
    pub fn count(&self, texts: &Texts) -> Option<String> {
        let mut lists = self.over.borrow().clone();
        // One that waits for them is of a request before this one.
        if self.is_planned.get() && !self.list_waits() {
            lists.push(self.plan.borrow().clone());
        }
        plan::count(&lists, texts)
    }

    /// The request ends with a question. What is left of the list waits for what they
    /// say to that, and only once: a part that has waited before is off, unless
    /// something was done since of what waited with it. Each step of a procedure may
    /// need a word of theirs.
    pub fn asks_about_the_list(&self) {
        let left = self.left();
        if left.is_empty() || self.list_waits.replace(true) || self.plan.borrow().has_numbers() {
            return;
        }
        let mut before = self.asked.take();
        if before.iter().any(|part| !left.contains(part)) {
            before.clear();
        }
        let left: Vec<String> = left.into_iter().filter(|part| !before.contains(part)).collect();
        if left.is_empty() {
            return self.end_plan();
        }
        if !before.is_empty() {
            self.plan.borrow_mut().leave_out(&before);
            self.show_plan();
        }
        self.asked.replace(left);
    }

    /// They were asked while parts of it were left, and what they say next tells
    /// whether anybody goes on with them.
    pub fn list_waits(&self) -> bool {
        self.list_waits.get() && !self.left().is_empty()
    }

    /// Somebody is at it again, so it waits for no answer.
    pub fn goes_on_with_the_list(&self) {
        self.list_waits.set(false);
        self.plan.borrow_mut().waits = false;
    }

    /// Nobody goes on with what is left of the list. One that is through goes
    /// by itself, and they can come back to a procedure.
    pub fn end_plan(&self) {
        let is_open = !self.plan.borrow().is_over();
        self.leaves_the_procedure();
        self.list_waits.set(false);
        self.asked.take();
        if is_open {
            self.plan.take();
            self.show_plan();
        }
    }

    /// The work ended before a list of theirs did. What they are told of it, for they can come
    /// back to it. `None`: it was at none.
    pub fn breaks_off(&self, texts: &Texts) -> Option<String> {
        let is_theirs = self.is_in_a_procedure() || self.before.borrow().is_some();
        if !(self.is_planned.get() && is_theirs) {
            return None;
        }
        let now = Instant::now();
        self.end_plan();
        self.past.left_since(now, texts)
    }

    /// Nobody comes back to a list of the model's own.
    fn leaves_the_procedure(&self) {
        // It waited for a word of theirs, and they wanted something else.
        let is_last = self.is_planned.get() || !self.list_waits();
        let since = self.desk.since_their_yes();
        if self.tells_the_lists(&since) {
            self.keeps_the_count();
        }
        let list = self.takes_away().and_then(|list| match list.plan.has_numbers() {
            true => Some(list),
            false => list.before,
        });
        if let Some(mut list) = list {
            (list.plan.waits, list.since, list.went_to) = (false, since.said, since.went_to);
            list.over.extend(self.over.take());
            self.past.leave_list(*list, is_last);
        }
    }

    fn show_plan(&self) {
        self.planned.set(Instant::now());
        self.desk.tell(News::Plan(self.plan.borrow().clone()));
    }

    /// Hand a job over. When one is at work already, that is something more for
    /// it. The answer is the number of the task, and what the model is told of
    /// it; how it ends comes as a note.
    pub fn delegate(&self, job: &str) -> Result<(u64, &'static str), String> {
        let handed = match self.adds(job) {
            Some(task) => (task, GOES_ALONG),
            None => {
                let job = self.desk.delegate(job)?;
                let told = job.adds.as_ref().map_or(UNDER_WAY, |_| TAKES_MORE);
                let task = job.task;
                self.watch(job);
                (task, told)
            }
        };
        self.is_urgent.set(false);
        Ok(handed)
    }

    /// `None`: none is at work that can be told of more.
    fn adds(&self, more: &str) -> Option<u64> {
        let delegated = self.delegated.borrow();
        let job = delegated.last()?;
        job.adds.as_ref()?(more).then_some(job.task)
    }

    fn watch(&self, job: Delegated) {
        let Delegated { task, adds, ended } = job;
        let notes = self.notes.clone();
        let mut delegated = self.delegated.borrow_mut();
        delegated.retain(|job| !job.watch.is_finished());
        let watch = Job::spawn(async move {
            let note = format!("Delegated task #{task} ended: {}", ended.await);
            // Nobody listens once the conversation is over.
            let _ = notes.send(note.chars().take(MAX_NOTE).collect());
        });
        delegated.push(HandedOver { task, adds, watch });
    }

    /// A delegated task is at work.
    pub fn has_a_job(&self) -> bool {
        self.delegated.borrow().iter().any(|job| !job.watch.is_finished())
    }

    /// Everything was stopped: how the delegated tasks end is no news.
    pub fn let_go(&self) {
        self.delegated.borrow_mut().clear();
    }

    /// The user has to do this, or no longer.
    pub fn task(&self, what: &str, on: bool) -> Result<String, String> {
        self.desk.task(what, on)
    }

    /// What the user has to do, for the model.
    pub fn tasks(&self) -> Result<String, String> {
        self.desk.tasks()
    }

    /// One of the user's own words, or none of them any more.
    pub fn learn(&self, word: &str, on: bool) -> Result<(), String> {
        self.desk.learn(word, on)
    }

    /// The user wants this kept for good, in place of what has these words.
    pub fn remember(&self, what: &str, instead: Option<&str>) -> Result<String, String> {
        self.desk.remember(what, instead)
    }

    /// Or no longer: what has these words, or all of it.
    pub async fn forget(&self, what: Option<&str>) -> Result<String, String> {
        self.desk.forget(what).await
    }

    /// All of that, for the model.
    pub fn remembered(&self) -> Option<String> {
        self.desk.remembered()
    }

    /// They want to be asked nothing.
    pub fn wants_no_questions(&self) -> bool {
        self.desk.is_ultra_fast()
    }

    /// The user wants to say `says` for `means` from now on, or for nothing any
    /// more.
    pub fn shortcut(&self, says: &str, means: Option<&str>) -> Result<(), String> {
        self.desk.shortcut(says, means)
    }

    /// Stop everything that works for the user.
    pub async fn stop(&self) {
        self.let_go();
        self.desk.stop().await;
    }

    /// Why the model should not write this into a terminal. It is told once: the
    /// user may want just that.
    fn loses_itself(&self, line: &str) -> Option<&'static str> {
        let is_it = self.in_claude_code.get() && self.desk.is_in_a_terminal() && signs_out(line);
        (is_it && !self.was_warned.replace(true)).then_some(LOSES_ITSELF)
    }
}

/// They see a list that they are asked about. Once this is dropped it is the one at hand
/// again, whatever came of the question.
struct Shows<'a>(&'a Tools);

impl Drop for Shows<'_> {
    fn drop(&mut self) {
        self.0.show_plan();
    }
}

/// It types what signs Claude Code out: `/logout`, `claude auth logout`.
fn signs_out(line: &str) -> bool {
    let Some(Ok(line)) = Grammar::default().read(line) else {
        return false;
    };
    let words: Vec<&str> = line.typed().unwrap_or_default().split_whitespace().collect();
    words.contains(&"/logout") || words.contains(&"claude") && words.contains(&"logout")
}

struct HandedOver {
    task: u64,
    adds: Option<Adds>,
    /// Waits for its end, and tells of it.
    watch: Job<()>,
}

/// The one turn to act.
pub struct Turn<'a> {
    tools: &'a Tools,
    turn: Box<dyn ActingTurn>,
}

impl Turn<'_> {
    /// One line. It may name what it is about, as `click @"Send"`. An error:
    /// it could not even begin.
    pub async fn act(&self, line: &str) -> Result<Ended, String> {
        let line = line.trim();
        if has_to_look(line) {
            self.tools.note(Note::Names(line));
        }
        let placed = match self.tools.loses_itself(line) {
            Some(why) => Err(why.into()),
            None => self.tools.targets.put_in(line).await,
        };
        let placed = placed.inspect_err(|why| self.tools.note(Note::Refused { line, why }))?;
        self.tools.has_acted.set(true);
        let mut ended = self.turn.act(&placed).await?;
        if let How::Denied(why) = &mut ended.how
            && let Some(told) = self.tools.takes_off_by_a_no()
        {
            *why += &format!(". {told}");
        }
        Ok(ended)
    }

    /// Only the user can do `what`, and it shows `at` that place when they have. `None`: it does
    /// so nowhere. An error: there is no such place.
    pub async fn leaves_to_them(&self, eyes: &Eyes, at: Option<&str>, what: &str) -> Result<Became, String> {
        let Tools { desk, targets, .. } = self.tools;
        let at = match at {
            Some(at) => Some(targets.place_of(at).await?),
            None => None,
        };
        let became = Cell::new(Became::Done);
        let done = async {
            match at {
                Some(at) => became.set(shows(&**desk, eyes, (at, what), targets.shown()).await),
                None => pending().await,
            }
        };
        let reply = self.turn.leaves_to_them(what, at, Box::pin(done)).await;
        Ok(match reply {
            Reply::No => Became::Left,
            Reply::Yes | Reply::YesToAll(_) => became.get(),
            Reply::Else(_) | Reply::Nothing | Reply::Gone => Became::Open,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_language::ENGLISH;
    use futures_util::future::join;
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::task::LocalSet;
    use tokio::time::{sleep, timeout};

    use super::*;
    use crate::history::PAST_LASTS;
    use crate::testing::{World, button};

    #[tokio::test(start_paused = true)]
    async fn shows_the_user_what_it_found_and_what_it_says() {
        let world = World::new();
        world.desk.shows([button("Search", 1180, 558)]);
        let tools = world.tools(unbounded_channel().0);
        let found = Some(("t1".into(), "button \"Search\"".into()));
        assert_eq!(tools.find("search button").await, found);
        assert_eq!(tools.find("trash").await, None);
        tools.say(&"ñ".repeat(500));
        let long = News::Says("ñ".repeat(MAX_SAID));
        assert_eq!(*world.desk.news.borrow(), [News::Found((1200, 568)), long]);
    }

    /// The last list that the user was shown: its parts, and how many are done.
    fn shown(world: &World) -> Option<(String, usize)> {
        let last = world.desk.news.take().pop();
        last.map(|news| match news {
            News::Plan(plan) => {
                let says: Vec<_> = plan.steps.iter().map(|step| &*step.says).collect();
                (says.join(", "), plan.over())
            }
            other => panic!("{other:?}"),
        })
    }

    fn write(tools: &Tools, steps: &[&str]) -> Result<Option<String>, String> {
        let steps: Vec<String> = steps.iter().map(|&step| step.into()).collect();
        tools.plan(&steps).now_or_never().expect("it asks them nothing")
    }

    fn list(tools: &Tools, steps: &[&str]) {
        assert_eq!(write(tools, steps), Ok(None), "the model knows what it wrote");
    }

    fn tick(tools: &Tools) {
        assert_eq!(tools.end(None, End::Done), Ok(None));
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_is_open_until_all_of_it_is_done() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        tick(&tools);
        tools.end_plan();
        assert!(shown(&world).is_none() && tools.left().is_empty(), "there is none");
        list(&tools, &["find it", "copy it", "send it"]);
        assert_eq!(shown(&world), Some(("find it, copy it, send it".into(), 0)));
        tick(&tools);
        // It takes another way, and says why nobody does the rest.
        let told = write(&tools, &["ask for it"]).unwrap().unwrap();
        assert_eq!(told, format!("off the list: \"copy it\", \"send it\". {SAY_WHY}"));
        assert_eq!(shown(&world), Some(("find it, copy it, send it, ask for it".into(), 3)));
        let why = || End::Skipped("nobody has it".into());
        assert_eq!(tools.end(Some("copy it"), why()), Ok(None));
        assert_eq!(tools.plan.borrow().steps[1].end, Some(why()));
        // They ask for something more in the middle of it.
        tools.begin("");
        assert_eq!(tools.left(), ["ask for it"]);
        list(&tools, &["+pay it"]);
        assert_eq!(
            shown(&world),
            Some(("find it, copy it, send it, ask for it, pay it".into(), 3))
        );
        tick(&tools);
        tick(&tools);
        assert_eq!((shown(&world).unwrap().1, tools.left()), (5, vec![]));
        list(&tools, &["archive it"]);
        assert_eq!(
            shown(&world),
            Some(("find it, copy it, send it, ask for it, pay it, archive it".into(), 5)),
            "of the same request"
        );
        tick(&tools);
        tools.begin("");
        list(&tools, &["another", "thing"]);
        assert_eq!(shown(&world), Some(("another, thing".into(), 0)), "nothing was left");
    }

    #[tokio::test(start_paused = true)]
    async fn a_part_that_they_were_asked_about_twice_is_off_the_list() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        tools.asks_about_the_list();
        assert!(!tools.list_waits(), "there is none");
        list(&tools, &["find it", "pay it", "send it"]);
        tools.asks_about_the_list();
        assert!(tools.list_waits());
        // One part is done, and the next one needs a word of theirs, too.
        tools.begin("");
        tick(&tools);
        assert!(!tools.list_waits());
        tools.asks_about_the_list();
        assert_eq!(
            (tools.left(), tools.list_waits()),
            (vec!["pay it".into(), "send it".into()], true)
        );
        // They asked for something else, and nobody went on with those two.
        tools.begin("");
        list(&tools, &["+book it", "pay it", "send it"]);
        tools.asks_about_the_list();
        assert_eq!(shown(&world), Some(("find it, book it, pay it, send it".into(), 1)));
        assert_eq!((tools.left(), tools.list_waits()), (vec!["book it".into()], true));
        tools.begin("");
        list(&tools, &["book it"]);
        tools.asks_about_the_list();
        assert_eq!((shown(&world), tools.list_waits()), (Some((String::new(), 0)), false));
    }

    /// They see that it is their turn, until they have said something.
    #[tokio::test(start_paused = true)]
    async fn a_list_says_that_its_next_part_waits_for_them() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        let waits = || match world.desk.news.take().as_slice() {
            [] => None,
            [News::Plan(plan)] => Some(plan.waits),
            others => panic!("{others:?}"),
        };
        tools.shows_whether_it_waits();
        assert_eq!(waits(), None, "there is none");
        list(&tools, &["find it", "pay it"]);
        tools.shows_whether_it_waits();
        assert_eq!(waits(), Some(false), "it has asked nothing");
        tools.asks_about_the_list();
        tools.shows_whether_it_waits();
        assert_eq!(waits(), Some(true));
        // A job has ended, and they have said nothing.
        tools.begin("");
        tools.shows_whether_it_waits();
        assert_eq!(waits(), None);
        tools.begin("the blue one");
        assert_eq!(waits(), Some(false));
        // That was for somebody else.
        tools.shows_whether_it_waits();
        assert_eq!(waits(), Some(true));
        sleep(FORGOTTEN).await;
        tools.begin("what time is it?");
        assert_eq!(waits(), None, "nobody speaks of it any more");
        list(&tools, &["find a train"]);
        assert_eq!(waits(), Some(false));
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_that_is_over_goes_away() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        let nothing_worked = Failure {
            what: "No.".into(),
            tried: vec![],
        };
        for end in [&|| tools.end_plan(), &|| tools.give_up(&nothing_worked)] as [&dyn Fn(); 2] {
            list(&tools, &["find it", "copy it"]);
            tick(&tools);
            world.desk.news.take();
            end();
            let gone = News::Plan(Plan::default());
            assert!(world.desk.news.take().contains(&gone) && tools.left().is_empty());
            list(&tools, &["find it"]);
            tick(&tools);
            world.desk.news.take();
            end();
            assert!(
                !world.desk.news.take().contains(&gone),
                "they see that all of it is done"
            );
        }
    }

    /// Nobody pays a bill that they spoke of an hour ago.
    #[tokio::test(start_paused = true)]
    async fn a_list_that_nobody_came_back_to_is_forgotten() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        list(&tools, &["find it", "pay it"]);
        sleep(FORGOTTEN - Duration::from_secs(1)).await;
        tick(&tools);
        sleep(FORGOTTEN - Duration::from_secs(1)).await;
        assert_eq!(tools.left(), ["pay it"], "since they were last at it");
        sleep(Duration::from_secs(2)).await;
        assert!(tools.left().is_empty());
        tools.begin("");
        list(&tools, &["another", "thing"]);
        assert_eq!(shown(&world), Some(("another, thing".into(), 0)));
    }

    const SHOP: [&str; 4] = [
        "1. Lock the back door",
        "2. Count the till",
        "3. Lights off",
        "4. Lock the front",
    ];

    /// It is two steps far, and nobody is at it any more.
    fn broken_off(world: &World) -> Past {
        let past = Past::default();
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        tools.begin("close the shop as it says there");
        write(&tools, &SHOP).unwrap();
        tools.end(None, End::Done).unwrap();
        tools.end(Some("2"), End::Skipped("you said no".into())).unwrap();
        drop(tools);
        past
    }

    #[tokio::test(start_paused = true)]
    async fn a_procedure_goes_on_where_it_was_broken_off() {
        let world = World::new();
        // The model asks for it, or writes down again what is left or all of it.
        for steps in [&SHOP[..0], &SHOP[2..], &SHOP] {
            let past = broken_off(&world);
            let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
            let note = tools.broken_off().unwrap();
            assert!(
                note.contains("2 of 4 are over. Next: \"3. Lights off\"")
                    && note.contains("\"close the shop as it says"),
                "{note}"
            );
            assert!(tools.left().is_empty(), "they may want something else");
            let told = write(&tools, steps).unwrap().unwrap();
            for part in [
                "\n1. Lock the back door (done)\n2. Count the till (skipped: you said no)\n3. Lights",
                LOOK_FIRST,
            ] {
                assert!(told.contains(part), "{told}");
            }
            assert_eq!(shown(&world), Some((SHOP.join(", "), 2)));
            assert_eq!(
                (tools.left(), tools.broken_off()),
                (vec![SHOP[2].into(), SHOP[3].into()], None)
            );
            // Once more, while it waits for them, and with what they had asked for in the first place.
            tools.asks_about_the_list();
            tools.shows_whether_it_waits();
            tools.end_plan();
            assert_eq!(shown(&world), Some((String::new(), 0)));
            assert!(tools.broken_off().unwrap().contains("close the shop"));
            assert!(!past.list().unwrap().plan.waits);
        }
        let past = broken_off(&world);
        let tools = world.tools(unbounded_channel().0).goes_on_from(past);
        // A limit of the model, and the night after it.
        sleep(Duration::from_hours(23)).await;
        assert!(tools.broken_off().is_some() && tools.is_to_go_on("sigue"));
        sleep(Duration::from_hours(2)).await;
        assert!(tools.broken_off().is_none() && write(&tools, &[]).is_err());
        assert!(!tools.is_to_go_on("sigue"));
    }

    /// Both open and press something. What is done of the one is not done of the other.
    #[tokio::test(start_paused = true)]
    async fn another_procedure_begins_at_its_first_step() {
        let (world, past) = (World::new(), Past::default());
        for (asked, steps) in [
            (
                "ponlo más grande",
                ["1. Abre Ajustes", "2. Pulsa General", "3. Pulsa Guardar"],
            ),
            (
                "escribe a Ana",
                ["1. Abre Correo", "2. Pulsa Redactar", "3. Pulsa Enviar"],
            ),
        ] {
            let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
            tools.begin(asked);
            write(&tools, &steps).unwrap();
            assert_eq!(shown(&world), Some((steps.join(", "), 0)));
            tools.end(None, End::Done).unwrap();
            tools.end(None, End::Done).unwrap();
        }
    }

    /// "Sigue" can be about that list, or about what they asked for since.
    #[tokio::test(start_paused = true)]
    async fn go_on_is_about_a_list_until_they_ask_for_something_else() {
        let world = World::new();
        for (said, is_last) in [
            (&[][..], true),
            (&["vale", "gracias", ""], true),
            (&["open Notes"], false),
            (&["go on with the shop", "vale"], false),
        ] {
            let tools = world.tools(unbounded_channel().0).goes_on_from(broken_off(&world));
            for words in said {
                tools.hears(words);
            }
            assert_eq!(tools.is_to_go_on("Vale, sigue."), is_last, "{said:?}");
            assert!(!tools.is_to_go_on("sigue con la tienda") && !tools.is_to_go_on("vale"));
            assert!(tools.broken_off().is_some(), "the model hears of it");
        }
        // It had asked about its next step, and they stopped it, or wanted something else.
        for they_say in [&[][..], &["what time is it?"]] {
            let tools = world.tools(unbounded_channel().0);
            write(&tools, &SHOP).unwrap();
            tools.asks_about_the_list();
            for words in they_say {
                tools.hears(words);
                tools.begin(words);
            }
            tools.end_plan();
            assert_eq!(tools.is_to_go_on("sigue"), they_say.is_empty());
        }
    }

    /// Another list came in the middle of it, or when it had asked them something.
    #[tokio::test(start_paused = true)]
    async fn a_procedure_goes_on_after_another_list() {
        let world = World::new();
        for (steps, is_one, asks) in [
            (&["Find a train", "Write to Ana"][..], false, 0),
            (&["1. Boil the water", "2. Pour it"], true, 0),
            (&["1. Boil the water", "2. Pour it"], true, 3),
        ] {
            let tools = world.tools(unbounded_channel().0);
            write(&tools, &SHOP).unwrap();
            tools.end(None, End::Done).unwrap();
            // It asks more than once. No step of it goes for that.
            for _ in 0..asks {
                tools.asks_about_the_list();
                assert_eq!(tools.left().len(), 3);
                tools.begin("something else");
            }
            let told = write(&tools, steps).unwrap();
            assert_eq!((shown(&world), told.is_some()), (Some((steps.join(", "), 0)), is_one));
            tools.end(None, End::Done).unwrap();
            let told = tools.end(None, End::Done).unwrap().unwrap();
            let goes_on = format!("{GOES_ON}: 1 of 4 are over. Next: \"2. Count the till\"");
            assert!(told.ends_with(&goes_on), "{told}");
            assert_eq!(told.starts_with("2 of 2 are over. The list"), is_one, "{told}");
            assert_eq!(shown(&world), Some((SHOP.join(", "), 1)));
            assert_eq!((tools.left().len(), tools.list_waits()), (3, asks > 0));
            let count = tools.count(ENGLISH).unwrap();
            let is_new = count == "2 of 2 steps done.";
            assert_eq!(is_new, asks > 0, "that waits is of a request before this one: {count}");
        }
    }

    /// They say "the lights, leave them on" and "water the plants, too" meanwhile.
    #[tokio::test(start_paused = true)]
    async fn what_they_say_meanwhile_changes_only_that_of_a_procedure() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        assert!(write(&tools, &SHOP).unwrap().unwrap().ends_with(ITS_STEPS));
        tools.end(None, End::Done).unwrap();
        tools.begin("the lights, leave them on");
        let told = tools.end(Some("3"), End::Skipped("you said no".into()));
        assert_eq!(told, Ok(Some("2 of 4 are over. Next: \"2. Count the till\"".into())));
        tools.begin("water the plants, too");
        let told = write(&tools, &["+Water the plants"]);
        assert_eq!(told, Ok(Some("2 of 5 are over. Next: \"2. Count the till\"".into())));
        assert_eq!(
            shown(&world),
            Some((format!("{}, Water the plants", SHOP.join(", ")), 1))
        );
        // The model wrote only a part of it, and one that is not there.
        assert!(write(&tools, &["2. Count the till", "6. Go home"]).is_err());
        assert_eq!((tools.left().len(), shown(&world)), (3, None));
        for which in ["2", "4", "Water the plants"] {
            tools.end(Some(which), End::Done).unwrap();
        }
        let count = "4 of 5 steps done, 1 skipped: 3 (you said no).";
        assert_eq!(tools.count(ENGLISH).as_deref(), Some(count));
        tools.begin("what time is it?");
        assert_eq!(tools.count(ENGLISH), None, "that has nothing to do with it");
    }

    const TO_THREE: [&str; 3] = ["Nora: her talk", "Theo: his photo", "Ada: her post"];

    fn owned(to: &[&str]) -> Vec<String> {
        to.iter().map(|&one| one.into()).collect()
    }

    /// They are asked, and say that.
    async fn answers(world: &World, says: &str) {
        let asks = async {
            while world.desk.question().is_none() {
                sleep(Duration::from_millis(1)).await;
            }
        };
        // Nobody asks when it was refused before that.
        if timeout(Duration::from_secs(5), asks).await.is_ok() {
            world.desk.answer(says, world.desk.question().as_ref());
        }
    }

    /// They are asked about these, and say that.
    async fn asked_about(world: &World, tools: &Tools, to: &[&str], says: &str) -> Result<String, String> {
        join(tools.messages(&owned(to)), answers(world, says)).await.0
    }

    /// To write to several people is one of its steps.
    #[tokio::test(start_paused = true)]
    async fn a_procedure_makes_room_for_a_list_of_messages() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        write(&tools, &SHOP).unwrap();
        tools.end(None, End::Done).unwrap();
        let told = asked_about(&world, &tools, &TO_THREE, "no").await;
        assert_eq!(told, Err("they did not say yes".into()));
        assert_eq!(shown(&world), Some((SHOP.join(", "), 1)), "it is at hand again");
        let told = asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        assert!(
            told.starts_with("0 of 3 are over. ") && told.ends_with(AFTER_IT),
            "{told}"
        );
        assert_eq!(tools.plan.borrow().agreed(), ["Nora", "Theo", "Ada"]);
        assert_eq!(
            shown(&world).unwrap().0,
            "1. Nora: her talk, 2. Theo: his photo, 3. Ada: her post"
        );
        tools.end(None, End::Done).unwrap();
        tools.end(Some("2"), End::Failed("no chat".into())).unwrap();
        // Something ends all of it before the last one, and then it goes on.
        tools.end_plan();
        assert!(tools.left().is_empty() && tools.has_unsent());
        let (told, ()) = join(tools.plan(&[]), answers(&world, "yes")).await;
        let told = told.unwrap().unwrap();
        assert_eq!(
            world.desk.lists.borrow().last().unwrap(),
            &["Ada"],
            "they are asked again"
        );
        assert!(
            told.starts_with("2 of 3 are over. ") && told.ends_with(AFTER_IT),
            "{told}"
        );
        let told = tools.end(None, End::Done).unwrap().unwrap();
        let goes_on = format!("3 of 3 are over. {GOES_ON}: 1 of 4 are over. Next: \"2. Count the till\"");
        assert_eq!(told, goes_on);
        assert_eq!(shown(&world), Some((SHOP.join(", "), 1)));
        assert!(tools.plan.borrow().agreed().is_empty());
        // More of the same step, and it goes on once more.
        let others = ["Zoe: her boat", "Bob: his car", "Kim: her song"];
        asked_about(&world, &tools, &others, "yes").await.unwrap();
        for _ in others {
            tools.end(None, End::Done).unwrap();
        }
        for _ in &SHOP[1..] {
            tools.end(None, End::Done).unwrap();
        }
        assert_eq!(
            tools.count(ENGLISH).unwrap(),
            "4 of 4 steps done. 5 of 6 messages sent, 1 did not work: Theo (no chat)."
        );
    }

    /// The real model wrote these two next to each other, and their yes was for a list that nobody
    /// was at any more.
    #[tokio::test(start_paused = true)]
    async fn a_list_of_its_own_takes_no_messages_away() {
        let (world, past) = (World::new(), Past::default());
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        let its_own = ["Escribir a Nora", "Escribir a Theo", "Escribir a Ada"];
        let is_at_hand = |over: usize| {
            let plan = tools.plan.borrow();
            assert_eq!((plan.steps.len(), plan.over(), plan.is_agreed), (3, over, true));
        };
        // It wrote its own first.
        list(&tools, &its_own);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        is_at_hand(0);
        assert!(tools.before.borrow().is_none(), "that says the same");
        world.desk.news.take();
        assert_eq!(write(&tools, &its_own), Ok(Some(SAID_THERE.into())));
        assert!(world.desk.news.borrow().is_empty(), "they see no other list");
        tools.end(None, End::Done).unwrap();
        is_at_hand(1);
        // Also when they have said something in between.
        tools.begin("sí");
        assert_eq!(write(&tools, &its_own[1..]), Ok(Some(SAID_THERE.into())));
        is_at_hand(1);
        tools.end(None, End::Done).unwrap();
        // There is more to do than to write to them.
        let all = ["Escribir a los tres", "Reservar la mesa"];
        assert_eq!(write(&tools, &all), Ok(Some(COMES_AFTER.into())));
        assert_eq!(write(&tools, &["Pagar la mesa"]), Ok(Some(ONE_WAITS.into())));
        is_at_hand(2);
        let told = tools.end(None, End::Done).unwrap().unwrap();
        assert_eq!(
            told,
            format!("3 of 3 are over. {GOES_ON}: 0 of 2 are over. Next: \"Escribir a los tres\"")
        );
        assert_eq!(shown(&world), Some((all.join(", "), 0)));
        // They want something else in the middle of it.
        asked_about(
            &world,
            &tools,
            &["Zoe: her boat", "Bob: his car", "Kim: her song"],
            "yes",
        )
        .await
        .unwrap();
        tools.begin("what is on my calendar?");
        list(&tools, &["Open it", "Read it"]);
        assert_eq!(shown(&world), Some(("Open it, Read it".into(), 0)));
    }

    /// A tick can be for a part of a list of its own, which it has just heard is not kept.
    #[tokio::test(start_paused = true)]
    async fn a_message_that_nobody_sent_is_named_to_get_its_tick() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        assert!(tools.is_not_out(false) && tools.is_not_out(true), "nothing was done");
        tools.has_acted.set(true);
        assert!(
            tools.is_not_out(false),
            "that opened the app, for all that anybody knows"
        );
        assert!(!tools.is_not_out(true), "the model has seen it in her chat");
        since(&world, "", &["Nora"]);
        assert!(!tools.is_not_out(false));
        since(&world, "", &["Theo"]);
        assert!(tools.is_not_out(false), "hers is next");
    }

    /// They have said this since their yes, to whomever.
    fn since(world: &World, said: &str, went_to: &[&str]) {
        world.desk.since.replace(Since {
            said: said.into(),
            went_to: owned(went_to),
            ..Since::default()
        });
    }

    /// The model need not have heard it: they said so to a job, or before it wrote the list.
    #[tokio::test(start_paused = true)]
    async fn whoever_is_to_get_none_is_off_the_list() {
        let (world, past) = (World::new(), Past::default());
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        since(&world, "don't send it to Zoe", &[]);
        let to = [&TO_THREE[..], &["Zoe: her boat"]].concat();
        let told = asked_about(&world, &tools, &to, "yes").await.unwrap();
        assert_eq!(world.desk.lists.take(), [["Nora", "Theo", "Ada"]]);
        assert!(told.starts_with("1 of 4 are over. Next: \"1. Nora"), "{told}");
        since(&world, "don't send it to Theo", &["Nora"]);
        let told = tools.end(None, End::Done).unwrap().unwrap();
        assert_eq!(told, "3 of 4 are over. Next: \"3. Ada: her post\"");
        // Hers has gone out when everything stops.
        since(&world, "don't send it to Theo\nnor to Ada", &["Ada"]);
        drop(tools);
        let left = || past.list().unwrap();
        assert_eq!(left().plan.agreed(), ["Ada"], "somebody has to look");
        assert_eq!(left().since, "don't send it to Theo\nnor to Ada");
        // Of a list that comes twice nobody is left.
        since(&world, "not to Nora, not to Theo, not to Ada", &[]);
        let tools = world.tools(unbounded_channel().0);
        let told = asked_about(&world, &tools, &TO_THREE, "yes").await;
        assert_eq!(told, Err(NOBODY.into()));
        assert!(world.desk.lists.borrow().is_empty(), "nobody asks");
    }

    #[tokio::test(start_paused = true)]
    async fn what_they_say_of_a_list_counts_also_while_nobody_is_at_it() {
        let (world, past) = (World::new(), Past::default());
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        since(&world, "ask me before each one", &[]);
        drop(tools);
        world.desk.since.take();
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        for words in ["gracias", "a Theo no"] {
            assert!(tools.is_to_go_on("sigue"), "{words}");
            tools.hears(words);
        }
        assert!(!tools.is_to_go_on("sigue"), "that can be about something else by now");
        assert_eq!(past.list().unwrap().since, "ask me before each one\ngracias\na Theo no");
        // Meanwhile they take off one more.
        let answer = async {
            sleep(Duration::from_millis(1)).await;
            since(&world, "a Nora tampoco", &[]);
            answers(&world, "yes").await;
        };
        let (told, ()) = join(tools.plan(&[]), answer).await;
        assert_eq!(world.desk.lists.borrow()[1..], [["Nora", "Ada"]]);
        let told = told.unwrap().unwrap();
        assert!(told.starts_with("2 of 3 are over. Next: \"3. Ada"), "{told}");
    }

    /// Nora has hers, everything stops, and then they say that nobody else gets one.
    #[tokio::test(start_paused = true)]
    async fn the_model_knows_when_nobody_is_left_on_a_broken_off_list() {
        for is_a_step in [false, true] {
            let (world, past) = (World::new(), Past::default());
            let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
            if is_a_step {
                write(&tools, &SHOP).unwrap();
                tools.end(None, End::Done).unwrap();
            }
            asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
            tools.end(None, End::Done).unwrap();
            drop(tools);
            let tools = world.tools(unbounded_channel().0).goes_on_from(past);
            tools.hears("go on, but not to Theo and not to Ada");
            let note = tools.broken_off().unwrap();
            let ends = "\n1. Nora: her talk (done)\n2. Theo: his photo (skipped: they want none to go there)\n3. Ada: \
                        her post (skipped: they want none to go there)\n";
            if !is_a_step {
                assert!(
                    note.contains("now nobody is left on it") && note.contains(ends),
                    "{note}"
                );
                assert!(tools.broken_off().is_none(), "it knows that by now");
                assert!(!tools.is_to_go_on("go on"));
                continue;
            }
            // The rest of the procedure is still to do, and it takes that up without a question.
            assert!(note.contains("1 of 4 are over. Next: \"2. Count the till\""), "{note}");
            let all = tools.plan(&[]).await.unwrap().unwrap();
            assert!(
                all.contains("A step that is about them is done") && all.contains(ends),
                "{all}"
            );
            assert_eq!(world.desk.lists.borrow().len(), 1);
        }
    }

    /// "Only to Nora", "stop", "go on": with that they can mean the others, or something else.
    #[tokio::test(start_paused = true)]
    async fn a_list_asks_again_when_the_others_were_to_get_none() {
        for (said, asks) in [
            ("only to Nora", true),
            ("a los demás no", true),
            ("nur an Nora", true),
            ("wait", false),
            ("not to Theo", false),
        ] {
            let (world, past) = (World::new(), Past::default());
            let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
            asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
            tools.end(None, End::Done).unwrap();
            since(&world, said, &[]);
            drop(tools);
            world.desk.since.take();
            let tools = world.tools(unbounded_channel().0).goes_on_from(past);
            let told = tools.takes_up_the_last();
            let told = match asks {
                true => join(told, answers(&world, "yes")).await.0,
                false => told.await,
            };
            assert!(told.unwrap().starts_with("A list of theirs goes on. "), "{said}");
            assert_eq!(world.desk.lists.borrow().len(), if asks { 2 } else { 1 }, "{said}");
        }
    }

    /// The messages were one step of it.
    #[tokio::test(start_paused = true)]
    async fn a_procedure_goes_on_when_they_take_everybody_off() {
        for is_at_it in [true, false] {
            let (world, past) = (World::new(), Past::default());
            let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
            write(&tools, &SHOP).unwrap();
            tools.end(None, End::Done).unwrap();
            asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
            tools.end(None, End::Done).unwrap();
            if !is_at_it {
                since(&world, "ni a Theo ni a Ada", &[]);
                drop(tools);
                let told = past.list().unwrap().told(ENGLISH);
                assert!(
                    told.starts_with("1 of 4 steps done. 1 of 3 messages sent, 2 skipped. "),
                    "{told}"
                );
                continue;
            }
            tools.hears("ni a Theo ni a Ada");
            tools.begin("ni a Theo ni a Ada");
            assert_eq!(shown(&world), Some((SHOP.join(", "), 1)));
            for _ in &SHOP[1..] {
                tools.end(None, End::Done).unwrap();
            }
            assert_eq!(
                tools.count(ENGLISH).unwrap(),
                "4 of 4 steps done. 1 of 3 messages sent, 2 skipped: Theo and Ada."
            );
        }
    }

    /// It is written down in two halves, and counts as one.
    #[tokio::test(start_paused = true)]
    async fn what_fills_a_list_can_have_more() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        tools.begin("close the shop as it says there");
        let all: Vec<String> = (1..=45).map(|n| format!("{n}. Lock door {n}")).collect();
        let all: Vec<&str> = all.iter().map(|step| &**step).collect();
        write(&tools, &all[..40]).unwrap();
        for n in 1..=45 {
            if n == 41 {
                write(&tools, &all[40..]).unwrap();
            }
            assert!(tools.through_a_full_one().is_none(), "{n}");
            let told = tools.end(Some(&n.to_string()), End::Done).unwrap().unwrap();
            assert_eq!(
                told.contains("If there are more, write those now. Else"),
                n == 40,
                "{told}"
            );
            assert_eq!(tools.through_a_full_one().is_some(), n == 40);
        }
        assert_eq!(tools.count(ENGLISH).unwrap(), "45 of 45 steps done.");
        tools.begin("what time is it?");
        assert_eq!(tools.count(ENGLISH), None);
    }

    /// They want others now, and nobody comes back to these.
    #[tokio::test(start_paused = true)]
    async fn the_model_knows_who_of_the_list_before_had_no_message() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        tools.end(None, End::Done).unwrap();
        let others = ["Zoe: her boat", "Bob: his car", "Kim: her song"];
        let told = asked_about(&world, &tools, &others, "yes").await.unwrap();
        assert!(told.ends_with("these had none yet: Theo, Ada"), "{told}");
        assert!(tools.past.list().is_none());
        for _ in others {
            tools.end(None, End::Done).unwrap();
        }
        let count = tools.count(ENGLISH).unwrap();
        assert_eq!(count, "4 of 4 messages sent.", "with that of Nora");
    }

    /// They change something, and the model writes all of its list again.
    #[tokio::test(start_paused = true)]
    async fn nobody_is_on_the_next_list_who_has_theirs() {
        for takes_long in [false, true] {
            let world = World::new();
            let tools = world.tools(unbounded_channel().0);
            asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
            tools.end(None, End::Done).unwrap();
            // That to him went out, and the list does not say so yet.
            since(&world, "and say that it is by the station", &["Theo"]);
            tools.begin(if takes_long {
                "and say that it is by the station"
            } else {
                ""
            });
            let told = asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap_err();
            assert!(
                told.starts_with("these had theirs already for what they asked: Nora, Theo. "),
                "{told}"
            );
            assert_eq!(world.desk.lists.borrow().len(), 1, "nobody is asked about that");
            let told = asked_about(&world, &tools, &TO_THREE[2..], "yes").await.unwrap();
            assert!(told.starts_with("0 of 1 are over. Next: \"1. Ada"), "{told}");
            assert!(!told.contains("had none yet"), "{told}");
            tools.end(None, End::Done).unwrap();
            assert_eq!(tools.count(ENGLISH).unwrap(), "3 of 3 messages sent.");
        }
    }

    /// Nora has hers when they type something, and that is a request of its own. `is_ticked`: the
    /// list says so. What is left, and the tools of whoever does what they typed.
    async fn typed_after_nora(is_ticked: bool) -> (World, Past, Tools) {
        let (world, past) = (World::new(), Past::default());
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        if is_ticked {
            tools.end(None, End::Done).unwrap();
        } else {
            since(&world, "", &["Nora"]);
        }
        drop(tools);
        world.desk.since.take();
        world.desk.lists.take();
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        (world, past, tools)
    }

    /// "Not to Theo", and then "better in English": he gets none by that.
    #[tokio::test(start_paused = true)]
    async fn whom_they_took_off_stays_off_when_they_type_a_change() {
        let (world, past, tools) = typed_after_nora(true).await;
        tools.hears("don't send it to Theo");
        assert_eq!(past.list().unwrap().plan.agreed(), ["Ada"]);
        let told = asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap_err();
        let who = "these had theirs already for what they asked: Nora; the user took these off the list: Theo. ";
        assert!(told.starts_with(who), "{told}");
        assert!(world.desk.lists.borrow().is_empty(), "nobody is asked about that");
        // It has looked, and he is to get this one.
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        assert_eq!(world.desk.lists.take(), [["Nora", "Theo", "Ada"]]);
    }

    /// "Better in English": the model writes all of the list again.
    #[tokio::test(start_paused = true)]
    async fn nobody_gets_two_because_they_typed_a_change() {
        for is_ticked in [true, false] {
            let (world, past, tools) = typed_after_nora(is_ticked).await;
            let told = asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap_err();
            let hers = "these had theirs already for what they asked: Nora. ";
            assert!(told.starts_with(hers), "{told}");
            assert!(world.desk.lists.borrow().is_empty(), "nobody is asked about that");
            assert_eq!(past.list().unwrap().plan.agreed().len(), if is_ticked { 2 } else { 3 });
            // It has looked, and she is to get this one, too.
            let told = asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
            assert!(
                told.starts_with("0 of 3 are over. ") && !told.contains("had none yet"),
                "{told}"
            );
            assert_eq!(world.desk.lists.take(), [["Nora", "Theo", "Ada"]]);
            assert!(past.list().is_none(), "nobody goes on with the one before");
            // The two who have none are enough for a list.
            let (world, past, tools) = typed_after_nora(is_ticked).await;
            let told = asked_about(&world, &tools, &TO_THREE[1..], "yes").await.unwrap();
            assert!(told.starts_with("0 of 2 are over. "), "{told}");
            assert_eq!(world.desk.lists.take(), [["Theo", "Ada"]]);
            assert!(past.list().is_none());
            // This model knows more of his name.
            let (world, _, tools) = typed_after_nora(is_ticked).await;
            let told = asked_about(&world, &tools, &["Theo Lind: by the station"], "yes").await;
            let told = told.unwrap();
            let gone = "The list before this one is gone, and these had none yet: Ada";
            assert!(told.ends_with(gone), "{told}");
        }
    }

    /// They want something else, and can come back to it.
    #[tokio::test(start_paused = true)]
    async fn a_list_for_others_leaves_the_one_that_was_broken_off() {
        let others = ["Zoe: her boat", "Bob: his car", "Kai: his song"];
        let (world, past, tools) = typed_after_nora(true).await;
        assert_eq!(tools.messages(&owned(&others[..2])).await, Err(TOO_FEW.into()));
        let told = asked_about(&world, &tools, &others, "yes").await.unwrap();
        assert!(!told.contains("had none yet"), "{told}");
        assert_eq!(past.list().unwrap().plan.agreed(), ["Theo", "Ada"]);
        // After so long it is no change of that any more.
        let (world, _, tools) = typed_after_nora(true).await;
        sleep(PAST_LASTS + Duration::from_secs(1)).await;
        assert!(asked_about(&world, &tools, &TO_THREE, "yes").await.is_ok());
        // Steps are no messages, whomever they name.
        let past = Past::default();
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        write(&tools, &["1. Write to Nora", "2. Write to Theo"]).unwrap();
        tools.end(None, End::Done).unwrap();
        drop(tools);
        let tools = world.tools(unbounded_channel().0).goes_on_from(past.clone());
        assert!(asked_about(&world, &tools, &TO_THREE, "yes").await.is_ok());
        assert!(past.list().is_some());
    }

    /// Every chat of that app has the same field. The model left Theo out in its head, wrote to
    /// Ada, and that counts as his.
    #[tokio::test(start_paused = true)]
    async fn a_tick_says_whose_it_is_where_no_field_did() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        tools.end(None, End::Done).unwrap();
        let went_to = |who: &str| {
            world.desk.since.replace(Since {
                went_to: owned(&[who]),
                unnamed: owned(&[who]),
                ..Since::default()
            });
        };
        went_to("Theo");
        assert_eq!(tools.end(None, End::Done), Err(WHOSE.into()));
        assert_eq!(tools.plan.borrow().agreed(), ["Theo", "Ada"], "nobody is crossed off");
        let told = tools.end(Some("3"), End::Done).unwrap_err();
        assert!(told.contains("2 comes first"), "{told}");
        tools.end(Some("2"), End::Skipped("no chat".into())).unwrap();
        // The session knows by that whose it was.
        went_to("Ada");
        assert!(
            !tools.is_not_out(true),
            "nothing was done since, and hers went out before"
        );
        tools.end(Some("3"), End::Done).unwrap();
        let count = tools.count(ENGLISH).unwrap();
        assert_eq!(count, "2 of 3 messages sent, 1 skipped: Theo (no chat).");
        // Nobody reads a step of its own.
        let tools = world.tools(unbounded_channel().0);
        list(&tools, &["find it", "send it"]);
        tick(&tools);
    }

    /// "Send the message to “Theo”?" "No." The session puts that as "not to him".
    #[tokio::test(start_paused = true)]
    async fn a_no_to_the_message_for_somebody_skips_them_at_once() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        tools.end(None, End::Done).unwrap();
        world.desk.news.take();
        let is_denied = async || {
            let no = How::Denied("not confirmed".into());
            world.desk.ends.borrow_mut().push_back(Ok(no));
            let ended = tools.take_turn().unwrap().act("press return").await;
            ended.unwrap().to_string()
        };
        let told = is_denied().await;
        assert!(!told.contains(OFF_ALREADY), "it was about something else: {told}");
        assert!(world.desk.news.borrow().is_empty());
        since(&world, &plan::not_to("Theo"), &[]);
        let told = is_denied().await;
        let next = format!("{OFF_ALREADY}: 2 of 3 are over. Next: \"3. Ada: her post\"");
        assert!(told.contains(&next), "{told}");
        assert_eq!(shown(&world).unwrap().1, 2, "they see it");
        // They think again.
        since(&world, &format!("{}\na Theo sí", plan::not_to("Theo")), &[]);
        tools.hears("gracias");
        assert_eq!(tools.plan.borrow().agreed(), ["Theo", "Ada"]);
    }

    /// "Send each of them the picture, too": the model reads who has a message, and means it.
    #[tokio::test(start_paused = true)]
    async fn they_can_get_another_one() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        for _ in TO_THREE {
            tools.end(None, End::Done).unwrap();
        }
        let pictures = ["Nora: the picture", "Theo: the picture", "Ada: the picture"];
        assert!(asked_about(&world, &tools, &pictures, "yes").await.is_err());
        let told = asked_about(&world, &tools, &pictures, "yes").await.unwrap();
        assert!(told.starts_with("0 of 3 are over. "), "{told}");
        // What they ask for later has nothing to do with that.
        for _ in TO_THREE {
            tools.end(None, End::Done).unwrap();
        }
        tools.begin("tell each of them that dinner is at nine");
        let dinner = ["Nora: dinner is at nine", "Theo: the same", "Ada: the same"];
        assert!(asked_about(&world, &tools, &dinner, "yes").await.is_ok());
    }

    /// Those who have none yet stay on it with other words. It need not be three of them.
    #[tokio::test(start_paused = true)]
    async fn the_rest_of_a_list_can_be_written_again() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        asked_about(&world, &tools, &TO_THREE, "yes").await.unwrap();
        tools.end(None, End::Done).unwrap();
        let others = owned(&["Theo: his bike", "Zoe: her boat"]);
        assert_eq!(tools.messages(&others).await, Err(TOO_FEW.into()));
        let told = asked_about(&world, &tools, &["Theo: by the station"], "yes")
            .await
            .unwrap();
        assert!(told.starts_with("0 of 1 are over. Next: \"1. Theo"), "{told}");
        assert!(told.ends_with("these had none yet: Ada"), "{told}");
    }

    /// One or two go out as they asked for them, unless they have just made a list shorter.
    #[tokio::test(start_paused = true)]
    async fn two_are_asked_about_only_when_they_were_more() {
        let world = World::new();
        let tools = world.tools(unbounded_channel().0);
        let two = &TO_THREE[..2];
        assert_eq!(tools.messages(&owned(two)).await, Err(TOO_FEW.into()));
        asked_about(&world, &tools, &TO_THREE, "no").await.unwrap_err();
        asked_about(&world, &tools, two, "yes").await.unwrap();
        let others = owned(&["Zoe: her boat", "Bob: his car"]);
        assert_eq!(tools.messages(&others).await, Err(TOO_FEW.into()));
    }

    /// It would be gone in the middle of its work.
    #[tokio::test(start_paused = true)]
    async fn a_model_in_claude_code_hears_first_what_signs_it_out() {
        let world = World::new();
        let act = async |tools: &Tools, line: &str| tools.take_turn().unwrap().act(line).await.is_ok();
        for (model, in_a_terminal, line, runs) in [
            ("claude-code:m", true, "type \"claude auth logout\\n\"", false),
            ("claude-code:m", true, "type \"/logout\"", false),
            ("claude-code:m", true, "type \"/login\"", true),
            ("claude-code:m", false, "type \"/logout\"", true),
            ("ollama:m", true, "type \"/logout\"", true),
        ] {
            let tools = world.tools(unbounded_channel().0);
            tools.are_for(model);
            world.desk.is_in_a_terminal.set(in_a_terminal);
            assert_eq!(act(&tools, line).await, runs, "{model}: {line}");
            assert!(act(&tools, line).await, "they may want just that");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_delegated_task_tells_how_it_ended_unless_it_was_let_go() {
        let world = World::new();
        LocalSet::new()
            .run_until(async {
                let (notes, mut told) = unbounded_channel();
                let tools = world.tools(notes);
                assert!(!tools.has_a_job());
                assert_eq!(tools.delegate("tidy the desktop"), Ok((1, UNDER_WAY)));
                assert!(tools.has_a_job());
                assert_eq!(
                    told.recv().await.unwrap(),
                    "Delegated task #1 ended: done: tidy the desktop"
                );
                sleep(Duration::from_millis(1)).await;
                assert!(!tools.has_a_job());
                let found = format!("{}and the last train is at nine", "a train, ".repeat(300));
                for (job, most) in [(&found, found.len() + 31), (&found.repeat(2), MAX_NOTE)] {
                    tools.delegate(job).unwrap();
                    let note = told.recv().await.unwrap();
                    assert!(note.starts_with("Delegated task #") && note.len() == most, "{note}");
                }
                tools.delegate("tidy it again").unwrap();
                tools.let_go();
                sleep(Duration::from_millis(1)).await;
                tools.delegate("and again").unwrap();
                tools.stop().await;
                sleep(Duration::from_secs(1)).await;
                assert!(told.is_empty());
            })
            .await;
    }

    /// It would begin again from nothing if it had to stop for that.
    #[tokio::test(start_paused = true)]
    async fn what_they_add_goes_to_the_job_that_is_at_work() {
        let world = World::new();
        LocalSet::new()
            .run_until(async {
                let (notes, mut told) = unbounded_channel();
                let tools = world.tools(notes);
                world.desk.jobs_take.set(Duration::from_secs(60));
                world.desk.jobs_take_more.set(true);
                assert_eq!(tools.delegate("look in the mail"), Ok((1, TAKES_MORE)));
                assert_eq!(tools.delegate("and in the calendar"), Ok((1, GOES_ALONG)));
                assert_eq!(*world.desk.added.borrow(), ["and in the calendar"]);
                sleep(Duration::from_secs(61)).await;
                assert_eq!(
                    told.recv().await.unwrap(),
                    "Delegated task #1 ended: done: look in the mail"
                );
                assert!(told.is_empty(), "one note for all of it");
                assert_eq!(
                    tools.delegate("tidy the desktop"),
                    Ok((2, TAKES_MORE)),
                    "that one is over"
                );
                assert_eq!(world.desk.added.borrow().len(), 1);
            })
            .await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_that_was_typed_tells_that_it_made_room() {
        let world = World::new();
        let (notes, mut told) = unbounded_channel();
        let tools = world.tools(notes);
        tools.serves_the_user(true);
        world.desk.elsewhere.replace(Some("\"tidy up\" was stopped".into()));
        tools.make_room().await;
        assert_eq!(told.try_recv().unwrap(), "\"tidy up\" was stopped");
        tools.make_room().await;
        assert!(told.is_empty());
    }
}

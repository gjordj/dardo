//! One line on its way out: refuse what may not run, ask the gate, look at the
//! screen once more and hand it to the client.

use std::cell::Cell;
use std::rc::Rc;
use std::slice;
use std::sync::Arc;
use std::time::Duration;

use dardo_gate::{Action, Landing, Verdict, costs_the_same, is_for_anybody, is_place, is_still, reader, takes_text};
use dardo_kernel::{Frame, Platform};
use dardo_lines::apps::is_terminal;
use dardo_lines::{Command, Element, Place, Point, Verb};
use dardo_protocol::brain::Unread;
use dardo_protocol::{Mode, NotDone};
use futures_util::future::join_all;
use tokio::time::sleep;

use super::ended::{came_to_nothing, greyed_out, not_seen};
use super::{Miss, Parts, Runner, Step};
use crate::forecast::{Planned, may_take_none, takes_no_text, text_of, types_a_text, uses_keys};
use crate::hands::{Copied, Hands, Line, LineId, Ran};
use crate::reaction::Before;
use crate::refusal::{self, Refusal, lets_go};
use crate::sight;
use crate::unread::why_unread;

/// How long the field of a search or a new mail that just opened may take to
/// get the keys, in seconds. A refusal costs a turn of the model, and that is
/// longer.
const FIELD_COMES_WITHIN: f64 = 1.0;
const LOOKS_EVERY: Duration = Duration::from_millis(50);
/// How long an app may take to say that a field has the keys which the click before the text has opened, in seconds.
/// The drawing programs in a browser have such fields. A look of the model takes four times as long and more.
const TELLS_OF_IT_WITHIN: f64 = 0.3;
/// How long an app may take to say that what they pay with is still there, in seconds.
const TELLS_WITHIN: f64 = 1.0;
/// How long a page may take to turn a button on after its box was ticked, in
/// seconds.
const TURNS_ON_WITHIN: f64 = 0.3;
/// How long an app may take to give the keys back to what had them, once its window
/// is in front again, in seconds.
const KEYS_COME_BACK_WITHIN: f64 = 1.0;
/// What the model is told when they did not come back.
const LOST_THE_KEYS: &str = "what had the keys lost them while the user was asked, so nothing was typed or pressed. \
                             Look first, click where it goes and write it again";

pub(super) struct Sent {
    pub(super) id: LineId,
    pub(super) ran: Ran,
    pub(super) before: Before,
    /// Outside a dry run the user would have been asked.
    pub(super) would_ask: bool,
    /// The app's name for what it acted on.
    pub(super) on: Option<String>,
}

impl Runner {
    pub(super) async fn attempt(&self, mut step: Step, frame: &Rc<Frame>) -> Option<Ran> {
        let sent = if self.halt.is_set() {
            Err(Miss::Stopped)
        } else if let Some(refusal) = self.refusal(&step) {
            Err(Miss::Refused(refusal))
        } else {
            self.turned.borrow_mut().ran = true;
            let sent = self.send(&mut step, frame).await;
            if sent.is_err() {
                self.drawings.not_shown(&step.cmd);
            }
            sent
        };
        match sent {
            Ok(sent) => Some(self.ran(step, sent)),
            Err(miss) => {
                self.missed(&step.cmd, miss);
                None
            }
        }
    }

    /// Why a line may not run as things are. Nobody is asked about it.
    fn refusal(&self, step: &Step) -> Option<Refusal> {
        let cmd = &step.cmd;
        let mouse_down = !self.mouse_down.borrow().is_empty() || self.parts.gate.mouse_held();
        let mut turned = self.turned.borrow_mut();
        if turned.refused {
            return (!lets_go(cmd, mouse_down)).then(|| Refusal::skipped("an earlier line was refused"));
        }
        refusal::by_mode(cmd, &self.parts.settings)
            .or_else(|| self.drawings.refuse(cmd, self.parts.clock.now()))
            .or_else(|| turned.strokes.refuse(cmd, mouse_down))
            .or_else(|| (cmd.holds_mouse() && step.planned.places.is_empty()).then(|| refusal::unplaced_press(cmd)))
            .or_else(|| self.repeats.borrow_mut().refuse(cmd))
    }

    /// Ask the gate and post the line.
    async fn send(&self, step: &mut Step, frame: &Rc<Frame>) -> Result<Sent, Miss> {
        let Parts { gate, hands, ring, .. } = &self.parts;
        let snapped = self.on_element(&step.cmd);
        let cmd = snapped.as_ref().unwrap_or(&step.cmd);
        let preview = Preview {
            hands: &**hands,
            id: hands.begin(cmd, frame),
            sent: Cell::new(false),
        };
        let held = gate.held();
        // Nothing ran, and it may be written again for what is there now.
        let undone = |miss| {
            gate.restore_held(held.clone());
            self.repeats.borrow_mut().forget(cmd);
            miss
        };
        let checked = (&mut step.check).await;
        let checked = self.checked_now(cmd, checked, &step.planned, frame).await;
        let checked = match checked.and_then(|checked| self.for_whom_it_knows(cmd, checked)) {
            Ok(checked) => self.pays_once(cmd, checked).await,
            refused => refused,
        };
        let checked = match checked {
            Ok(checked) => checked,
            Err(refusal) => return Err(undone(Miss::Refused(refusal))),
        };
        // They can be saying just now that this one gets none: "a Theo no".
        if let Some(is_known) = hands.they_talk()
            && gate.sends_by_a_list(cmd, &checked)
        {
            is_known.await;
        }
        let keys = self.keys_at_stake(cmd, &checked).await;
        let mut verdict = gate.finalize(cmd, checked).await;
        if verdict.let_go && !self.are_back(keys).await {
            return Err(undone(Miss::Outdated(NotDone::StaleTarget.saying(LOST_THE_KEYS))));
        }
        loop {
            if verdict.action == Action::Deny {
                return Err(match verdict.instead {
                    Some(words) => undone(Miss::Answered(words)),
                    None if verdict.unasked => undone(Miss::Refused(refusal::unasked(&cmd.written, &verdict.reason))),
                    None if verdict.gone => undone(Miss::Gone),
                    None => Miss::Denied(verdict.reason),
                });
            }
            match self.at_another_price(cmd, &step.planned, frame, &verdict).await {
                Ok(None) => {}
                Ok(Some(checked)) => {
                    gate.restore_held(held.clone());
                    if verdict.sends {
                        gate.is_still_there();
                    }
                    verdict = gate.finalize(cmd, checked).await;
                    continue;
                }
                Err(miss) => return Err(undone(miss)),
            }
            let picture = match self.last_look(cmd, frame, &verdict).await {
                Ok(picture) => picture,
                Err(miss) => return Err(undone(miss)),
            };
            let before = Before::now(ring);
            preview.sent.set(true);
            let line = Line {
                id: preview.id,
                cmd,
                frame,
                picture,
                ax_only: verdict.fast,
                sends: verdict.sends,
                is_a_message: verdict.is_a_message(),
                pays: verdict.pays,
                own: verdict.own,
                on: verdict.target.as_deref(),
            };
            match hands.run(line).await {
                Ok(ran) => {
                    if self.is_greyed_out(cmd, &verdict, frame).await {
                        return Err(Miss::DidNothing(greyed_out(&verdict)));
                    }
                    if self.needs_a_look(cmd, &verdict).await {
                        return Err(Miss::DidNothing(not_seen()));
                    }
                    let would_ask = verdict.action == Action::Confirm;
                    return Ok(Sent {
                        id: preview.id,
                        ran,
                        before,
                        would_ask,
                        on: verdict.on(),
                    });
                }
                Err(why) => match NotDone::of(&why) {
                    // The gate let the line through without a judgment because it
                    // would go into one known field. The field refused keyboard
                    // focus, and nothing was typed: judge it the normal way.
                    Some(NotDone::AxFocusFailed) if verdict.fast => {
                        let landing = step.planned.landing().await;
                        let again = gate.assess(cmd, Some(frame), &self.context(), &landing, false).await;
                        verdict = gate.finalize(cmd, again).await;
                    }
                    Some(NotDone::StaleTarget) => return Err(undone(Miss::Outdated(why))),
                    Some(code @ (NotDone::Compacting | NotDone::Asking)) => {
                        let unread = match code {
                            NotDone::Asking => Unread::Asking,
                            _ => Unread::Compacting,
                        };
                        return Err(undone(Miss::DidNothing(code.saying(why_unread(unread)))));
                    }
                    code => {
                        if code == Some(NotDone::StillThere) {
                            gate.is_still_there();
                        }
                        let nothing = code.and_then(|code| Some(code.saying(came_to_nothing(code)?)));
                        return Err(nothing.map_or(Miss::Failed(why), Miss::DidNothing));
                    }
                },
            }
        }
    }

    /// When a line was checked, the ones before it were still to run. In its turn
    /// the app can say where the keys are, or what is there in a window of Dardo,
    /// and it is checked again. A text that nothing there takes is refused.
    async fn checked_now(
        &self,
        cmd: &Command,
        checked: Verdict,
        planned: &Planned,
        frame: &Rc<Frame>,
    ) -> Result<Verdict, Refusal> {
        let needs_the_keys = self.needs_the_keys(cmd) || planned.takes_out;
        let targets = if needs_the_keys && planned.waits_for_the_keys().await {
            // In a dry run no click gave them to a field.
            let is_text = types_a_text(cmd) && !self.parts.settings.dry_run();
            let Some(focused) = self.focused(is_text).await else {
                return Ok(checked);
            };
            if is_text && takes_no_text(&focused) {
                return Err(refusal::no_field());
            }
            vec![focused]
        } else if checked.own {
            self.there(&planned.places, frame).await
        } else {
            return Ok(checked);
        };
        let landing = Landing {
            targets,
            ..Landing::default()
        };
        let gate = &self.parts.gate;
        Ok(gate.assess(cmd, Some(frame), &self.context(), &landing, true).await)
    }

    /// They may have looked for their card for an hour, and nothing old is pressed after
    /// that: it has to be the same button still. When it costs something else by now, they
    /// have to hear of that first, and this is what the gate says about it.
    async fn at_another_price(
        &self,
        cmd: &Command,
        planned: &Planned,
        frame: &Rc<Frame>,
        verdict: &Verdict,
    ) -> Result<Option<Verdict>, Miss> {
        let Parts { gate, hands, clock, .. } = &self.parts;
        // Of one that has a number in a list the app compares all but the dialog around it.
        let middle = cmd.element().map(|element| element.area.center());
        let places = middle.as_ref().map_or(&planned.places[..], slice::from_ref);
        // What has neither a place nor goes to the keys is not to be found here.
        let is_found_here = !places.is_empty() || !cmd.keys().is_empty() || cmd.typed().is_some();
        let is_ours_to_look = verdict.pays && is_found_here && hands.can_tell(places);
        let Some(then) = verdict.target.as_ref().filter(|_| is_ours_to_look) else {
            return Ok(None);
        };
        let latest = clock.now() + TELLS_WITHIN;
        let now = loop {
            let there = self.there(places, frame).await;
            if let Some(now) = there.into_iter().find(|now| is_still(then, now)) {
                break now;
            }
            if clock.now() >= latest {
                return Err(Miss::Outdated(NotDone::StaleTarget.as_str().into()));
            }
            sleep(LOOKS_EVERY).await;
        };
        if costs_the_same(then, &now) {
            return Ok(None);
        }
        let mut cmd = cmd.clone();
        // Its number stands for what was in the list.
        if let Verb::Use(target, _) = &mut cmd.verb {
            target.element = now.clone();
        }
        let landing = Landing {
            targets: vec![now],
            ..Landing::default()
        };
        Ok(Some(Verdict {
            sum: verdict.sum.clone(),
            moved: verdict.moved + 1,
            ..gate.assess(&cmd, Some(frame), &self.context(), &landing, false).await
        }))
    }

    /// What is at these places now, or has the keys when there are none.
    async fn there(&self, places: &[Point], frame: &Rc<Frame>) -> Vec<Arc<Element>> {
        let hands = &self.parts.hands;
        let asked = match places {
            [] => vec![hands.keys()],
            _ => places.iter().map(|at| hands.under(*at, frame)).collect(),
        };
        join_all(asked).await.into_iter().flatten().collect()
    }

    /// A step that the model took without looking can end in the chat of somebody
    /// else. What it writes is not for them, nor for whoever has it already. A click
    /// on what nobody can name only brings a chat, for all that anybody knows.
    fn for_whom_it_knows(&self, cmd: &Command, checked: Verdict) -> Result<Verdict, Refusal> {
        let hands = &self.parts.hands;
        let on = checked.target.as_deref();
        let types = cmd.typed().is_some();
        let who = on.filter(|_| types || cmd.presses_return()).and_then(reader);
        let is_known = cmd.presses_return() || on.is_some();
        let sends = is_known && checked.sends_to_somebody();
        let is_for_a_chat = sends || who.is_some() || types && on.is_some_and(is_for_anybody);
        if is_for_a_chat && let Some(before) = hands.may_have_theirs() {
            return Err(refusal::may_be_there(&cmd.written, &before));
        }
        if let Some(who) = who {
            return match hands.knows(who) {
                true => Ok(checked),
                false => Err(refusal::for_a_stranger(&cmd.written, who)),
            };
        }
        let may_be_for_one = types && on.is_none();
        match hands.unseen_chat_of().filter(|_| is_for_a_chat || may_be_for_one) {
            Some(who) => Err(refusal::for_whoever_is_there(&cmd.written, &who)),
            None => Ok(checked),
        }
    }

    /// A page that takes its time looks as if nobody had pressed its button.
    async fn pays_once(&self, cmd: &Command, checked: Verdict) -> Result<Verdict, Refusal> {
        let hands = &self.parts.hands;
        match checked.target.as_deref() {
            Some(on) if hands.may_be_paid_by(on, checked.may_pay()).await => Err(refusal::may_be_paid(&cmd.written)),
            _ => Ok(checked),
        }
    }

    /// What has the keys as the user is asked about a line for it, if anybody can
    /// say. On a PC the question stands in a terminal, which comes to the front for
    /// it, and no app has to give the keys back to the field that had them.
    async fn keys_at_stake(&self, cmd: &Command, checked: &Verdict) -> Option<Arc<Element>> {
        let Parts { settings, hands, .. } = &self.parts;
        let in_a_terminal = settings.platform != Platform::Macos && settings.mode == Mode::Drive;
        if !in_a_terminal || checked.action != Action::Confirm || !uses_keys(cmd) {
            return None;
        }
        hands.keys().await
    }

    /// What had the keys has them again, or nobody can say.
    async fn are_back(&self, had: Option<Arc<Element>>) -> bool {
        let Some(had) = had else { return true };
        let Parts { hands, clock, .. } = &self.parts;
        let latest = clock.now() + KEYS_COME_BACK_WITHIN;
        while !hands.keys().await.is_some_and(|has| is_the_same(&had, &has)) {
            if clock.now() >= latest {
                return false;
            }
            sleep(LOOKS_EVERY).await;
        }
        true
    }

    /// What has the keys now. A text also waits for the field that something
    /// just opened.
    async fn focused(&self, is_text: bool) -> Option<Arc<Element>> {
        let Parts { hands, clock, .. } = &self.parts;
        let is_settled = hands.report().is_new;
        let latest = clock.now() + if is_settled { 0.0 } else { FIELD_COMES_WITHIN };
        loop {
            let focused = hands.keys().await?;
            if !is_text || !takes_no_text(&focused) || clock.now() >= latest {
                return Some(focused);
            }
            sleep(LOOKS_EVERY).await;
        }
    }

    /// Whether the line still fits the screen, right before it goes out, and
    /// the picture a `copy` takes. Nothing is awaited between the last checks
    /// here and the post.
    async fn last_look(&self, cmd: &Command, frame: &Rc<Frame>, verdict: &Verdict) -> Result<Option<Copied>, Miss> {
        let Parts {
            settings,
            ring,
            hold,
            clock,
            ..
        } = &self.parts;
        let needs_it = !settings.blind && cmd.is_about_the_screen();
        let looks_different = sight::changed_under(cmd, frame, ring, clock.now()).await;
        // Next to a video it would look different each time. The model has seen the
        // new picture and means that place, and nobody had to be asked about it.
        let is_second = cmd.point().is_some() && self.looked_different.take() && !verdict.let_go;
        let changed = looks_different && !is_second && !self.is_there_still(cmd, frame, verdict).await;
        let copied = match cmd.verb {
            Verb::Copy(area) => Some(sight::copy(area, frame).await),
            _ => None,
        };
        if self.halt.is_set() {
            Err(Miss::Stopped)
        } else if changed {
            self.looked_different.set(true);
            Err(Miss::Outdated(NotDone::StaleTarget.as_str().into()))
        } else if needs_it && hold.covers(frame) {
            Err(Miss::Outdated(hold.message()))
        } else if let Some(None) = copied {
            Err(Miss::Failed(
                NotDone::BadCommand.saying("nothing to copy in that region"),
            ))
        } else {
            Ok(copied.flatten())
        }
    }

    /// What was clicked did not take it: that was greyed out before, and is still.
    async fn is_greyed_out(&self, cmd: &Command, verdict: &Verdict, frame: &Rc<Frame>) -> bool {
        let Parts {
            settings, hands, clock, ..
        } = &self.parts;
        let is_off = |on: Option<&Element>| on.is_some_and(|on| on.is_disabled);
        // A drag can go on from what takes no click.
        let is_click = cmd.has_to_show() && cmd.end_point() == cmd.point();
        let clicked = cmd.point().filter(|_| is_click && !settings.dry_run());
        let Some(at) = clicked.filter(|_| is_off(verdict.target.as_deref())) else {
            return false;
        };
        let latest = clock.now() + TURNS_ON_WITHIN;
        while is_off(hands.under(at, frame).await.as_deref()) {
            if clock.now() >= latest {
                return true;
            }
            sleep(LOOKS_EVERY).await;
        }
        false
    }

    /// Whether what has the keys turns out to be a field with this text in it.
    async fn a_field_has(&self, text: &str) -> bool {
        let Parts { hands, clock, .. } = &self.parts;
        let letters = |text: &str| -> String { text.split_whitespace().collect() };
        // The app sends no more than the beginning of what is in it.
        let begins: String = letters(text).chars().take(24).collect();
        let latest = clock.now() + TELLS_OF_IT_WITHIN;
        while clock.now() < latest {
            sleep(LOOKS_EVERY).await;
            let has = hands.keys().await.filter(|has| takes_text(has));
            if has.is_some_and(|has| letters(&has.value).contains(&begins)) {
                return true;
            }
        }
        false
    }

    /// A model typed into something that may take no text, as a list, and its app
    /// cannot say. In Background its window may be behind another, and no picture
    /// shows the text.
    async fn needs_a_look(&self, cmd: &Command, verdict: &Verdict) -> bool {
        let Parts {
            settings,
            hands,
            forecast,
            clock,
            ..
        } = &self.parts;
        let Some(text) = text_of(cmd) else { return false };
        let is_sure = verdict.fast || verdict.target.as_ref().is_some_and(|into| !may_take_none(into));
        if is_sure || settings.mode != Mode::Drive || settings.blind {
            return false;
        }
        let into = hands.keys().await.filter(|into| may_take_none(into));
        let Some(into) = into.filter(|into| !is_terminal(&into.app)) else {
            return false;
        };
        // Nothing opens in a list.
        let may_have_one = is_place(&into);
        if !forecast.borrow_mut().needs_a_look(text, into, clock.now()) {
            return false;
        }
        if may_have_one && self.a_field_has(text).await {
            forecast.borrow_mut().went_into_a_field();
            return false;
        }
        true
    }

    /// They let the line go for this thing, and its app says that it is there
    /// still, as it was. A count takes longer than a place next to a video looks
    /// the same. Of money it may show another time, and no other amount.
    async fn is_there_still(&self, cmd: &Command, frame: &Rc<Frame>, verdict: &Verdict) -> bool {
        let Some(at) = cmd.point().filter(|at| verdict.let_go && cmd.end_point() == Some(*at)) else {
            return false;
        };
        let there = self.parts.hands.under(at, frame).await;
        there.zip(verdict.target.as_ref()).is_some_and(|(now, then)| {
            now.is_as_it_was(then) || verdict.pays && is_still(then, &now) && costs_the_same(then, &now)
        })
    }

    /// `point X Y` on a known element points at the element: the client then
    /// flies to its exact place and not to the model's guess.
    fn on_element(&self, cmd: &Command) -> Option<Command> {
        let Verb::Point(Place::At(at), label) = &cmd.verb else {
            return None;
        };
        let target = self.table()?.elements.at(*at)?;
        Some(Command {
            verb: Verb::Point(Place::On(target), label.clone()),
            written: cmd.written.clone(),
        })
    }
}

/// What has the keys is what had them, as far as its app tells. A text that was just
/// typed there may have changed its name or its place. And of a page that nobody had
/// asked before, an app may first tell only that it is one.
fn is_the_same(had: &Element, has: &Element) -> bool {
    let is_in_it = had.area.contains(has.area.center());
    let is_called_so = !had.name().is_empty() && had.name() == has.name();
    let is_one = had.role == has.role && (had.area.is_where(has.area) || is_called_so);
    had.app == has.app && (is_one || is_in_it && !takes_text(had))
}

/// Where the client shows that a line will act. Taken back if it never does,
/// also when the run is stopped in the middle of the check.
struct Preview<'a> {
    hands: &'a dyn Hands,
    id: LineId,
    sent: Cell<bool>,
}

impl Drop for Preview<'_> {
    fn drop(&mut self) {
        if !self.sent.get() {
            self.hands.withdraw(self.id);
        }
    }
}

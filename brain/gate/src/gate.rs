//! The safety gate of one task: which lines run, which ask the user first and
//! which never run.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dardo_kernel::config::RiskCheck;
use dardo_kernel::{Decider, Frame, Platform};
use dardo_lines::apps::is_terminal_by_name;
use dardo_lines::{Command, Element, Hold, Verb};
use dardo_protocol::Payment;
use dardo_text::tongue::Tongue;
use futures_util::future::{LocalBoxFuture, ready};

use crate::asked_for::{AskedFor, Objection};
use crate::draft::may_send;
use crate::effect::{Effect, Effects};
use crate::fields::{in_a_quiet_app, is_password, is_search, is_terminal};
use crate::harmless::is_harmless;
use crate::keyboard::Keyboard;
use crate::keys::{Held, MODIFIER_KEYS, reported_name};
use crate::payment::paid_by;
use crate::reply::Reply;
use crate::rules::Rules;
use crate::said_no::{NOBODY_ANSWERED, NOT_CONFIRMED, STOPPED};
use crate::shop::is_the_same_shop;
use crate::still::is_still;
use crate::typed_line::is_a_sentence;
use crate::verdict::{Action, Verdict};
use crate::words::names_a_password;
use crate::yes_or_no::says_to_pay;
use crate::{fast_path, floor, own, person, question, risk, stays};

/// Why what they dictated is not sent, for the model.
const LEAVE_IT: &str = "they asked you to write it, not to send it: leave it in its field, and ask nothing";
const TYPE_IT: &str = "they asked you to write it, not to send it: type it without the line break at the end";
const NOBODY_CAN_SAY: &str = "nobody can say what it presses";
/// So often a payment that they only hear of may cost something else than they heard, and still go by itself. A price that
/// goes on like that would be let go by whoever looks away.
const MAY_MOVE: u32 = 1;
/// The model may have read their words another way than they stand there. It hears this once,
/// and after that what it writes is what they want: who chose to have no questions gets none.
const SAID_NO: &str = "not without a second look: they said no to something, or to wait. If that was about this, leave it, \
                       and ask nothing. If this is what they want now, write the line again, and it runs";
/// It waited for their yes to pay, and it was not the first one.
const GONE_ON: &str = "it is no longer there, and you had pressed something to pay before it: look at the page whether \
                       that was paid";

/// Where a line lands, as far as the planner can tell before it runs.
#[derive(Debug, Clone, Default)]
pub struct Landing {
    /// The table elements it acts on: under a click or the pointer, or with
    /// keyboard focus for Space, Return and typed text. An element line
    /// carries its own.
    pub targets: Vec<Arc<Element>>,
    /// What the lines planned before it hold down.
    pub held: BTreeSet<Hold>,
}

/// The question a line needs answered before it runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// In the language they talk in: "Close this tab?", and without the mark
    /// when it goes `by_itself`. To money that waits it also says what to say.
    pub summary: String,
    pub reason: String,
    pub held: BTreeSet<Hold>,
    /// The user wants no questions: whoever shows them this says yes for them
    /// once they had the time to stop it.
    pub by_itself: bool,
    /// Money goes out, and that takes more than a "sí" ([`says_to_pay`]). This is
    /// what they are told when they say no more than that.
    ///
    /// [`says_to_pay`]: crate::says_to_pay
    pub pays: Option<String>,
    /// What `summary` and `pays` are told in.
    pub told_in: Tongue,
    /// What the page says of that money. It is there whenever `pays` is.
    pub payment: Option<Payment>,
    /// Nothing when nobody knows it. A command that they read there can do anything.
    pub does: Effects,
    /// What it would press, if anybody knows. Money that waits has no other end than their
    /// answer and this going away.
    pub on: Option<Arc<Element>>,
}

/// How the user hears of a line that may do what they did not ask for. The deny
/// rules always apply. What they said not to do waits for a yes, and where nothing waits
/// for them the model has to look twice at it. Money waits for a yes, unless they may be
/// told of it ([`May::pays`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asks {
    /// It waits for a yes.
    First,
    /// They are told, and it runs a few seconds later unless they say no.
    Announces,
    /// The same, and whoever tells them gives them no time to say no: they want no
    /// questions. Those that are left are about money, a password, Dardo itself, and what
    /// another program wants, or they said that they want to be asked.
    AtOnce,
    /// It runs. Only quit and close shortcuts ask, what changes Dardo, and
    /// whatever another program wants.
    Never,
}

impl Asks {
    /// They hear of it, and nothing waits for them.
    pub fn only_tells(self) -> bool {
        matches!(self, Asks::Announces | Asks::AtOnce)
    }
}

/// What it does for the user without asking them, whatever they chose in [`Asks`].
/// Nothing of it is for another program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct May {
    /// It sends what they asked it to send. Without this it always asks before.
    pub sends: bool,
    /// It pays what they asked it to pay: they are told, and have a moment to stop it.
    /// Without this, and for money that they never spoke of, it waits for a yes that says
    /// so.
    pub pays: bool,
    /// It types a password that they gave it in this request. Without this it does so only
    /// when they asked it to sign in.
    pub signs_in: bool,
}

impl Default for May {
    fn default() -> May {
        May {
            sends: true,
            pays: false,
            signs_in: false,
        }
    }
}

/// The user's side of the gate.
pub trait Confirm {
    /// What they asked for, with all that they said about it until now. Without
    /// this, nobody did.
    fn asked_for(&self) -> AskedFor {
        AskedFor::default()
    }

    /// The keys and buttons the client says are down now, as it names them.
    /// `None`: it sent a report nobody can read.
    fn reported_held(&self) -> Option<Vec<String>>;

    /// The verdict of a line in its turn, before the user is asked.
    fn decided(&self, cmd: &Command, verdict: &Verdict);

    /// What they say to it. It is a yes, too, when they let it go `by_itself`.
    fn ask(&self, ask: Ask) -> LocalBoxFuture<'_, Reply>;

    /// All that the window in front of them shows. `None`: nobody can tell.
    fn in_front(&self) -> LocalBoxFuture<'_, Option<Vec<Element>>> {
        Box::pin(ready(None))
    }

    /// They said yes to what does this, or whoever writes the lines looks twice at it: what they
    /// had said against it by then is in its way no longer. See [`AskedFor::settles`].
    fn settles(&self, does: &Effects);

    /// The app that the lines go to, by the name it shows. `None`: nobody knows.
    fn app(&self) -> Option<String> {
        None
    }
}

#[derive(Debug, Clone)]
pub struct Settings {
    /// The client's computer, not the brain's.
    pub platform: Platform,
    /// False in a dry run: nothing is posted, so nobody is asked.
    pub live: bool,
    pub asks: Asks,
    pub may: May,
    /// Off counts in a dry run only.
    pub risk_check: RiskCheck,
    pub fast_path: bool,
    /// 0 to 1; at or above it the user is asked.
    pub threshold: f64,
    pub timeout: Duration,
}

pub struct Gate {
    decider: Option<Rc<dyn Decider>>,
    user: Rc<dyn Confirm>,
    settings: Settings,
    keyboard: Rc<Keyboard>,
    rules: Rules,
}

impl Gate {
    /// Without a decider (no key for one yet) the offline word check judges
    /// alone.
    pub fn new(
        decider: Option<Rc<dyn Decider>>,
        user: Rc<dyn Confirm>,
        settings: Settings,
        keyboard: Rc<Keyboard>,
    ) -> Gate {
        let rules = Rules {
            platform: settings.platform,
            risk_check: if settings.live {
                RiskCheck::Mutating
            } else {
                settings.risk_check
            },
        };
        Gate {
            decider,
            user,
            settings,
            keyboard,
            rules,
        }
    }

    /// The rules and a risk score, without asking anybody: safe to run ahead
    /// and for several lines at once. `fast` false skips the fast path, for a
    /// line whose field refused keyboard focus.
    pub async fn assess(
        &self,
        cmd: &Command,
        frame: Option<&Rc<Frame>>,
        context: &str,
        landing: &Landing,
        fast: bool,
    ) -> Verdict {
        let held = self.down(&landing.held);
        let elements = floor::elements(cmd, &landing.targets);
        let plain = self.is_plain(cmd, &held, elements);
        // Nobody knows the field, and the words say that it may be one.
        let hides = elements.is_empty() && cmd.typed().is_some() && names_a_password(context);
        let asked = self.user.asked_for();
        let case = risk::Case {
            cmd,
            elements,
            // A held key turns typing and presses into shortcuts.
            harmless: held.is_empty() && !hides && is_harmless(cmd, elements, plain),
            plain,
            frame,
            context,
            asked: &asked,
        };
        let verdict = self.judge(case, &held, landing, fast).await;
        let of_command = self.rules.of_command(cmd, elements.first().map(Arc::as_ref));
        Verdict {
            target: verdict.target.clone().or_else(|| elements.first().cloned()),
            own: elements.iter().any(|on| on.is_own()),
            ..verdict.or_stricter(of_command)
        }
    }

    async fn judge(&self, case: risk::Case<'_>, held: &Held, landing: &Landing, fast: bool) -> Verdict {
        let cmd = case.cmd;
        if let Some(verdict) = person::judge(cmd, case.elements) {
            return verdict;
        }
        // Of one with a number in a list, what has the keys is among the targets only.
        let on = [&landing.targets[..], case.elements].concat();
        if let Some(verdict) = stays::judge(cmd, &on, held, self.settings.platform) {
            return verdict;
        }
        if let Some(verdict) = self.rules.rule_check(cmd, held) {
            return verdict;
        }
        if let Some(verdict) = own::judge(cmd, case.elements, held) {
            return verdict;
        }
        if !self.rules.needs_risk_check(cmd, held) {
            return Verdict::allow("");
        }
        if fast
            && self.settings.fast_path
            && let Some(why) = fast_path::allows(cmd, held)
        {
            return Verdict {
                backend: "fast path".into(),
                fast: true,
                ..Verdict::allow(format!("fast path: {why}"))
            };
        }
        let risk = risk::judge(&case, self.decider.as_deref(), self.settings.timeout).await;
        let threshold = self.settings.threshold;
        let asks = match case.harmless {
            true => None,
            false => floor::asks(cmd, &landing.targets, case.plain, case.asked),
        };
        let target = asks.as_ref().map(|asks| asks.on.clone());
        let asks = asks.map(|asks| Verdict {
            needs_yes: asks.needs_yes,
            ..Verdict::confirm(asks.why).doing(asks.does)
        });
        let verdict = match risk.score {
            None => Verdict::confirm(format!("no usable risk score: {}", risk.backend)),
            Some(score) if !below(score, threshold) => {
                let scored = Verdict::confirm(format!("risk {score:.2} >= {threshold:?}"));
                // A decider that saw what no word says keeps that to itself.
                let scored = if risk.does.is_empty() {
                    scored
                } else {
                    scored.doing(risk.does)
                };
                scored.or_stricter(asks)
            }
            Some(_) => asks.unwrap_or_else(|| Verdict::allow("")),
        };
        Verdict {
            risk: risk.score,
            backend: risk.backend,
            target,
            ..verdict
        }
    }

    /// The verdict in line order: checked again with the keys held now, asked
    /// to the user when it must be, and remembered when the line runs.
    pub async fn finalize(&self, cmd: &Command, verdict: Verdict) -> Verdict {
        let mut then = Then {
            sum: verdict.sum.clone(),
            moved: verdict.moved,
            can_look: true,
        };
        let (mut verdict, asked_for) = self.in_order(cmd, verdict);
        if !verdict.unasked {
            self.user.decided(cmd, &verdict);
        }
        let asks = verdict.action == Action::Confirm && self.settings.live;
        if asks {
            let was_refused = self.user.asked_for().refuses(verdict.does.as_ref());
            let (question, reply) = loop {
                let question = self.to_ask(cmd, &verdict, &then).await;
                let reply = self.user.ask(question.clone()).await;
                let still = match reply.is_a_yes() {
                    true => self.costs_so_still(&question).await,
                    false => Some(true),
                };
                if still == Some(true) {
                    break (question, reply);
                }
                then = Then {
                    sum: question.payment.and_then(|it| it.amount).or(then.sum),
                    moved: then.moved + 1,
                    can_look: still.is_some(),
                };
            };
            verdict.pays = question.pays.is_some();
            verdict.sum = question.payment.and_then(|it| it.amount).or(then.sum);
            verdict.moved = then.moved;
            let (action, answer) = match (reply, question.by_itself) {
                (Reply::Yes | Reply::YesToAll(_), false) => (Action::Allow, " (confirmed by user)"),
                (Reply::No, false) => (Action::Deny, NOT_CONFIRMED),
                (Reply::Yes | Reply::YesToAll(_), true) => (Action::Allow, " (not stopped by the user)"),
                (Reply::No, true) => (Action::Deny, STOPPED),
                (Reply::Else(words), _) => {
                    verdict.instead = Some(words);
                    (Action::Deny, " (the user said something else)")
                }
                (Reply::Nothing, _) => (Action::Deny, NOBODY_ANSWERED),
                // The page has gone on, and nobody can say that they paid nothing.
                (Reply::Gone, _) if self.user.asked_for().may_be_paid() => return verdict.unasked(GONE_ON),
                (Reply::Gone, _) => {
                    verdict.gone = true;
                    (Action::Deny, " (it is no longer there)")
                }
            };
            verdict.let_go = action == Action::Allow;
            if verdict.let_go && was_refused {
                self.settles(verdict.does.as_ref());
            }
            verdict.action = action;
            verdict.reason += answer;
        }
        if verdict.action != Action::Deny {
            self.keyboard.press(cmd);
            let (held, asked) = (self.down(&BTreeSet::new()), self.user.asked_for());
            verdict.sends = self.sends(cmd, &verdict, &held, &asked);
            let on = verdict.target.as_deref();
            let sent = (asks || asked_for) && (verdict.does_send() || may_send(cmd, on));
            self.keyboard.follow_typed(cmd, on, &held, sent, asked.text());
        }
        verdict
    }

    /// What the last line was to send is still in its field.
    pub fn is_still_there(&self) {
        self.keyboard.keep_draft();
    }

    /// This line would send a message by their yes to a list of them, or it is one of those and a
    /// word of theirs holds it back for a look. `checked`: what was said of it ahead. What they
    /// say just now can be about whoever gets it.
    pub fn sends_by_a_list(&self, cmd: &Command, checked: &Verdict) -> bool {
        let verdict = self.checked_again(cmd, checked.clone(), &self.down(&BTreeSet::new()));
        let asked = self.user.asked_for();
        let (does, on) = (verdict.does.as_ref(), verdict.target.as_deref());
        let goes = || asked.has_their_yes(does) || self.looks_twice(&asked, does);
        verdict.action == Action::Confirm && self.can_send(cmd, on) && !self.is_theirs_alone(on) && goes()
    }

    /// The user hears of what could go wrong: they want to, it is another program
    /// that wants it, or it is money or a message of which they always hear.
    pub fn asks(&self) -> bool {
        let asked = self.user.asked_for();
        let hears_of_messages = !self.settings.may.sends || asked.has_a_list();
        let always_hears = hears_of_messages || asked.may_cost() || asked.program().is_some();
        self.way(&asked) != Asks::Never || always_hears
    }

    /// The keys and buttons held by the lines that ran.
    pub fn held(&self) -> BTreeSet<Hold> {
        self.keyboard.held()
    }

    /// A line that was finalized did not run after all.
    pub fn restore_held(&self, held: BTreeSet<Hold>) {
        self.keyboard.restore_held(held);
    }

    /// By a line that ran or by the user.
    pub fn mouse_held(&self) -> bool {
        self.down(&BTreeSet::new()).mouse()
    }

    /// When nobody knows what it does, it may be anything.
    fn settles(&self, does: Option<&Effects>) {
        let does = does.cloned().unwrap_or_else(Effect::all);
        self.user.settles(&does);
    }

    /// How they hear of things in this request. "Yes to all" is for the rest of it.
    fn way(&self, asked: &AskedFor) -> Asks {
        match self.settings.asks {
            asks if !asked.asks_nothing() => asks,
            Asks::First => Asks::Never,
            Asks::Announces => Asks::AtOnce,
            asks => asks,
        }
    }

    /// Lines are assessed at the same time, before the holds in front of them
    /// ran: `hold cmd`, then `press delete`, must ask like `press cmd+delete`.
    /// Only ever stricter than the assessment.
    fn checked_again(&self, cmd: &Command, assessed: Verdict, held: &Held) -> Verdict {
        let withdrawn = (assessed.fast && !held.is_empty())
            .then(|| Verdict::confirm("a key or mouse button is held (fast path withdrawn)"));
        // Where a Return runs nothing, a text that is too long to check is a text.
        let may_run = self.is_command(assessed.target.as_deref()) != Some(false);
        let typed = self.keyboard.check_typed(cmd, held, &self.rules);
        let typed = typed.map(|typed| Verdict {
            needs_yes: typed.needs_yes && may_run,
            ..typed
        });
        let answers = self.keyboard.check_draft(cmd, assessed.target.as_deref());
        assessed
            .or_stricter(self.rules.rule_check(cmd, held))
            .or_stricter(typed)
            .or_stricter(answers)
            .or_stricter(withdrawn)
    }

    /// The same, and what they asked for: that runs, and nothing asks when they
    /// turned confirmations off. Second: whether it runs because they asked.
    fn in_order(&self, cmd: &Command, assessed: Verdict) -> (Verdict, bool) {
        let held = self.down(&BTreeSet::new());
        let verdict = self.checked_again(cmd, assessed, &held);
        let asked = self.user.asked_for();
        let has_their_yes = asked.has_their_yes(verdict.does.as_ref());
        if verdict.action != Action::Deny && !has_their_yes && self.stays(cmd, &verdict, &held, &asked) {
            let why = if cmd.typed().is_some() { TYPE_IT } else { LEAVE_IT };
            return (verdict.unasked(why), false);
        }
        let (is_blind, refused) = (self.is_blind(cmd, &verdict, &asked), asked.refused());
        let verdict = match is_blind && !refused.is_empty() {
            true => verdict.or_stricter(Some(Verdict::confirm(NOBODY_CAN_SAY).doing(refused))),
            false => verdict,
        };
        let (does, on) = (verdict.does.as_ref(), verdict.target.as_deref());
        if verdict.action == Action::Confirm {
            // Whatever they said before that, this was the question about it.
            if asked.has_their_yes(does) {
                return (verdict.let_through(" (on their list of messages)"), true);
            }
            let can_send = self.can_send(cmd, on);
            if !can_send && asked.opens_the_next(does) {
                return (verdict.let_through(" (to the next one on their list)"), true);
            }
            if let Some(objection) = asked.objects(does) {
                // They hear of these in any case.
                let waits = verdict.needs_yes
                    || self.costs(cmd, &asked, does, on, &held)
                    || self.asks_to_send(cmd, &asked, does, on, &held);
                if !waits && self.is_for_the_model(objection, &asked) {
                    self.settles(does);
                    return (verdict.unasked(SAID_NO), false);
                }
                let reason = format!("{} ({})", verdict.reason, objection.why());
                return (Verdict { reason, ..verdict }, false);
            }
            // Of these they always hear.
            if self.costs(cmd, &asked, does, on, &held) || self.asks_to_send(cmd, &asked, does, on, &held) {
                return (verdict, false);
            }
            // In the other ways that one asks by itself.
            if can_send && !self.is_theirs_alone(on) && self.looks_twice(&asked, does) {
                self.settles(does);
                return (verdict.unasked(SAID_NO), false);
            }
            let is_asked_for = |does: &Effects| match does.contains(&Effect::Itself) {
                true => on.is_some_and(|on| asked.changes(on)),
                false => asked.covers(does, cmd.presses_return()),
            };
            if !is_blind && does.is_some_and(is_asked_for) {
                return (verdict.let_through(" (asked for)"), true);
            }
            if let Some(password) = password(cmd, on) {
                let is_only_that = does.is_some_and(|does| does.iter().eq([&Effect::SignsIn]));
                return match self.settings.may.signs_in && is_only_that && asked.gave(password) {
                    true => (verdict.let_through(" (they gave it)"), true),
                    false => (verdict, false),
                };
            }
        }
        // What they chose is about their own words.
        let is_theirs = asked.program().is_none();
        match self.way(&asked) {
            Asks::Never if is_theirs => (self.rules.without_confirmations(cmd, verdict, &held), false),
            _ => (verdict, false),
        }
    }

    /// The model has read that "no" as well, and what they said after it. Where nothing waits
    /// for them, it looks twice, and nobody asks them line after line whether they meant this.
    /// What they named waits for them all the same while they have the time to say no.
    fn is_for_the_model(&self, objection: Objection, asked: &AskedFor) -> bool {
        let way = self.way(asked);
        let is_told = match objection {
            Objection::NoMoney | Objection::AsksFirst => false,
            Objection::SaidNot => way == Asks::AtOnce,
            Objection::Waits => way.only_tells(),
        };
        is_told && asked.program().is_none()
    }

    /// A word of theirs holds this message of their list back, and nobody asks them about it: so
    /// the model looks at it once more.
    fn looks_twice(&self, asked: &AskedFor, does: Option<&Effects>) -> bool {
        self.way(asked) == Asks::AtOnce && asked.holds_back(does)
    }

    /// A line that may send does no more than to open a chat when it clicks on what nobody can
    /// name, and nothing is written.
    fn can_send(&self, cmd: &Command, on: Option<&Element>) -> bool {
        on.is_some() || !uses_a_button(cmd) || self.keyboard.has_a_draft()
    }

    /// It presses something, and nobody can say what. It may be what they said not
    /// to do, and in "send Bob the report" also Delete: so they hear of it. On a Mac
    /// an app hardly ever keeps silent; on a PC some do, and under Wayland all of
    /// them.
    fn is_blind(&self, cmd: &Command, verdict: &Verdict, asked: &AskedFor) -> bool {
        let is_known = verdict.target.is_some() || asked.names_it(false);
        self.settings.platform != Platform::Macos && !is_known && uses_a_button(cmd)
    }

    /// It would send what they only dictated. Who wants to be asked is asked about
    /// that, too.
    fn stays(&self, cmd: &Command, verdict: &Verdict, held: &Held, asked: &AskedFor) -> bool {
        let (on, does) = (verdict.target.as_deref(), verdict.does.as_ref());
        // Nobody knows what has the keys. That is no reason to ask, and one to leave
        // a text where it is.
        let is_unknown = self.way(asked).only_tells() && on.is_none() && does.is_none();
        let sends = verdict.does_send() || is_unknown && cmd.presses_return();
        let is_command = self.is_command(on) == Some(true);
        let asks = self.way(asked) == Asks::First;
        sends && !is_command && !asks && self.keyboard.keeps_draft(cmd, on, held, asked.text())
    }

    /// Whether money may go out by this line. What tells the program in a terminal something, as Claude Code, pays
    /// nothing, whatever it speaks of. A command may, and so may the answer to a program that asks for one.
    fn costs(
        &self,
        cmd: &Command,
        asked: &AskedFor,
        does: Option<&Effects>,
        on: Option<&Element>,
        held: &Held,
    ) -> bool {
        let only_sends = does.is_some_and(|does| does.iter().eq([&Effect::Sends]));
        let is_told = |line: String| is_a_sentence(&line) && !says_to_pay(&line);
        let tells_a_program =
            || self.is_command(on) == Some(true) && self.keyboard.run_by(cmd, held).is_some_and(is_told);
        asked.costs(does, on) && !(only_sends && tells_a_program())
    }

    /// They want to be asked before anything goes out, or it is none of the messages that
    /// they said yes to, and they want questions. To run a command or to look for something
    /// sends nothing to anybody. Nor does a click on what nobody can name, when nothing is
    /// written: it opens the next chat.
    fn asks_to_send(
        &self,
        cmd: &Command,
        asked: &AskedFor,
        does: Option<&Effects>,
        on: Option<&Element>,
        held: &Held,
    ) -> bool {
        let sends = does.is_some_and(|does| does.contains(&Effect::Sends));
        let is_a_message = || on.is_some() || self.keyboard.sends_draft(cmd, held);
        let is_another = || asked.has_a_list() && self.way(asked) != Asks::AtOnce && is_a_message();
        let hears_of_it = !self.settings.may.sends || is_another();
        sends && hears_of_it && !self.is_theirs_alone(on)
    }

    /// Nobody gets what they look for, or a command that they run.
    fn is_theirs_alone(&self, on: Option<&Element>) -> bool {
        on.is_some_and(is_search) || self.is_command(on) == Some(true)
    }

    /// Whether the line is there to send what is written.
    fn sends(&self, cmd: &Command, verdict: &Verdict, held: &Held, asked: &AskedFor) -> bool {
        let is_command = self.is_command(verdict.target.as_deref()) == Some(true);
        verdict.does_send()
            && !is_command
            && !asked.names_it(cmd.presses_return())
            && self.keyboard.sends_draft(cmd, held)
    }

    /// Whether a Return there runs what is written. `None`: nobody knows.
    fn is_command(&self, on: Option<&Element>) -> Option<bool> {
        let in_front = || self.user.app().map(|app| is_terminal_by_name(&app));
        on.map(is_terminal).or_else(in_front)
    }

    /// Everything down now: by the lines planned before this one, by the lines
    /// that ran, and by the user as the client reports it. The client's report
    /// can miss a key after a reconnect and the lines' own after a pause, so
    /// a key in either counts.
    fn down(&self, planned: &BTreeSet<Hold>) -> Held {
        let windows_keys = self.settings.platform == Platform::Windows;
        let reported: Vec<String> = match self.user.reported_held() {
            Some(names) => names.iter().map(|name| reported_name(name, windows_keys)).collect(),
            None => MODIFIER_KEYS.iter().map(|&key| key.to_owned()).collect(),
        };
        let of_lines = self.keyboard.held();
        let of_lines = planned.iter().chain(&of_lines).map(|hold| hold.name());
        of_lines.chain(reported.iter().map(String::as_str)).collect()
    }

    /// Return alone or with Shift, where it is known what that does: see
    /// `return_may_send`.
    fn is_plain(&self, cmd: &Command, held: &Held, elements: &[Arc<Element>]) -> bool {
        let is_known = self.settings.platform == Platform::Macos || in_a_quiet_app(elements);
        is_known && held.with_line(cmd).iter().all(|key| key == "return" || key == "shift")
    }

    /// The question, with what the window shows where the button of a payment says too little.
    async fn to_ask(&self, cmd: &Command, verdict: &Verdict, then: &Then) -> Ask {
        let ask = self.question(cmd, verdict, &[], then);
        let is_known = |payment: &Payment| payment.amount.is_some() && payment.to.is_some();
        if !then.can_look || ask.payment.as_ref().is_none_or(is_known) {
            return ask;
        }
        let listed = self.user.in_front().await.unwrap_or_default();
        self.question(cmd, verdict, &listed, then)
    }

    /// What only the window shows can be another sum by the time they say yes, or another shop, and then
    /// they have to hear of that first. At the button itself somebody looks once more in any case.
    /// `None`: nobody can see it now.
    async fn costs_so_still(&self, ask: &Ask) -> Option<bool> {
        let Some((on, then)) = ask.on.as_deref().zip(ask.payment.as_ref()) else {
            return Some(true);
        };
        let is_it =
            |paid: &Payment| paid.amount == then.amount && is_the_same_shop(paid.to.as_deref(), then.to.as_deref());
        let own = paid_by(on, &[]);
        if is_it(&own) {
            return Some(true);
        }
        let listed = self.user.in_front().await.unwrap_or_default();
        match listed.iter().find(|it| is_still(on, it)) {
            Some(now) => Some(is_it(&paid_by(now, &listed))),
            // With another window in front nobody sees what it costs by now, unless it says so
            // itself. It can be pressed all the same: one beside that window stays where it was.
            None => (then.amount == own.amount).then_some(true),
        }
    }

    /// `listed`: what the window in front shows, when somebody has looked there.
    fn question(&self, cmd: &Command, verdict: &Verdict, listed: &[Element], then: &Then) -> Ask {
        let (does, on, asked) = (verdict.does.as_ref(), verdict.target.as_deref(), self.user.asked_for());
        let (held, app) = (self.down(&BTreeSet::new()), self.user.app());
        let costs = self.costs(cmd, &asked, does, on, &held);
        let way = self.way(&asked);
        let is_told = match costs {
            // Whatever they chose for the rest.
            true => self.settings.may.pays && asked.pays(),
            false => way.only_tells(),
        };
        let signs_in = self.settings.may.signs_in && way == Asks::AtOnce;
        let is_a_password = || !signs_in && password(cmd, on).is_some();
        let is_kept = self.asks_to_send(cmd, &asked, does, on, &held) || is_a_password();
        let keeps_moving = then.moved > MAY_MOVE || !then.can_look;
        let by_itself = is_told && !is_kept && !verdict.needs_yes && !asked.waits_for(does) && !keeps_moving;
        let tongue = asked.tongue();
        let texts = tongue.texts();
        let is_command = |line: &String| on.is_some_and(is_terminal) || self.rules.text_rules(line).is_some();
        let runs = self.keyboard.run_by(cmd, &held).filter(is_command);
        let line = question::Line {
            cmd,
            on,
            does,
            costs,
            runs: runs.as_deref(),
            held: &held,
            platform: self.settings.platform,
            app: app.as_deref(),
            listed,
            texts,
        };
        let asks = &texts.asks;
        let words = line.in_words();
        let words = if by_itself { words } else { asks.asked(&words) };
        let words = match asked.pressed().filter(|_| costs) {
            Some(pressed) => texts.writing.sentences(&question::may_be_paid(pressed, texts), &words),
            None => words,
        };
        let says = |words: String| match asked.program() {
            Some(name) => texts.orders.who_said(&words, name),
            None => words,
        };
        let pays = texts.writing.quoted(tongue.to_say().pays);
        let pays_again = costs.then(|| says(asks.pay_again(&pays, &words)));
        let payment = || {
            let paid = on.map(|on| paid_by(on, listed)).unwrap_or_default();
            let what = question::beside_the_sum(paid.amount.as_deref(), then.sum.as_deref(), asked.program(), texts);
            Payment { what, ..paid }
        };
        let waits_for_money = costs && !by_itself;
        Ask {
            summary: says(if waits_for_money {
                asks.pay_first(&pays, &words)
            } else {
                words
            }),
            reason: verdict.reason.clone(),
            held: self.keyboard.held(),
            by_itself,
            pays: pays_again,
            told_in: tongue,
            payment: costs.then(payment),
            does: does.filter(|_| runs.is_none()).cloned().unwrap_or_default(),
            on: verdict.target.clone(),
        }
    }
}

/// What they said yes to, or let go, when it is not sure any more that it is that.
struct Then {
    /// Of a payment, when it was known.
    sum: Option<String>,
    /// See [`Verdict::moved`].
    moved: u32,
    /// Else nobody saw what the window shows when it was time to press. One that is slow would show them the same sum
    /// again and again.
    can_look: bool,
}

/// What the line types where a password goes.
fn password<'a>(cmd: &'a Command, on: Option<&Element>) -> Option<&'a str> {
    cmd.typed().filter(|_| on.is_some_and(is_password))
}

/// One of the mouse. What is under it also fires where that is let go.
fn uses_a_button(cmd: &Command) -> bool {
    let is_held = |hold: &Hold| matches!(hold, Hold::Mouse(_));
    match &cmd.verb {
        Verb::Click { .. } | Verb::Double(_) | Verb::Drag { .. } => true,
        Verb::Hold(hold) | Verb::Release(Some(hold)) => is_held(hold),
        _ => false,
    }
}

/// A threshold that is not a number is no reason to let anything through.
fn below(score: f64, threshold: f64) -> bool {
    score < threshold
}

#[cfg(test)]
mod replay;

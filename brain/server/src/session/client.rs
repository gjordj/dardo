//! The app at the other end: the lines it runs and the questions it answers.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::future::pending;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use dardo_gate::{Effect, Effects, Keyboard, Matter, Question, Reply, is_still};
use dardo_instant::Last;
use dardo_kernel::SessionClock;
use dardo_kernel::job::{unless, wait_until};
use dardo_kernel::shared::Shared;
use dardo_lines::Element;
use dardo_live::{NOT_UNDERSTOOD, PAST_LASTS, THEIRS_LASTS};
use dardo_planner::LineId;
use dardo_protocol::brain::{
    AxResult, CommandResult, CommandResults, ConfirmReply, DrawEvent, DrawKind, Speaker, Unread,
};
use dardo_protocol::{AxPlace, AxQuery, Commands, ConfirmRequest, Label, Payment, Watch, WireCommand, ev};
use dardo_text::tongue::Tongue;
use serde_json::Value;
use tokio::sync::Notify;
use tokio::time::{Instant, sleep, timeout};

use super::app_asks::AppQuestions;
use super::paying::Paying;
use super::reported::{Reported, name};
use super::sent::Sent;
use super::told_in::ToldIn;
use super::waiting::Waiting;
use super::wire::Wire;

const RUNS_WITHIN: Duration = Duration::from_secs(30);
/// How long the user may think about a line. No answer is a no. Money has no such end:
/// whoever looks for their card needs longer, and comes back to it.
const CONFIRMS_WITHIN: Duration = Duration::from_secs(60);
/// The app counts that, and stands still while they talk. When it says nothing so much
/// later either, it is gone.
const ANSWERS_LATER: Duration = Duration::from_secs(60);
pub const LISTS_WITHIN: Duration = Duration::from_secs(2);
/// Of one element only. A line waits for it.
pub const TELLS_WITHIN: Duration = Duration::from_millis(300);
/// Of a tab that is watched. The app may have to show it first, to take hold of it.
const WATCHES_WITHIN: Duration = Duration::from_secs(4);
/// How often somebody looks whether what they are to pay with is still there.
const LOOKS_EVERY: Duration = Duration::from_secs(3);
/// Once it was seen that they have done what only they can, they may begin to say so for so long.
const SAY_SO_WITHIN: Duration = Duration::from_secs(2);
/// A message that goes out by their yes to a list waits for so long, at most, to know what they say.
const HEARS_THEM_OUT: Duration = Duration::from_secs(4);

pub struct Client {
    pub wire: Rc<Wire>,
    pub reported: Reported,
    pub app_questions: AppQuestions,
    /// What the lines hold down there.
    pub keyboard: Rc<Keyboard>,
    /// For "again", "a bit more" and "close it", whoever did it.
    pub last: RefCell<Option<Last>>,
    /// When the keys are where the last line put them, at the earliest.
    pub settles: Cell<f64>,
    pub tongue: ToldIn,
    /// How many lines began so far. The next one has the next number.
    lines: Cell<LineId>,
    questions: Cell<u64>,
    results: Waiting<CommandResult>,
    confirms: Waiting<Reply>,
    /// The line that waits for the user goes by itself.
    announced: Cell<bool>,
    matter: Cell<Matter>,
    /// What the line that waits would do, if anybody knows.
    does: RefCell<Effects>,
    /// The same question in other words, for who says yes and not to what.
    again: RefCell<Option<Again>>,
    /// Whoever has said nothing to it by then says no, as the app counts it.
    until: Cell<Option<Instant>>,
    /// The words of their no to the last one.
    no: RefCell<Option<String>>,
    /// What only they could do, and when it was seen that they had.
    done: RefCell<Option<(Question, Instant)>>,
    /// For their ears: whether one waited when they began to talk.
    asked: Arc<AtomicBool>,
    talk: Cell<Talks>,
    /// It is known what they said.
    understood: Notify,
    /// To a program in a terminal.
    sent: Sent,
    found: Waiting<AxResult>,
}

/// What they are saying, in the open conversation or with the talk keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Talks {
    /// Nothing, or it is known what.
    #[default]
    No,
    Yes,
    /// They have finished since then. The words can come later, or never when it was a noise.
    Silent(Instant),
}

/// Money that goes out by what they are asked.
#[derive(Default)]
pub struct Money {
    /// What they are asked once they said yes, and not that it pays.
    pub again: String,
    pub payment: Payment,
    /// For an app that shows what comes of it.
    pub paying: Option<Rc<Paying>>,
}

/// What they are asked.
struct Asks {
    line: Option<LineId>,
    summary: String,
    /// The language of `summary` and `again`.
    told_in: Tongue,
    /// The app says yes for them, unless they say something while it counts down.
    by_itself: bool,
    matter: Matter,
    does: Effects,
    /// What they are asked once they said yes, and not to what.
    again: Option<String>,
    /// The time that they have, unless it is about money.
    within: Duration,
    payment: Option<Payment>,
    paying: Option<Rc<Paying>>,
}

struct Again {
    request: ConfirmRequest,
    /// It waits until then.
    until: Instant,
}

impl Client {
    /// `tongue`: see [`Config::tongue`](dardo_kernel::Config::tongue).
    pub fn new(wire: Rc<Wire>, asked: Arc<AtomicBool>, tongue: Shared<Tongue>) -> Client {
        Client {
            wire,
            reported: Reported::default(),
            app_questions: AppQuestions::default(),
            keyboard: Rc::default(),
            last: RefCell::default(),
            settles: Cell::default(),
            tongue: ToldIn::new(tongue),
            lines: Cell::default(),
            questions: Cell::default(),
            results: Waiting::default(),
            confirms: Waiting::default(),
            announced: Cell::default(),
            matter: Cell::default(),
            does: RefCell::default(),
            again: RefCell::default(),
            until: Cell::default(),
            no: RefCell::default(),
            done: RefCell::default(),
            asked,
            talk: Cell::default(),
            understood: Notify::new(),
            sent: Sent::default(),
            found: Waiting::default(),
        }
    }

    /// The agent did or showed something, which the next words can be about.
    pub fn did(&self, last: Last) {
        let before = self.last.take();
        self.last.replace(Some(last.after(before)));
    }

    /// Whether that is all about what stays until they close it, which has no
    /// name. It is gone, and no words are about it.
    pub fn closed(&self, event: &DrawEvent) -> bool {
        let has_no_name = event.ids.iter().flatten().next().is_none();
        let goes = match event.kind {
            DrawKind::Cleared => true,
            DrawKind::Dismissed => has_no_name,
            _ => false,
        };
        let open = self.last.borrow_mut().take_if(|last| goes && last.is_open());
        open.is_some() && has_no_name
    }

    /// Nothing acts now. The app lets go of every key when it hears so.
    pub fn rest(&self, label: Label) {
        self.keyboard.restore_held(BTreeSet::new());
        self.wire.show(label);
    }

    pub fn ran(&self, CommandResults { results }: CommandResults) {
        for result in results {
            if is_observed(&result, "unread") {
                self.sent.one_more();
            }
            self.results.answer(&result.cmd_id.clone(), result);
        }
    }

    pub fn confirmed(&self, ConfirmReply { confirm_id, approved }: ConfirmReply) {
        // Their silence is a no, too, and not one that they said.
        let is_in_time = self.until.get().is_some_and(|until| Instant::now() < until);
        self.no.replace((!approved && is_in_time).then(|| "no".into()));
        self.confirms.answer(&confirm_id, approved.into());
    }

    /// What they said to the last question, when that was a no. A click on it says as much as the
    /// word. `None`: they did not say anything.
    pub fn said_no(&self) -> Option<String> {
        self.no.take()
    }

    /// A line that waits for the user, until they have answered.
    pub fn question(&self) -> Option<Question> {
        let name = self.confirms.open()?;
        Some(Question {
            name,
            by_itself: self.announced.get(),
            matter: self.matter.get(),
            does: self.does.borrow().clone(),
            tongue: self.tongue.now(),
        })
    }

    /// What only they could do, when it was seen a moment ago that they had: they may be saying
    /// so just now.
    pub fn just_done(&self) -> Option<Question> {
        let done = self.done.borrow();
        let (question, at) = done.as_ref()?;
        (at.elapsed() < SAY_SO_WITHIN).then(|| question.clone())
    }

    /// The user begins to talk. What they say can be the answer to a line that
    /// waits for them now, and to no later one.
    pub fn begins(&self) -> Option<Question> {
        self.talk.set(Talks::Yes);
        let question = self.question().or_else(|| self.just_done());
        self.asked.store(question.is_some(), Ordering::Relaxed);
        question
    }

    /// They have finished, and nobody has said yet what it was.
    pub fn falls_silent(&self) {
        if self.talk.get() == Talks::Yes {
            self.talk.set(Talks::Silent(Instant::now()));
        }
    }

    /// Whoever has to know what they said does, or it was nothing.
    pub fn is_understood(&self) {
        self.talk.set(Talks::No);
        self.understood.notify_waiters();
    }

    /// The conversation is through with all that they said. They can be saying more by now.
    pub fn is_through(&self) {
        if self.talk.get() != Talks::Yes {
            self.is_understood();
        }
    }

    /// Ends when it is known what they are saying, and does not wait for long. `None`: they say
    /// nothing.
    pub fn they_talk(&self) -> Option<impl Future<Output = ()>> {
        let within = match self.talk.get() {
            Talks::No => return None,
            Talks::Yes => HEARS_THEM_OUT,
            Talks::Silent(since) => HEARS_THEM_OUT.checked_sub(since.elapsed())?,
        };
        let is_known = move || (self.talk.get() == Talks::No).then_some(());
        Some(async move {
            // Then it goes on without that.
            let _ = timeout(within, wait_until(&self.understood, is_known)).await;
        })
    }

    /// Whether they said that to a line that waits for them. `seen`: the one
    /// that was there when they began.
    pub fn hears(&self, words: &str, seen: Option<&Question>) -> bool {
        let question = self.question();
        let reply = question.as_ref().and_then(|question| question.reply(words, seen));
        match question.zip(reply) {
            Some((question, reply)) => {
                self.no.replace((reply == Reply::No).then(|| words.into()));
                self.confirms.answer(&question.name, reply);
                true
            }
            // They clicked on it, too, only say thanks, or do not say to what they say yes.
            None => {
                let still_waits = self.question().filter(|now| seen.is_some_and(|seen| seen.is_same(now)));
                if still_waits.is_some_and(|now| now.says_too_little(words)) {
                    self.asks_again();
                }
                seen.is_some_and(|seen| seen.stays_or_goes(words))
            }
        }
    }

    /// They said this, and it may be to something else than what waits for them.
    pub fn overhears(&self, words: &str) {
        let is_to_it = |question: Question| question.stays_or_goes(words);
        if !self.question().is_some_and(is_to_it) {
            self.talks_on();
        }
    }

    /// A few words for the user, and what they say then can be to these.
    pub fn says(&self, text: impl Into<String>) {
        self.wire.say(text);
        self.talks_on();
    }

    /// They said or heard something else since they were asked, and a yes may be to that.
    pub fn talks_on(&self) {
        if let Matter::Messages { .. } = self.matter.get() {
            self.matter.set(Matter::Messages { talked_since: true });
        }
    }

    /// It still waits. Of money they hear once what to say, and of messages each time that
    /// they said yes to something else, or so it seems: a yes is to them now.
    fn asks_again(&self) {
        let Some(mut again) = self.again.take() else {
            return;
        };
        if self.matter.get() == Matter::Money {
            return self.wire.tell(ev::CONFIRM_REQUEST, &again.request);
        }
        let left = again.until.saturating_duration_since(Instant::now());
        again.request.countdown_s = left.as_secs_f64();
        self.wire.tell(ev::CONFIRM_REQUEST, &again.request);
        self.matter.set(Matter::Messages { talked_since: false });
        self.again.replace(Some(again));
    }

    /// Nobody will ever know what they said with the talk keys, and that is no
    /// yes.
    pub fn misheard(&self) {
        self.misses_it();
        self.is_understood();
    }

    /// The same, while what they said before that is still read. That can be about whatever waits.
    pub fn misses_it(&self) {
        self.hears(NOT_UNDERSTOOD, None);
        self.wire.talks(Speaker::User, false);
        self.falls_silent();
    }

    pub fn listed(&self, result: AxResult) {
        self.found.answer(&result.query_id.clone(), result);
    }

    pub fn begin_line(&self) -> LineId {
        self.lines.set(self.lines.get() + 1);
        self.last_line()
    }

    pub fn last_line(&self) -> LineId {
        self.lines.get()
    }

    /// Have the app run a line. It is on its way when this returns; the
    /// answer is what the app says about it, or why it did not run.
    pub fn run(&self, cmd: WireCommand) -> impl Future<Output = Result<CommandResult, String>> {
        let answer = self.results.listen(&cmd.cmd_id);
        self.wire.tell(ev::COMMANDS, &Commands { cmds: vec![cmd] });
        async move {
            match answer.within(RUNS_WITHIN).await {
                Some(result) if result.ok => Ok(result),
                Some(CommandResult { error: Some(why), .. }) if !why.is_empty() => Err(why),
                _ => Err("no acknowledgement".into()),
            }
        }
    }

    /// What the user says to a line, or to something else that needs their yes.
    /// `by_itself`: the app says yes for them, unless they say something while it
    /// counts down.
    pub async fn confirm(&self, line: Option<LineId>, summary: String, by_itself: bool) -> Reply {
        let summary = (summary, self.tongue.now());
        self.asks(line, summary, by_itself, None, Effects::new(), pending())
            .await
    }

    /// The same. A question about `money` waits until they answer, or until what it is
    /// about is `gone`. `does`: what the line does, if anybody knows. `told_in`: the language
    /// of `summary`, which need not be the one that they talk in by now.
    pub async fn asks(
        &self,
        line: Option<LineId>,
        (summary, told_in): (String, Tongue),
        by_itself: bool,
        money: Option<Money>,
        does: Effects,
        gone: impl Future<Output = ()>,
    ) -> Reply {
        let matter = money.as_ref().map_or(Matter::Line, |_| Matter::Money);
        let (again, payment, paying) = match money {
            Some(Money { again, payment, paying }) => (Some(again), Some(payment), paying),
            None => (None, None, None),
        };
        let asks = Asks {
            line,
            summary,
            told_in,
            by_itself,
            matter,
            does,
            again: again.filter(|_| !by_itself),
            within: CONFIRMS_WITHIN,
            payment,
            paying,
        };
        self.waits_for(asks, gone).await
    }

    /// What they say to several messages at once, which they see on a list. They may be
    /// away when it is there, and it waits for them as long as a conversation does. `again`:
    /// what they are asked when they talked of something else, and say yes.
    pub async fn agrees(&self, summary: String, again: String) -> Reply {
        let asks = Asks {
            line: None,
            summary,
            told_in: self.tongue.now(),
            by_itself: false,
            matter: Matter::Messages { talked_since: false },
            does: [Effect::Sends].into(),
            again: Some(again),
            within: PAST_LASTS,
            payment: None,
            paying: None,
        };
        self.waits_for(asks, pending()).await
    }

    /// `what` only they can do, and nobody is asked anything. A yes says that they have done it,
    /// and so does it when `done` ends: then that can be seen.
    pub async fn leaves_to_them(&self, what: String, done: impl Future<Output = ()>) -> Reply {
        let done = async {
            done.await;
            self.done
                .replace(self.question().map(|question| (question, Instant::now())));
        };
        let asks = Asks {
            line: None,
            summary: what,
            told_in: self.tongue.now(),
            by_itself: false,
            matter: Matter::Theirs,
            does: Effects::new(),
            again: None,
            within: THEIRS_LASTS,
            payment: None,
            paying: None,
        };
        match self.waits_for(asks, done).await {
            Reply::Gone => Reply::Yes,
            reply => reply,
        }
    }

    /// `gone`: what it is about is, and nobody has to answer. Only money and what they do
    /// themselves can be.
    async fn waits_for(&self, asks: Asks, gone: impl Future<Output = ()>) -> Reply {
        let Asks {
            line,
            summary,
            told_in,
            by_itself,
            matter,
            does,
            again,
            within,
            payment,
            paying,
        } = asks;
        let id = self.next_question("ask");
        let answer = self.confirms.listen(&id);
        self.announced.set(by_itself);
        self.matter.set(matter);
        self.until.set(Some(Instant::now() + within));
        let names = Effect::names(&does);
        self.does.replace(does);
        self.wire.show(Label::Asking);
        let is_money = matter == Matter::Money;
        let request = ConfirmRequest {
            confirm_id: id,
            cmd_id: line.map(name),
            summary,
            language: Some(told_in.texts().writing.code.into()),
            countdown_s: within.as_secs_f64(),
            by_itself: by_itself.then_some(true),
            pays: is_money.then_some(true),
            payment,
            theirs: (matter == Matter::Theirs).then_some(true),
            does: Some(names).filter(|names| !names.is_empty()),
        };
        if let Some(paying) = &paying {
            paying.asks(&request.confirm_id, told_in);
        }
        self.wire.tell(ev::CONFIRM_REQUEST, &request);
        self.again.replace(again.map(|summary| Again {
            request: ConfirmRequest { summary, ..request },
            until: Instant::now() + within,
        }));
        let reply = match matter {
            Matter::Money if !by_itself => unless(gone, answer.comes()).await.unwrap_or(Some(Reply::Gone)),
            // The app counts nothing of this.
            Matter::Theirs => unless(gone, answer.within(within)).await.unwrap_or(Some(Reply::Gone)),
            _ => answer.within(within + ANSWERS_LATER).await,
        };
        self.again.take();
        let reply = reply.unwrap_or(Reply::Nothing);
        // Before the label, which says of any other question only that it is answered.
        if let Some(paying) = paying {
            paying.hears(&reply);
        }
        self.wire.show(Label::Working);
        reply
    }

    /// What accessibility lists now, in frame pixels. `None`: no answer in that
    /// time.
    pub async fn elements(&self, within: Duration) -> Option<Vec<Element>> {
        self.list(AxQuery::default(), within).await
    }

    /// Of that only the window in front and what is open over it: a list that is
    /// there sooner.
    pub async fn in_front(&self, within: Duration) -> Option<Vec<Element>> {
        let query = AxQuery {
            front: Some(true),
            ..AxQuery::default()
        };
        self.whole(query, within).await
    }

    /// What a click there would press, of an app that can `ax.at`.
    pub async fn under(&self, at: AxPlace) -> Option<Element> {
        let query = AxQuery {
            at: Some(at),
            ..AxQuery::default()
        };
        self.list(query, TELLS_WITHIN).await?.pop()
    }

    /// What is in the closed menus there, also what is dim, of an app that can
    /// `ax.menus`.
    pub async fn commands(&self, within: Duration) -> Option<Vec<Element>> {
        let query = AxQuery {
            menus: Some(true),
            ..AxQuery::default()
        };
        self.whole(query, within).await
    }

    /// The one of them at the end of this way.
    pub async fn command(&self, way: String) -> Option<Element> {
        let query = AxQuery {
            chooses: Some(way),
            ..AxQuery::default()
        };
        self.list(query, TELLS_WITHIN).await?.pop()
    }

    /// Ends once `on` is no longer there, of an app that can `ax.kept`: `at` that place, or
    /// where the keys are. What nobody ever found there does not go away either.
    pub async fn leaves(&self, on: &Element, at: Option<AxPlace>) {
        let (mut was_there, mut is_there) = (false, false);
        loop {
            let before = is_there;
            is_there = before && self.is_kept().await || self.keeps(on, at).await;
            // Twice in a row: a page that draws itself anew has it back in a moment.
            if was_there && !before && !is_there {
                return;
            }
            was_there |= is_there;
            sleep(LOOKS_EVERY).await;
        }
    }

    /// Whether it is there. The app keeps hold of what it found, wherever that goes.
    async fn keeps(&self, on: &Element, at: Option<AxPlace>) -> bool {
        let query = AxQuery {
            at,
            focus: at.is_none().then_some(true),
            keeps: Some(true),
            ..AxQuery::default()
        };
        let found = self.list(query, TELLS_WITHIN).await.and_then(|mut found| found.pop());
        found.is_some_and(|now| is_still(on, &now))
    }

    /// Whether that still exists, also behind a window or in another tab. An app that is
    /// busy says nothing, and has it still as far as anybody knows.
    async fn is_kept(&self) -> bool {
        let query = AxQuery {
            kept: Some(true),
            ..AxQuery::default()
        };
        let kept = self.list(query, TELLS_WITHIN).await;
        kept.is_none_or(|kept| !kept.is_empty())
    }

    /// Whether `open` would bring an app by that name, of an app that can
    /// `ax.app`.
    pub async fn has_app(&self, name: &str) -> bool {
        let query = AxQuery {
            opens: Some(name.into()),
            ..AxQuery::default()
        };
        let found = self.list(query, TELLS_WITHIN).await;
        found.is_some_and(|found| !found.is_empty())
    }

    /// What has the keys once they are where the last line put them, of an app
    /// that can `ax.focus`.
    pub async fn focused(&self, clock: SessionClock, within: Duration) -> Option<Element> {
        let settles_in = self.settles.get() - clock.now();
        sleep(Duration::from_secs_f64(settles_in.max(0.0))).await;
        let query = AxQuery {
            focus: Some(true),
            ..AxQuery::default()
        };
        self.list(query, within).await?.pop()
    }

    /// Why the text that a line sent last to a program in a terminal was not
    /// read. `None`: it was, or nobody can say. It is told once.
    pub async fn unread(&self) -> Option<Unread> {
        self.sent.why_unread(|| self.what_was_sent()).await
    }

    /// Waits until a text that was in the queue of such a program has been read.
    pub async fn is_read_at_last(&self) {
        self.sent.is_read_at_last(|| self.what_was_sent()).await;
    }

    /// How a tab of a terminal stands that somebody watches, of an app that can
    /// `ax.watch`.
    pub async fn watch(&self, watch: Watch) -> Option<AxResult> {
        self.ask(watched(watch), WATCHES_WITHIN).await
    }

    /// The app lets go of it.
    pub fn watches_no_more(&self, id: &str) {
        let query = AxQuery {
            query_id: self.next_question("ax"),
            ..watched(Watch {
                id: id.into(),
                ends: Some(true),
                ..Watch::default()
            })
        };
        self.wire.tell(ev::AX_QUERY, &query);
    }

    async fn what_was_sent(&self) -> Option<AxResult> {
        let query = AxQuery {
            unread: Some(true),
            ..AxQuery::default()
        };
        self.ask(query, TELLS_WITHIN).await
    }

    /// `None` also when there is more than the app lists: whoever looks for the only
    /// one of a name has to know all of them.
    async fn whole(&self, query: AxQuery, limit: Duration) -> Option<Vec<Element>> {
        let found = self.ask(query, limit).await;
        found.filter(|found| found.truncated != Some(true)).map(read)
    }

    async fn list(&self, query: AxQuery, limit: Duration) -> Option<Vec<Element>> {
        self.ask(query, limit).await.map(read)
    }

    async fn ask(&self, query: AxQuery, limit: Duration) -> Option<AxResult> {
        let query_id = self.next_question("ax");
        let answer = self.found.listen(&query_id);
        self.wire.tell(ev::AX_QUERY, &AxQuery { query_id, ..query });
        answer.within(limit).await
    }

    fn next_question(&self, kind: &str) -> String {
        self.questions.set(self.questions.get() + 1);
        format!("{kind}_{}", self.questions.get())
    }
}

fn watched(watch: Watch) -> AxQuery {
    AxQuery {
        watch: Some(watch),
        ..AxQuery::default()
    }
}

fn read(found: AxResult) -> Vec<Element> {
    found.elements.into_iter().filter_map(Element::read).collect()
}

/// What the app saw while it ran a line.
pub fn observed<'a>(result: &'a CommandResult, what: &str) -> Option<&'a Value> {
    result.observed.as_ref()?.get(what)
}

pub fn is_observed(result: &CommandResult, what: &str) -> bool {
    observed(result, what).is_some_and(|it| *it == true)
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;
    use futures_util::future::{LocalBoxFuture, join};
    use serde_json::{Value, json};
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    use super::*;
    use crate::session::testing::event;
    use dardo_kernel::connection::Message;
    use dardo_lines::testing::element;

    const ANSWERS_WITHIN: Duration = CONFIRMS_WITHIN.saturating_add(ANSWERS_LATER);

    fn client() -> (Client, UnboundedReceiver<Message>) {
        told_in(&Shared::default())
    }

    /// `tongue`: where the app says it.
    fn told_in(tongue: &Shared<Tongue>) -> (Client, UnboundedReceiver<Message>) {
        let (out, app) = unbounded_channel();
        let wire = Wire::new("s".into(), SessionClock::start(), out);
        (Client::new(Rc::new(wire), Arc::default(), tongue.clone()), app)
    }

    fn next(app: &mut UnboundedReceiver<Message>) -> (String, Value) {
        event(app.try_recv().unwrap())
    }

    fn event_of(app: &mut UnboundedReceiver<Message>, kind: &str) -> Value {
        loop {
            let (event, data) = next(app);
            if event == kind {
                return data;
            }
        }
    }

    fn money(again: &str) -> Option<Money> {
        Some(Money {
            again: again.into(),
            ..Money::default()
        })
    }

    fn line(id: LineId) -> WireCommand {
        serde_json::from_value(json!({"cmd_id": name(id), "line": "press tab"})).unwrap()
    }

    fn results(results: Value) -> CommandResults {
        serde_json::from_value(json!({ "results": results })).unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn a_line_ends_with_what_the_app_says_about_it() {
        let (client, mut app) = client();
        assert_eq!(
            (client.begin_line(), client.begin_line(), client.last_line()),
            (1, 2, 2)
        );
        let done = client.run(line(2));
        let (event, data) = next(&mut app);
        assert_eq!(
            (event.as_str(), &data["cmds"][0]["line"]),
            ("computer.commands", &json!("press tab"))
        );
        client.ran(results(json!([
            {"cmd_id": name(1), "ok": false, "at": 1.0},
            {"cmd_id": name(2), "ok": true, "at": 2.0},
        ])));
        assert_eq!(done.await.unwrap().at, 2.0);
        for (answer, why) in [
            (
                json!([{"cmd_id": name(2), "ok": false, "at": 1.0, "error": "stale_target"}]),
                "stale_target",
            ),
            (
                json!([{"cmd_id": name(2), "ok": false, "at": 1.0, "error": ""}]),
                "no acknowledgement",
            ),
            (json!([]), "no acknowledgement"),
        ] {
            let done = client.run(line(2));
            client.ran(results(answer));
            assert_eq!(done.await, Err(why.into()));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_yes_is_a_yes() {
        let (client, mut app) = client();
        for approved in [true, false] {
            let (answer, ()) = join(client.confirm(Some(7), "press cmd+q".into(), false), async {
                assert_eq!(next(&mut app).1["label"], "Waiting for you");
                let (event, request) = next(&mut app);
                assert_eq!(
                    (event.as_str(), &request["summary"]),
                    ("confirm.request", &json!("press cmd+q"))
                );
                assert_eq!(
                    (&request["cmd_id"], &request["countdown_s"]),
                    (&json!(name(7)), &json!(60.0))
                );
                let confirm_id = request["confirm_id"].as_str().unwrap().into();
                client.confirmed(ConfirmReply { confirm_id, approved });
            })
            .await;
            assert_eq!(answer, approved.into());
            assert_eq!(next(&mut app).1["label"], "Working");
        }
        // Also when it goes by itself: then it is the app that says yes.
        for by_itself in [false, true] {
            let start = Instant::now();
            assert_eq!(
                client.confirm(Some(8), "press cmd+q".into(), by_itself).await,
                Reply::Nothing
            );
            assert_eq!(start.elapsed(), ANSWERS_WITHIN);
            let asked = event_of(&mut app, "confirm.request");
            assert_eq!(asked.get("by_itself"), by_itself.then_some(&json!(true)));
        }
    }

    /// Nobody hears it who is at lunch, and they answer when they are back.
    #[tokio::test(start_paused = true)]
    async fn a_list_of_messages_waits_as_long_as_a_conversation_does() {
        let (client, mut app) = client();
        let again = "The 4 messages still wait. Shall I send them?";
        let asks = || client.agrees("4 messages. Shall I send them?".into(), again.into());
        let (reply, ()) = join(asks(), async {
            let asked = event_of(&mut app, "confirm.request");
            assert_eq!(asked["countdown_s"], json!(1800.0));
            assert_eq!((asked.get("by_itself"), asked.get("pays")), (None, None));
            sleep(PAST_LASTS - Duration::from_secs(1)).await;
            assert!(client.hears("Sí, envíalos.", client.question().as_ref()));
        })
        .await;
        assert_eq!(reply, Reply::Yes);
        let start = Instant::now();
        assert_eq!(asks().await, Reply::Nothing);
        assert_eq!(start.elapsed(), PAST_LASTS + ANSWERS_LATER);
    }

    /// They were told the time meanwhile, and say "OK" to that.
    #[tokio::test(start_paused = true)]
    async fn a_yes_after_something_else_sends_no_list() {
        let (client, mut app) = client();
        let again = "The 4 messages still wait. Shall I send them?";
        let asks = client.agrees("4 messages. Shall I send them?".into(), again.into());
        let says = |words: &str| client.hears(words, client.question().as_ref());
        let (reply, ()) = join(asks, async {
            let first = event_of(&mut app, "confirm.request");
            for words in ["what time is it", "delete them"] {
                assert!(!says(words), "{words}: that is for somebody else");
                sleep(Duration::from_secs(300)).await;
                client.overhears(words);
                assert!(says("ok"), "{words}: it is no request either");
                let asked = event_of(&mut app, "confirm.request");
                assert_eq!(
                    (&asked["confirm_id"], &asked["summary"]),
                    (&first["confirm_id"], &json!(again))
                );
                assert!(client.question().is_some(), "{words}: nothing went out");
            }
            // What is left of the half hour.
            client.talks_on();
            assert!(says("ok"));
            assert_eq!(event_of(&mut app, "confirm.request")["countdown_s"], json!(1200.0));
            // Thanks, and what was a yes to it already, are no other subject.
            client.overhears("thanks");
            client.overhears("ok");
            assert!(says("ok"), "that is to the question");
        })
        .await;
        assert_eq!(reply, Reply::Yes);
    }

    /// They see a wrong one among them, and want them gone.
    #[tokio::test(start_paused = true)]
    async fn a_word_for_something_else_sends_no_list() {
        const YES: &str = "Envíalos y no me preguntes más.";
        let (client, _app) = client();
        let asks = client.agrees("3 messages. Shall I send them?".into(), "Still?".into());
        let says = |words: &str| client.hears(words, client.question().as_ref());
        let (reply, ()) = join(asks, async {
            for words in [
                "Bórralos.",
                "Bórralos y no me preguntes más.",
                "Delete them, and don't ask me again.",
            ] {
                assert!(!says(words), "{words}: that is for the model");
                assert!(client.question().is_some(), "{words}: nothing went out");
            }
            assert!(says(YES));
        })
        .await;
        assert_eq!(reply, Reply::YesToAll(YES.into()));
    }

    /// An app that reads their answer itself has to know it.
    #[tokio::test(start_paused = true)]
    async fn the_app_is_told_what_it_does_when_anybody_knows() {
        use Effect::{Deletes, Sends, SignsIn};
        let (client, mut app) = client();
        for (does, told) in [
            (&[Deletes][..], Some(json!(["deletes"]))),
            (&[SignsIn, Sends], Some(json!(["sends", "signs in"]))),
            (&[], None),
        ] {
            let does = does.iter().copied().collect();
            let says = ("press return".into(), Tongue::ENGLISH);
            let asks = client.asks(Some(7), says, false, None, does, pending());
            assert_eq!(asks.await, Reply::Nothing);
            assert_eq!(event_of(&mut app, "confirm.request").get("does"), told.as_ref());
        }
        // Also when they are asked again.
        let asks = client.agrees("3 messages. Shall I send them?".into(), "Still?".into());
        let (_, ()) = join(asks, async {
            client.talks_on();
            assert!(client.hears("ok", client.question().as_ref()));
            for summary in ["3 messages. Shall I send them?", "Still?"] {
                let asked = event_of(&mut app, "confirm.request");
                assert_eq!(
                    (&asked["summary"], &asked["does"]),
                    (&json!(summary), &json!(["sends"]))
                );
            }
        })
        .await;
    }

    /// Whoever says what they want is not asked twice.
    #[tokio::test(start_paused = true)]
    async fn a_yes_that_says_what_it_sends_needs_no_second_question() {
        for (words, goes) in [("Sí, envíalos.", Reply::Yes), ("No.", Reply::No)] {
            let (client, mut app) = client();
            let asks = client.agrees(
                "Son 4 mensajes. ¿Los envío?".into(),
                "Siguen esperando. ¿Los envío?".into(),
            );
            let (reply, ()) = join(asks, async {
                event_of(&mut app, "confirm.request");
                client.talks_on();
                assert!(client.hears(words, client.question().as_ref()));
            })
            .await;
            assert_eq!(reply, goes, "{words}");
        }
    }

    /// In Spanish it is a laugh, and somebody may speak that.
    #[tokio::test(start_paused = true)]
    async fn a_ja_alone_is_a_yes_where_nobody_speaks_spanish() {
        for (tongue, is_yes) in [(Tongue::NEITHER, true), (Tongue::UNKNOWN, false)] {
            let (client, _app) = told_in(&tongue.into());
            let (answer, ()) = join(client.confirm(Some(7), "press cmd+q".into(), false), async {
                let question = client.question();
                assert_eq!(client.hears("Ja.", question.as_ref()), is_yes, "{tongue:?}");
                if !is_yes {
                    assert!(client.hears("Ja, bitte.", question.as_ref()));
                }
            })
            .await;
            assert_eq!(answer, Reply::Yes);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_yes_that_is_said_is_for_one_question() {
        let (client, _app) = client();
        assert_eq!(client.question(), None);
        assert!(!client.hears("yes", None), "nothing waits");
        let (answer, first) = join(client.confirm(Some(7), "press cmd+q".into(), false), async {
            let question = client.question();
            assert!(client.hears("yes", question.as_ref()));
            assert_eq!(client.question(), None);
            question
        })
        .await;
        assert_eq!(answer, Reply::Yes);
        for (by_itself, goes_on, other) in [
            (false, true, None),
            (true, false, Some(Reply::Else("save it first".into()))),
        ] {
            let (answer, ()) = join(client.confirm(Some(8), "press cmd+q".into(), by_itself), async {
                assert!(
                    client
                        .question()
                        .is_some_and(|question| question.by_itself == by_itself)
                );
                // They began before it was there.
                assert!(!client.hears("yes", None));
                assert!(!client.hears("thanks", None));
                for words in ["yes", "go on", "thanks"] {
                    assert!(client.hears(words, first.as_ref()), "{words}: it was to the first one");
                }
                assert_eq!(client.hears("save it first", first.as_ref()), other.is_some());
                assert_eq!(client.question().is_some(), goes_on);
            })
            .await;
            assert_eq!(answer, other.unwrap_or(Reply::Nothing));
        }
    }

    /// "Yes" pays nothing. They hear once what to say, and it goes on waiting.
    #[tokio::test(start_paused = true)]
    async fn money_waits_for_a_yes_that_says_so() {
        let (client, mut app) = client();
        let pay = |by_itself| {
            let (first, again) = ("Pay $5? Say “yes, pay”", "To pay, say “yes, pay”. Pay $5?");
            let does = Effects::new();
            let first = (first.into(), Tongue::ENGLISH);
            client.asks(Some(7), first, by_itself, money(again), does, pending())
        };
        let (answer, ()) = join(pay(false), async {
            let first = event_of(&mut app, "confirm.request");
            assert_eq!((&first["pays"], first.get("by_itself")), (&json!(true), None));
            let question = client.question();
            let seen = question.as_ref();
            assert!(!client.hears("yes", None), "they began before it was there");
            assert!(app.try_recv().is_err());
            assert!(client.hears("yes", seen));
            let again = event_of(&mut app, "confirm.request");
            assert_eq!(again["summary"], "To pay, say “yes, pay”. Pay $5?");
            assert_eq!(
                (&again["confirm_id"], &again["pays"]),
                (&first["confirm_id"], &json!(true))
            );
            for words in ["ok", "yes", "send it", "thanks"] {
                assert!(client.hears(words, seen), "{words}");
                assert!(app.try_recv().is_err(), "{words}: once is enough");
                assert_eq!(client.question(), question, "{words}: it still waits");
            }
            assert!(client.hears("yes, pay", seen));
        })
        .await;
        assert_eq!(answer, Reply::Yes);
        // It goes by itself: a yes does not stop it, and nothing is asked again.
        let (answer, ()) = join(pay(true), async {
            let told = event_of(&mut app, "confirm.request");
            assert_eq!((&told["pays"], &told["by_itself"]), (&json!(true), &json!(true)));
            let question = client.question();
            assert!(client.hears("ok", question.as_ref()));
            assert!(app.try_recv().is_err());
            assert_eq!(client.question(), question);
            assert!(client.hears("cancel", question.as_ref()));
        })
        .await;
        assert_eq!(answer, Reply::No);
        // They have all the time that they need, and an app that counts down has its own.
        let day = Duration::from_secs(86_400);
        assert!(timeout(day, pay(false)).await.is_err());
        assert_eq!(client.question(), None, "nobody waits for it any more");
        let start = Instant::now();
        assert_eq!(pay(true).await, Reply::Nothing);
        assert_eq!(start.elapsed(), ANSWERS_WITHIN);
    }

    /// Whoever shows it puts words of the same one on its buttons.
    #[tokio::test(start_paused = true)]
    async fn every_question_says_which_language_it_is_in() {
        let (client, mut app) = told_in(&Tongue::SPANISH.into());
        let mut language = |asks: LocalBoxFuture<'_, Reply>| {
            assert_eq!(asks.now_or_never(), None, "it waits");
            event_of(&mut app, ev::CONFIRM_REQUEST)["language"].clone()
        };
        let confirms = client.confirm(None, "¿Lo olvido todo?".into(), false);
        assert_eq!(language(confirms.boxed_local()), "es");
        let agrees = client.agrees("4 mensajes. ¿Los envío?".into(), "¿Los envío?".into());
        assert_eq!(language(agrees.boxed_local()), "es");
        let theirs = client.leaves_to_them("Marca la casilla".into(), pending());
        assert_eq!(language(theirs.boxed_local()), "es");
        // Of a line the gate knows it.
        for (by_itself, pays) in [(false, false), (true, false), (false, true), (true, true)] {
            let pays = pays.then(|| money("To pay, say “yes, pay”. Pay $5?")).flatten();
            let says = ("Pay $5?".into(), Tongue::ENGLISH);
            let asks = client.asks(Some(7), says, by_itself, pays, Effects::new(), pending());
            assert_eq!(language(asks.boxed_local()), "en");
        }
    }

    /// They have talked on in the other one, and its text is still that of before.
    #[tokio::test(start_paused = true)]
    async fn a_question_that_comes_once_more_is_in_the_language_that_it_was_in() {
        let (client, mut app) = told_in(&Tongue::SPANISH.into());
        let again = "Para pagar, di «sí, paga». ¿Pago 5 €?";
        let says = ("¿Pago 5 €? Di «sí, paga»".into(), Tongue::SPANISH);
        let pays = client.asks(Some(7), says, false, money(again), Effects::new(), pending());
        let agrees = client.agrees("4 mensajes. ¿Los envío?".into(), "Siguen ahí. ¿Los envío?".into());
        for asks in [agrees.boxed_local(), pays.boxed_local()] {
            let hears = |words: &str| client.hears(words, client.question().as_ref());
            let (reply, ()) = join(asks, async {
                let first = event_of(&mut app, ev::CONFIRM_REQUEST);
                client.tongue.hears("What time is it?");
                client.talks_on();
                assert!(hears("ok"));
                let again = event_of(&mut app, ev::CONFIRM_REQUEST);
                assert_eq!([&first["language"], &again["language"]], ["es"; 2]);
                assert_eq!(first["confirm_id"], again["confirm_id"]);
                assert!(hears("no"));
            })
            .await;
            assert_eq!(reply, Reply::No);
        }
    }

    /// What the app says each time that it is asked whether it is still there: `at` its
    /// place, or whether it still has it. `None`: it is busy.
    #[tokio::test(start_paused = true)]
    async fn a_payment_is_followed_until_it_is_gone() {
        const PAY: Option<&str> = Some("Pagar 41,20 €");
        const DEARER: Option<&str> = Some("Pagar 43,20 € (3:10)");
        const OTHER: Option<&str> = Some("Cancelar");
        const NOTHING: Option<&str> = Some("");
        for (says, asked, goes) in [
            // It is found once, and then the app has it still, or not any more.
            (&[PAY, PAY, PAY][..], "at kept kept kept", false),
            (&[PAY, PAY, NOTHING, NOTHING, NOTHING], "at kept kept at at", true),
            (&[PAY, NOTHING, OTHER, OTHER], "at kept at at", true),
            // A page that draws itself anew has another one there, a moment later or at once.
            (&[PAY, NOTHING, PAY, PAY], "at kept at kept kept", false),
            (&[PAY, NOTHING, NOTHING, DEARER, PAY], "at kept at at kept kept", false),
            // An app that is busy does not say that it is gone.
            (&[PAY, None, None, None, PAY], "at kept kept kept kept kept", false),
            // Something is in front of it, and nobody has found it yet.
            (&[OTHER, NOTHING, None, OTHER], "at at at at at", false),
            (&[OTHER, OTHER, PAY, NOTHING, OTHER, OTHER], "at at at kept at at", true),
        ] {
            let (client, mut app) = client();
            let was_asked = RefCell::<Vec<&str>>::default();
            let answers = async {
                let mut says = says.iter();
                loop {
                    let query = event(app.recv().await.unwrap()).1;
                    let is_at = query["at"] == json!({"x": 10, "y": 20, "frame_seq": 5});
                    assert_eq!((is_at, !is_at), (query["keeps"] == true, query["kept"] == true));
                    was_asked.borrow_mut().push(if is_at { "at" } else { "kept" });
                    let Some(says) = says.next() else { break };
                    let Some(title) = says else { continue };
                    let button = json!({"role": "AXButton", "title": title, "x": 1, "y": 2, "w": 3, "h": 4});
                    let elements = if title.is_empty() { vec![] } else { vec![button] };
                    let result = json!({"query_id": query["query_id"], "elements": elements});
                    client.listed(serde_json::from_value(result).unwrap());
                }
            };
            let button = element("AXButton", "Pagar 41,20 €");
            let place = AxPlace {
                x: 10,
                y: 20,
                frame_seq: 5,
            };
            let is_gone = unless(answers, client.leaves(&button, Some(place))).await.is_ok();
            assert_eq!(
                (was_asked.borrow().join(" "), is_gone),
                (asked.into(), goes),
                "{says:?}"
            );
        }
    }

    /// They tick the box that asks whether they are a person, say so, or leave it.
    #[tokio::test(start_paused = true)]
    async fn what_only_they_can_do_waits_until_it_is_done() {
        const TICK: &str = "Tick the box “I'm not a robot”";
        let (client, mut app) = client();
        let seconds = Duration::from_secs;
        for (says, sees_it_after, reply, waited) in [
            (Some("ya está"), None, Reply::Yes, 5),
            (Some("vale, voy"), None, Reply::Nothing, 180),
            (Some("déjalo"), None, Reply::No, 5),
            (None, Some(8), Reply::Yes, 8),
            (None, None, Reply::Nothing, 180),
        ] {
            let done = async {
                match sees_it_after {
                    Some(time) => sleep(seconds(time)).await,
                    None => pending().await,
                }
            };
            let start = Instant::now();
            let (came, ()) = join(client.leaves_to_them(TICK.into(), done), async {
                assert_eq!(next(&mut app).1["label"], "Waiting for you", "nothing is at work");
                let asked = next(&mut app).1;
                assert_eq!((&asked["summary"], &asked["theirs"]), (&json!(TICK), &json!(true)));
                assert_eq!((asked.get("by_itself"), asked.get("pays")), (None, None));
                sleep(seconds(5)).await;
                if let Some(words) = says {
                    assert!(client.hears(words, client.question().as_ref()), "{words}");
                }
            })
            .await;
            assert_eq!((came, start.elapsed().as_secs()), (reply, waited), "{says:?}");
            assert_eq!(client.question(), None);
            // Whoever begins to say so now says nothing new.
            let seen = client.begins();
            assert_eq!(seen.is_some(), sees_it_after.is_some(), "{says:?}");
            assert_eq!(client.hears("ya está", seen.as_ref()), seen.is_some());
            assert!(!client.hears("what does it cost?", seen.as_ref()));
            sleep(SAY_SO_WITHIN).await;
            assert_eq!(client.begins(), None);
            assert_eq!(
                event_of(&mut app, ev::LABEL_UPDATED)["label"],
                "Working",
                "the card goes"
            );
        }
        // On the card they press it.
        let (came, ()) = join(client.leaves_to_them(TICK.into(), pending()), async {
            let confirm_id = event_of(&mut app, ev::CONFIRM_REQUEST)["confirm_id"]
                .as_str()
                .unwrap()
                .into();
            client.confirmed(ConfirmReply {
                confirm_id,
                approved: true,
            });
        })
        .await;
        assert_eq!(came, Reply::Yes);
    }

    /// While it waits they choose Swedish, and can answer in that from then on. Dardo has no words
    /// of answer in it, and nobody who speaks it laughs with "ja".
    #[tokio::test(start_paused = true)]
    async fn what_waits_hears_the_language_that_they_choose_meanwhile() {
        let swedish = Tongue::reading(Some("sv"), &[]);
        for (words, reply) in [(swedish.texts().theirs.leave, Reply::No), ("Ja.", Reply::Yes)] {
            let app_says = Shared::default();
            let (client, _app) = told_in(&app_says);
            let hears = || client.hears(words, client.question().as_ref());
            let (came, ()) = join(client.leaves_to_them("Tick the box".into(), pending()), async {
                assert!(!hears(), "{words}: not yet");
                *app_says.lock() = swedish;
                assert!(hears(), "{words}");
            })
            .await;
            assert_eq!(came, reply, "{words}");
        }
    }

    /// It has gone before they came back.
    #[tokio::test(start_paused = true)]
    async fn nobody_has_to_answer_what_is_gone() {
        let (client, mut app) = client();
        let hour = Duration::from_secs(3600);
        for (by_itself, pays, reply) in [
            (false, true, Reply::Gone),
            (true, true, Reply::Nothing),
            (false, false, Reply::Nothing),
        ] {
            let pays = pays.then(|| money("To pay, say “yes, pay”. Pay $5?")).flatten();
            let start = Instant::now();
            let (does, says) = (Effects::new(), ("Pay $5?".into(), Tongue::ENGLISH));
            let asks = client.asks(Some(7), says, by_itself, pays, does, sleep(hour));
            assert_eq!(asks.await, reply);
            let waited = if reply == Reply::Gone { hour } else { ANSWERS_WITHIN };
            assert_eq!(start.elapsed(), waited);
            assert_eq!(client.question(), None);
            assert_eq!(event_of(&mut app, ev::CONFIRM_REQUEST)["summary"], "Pay $5?");
            assert_eq!(event_of(&mut app, ev::LABEL_UPDATED)["label"], "Working");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_yes_is_listened_for_when_a_line_waits_as_they_begin_to_talk() {
        let (client, _app) = client();
        let listens = || (client.begins(), client.asked.load(Ordering::Relaxed));
        assert_eq!(listens(), (None, false));
        let asks = client.confirm(Some(7), "press cmd+q".into(), false);
        let (_, question) = join(asks, async {
            assert!(!client.asked.load(Ordering::Relaxed), "they are talking already");
            let question = client.question();
            assert_eq!(listens(), (question.clone(), true));
            client.hears("no", question.as_ref());
            question
        })
        .await;
        assert!(question.is_some());
        assert_eq!(listens(), (None, false));
    }

    /// It can be about whoever gets the next message.
    #[tokio::test(start_paused = true)]
    async fn it_waits_until_it_is_known_what_they_say_and_not_for_long() {
        let second = Duration::from_secs(1);
        let silent: fn(&Client) = Client::falls_silent;
        let through: fn(&Client) = Client::is_through;
        let understood: fn(&Client) = Client::is_understood;
        let misheard: fn(&Client) = Client::misheard;
        let missed: fn(&Client) = Client::misses_it;
        // What comes once they have begun, a second after each other.
        for (comes, waits) in [
            (&[][..], 4),
            (&[silent], 4),
            (&[silent, understood], 2),
            (&[silent, through], 2),
            (&[misheard], 1),
            // The words that they said before that are still to come.
            (&[missed], 4),
            (&[missed, through], 2),
            // The conversation is through with what they said before that.
            (&[through, through], 4),
        ] {
            let (client, _app) = client();
            client.begins();
            let start = Instant::now();
            let waited = async {
                client.they_talk().unwrap().await;
                start.elapsed()
            };
            let they = async {
                for comes in comes {
                    sleep(second).await;
                    comes(&client);
                }
            };
            let (waited, ()) = join(waited, they).await;
            assert_eq!(waited, second * waits, "{} came", comes.len());
        }
        let (client, _app) = client();
        assert!(client.they_talk().is_none(), "they say nothing");
        client.falls_silent();
        assert!(client.they_talk().is_none(), "nobody had begun");
        client.begins();
        client.falls_silent();
        sleep(second * 3).await;
        let start = Instant::now();
        client.they_talk().unwrap().await;
        assert_eq!(start.elapsed(), second, "it counts from there");
        sleep(second).await;
        assert!(client.they_talk().is_none(), "nobody will ever know it");
    }

    /// "No" can be about whoever would get the message, and "no, espera" about all that goes on.
    #[tokio::test(start_paused = true)]
    async fn it_knows_with_which_words_they_said_no() {
        let (client, mut app) = client();
        let second = Duration::from_secs(1);
        for (says, after, no) in [
            (Some("No."), second, Some("No.")),
            (Some("No, espera."), second, Some("No, espera.")),
            // They click on it.
            (None, second, Some("no")),
            // They have not said anything, and then the app says it.
            (None, CONFIRMS_WITHIN, None),
        ] {
            let asks = client.confirm(Some(7), "Send the message to “Theo”?".into(), false);
            let (reply, ()) = join(asks, async {
                let asked = event_of(&mut app, "confirm.request");
                sleep(after).await;
                match says {
                    Some(words) => assert!(client.hears(words, client.question().as_ref()), "{words}"),
                    None => client.confirmed(ConfirmReply {
                        confirm_id: asked["confirm_id"].as_str().unwrap().into(),
                        approved: false,
                    }),
                }
            })
            .await;
            assert_eq!((reply, client.said_no().as_deref()), (Reply::No, no), "{says:?}");
        }
        let asks = client.confirm(Some(7), "Send the message to “Theo”?".into(), false);
        let (reply, _) = join(asks, async { client.hears("yes", client.question().as_ref()) }).await;
        assert_eq!((reply, client.said_no()), (Reply::Yes, None));
    }

    #[tokio::test(start_paused = true)]
    async fn asks_accessibility_and_does_not_wait_for_long() {
        let (client, mut app) = client();
        let (found, ()) = join(client.elements(LISTS_WITHIN), async {
            let (event, query) = next(&mut app);
            assert_eq!(event, "ax.query");
            let button = json!({"role": "AXButton", "x": 1, "y": 2, "w": 3, "h": 4});
            let result = json!({"query_id": query["query_id"], "elements": [button]});
            client.listed(serde_json::from_value(result).unwrap());
        })
        .await;
        assert_eq!(found.unwrap()[0].role, "AXButton");
        assert_eq!(client.elements(LISTS_WITHIN).await, None);
    }

    #[tokio::test(start_paused = true)]
    async fn what_was_sent_is_followed_until_it_was_read() {
        const SENDING: Option<Unread> = Some(Unread::Sending);
        const ASKING: Option<Unread> = Some(Unread::Asking);
        let (queued, compacting) = (Some(Unread::Queued), Some(Unread::Compacting));
        for (answers, unread) in [
            (&[SENDING, SENDING, None][..], None),
            (&[SENDING, queued], queued),
            (&[compacting], compacting),
            // It takes its time, so somebody has to look.
            (&[SENDING; 71], SENDING),
            (&[ASKING, ASKING, None], None),
            (&[ASKING; 201], ASKING),
        ] {
            let (client, mut app) = client();
            assert_eq!(client.unread().now_or_never(), Some(None), "no line said so");
            client.ran(results(
                json!([{"cmd_id": name(1), "ok": true, "at": 1.0, "observed": {"unread": true}}]),
            ));
            // Whoever asked was interrupted.
            assert_eq!(client.unread().now_or_never(), None);
            app.try_recv().unwrap();
            let answers = async {
                for unread in answers {
                    let query = event(app.recv().await.unwrap()).1;
                    assert_eq!(query["unread"], true);
                    client.listed(AxResult {
                        query_id: query["query_id"].as_str().unwrap().into(),
                        unread: *unread,
                        ..AxResult::default()
                    });
                }
                std::future::pending().await
            };
            let told = tokio::select! {
                told = client.unread() => told,
                () = answers => unreachable!(),
            };
            assert_eq!(told, unread);
            assert_eq!(client.unread().now_or_never(), Some(None), "it is told once");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn what_waits_in_a_queue_is_followed_until_the_app_sees_that_it_was_read() {
        let queued = || json!({"unread": "queued"});
        let nobody_can_say = || json!({});
        let read = || json!({"read": true});
        let (client, mut app) = client();
        let sends = |n| {
            let line = json!([{"cmd_id": name(n), "ok": true, "at": 1.0, "observed": {"unread": true}}]);
            client.ran(results(line));
        };
        let said = RefCell::<Vec<u64>>::default();
        let start = Instant::now();
        let work = async {
            let follows = async {
                loop {
                    client.is_read_at_last().await;
                    said.borrow_mut().push(start.elapsed().as_secs());
                }
            };
            let asks = async {
                sends(1);
                assert_eq!(client.unread().await, Some(Unread::Queued));
                sleep(Duration::from_secs(60)).await;
                assert_eq!(*said.borrow(), [9], "once");
                // Another one goes out while the first still waits.
                sends(2);
                assert_eq!(client.unread().await, Some(Unread::Queued));
                sends(3);
                assert_eq!(client.unread().await, None, "it was read at once");
                sleep(Duration::from_secs(60)).await;
                assert_eq!(*said.borrow(), [9], "it has said so");
            };
            tokio::select! {
                () = asks => {}
                () = follows => {}
            }
        };
        let answers = async {
            let mut answers = [queued(), queued(), nobody_can_say(), read(), queued(), read()].into_iter();
            loop {
                let query = event(app.recv().await.unwrap()).1;
                let mut found = answers.next().unwrap_or_else(read);
                found["query_id"] = query["query_id"].clone();
                found["elements"] = json!([]);
                client.listed(serde_json::from_value(found).unwrap());
            }
        };
        tokio::select! {
            () = work => {}
            () = answers => unreachable!(),
        }
    }

    #[tokio::test]
    async fn an_answer_that_comes_too_late_is_nobodys() {
        let (client, _app) = client();
        assert!(client.run(line(1)).now_or_never().is_none());
        client.ran(results(json!([{"cmd_id": name(1), "ok": true, "at": 1.0}])));
        assert!(client.run(line(2)).now_or_never().is_none());
    }
}

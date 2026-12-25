//! The model's side of the conversation. It is told what was said and shown
//! the screen, and what it asks for is done while it is still writing.

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::future::pending;
use std::mem::{replace, take};
use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::job::unless;
use dardo_kernel::model::Cause;
use dardo_kernel::online::{OFFLINE, Online};
use dardo_kernel::{Conversation, Frame, ModelError, StreamTiming};
use dardo_planner::{AGAIN, ANOTHER_WAY, Blocked, Circles, Obstacle, Obstacles, Round, STUCK, answer_card};
use dardo_text::text::prefix;
use dardo_text::tongue::Tongue;
use futures_util::StreamExt;
use futures_util::future::try_join;
use tokio::sync::SetOnce;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::{Instant, sleep};

use crate::app_asks::{before_the_end, is_meant, opens};
use crate::command::{Command, Doer, Outcome};
use crate::desk::{News, Note, Order, Ordered};
use crate::eyes::{Act, DID_NOTHING, Eyes};
use crate::failure::Failure;
use crate::history::History;
use crate::kept::Kept;
use crate::plan::still_on_it;
use crate::reply::{BROKEN_OFF, Halt, Limits, Reply, asks, read, run};
use crate::sight::Sight;
use crate::thinking::Thinking;
use crate::tools::Tools;
use crate::user::Request;
use crate::waiting::Waiting;

/// What the model is told of one, in characters: the names of forty tabs fit, and
/// a procedure of forty steps.
const MAX_TOLD: usize = 7200;
/// What the model is told when the user said something else than yes or no to a
/// line that waited for them.
pub const HELD_BACK: &str = "[Dardo note] Your last command was waiting for their yes, and they said that instead. \
                             If they ask something, only answer it, in words and without a command: they say when to \
                             go on. If they change the request, follow them. If it was not for you, carry on.";
/// What it is told of words that broke off its work.
pub const INTERRUPTED: &str = "[Dardo note] Those words interrupted what you were doing. What they ask for in them \
                               comes on top of that, so do both, unless they change it or take it back. When you \
                               write a plan now, put a + before each part that they just added: plan \"part\" \
                               \"+part\". If they were not for you, carry on.";
/// And when parts of its list are left. What they are comes before that.
pub const MORE: &str = "The list stays, and you go on with it. What these words take off it, skip: skip \"part\" \"why\". \
                        What they add to it, write alone and with a + before it: plan \"+part\".";
/// The same, when they had been asked about those parts, and nothing is under way.
pub const ASKED: &str = "They were asked about that. If these words go on with it, write plan again with all that is \
                         left, and a + before each part that they add. If they are about something else, it is off \
                         the list: do only what they say now, and do not ask about it again.";
/// The same of a procedure.
pub const ASKED_STEPS: &str = "They were asked about that. If these words go on with it, go on with its next step, and \
                               skip by its number what they do not want: skip 12 \"why\". If they are about \
                               something else, do only that: the list waits until they come back to it.";
/// What it is told with the screen, before the words are there.
const BEGINS: &str = "[Dardo note] The user begins to talk.";
const WAIT: &str = "What they say comes next. Reply with exactly: .";
/// What it is told when it wrote to the user as if a command had gone well.
const NOT_SHOWN: &str = "[Dardo note] What you wrote to the user after that was not shown to them.";
/// The same, when what it had sent was not read.
const NOT_TOLD: &str = "What you wrote to them was not shown.";
/// Why they must not hear yet that something is paid.
const PAYS_UNSEEN: &str = "Nobody has seen yet what came of that payment.";
/// Why nothing is open, for the model that says it is.
const STILL_IN_THE_TERMINAL: &str = "The terminal is still in front after your click. Unless what they want is in it, \
                                     nothing opened: open a file by its path and a page by its link, as in open \
                                     \"~/notes/plan.pdf\".";
/// So long the program in a terminal may take to open what was clicked there.
const OPENS_WITHIN: Duration = Duration::from_secs(3);
/// What it is told of what it reads late.
pub const WAITED: &str = "[Dardo note] You could not be reached until now, so that waited. Do what is still to be \
                          done of all they asked for; if they changed their mind, follow what they said last. The \
                          screen may be another one by now.";
/// So long nobody wonders whether they were heard.
const PATIENCE: Duration = Duration::from_secs(6);
/// What they are told then.
pub const SLOW: [&str; 2] = ["I heard you. Claude is slow.", "Te he oído. Claude está tardando."];
/// What it is told of a reply that ended where the connection did.
const CUT_OFF: &str = "[Dardo note] The connection was lost, and your reply broke off there. What you wrote to the \
                       user in it was not shown to them.";
/// Why it is not done, when parts of its list are left. What they are comes
/// before that.
const UNDONE: &str = "Cross off what is done, go on with what is not, and ask the user where you need a word of \
                      theirs. If nobody wants the rest, say so and end once more.";
/// The same of a procedure.
const UNDONE_STEPS: &str = "Do each of them to its end. What the screen shows as done, cross off by its number: tick 5. \
                            What the user does not want, or what was so already: skip 5 \"why\". What does not work in \
                            another way either: failed 5 \"what you tried\". Ask the user where you need a word of \
                            theirs. If nobody can go on, end once more.";
/// What the user is told.
const NO_ANSWER: [&str; 2] = [
    "The model gave no answer to that. Try saying it another way.",
    "El modelo no ha contestado a eso. Prueba a decirlo de otra manera.",
];

pub struct Mind {
    pub model: Box<dyn Conversation>,
    pub history: History,
    kept: Kept,
    /// What they asked for and its last words, when it is done with that. An app
    /// may still ask something because of it.
    pub done: Option<String>,
    /// It does nothing now, for the user to look.
    pub gives_time: Rc<Cell<bool>>,
    pub thinking: Rc<Thinking>,
    pub tools: Tools,
    eyes: Eyes,
    /// Whether the model can be reached.
    online: Online,
    /// Replies to one request.
    most_steps: usize,
    /// The reply under way.
    reply: RefCell<Reply>,
    /// An order that needs no model is under way.
    ordered: bool,
    /// Something was done for the request before the reply under way, or they
    /// heard that it waits.
    has_begun: bool,
    /// The reply under way has not begun for so long that they were told.
    is_late: Cell<bool>,
    /// What they are told in.
    pub tongue: Tongue,
    sight: Sight,
}

/// How the answer to a request ended.
#[derive(Debug)]
pub enum Answer {
    /// With these last words, which the user has seen. There may be none.
    Given(String),
    /// With a question for the user, which they have seen.
    Asked(String),
    /// The model could not do it. The user has seen that, and what it tried.
    GaveUp(Failure),
    /// After so many replies, which are all that it may write.
    Unfinished(usize),
    /// It did the same for the third time, and got nowhere.
    Stuck,
    /// Reply after reply its commands did not get through, because of this.
    Blocked(Obstacle),
    Failed(ModelError),
}

impl Answer {
    /// For the user, who has not seen yet that it did not end well.
    pub fn problem(&self, tongue: Tongue) -> Option<Failure> {
        let why = match self {
            Answer::Given(_) | Answer::Asked(_) | Answer::GaveUp(_) => return None,
            Answer::Unfinished(steps) => tongue.pick([
                format!("Stopped after {steps} steps."),
                format!("Lo he dejado después de {steps} pasos."),
            ]),
            Answer::Stuck => tongue.pick(STUCK).into(),
            Answer::Blocked(by) => by.told(tongue).into(),
            Answer::Failed(problem) if problem.cause == Cause::Refused => tongue.pick(NO_ANSWER).into(),
            Answer::Failed(problem) => problem.to_string(),
        };
        Some(Failure::because(&why))
    }
}

impl Mind {
    pub fn new(
        model: Box<dyn Conversation>,
        tools: Tools,
        eyes: Eyes,
        online: Online,
        thinking: Rc<Thinking>,
        most_steps: usize,
    ) -> Mind {
        tools.are_for(model.name());
        Mind {
            model,
            history: History::default(),
            kept: Kept::default(),
            done: None,
            gives_time: Rc::default(),
            thinking,
            tools,
            eyes,
            online,
            most_steps,
            reply: RefCell::default(),
            ordered: false,
            has_begun: false,
            is_late: Cell::default(),
            tongue: Tongue::default(),
            sight: Sight::default(),
        }
    }

    /// Have the model ready for the next words, for as long as there are none.
    /// `talks`: the user does, and they are on their way.
    pub async fn rest(&mut self, talks: bool) -> Infallible {
        // Whoever asks it next gets the problem.
        if let Ok(remembers_nothing) = self.model.ready().await
            && talks
            && self.online.is()
            && self.sight.is_worth_a_look(&self.eyes).await
        {
            self.look_ahead(remembers_nothing).await;
        }
        pending().await
    }

    /// Show the model the screen before it has the words.
    async fn look_ahead(&mut self, remembers_nothing: bool) {
        let Some(frame) = self.eyes.look() else {
            return;
        };
        if !remembers_nothing && self.sight.has(&self.eyes, &frame).await {
            return;
        }
        let news = self.history.next_message(remembers_nothing);
        let news = self.kept.before(
            news,
            self.tools.remembered(),
            self.tools.wants_no_questions(),
            remembers_nothing,
        );
        let message = format!("{news}\n\n{BEGINS} {} {WAIT}", attached(&frame));
        // It stays in the conversation also when nobody waits for the answer.
        self.sight.gets(&self.eyes, Some(&frame));
        let timing = StreamTiming::start();
        let pictures = std::slice::from_ref(&frame);
        let mut answer = self.model.ask(message.trim_start(), pictures, &timing);
        while let Some(piece) = answer.next().await {
            if piece.is_err() {
                self.sight.gets(&self.eyes, None);
            }
        }
    }

    /// Do what the user wants: an `order` as it is, and anything else with the
    /// model. There is no `request` when nobody said anything. The answer is for
    /// the user, when it did not go well.
    pub async fn carry_out(
        &mut self,
        order: Option<Order>,
        request: Option<&Request>,
        look: bool,
        sure: &SetOnce<()>,
    ) -> Option<News> {
        let asked = request.map_or("", |request| request.words.as_str());
        let begins = order.is_none() && request.is_some_and(|request| !request.goes_on);
        self.has_begun = self.history.waits;
        self.done = None;
        // While a job is at work, that may be one more part of it.
        let order = match begins && !self.tools.has_a_job() {
            true => self.tools.named(asked).await,
            false => order,
        };
        self.sight.hears(&self.eyes, look && order.is_none());
        if let Some(order) = order {
            sure.wait().await;
            if order.acts {
                self.tools.make_room().await;
            }
            self.ordered = true;
            let came = order.run.await;
            self.ordered = false;
            self.tools.note(Note::Ordered(&came));
            let (note, told) = match came {
                Ordered::Done(line) => (format!("That is done: {line}."), None),
                Ordered::Waits { why, told } => (format!("{why} They have read that."), Some(told.into())),
                Ordered::Failed(why) => (format!("That did not work: {why}"), Some(why)),
                Ordered::Nothing => return None,
                Ordered::Unknown { tried, .. } => {
                    if let Some(tried) = tried {
                        self.history.note(format!("That did not work: {tried}"));
                    }
                    return self.fails(asked, None, look, sure).await;
                }
            };
            self.has_begun = true;
            self.history.note(note);
            if !self.history.waits {
                return told.map(News::Says);
            }
            told.iter().for_each(|told| self.tools.say(told));
        }
        let first = match begins {
            true => self.tools.first_step(asked).await,
            false => None,
        };
        self.fails(asked, first, look, sure).await
    }

    /// Only when the model did not get there.
    async fn fails(&mut self, asked: &str, first: Option<String>, look: bool, sure: &SetOnce<()>) -> Option<News> {
        let answer = self.answer(asked, first, look, sure).await;
        let failure = answer.problem(self.tongue)?;
        let left = self.tools.breaks_off(self.tongue);
        Some(News::Failed(match left {
            Some(left) => failure.with(&left),
            None => failure,
        }))
    }

    /// Answer what the history has for the model, until there is nothing left
    /// to do. `asked`: what the user said for it, whatever went before that.
    /// `first`: the line that it begins with, when that needs no model. `look`:
    /// with the screen from the start.
    pub async fn answer(&mut self, asked: &str, first: Option<String>, look: bool, sure: &SetOnce<()>) -> Answer {
        self.tools.begin(asked);
        let goes_on = self.tools.is_to_go_on(asked);
        if goes_on {
            // They may say more: "sigue, pero a Theo no".
            sure.wait().await;
            self.takes_up_the_last().await;
        }
        // The model does the rest on what that opens.
        let look = look || first.is_some() || goes_on;
        let answer = match self.steps(first, asked, look, sure).await {
            Ok(answer) => answer,
            Err(problem) => {
                sure.wait().await;
                if problem.cause == Cause::Refused {
                    self.history.forget();
                }
                Answer::Failed(problem)
            }
        };
        self.history.asks = matches!(answer, Answer::Asked(_));
        if let Answer::Given(words) = &answer {
            self.done = Some(format!("{asked} {words}"));
        }
        self.tools.shows_whether_it_waits();
        self.tools.note(Note::Answered(&answer));
        answer
    }

    /// The list that was broken off is at hand again, before the model is asked.
    async fn takes_up_the_last(&mut self) {
        // That needs no model, and they may be asked.
        self.ordered = true;
        let note = self.tools.takes_up_the_last().await;
        (self.ordered, self.has_begun) = (false, true);
        note.into_iter().for_each(|note| self.history.note(note));
    }

    async fn steps(
        &mut self,
        mut first: Option<String>,
        asked: &str,
        mut look: bool,
        sure: &SetOnce<()>,
    ) -> Result<Answer, ModelError> {
        let (mut acted, mut recheck) = (None, true);
        // What it was told already of what is not done.
        let (mut owed, mut full, mut pays) = (usize::MAX, None, false);
        let (mut circles, mut obstacles) = (Circles::default(), Obstacles::default());
        let mut waiting = Waiting::default();
        for step in 0..self.most_steps {
            if let Some(act) = acted.take() {
                self.tools.note(Note::Looked(self.eyes.settled(act).await));
                look = true;
            }
            self.wait_for_internet(step == 0, sure).await;
            let (frame, changes) = (self.eyes.look(), self.eyes.changes());
            let is_known = match &frame {
                Some(frame) if step == 0 => self.sight.has(&self.eyes, frame).await,
                _ => false,
            };
            let frame = frame.filter(|_| look || is_known);
            let limits = Limits {
                shown: frame.as_ref(),
                is_known,
                may_look: !look || is_known,
                recheck,
                sure,
            };
            let came = self.step(first.take(), limits).await;
            self.tools.was_at_the_list();
            match came {
                Ok(last_act) => acted = last_act,
                Err(Halt::Look(why, last_act)) => {
                    self.close(why);
                    (acted, look, recheck) = (last_act, true, false);
                    continue;
                }
                Err(Halt::Failed(problem)) => {
                    self.close("not run: the reply broke off");
                    return Err(problem);
                }
            }
            if self.reply.get_mut().is_cut_off {
                self.close("");
                self.history.tell(CUT_OFF);
                (look, recheck) = (true, true);
                continue;
            }
            sure.wait().await;
            let left = self.leaves();
            let through = self.tools.through_a_full_one().filter(|_| self.ends_the_work());
            let not_yet = match self.not_yet(asked, acted).await {
                Some(why) => Some(why.into()),
                // It hears of them again when some of them are done since.
                None if (1..owed).contains(&left.len()) => {
                    owed = left.len();
                    let then = match self.tools.list_waits() {
                        true => self.of_the_list(ASKED, ASKED_STEPS),
                        false => self.of_the_list(UNDONE, UNDONE_STEPS),
                    };
                    Some(format!("{} {then}", still_on_it(&left)))
                }
                // Once: an app may keep the screen back.
                None if !pays && self.pays_unseen() => {
                    pays = true;
                    Some(PAYS_UNSEEN.into())
                }
                // Once of each.
                None if through.is_some() && through != full => {
                    full = through;
                    full.as_ref().map(|list| format!("{}.", list.progress(true)))
                }
                None => self.app_asks(asked).map(|asks| {
                    look = true;
                    before_the_end(&asks)
                }),
            };
            let reply = self.close("");
            if let Some(why) = not_yet {
                self.history.note(format!("{why} {NOT_TOLD}"));
                continue;
            }
            if reply.finishes() {
                return Ok(self.ends(reply, &left, !asked.is_empty()).await);
            }
            if reply.waits && !reply.only_waits() && self.eyes.changes() == changes {
                // The next thing that changes may be what it waits for.
                acted = acted.or_else(|| Some(self.eyes.at(Instant::now()).into()));
            }
            let words = reply.says();
            if !words.is_empty() {
                self.history.told_them(&words);
                self.tools.say(&words);
            }
            (look, recheck) = (true, true);
            if reply.only_waits() {
                // A noise breaks nothing off.
                self.gives_time.set(true);
                self.thinking.waits(waiting.is_long());
                let seen = waiting.goes_on(&self.eyes, &self.sight).await;
                self.thinking.waits(false);
                self.gives_time.set(false);
                let Some(seen) = seen else {
                    return Ok(Answer::Blocked(Obstacle::NeverComes));
                };
                self.tools.note(Note::Looked(seen));
                continue;
            }
            waiting = Waiting::default();
            if let Some(did) = reply.did() {
                match circles.turn(did, frame).await {
                    Round::New => {}
                    Round::Again => self.history.note(AGAIN),
                    Round::Stuck => return Ok(Answer::Stuck),
                }
            }
            match obstacles.turn(reply.came()) {
                Blocked::No => {}
                Blocked::Often => self.history.note(ANOTHER_WAY),
                Blocked::Always(by) => return Ok(Answer::Blocked(by)),
            }
        }
        Ok(Answer::Unfinished(self.most_steps))
    }

    /// Nothing comes after this reply. `left`: the parts of its list that nobody
    /// has done. `is_theirs`: it is to something that the user said.
    async fn ends(&mut self, mut reply: Reply, left: &[String], is_theirs: bool) -> Answer {
        let count = self.tools.count(self.tongue);
        if let Some(mut failure) = reply.failed.take() {
            if let Some(count) = count {
                failure = failure.with(&count);
            }
            self.history.told_them(&failure.what);
            self.tools.give_up(&failure);
            return Answer::GaveUp(failure);
        }
        if reply.silent {
            return Answer::Given(String::new());
        }
        let words = reply.says();
        let is_question = asks(&words);
        // It goes on with what they say to that.
        let count = count.filter(|_| !is_question || self.tools.left().is_empty());
        let words = count.into_iter().chain(Some(words).filter(|words| !words.is_empty()));
        let words = words.collect::<Vec<_>>().join(" ");
        // They were asked about the list, and wanted something else. Nobody can tell
        // that when they are asked again, and a procedure waits for it.
        let is_dropped = is_theirs && self.tools.list_waits();
        if is_question && (!is_dropped || self.tools.is_in_a_procedure()) {
            self.tools.asks_about_the_list();
        } else if is_dropped || !left.is_empty() {
            self.tools.end_plan();
        }
        self.history.told_them(&words);
        self.show(&words).await;
        match is_question {
            true => Answer::Asked(words),
            false => Answer::Given(words),
        }
    }

    /// What they asked for stays, and they can say more, or something else.
    /// `is_new`: nothing was done for it yet, so they hear that it waits.
    async fn wait_for_internet(&mut self, is_new: bool, sure: &SetOnce<()>) {
        let is_gone = async {
            // They may go on, and nothing shows before they have finished.
            sure.wait().await;
            self.online.goes().await;
        };
        if unless(self.online.comes(), is_gone).await.is_err() {
            return;
        }
        self.has_begun = true;
        if !replace(&mut self.history.waits, true) && is_new {
            self.tools.say(self.tongue.pick(OFFLINE));
        }
        // A noise breaks nothing off.
        self.gives_time.set(true);
        self.thinking.waits(true);
        // It stops at what nobody reads any more.
        let _ = self.model.ready().await;
        self.online.comes().await;
        self.thinking.waits(false);
        self.gives_time.set(false);
    }

    /// Why the user must not hear yet that something is done or was sent. Only
    /// words wait for that: the commands of the reply have run.
    async fn not_yet(&self, asked: &str, acted: Option<Act>) -> Option<&'static str> {
        let (speaks, is_done, about) = {
            let reply = self.reply.borrow();
            let about = format!("{asked} {}", reply.says());
            (reply.speaks(), reply.done.is_some(), about)
        };
        if speaks && let Some(why) = self.tools.unread().await {
            return Some(why);
        }
        let act = acted.filter(|_| is_done)?;
        if self.eyes.did_nothing(act).await {
            return Some(DID_NOTHING);
        }
        if !act.in_a_terminal || !opens(&about) {
            return None;
        }
        let is_up = || !self.tools.is_in_a_terminal();
        let is_open = self.eyes.is_so_within(act, OPENS_WITHIN, is_up).await;
        (!is_open).then_some(STILL_IN_THE_TERMINAL)
    }

    /// It tells them something after a line that pays, and has not looked since.
    fn pays_unseen(&self) -> bool {
        self.reply.borrow().speaks() && self.tools.is_paying()
    }

    /// What an app asks that the model knows nothing of, when the reply ends the
    /// work for them. When it asks them something itself, it looks again anyway.
    fn app_asks(&self, asked: &str) -> Option<String> {
        let reply = self.reply.borrow();
        let words = reply.says();
        let ends = reply.finishes() && !reply.silent && !asks(&words);
        let about = format!("{asked} {words}");
        self.tools.app_asks().filter(|_| ends && !is_meant(&about))
    }

    /// The parts of its list that nobody has done, when the reply ends the work
    /// for them.
    fn leaves(&self) -> Vec<String> {
        if self.ends_the_work() {
            self.tools.left()
        } else {
            vec![]
        }
    }

    /// The reply ends the work on its list. A question leaves that open, and so does an
    /// answer that has nothing to do with it. A list that waits for an answer is of a
    /// request before this one.
    fn ends_the_work(&self) -> bool {
        let reply = self.reply.borrow();
        let ends = reply.finishes() && reply.speaks() && reply.failed.is_none();
        let waits = reply.done.is_none() && asks(&reply.says());
        let has_begun = self.has_begun || reply.has_begun();
        let is_at_work = self.tools.is_planned() || has_begun && !self.tools.list_waits();
        ends && !waits && is_at_work
    }

    /// One reply, and its commands. The answer is the last one on the screen.
    /// `first`: a command that runs meanwhile, before those of the reply.
    async fn step(&mut self, first: Option<String>, limits: Limits<'_>) -> Result<Option<Act>, Halt> {
        self.tools.looks_at(limits.shown);
        let (commands, queue) = unbounded_channel();
        let given = first.map(|line| {
            let _ = commands.send(Ok(Command::Act(line.clone())));
            self.reply.borrow_mut().commands.push((line.clone(), None));
            already(&line, limits.shown.is_some())
        });
        let (has_begun, is_late, gives_time) = (Cell::new(false), &self.is_late, &self.gives_time);
        // With its first letter, or never.
        let answers = || {
            if is_late.take() {
                gives_time.set(false);
            }
        };
        let (model, history, eyes, reply) = (&mut self.model, &mut self.history, &self.eyes, &self.reply);
        let (sight, kept) = (&mut self.sight, &mut self.kept);
        let tools = &self.tools;
        let reading = async {
            let remembers_nothing = model.ready().await.map_err(Halt::Failed)?;
            // What was said longer ago does not have it.
            let procedure = tools.procedure().filter(|_| remembers_nothing);
            let procedure = procedure.map(|whole| format!("[Dardo note] You are at a list of theirs. {whole}"));
            let waited = history.waits.then(|| WAITED.into());
            let news = history.next_message(remembers_nothing);
            let news = kept.before(news, tools.remembered(), tools.wants_no_questions(), remembers_nothing);
            let is_known = limits.is_known && !remembers_nothing;
            let picture = limits.shown.filter(|_| !is_known);
            if picture.is_some() || remembers_nothing {
                sight.gets(eyes, picture);
            }
            let screen = about_the_screen(eyes, &limits, is_known);
            let about = [Some(news), procedure, waited, Some(screen), given];
            let message = about.into_iter().flatten().collect::<Vec<_>>().join("\n\n");
            let timing = StreamTiming::start();
            tools.note(Note::Asks(limits.shown));
            let stream = model.ask(
                message.trim_start(),
                picture.map(std::slice::from_ref).unwrap_or(&[]),
                &timing,
            );
            let writes = |_: &_| {
                has_begun.set(true);
                answers();
                tools.note(Note::Writes);
            };
            read(stream.inspect(writes).boxed_local(), &limits, reply, tools, commands).await
        };
        // What was written by the time the connection is lost runs to its end.
        let is_cut_off = |problem: &ModelError| {
            let has_begun = !reply.borrow().written.is_empty();
            !self.online.is() || has_begun && problem.cause == Cause::Network
        };
        let waiting = async {
            limits.sure.wait().await;
            sleep(PATIENCE).await;
            if !has_begun.get() {
                tools.say(self.tongue.pick(SLOW));
                // They can say more, and a noise breaks nothing off.
                is_late.set(true);
                gives_time.set(true);
            }
            pending::<Infallible>().await
        };
        let reading = async {
            let read = match unless(self.online.goes(), unless(waiting, reading)).await {
                Ok(Ok(Err(Halt::Failed(problem)))) if is_cut_off(&problem) => None,
                Ok(Ok(read)) => Some(read),
                Err(()) => None,
            };
            answers();
            reply.borrow_mut().is_cut_off = read.is_none();
            read.unwrap_or(Ok(()))
        };
        let doer = Doer::new(tools, eyes, &self.gives_time);
        let running = run(queue, &limits, reply, eyes, doer);
        try_join(reading, running).await.map(|((), acted)| acted)
    }

    /// They said these words in the middle of it, and that may be one more part of its
    /// list. Or they come back to one that was broken off.
    pub fn tells_what_is_left(&mut self, words: &str) {
        if self.tools.is_to_go_on(words) {
            // It hears more of it once that is so.
            return;
        }
        let left = self.tools.left();
        if !left.is_empty() {
            let then = match self.tools.list_waits() {
                true => self.of_the_list(ASKED, ASKED_STEPS),
                false => MORE,
            };
            self.history.note(format!("{} {then}", still_on_it(&left)));
        } else if let Some(before) = self.tools.broken_off() {
            self.history.note(before);
        }
    }

    /// What fits the list at hand: its parts are the model's own, or the `steps` of a
    /// procedure.
    fn of_the_list(&self, parts: &'static str, steps: &'static str) -> &'static str {
        if self.tools.is_in_a_procedure() { steps } else { parts }
    }

    /// They asked for something, and the model cannot be told, or does not answer.
    pub fn waits(&self) -> bool {
        self.history.waits || self.is_late.get()
    }

    /// Everything was stopped: how a job ends is no news, no question waits for
    /// an answer, and nothing for the internet.
    pub fn let_go(&mut self) {
        self.tools.let_go();
        self.tools.end_plan();
        self.done = None;
        (self.history.asks, self.history.waits) = (false, false);
    }

    /// Whether a line was under way when the work was dropped.
    pub fn was_acting(&self) -> bool {
        self.ordered || self.reply.borrow().is_acting()
    }

    /// Whether nothing came of the request so far: no line of it began.
    pub fn did_nothing(&self) -> bool {
        !(self.has_begun || self.is_late.get() || self.ordered || self.reply.borrow().has_begun())
    }

    /// Nothing came of what they said, and it was not all: it is as if the model
    /// had not been asked.
    pub fn take_back(&mut self) {
        self.reply.take();
        self.history.take_back();
    }

    /// The work was dropped where it was. `why`: for the model, of what had
    /// not begun. The last line had not either if it was waiting for a yes.
    pub fn break_off(&mut self, why: &str, was_waiting: bool) {
        if self.is_late.take() {
            self.history.is_late();
        }
        if was_waiting {
            self.reply.get_mut().takes_back_the_last();
        }
        self.tools.was_at_the_list();
        self.close(why);
        if take(&mut self.ordered) {
            let what = if was_waiting { why } else { BROKEN_OFF };
            self.history.note(format!("That was {what}."));
        }
    }

    /// The reply is over: it and what came of it are history. `why`: what to
    /// say of the commands that did not begin.
    fn close(&mut self, why: &str) -> Reply {
        let mut reply = self.reply.take();
        self.has_begun |= reply.has_begun();
        if !reply.written.is_empty() {
            self.history.wrote(&reply.written);
        }
        let (mut came, mut held_back) = (String::new(), false);
        for (line, outcome) in &mut reply.commands {
            let outcome = outcome.get_or_insert_with(|| {
                self.tools.note(Note::Refused { line, why });
                Outcome::new(line, false, why)
            });
            if !outcome.told.is_empty() {
                came += "\n";
                came += prefix(&outcome.told, MAX_TOLD);
            }
            held_back |= outcome.held_back;
        }
        if !came.is_empty() {
            self.history.tell(format!("[what came of your commands]{came}"));
        }
        let (well, written) = (reply.went_well(), reply.words.len());
        reply.words.retain(|(after, _)| *after <= well);
        if reply.words.len() < written {
            self.history.tell(NOT_SHOWN);
        }
        if held_back {
            self.history.tell(HELD_BACK);
        }
        reply
    }

    /// The last words of an answer.
    async fn show(&self, words: &str) {
        if let Some(card) = answer_card(words) {
            let on_card = match self.tools.take_turn() {
                Ok(turn) => turn.act(&card.to_string()).await,
                Err(why) => Err(why),
            };
            // A client that does not draw shows what fits in the bubble.
            if on_card.is_ok_and(|card| card.ran()) {
                return;
            }
        }
        if !words.is_empty() {
            self.tools.say(words);
        }
    }
}

fn about_the_screen(eyes: &Eyes, limits: &Limits<'_>, is_known: bool) -> String {
    match limits.shown {
        Some(frame) if is_known => format!(
            "[The screen still looks as in the last screenshot, which counts as attached; it is {}x{} pixels.]",
            frame.width, frame.height
        ),
        Some(frame) => format!("[{}]", attached(frame)),
        None if limits.may_look => "[No screenshot is attached. Reply LOOK if you need to see the screen.]".into(),
        None => format!("[The screen cannot be shown now: {}.]", eyes.why_not()),
    }
}

fn attached(frame: &Frame) -> String {
    format!(
        "A screenshot of the screen as it is now is attached; it is {}x{} pixels.",
        frame.width, frame.height
    )
}

/// What the model is told of a command that does not wait for it.
fn already(line: &str, is_shown: bool) -> String {
    let look = match is_shown {
        true => {
            " The screenshot is from before it: if you need to see what it brings before you go on, reply with \
             exactly: LOOK"
        }
        false => "",
    };
    format!(
        "[Dardo note] The first line of your reply is written and runs already: {line}. Write what comes after it.{look}"
    )
}

#[cfg(test)]
mod tests;

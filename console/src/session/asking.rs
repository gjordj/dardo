//! A line that waits for the user: what they read in the terminal, what they
//! answer there, and what it means when they say nothing.
//!
//! In Drive mode the terminal comes to the front for that, and what was there
//! comes back before the line runs: a click and keys go to what is in front.
//! The brain sees nothing of it: it gets no picture as long as the question
//! stands, and a new one before it hears the answer.

use std::time::{Duration, Instant};

use dardo_gate::{Matter, Question, Reply, to_pay};
use dardo_protocol::brain::{ConfirmReply, InputTextAppend};
use dardo_protocol::{ConfirmRequest, Mode, ev};
use dardo_text::answers::ToSay;
use dardo_text::text::lower;

use super::Client;
use crate::safety::{EVENT_TAG, UserEvent, UserEventKind};

/// How long there is to stop what is only announced. Longer than on the Mac:
/// they look at another window than the terminal.
pub(super) const ANNOUNCED: Duration = Duration::from_secs(5);

/// The same on Wayland. There they have to go to the terminal themselves, and no
/// program sees that they have begun to type.
pub(super) const ANNOUNCED_UNSEEN: Duration = Duration::from_secs(10);

/// How long what has no end waits: until they answer. It takes a while to find a card, and
/// silence pays nothing. What only they can do is over when the brain says so.
const NO_END: Duration = Duration::from_secs(24 * 60 * 60);

/// How long the window that it works in may take to come back.
pub(super) const COMES_BACK: Duration = Duration::from_secs(1);

/// How long until the screen shows it, once it is in front again.
pub(super) const SHOWN: Duration = Duration::from_millis(150);

/// How long they have to go back to it, where no program can bring it.
pub(super) const GO_BACK: Duration = Duration::from_secs(3);

pub(super) struct Asked {
    question: Question,
    summary: String,
    /// What was in front, if that was not the terminal.
    behind: Option<u64>,
    turn: Turn,
    /// How long they have for an answer.
    lasts: Duration,
    until: Instant,
    /// Since when they type one. The clock stands still from then on.
    types: Option<Instant>,
}

impl Asked {
    fn is_over(&self, now: Instant) -> bool {
        self.types.is_none() && self.until <= now
    }
}

/// Who has to do something until then.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Turn {
    /// They have not answered yet.
    Answer,
    /// They have, and the window is on its way back.
    Return { approved: bool },
    /// They said yes, and go back to the window themselves.
    GoBack,
    /// It is in front again, and the screen shows it in a moment.
    Shown { approved: bool },
}

/// What waits for the user, as the terminal shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    /// Another question has another one.
    pub name: String,
    pub line: String,
}

impl Client {
    pub(super) fn asks(&mut self, request: &ConfirmRequest) {
        // It was on its way when they stopped everything.
        if self.stopping {
            return;
        }
        let (by_itself, pays) = (request.by_itself == Some(true), request.pays == Some(true));
        let matter = match request.theirs {
            _ if pays => Matter::Money,
            Some(true) => Matter::Theirs,
            _ => Matter::Line,
        };
        if !self.terms.answers {
            self.reply(request.confirm_id.clone(), false);
            let why = match matter {
                Matter::Theirs => "nobody is here to do it",
                _ => "not done without your yes, and nobody is here to give it",
            };
            return self.words.push(format!("{why}: {}", request.summary));
        }
        let lasts = match by_itself {
            true if self.backends.desk.windows().is_none() => ANNOUNCED_UNSEEN,
            true => ANNOUNCED,
            false if matter != Matter::Line => NO_END,
            false => Duration::try_from_secs_f64(request.countdown_s).unwrap_or_default(),
        };
        self.asked = Some(Asked {
            question: Question {
                name: request.confirm_id.clone(),
                by_itself,
                matter,
                tongue: self.tongue,
                ..Question::default()
            },
            summary: request.summary.clone(),
            // They do it in the window that it works in.
            behind: match matter {
                Matter::Theirs => self.over_the_terminal(),
                _ => self.comes_forward(),
            },
            turn: Turn::Answer,
            lasts,
            until: self.link.now() + lasts,
            types: None,
        });
    }

    /// The window in front that is another one.
    fn over_the_terminal(&mut self) -> Option<u64> {
        // In the background nothing depends on what is in front.
        if self.terms.mode != Mode::Drive {
            return None;
        }
        self.in_front().filter(|front| self.terminal != Some(*front))
    }

    /// The terminal does, for them to read and to type in. Returns what was in
    /// front of it.
    fn comes_forward(&mut self) -> Option<u64> {
        let front = self.over_the_terminal()?;
        self.backends.desk.bring(self.terminal?);
        Some(front)
    }

    /// The terminal is over what the agent works in, or they go there themselves. In
    /// a picture of that the place of a click looks different, and the brain would
    /// not click there after their yes. What they do themselves it has to see.
    pub(super) fn covers_the_screen(&mut self) -> bool {
        let is_theirs = |asked: &Asked| asked.question.matter == Matter::Theirs;
        match self.asked.as_ref().map(is_theirs) {
            _ if self.terms.mode != Mode::Drive => false,
            Some(true) => self.terminal.is_some() && self.in_front() == self.terminal,
            asked => asked.is_some(),
        }
    }

    /// If somebody tells.
    pub(super) fn in_front(&mut self) -> Option<u64> {
        self.backends.desk.windows()?.front
    }

    /// Whoever begins to type an answer has all the time that they need for it.
    pub(super) fn heed_the_key(&mut self, event: UserEvent) {
        let is_theirs = event.tag != EVENT_TAG && matches!(event.kind, UserEventKind::KeyDown { .. });
        let waits = |asked: &Asked| asked.turn == Turn::Answer && asked.types.is_none();
        if !is_theirs || !self.asked.as_ref().is_some_and(waits) {
            return;
        }
        let (terminal, front, now) = (self.terminal, self.in_front(), self.link.now());
        // It is for another window, as far as anybody can tell.
        if front.is_some() && terminal.is_some() && front != terminal {
            return;
        }
        if let Some(asked) = &mut self.asked {
            asked.types = Some(now);
        }
    }

    /// What waits for them now, with the seconds that are left.
    pub fn standing(&self) -> Option<Standing> {
        let Asked {
            question,
            summary,
            turn,
            until,
            types,
            ..
        } = self.asked.as_ref()?;
        let now = types.unwrap_or_else(|| self.link.now());
        let left = until.saturating_duration_since(now).as_secs_f64().ceil();
        let [yes, no] = self.what_to_type(question);
        let line = match turn {
            // Esc twice does it too, but not on every system.
            Turn::Answer if question.by_itself => self.tongue.pick([
                format!("{summary} in {left} s. Type {no} to stop it."),
                format!("{summary} en {left} s. Escribe {no} para pararlo."),
            ]),
            // The question says itself which words pay.
            Turn::Answer if question.matter == Matter::Money => self
                .tongue
                .pick([format!("{summary} or {no}:"), format!("{summary} o {no}:")]),
            Turn::Answer if question.matter == Matter::Theirs => {
                let summary = summary.trim_end_matches('.');
                self.tongue.pick([
                    format!("{summary}. Then type {yes}, or {no}:"),
                    format!("{summary}. Luego escribe {yes}, o {no}:"),
                ])
            }
            Turn::Answer => self
                .tongue
                .pick([format!("{summary} {yes} or {no}:"), format!("{summary} {yes} o {no}:")]),
            Turn::GoBack => self.tongue.pick([
                format!("Click the window that it works in. It goes on in {left} s."),
                format!("Haz clic en la ventana en la que trabaja. Sigue en {left} s."),
            ]),
            Turn::Return { .. } | Turn::Shown { .. } => return None,
        };
        Some(Standing {
            name: question.name.clone(),
            line,
        })
    }

    /// A yes and a no to that, in words of theirs.
    fn what_to_type(&self, question: &Question) -> [String; 2] {
        let &ToSay {
            yes, no, done, leave, ..
        } = self.tongue.to_say();
        let words = match question.matter {
            Matter::Theirs => [done, leave],
            _ => [yes, no],
        };
        words.map(lower)
    }

    /// What they typed while a question stands.
    pub fn answer(&mut self, words: &str) -> Result<(), String> {
        // The keys that they typed it with are for the question.
        self.heed_the_user()?;
        self.sent = self.link.now();
        let waits = self.asked.as_ref().filter(|asked| asked.turn == Turn::Answer);
        let Some(Asked { question, lasts, .. }) = waits else {
            return Ok(());
        };
        let (question, lasts) = (question.clone(), *lasts);
        self.tongue.hears(words);
        let words = in_full(words);
        match question.reply(words, Some(&question)) {
            // They are in the terminal, and nobody can bring them back.
            Some(Reply::Yes | Reply::YesToAll(_))
                if self.terms.mode == Mode::Drive && self.backends.desk.windows().is_none() =>
            {
                self.turns(Turn::GoBack, GO_BACK);
            }
            Some(Reply::Yes) => self.settle(true)?,
            Some(Reply::YesToAll(words)) => {
                self.settle(true)?;
                // What is still to come needs them, too.
                self.write(&words);
            }
            Some(Reply::Else(words)) => {
                // The brain stops that line, and the agent reads them.
                self.leave_the_question();
                self.write(&words);
            }
            Some(Reply::No | Reply::Nothing | Reply::Gone) => self.settle(false)?,
            None => {
                // Their time begins again, for another try.
                self.turns(Turn::Answer, lasts);
                if !question.by_itself {
                    let [yes, no] = self.what_to_type(&question);
                    let which = match question.matter {
                        Matter::Money => to_pay(self.tongue),
                        _ => self
                            .tongue
                            .pick([format!("Type {yes} or {no}."), format!("Escribe {yes} o {no}.")]),
                    };
                    self.words.push(which);
                }
            }
        }
        if self.asked.as_ref().is_none_or(|asked| asked.turn != Turn::GoBack) {
            self.backends.input.terminal_is_in_front();
        }
        Ok(())
    }

    /// Silence is a no, but for what was only announced.
    pub(super) fn heed_the_question(&mut self) -> Result<(), String> {
        let now = self.link.now();
        let Some(asked) = &self.asked else {
            return Ok(());
        };
        let (turn, is_over, behind) = (asked.turn, asked.is_over(now), asked.behind);
        match turn {
            Turn::Answer if is_over => self.settle(asked.question.by_itself),
            Turn::GoBack if is_over => self.reply_with(true),
            Turn::Shown { approved } if is_over => self.reply_with(approved),
            Turn::Return { approved } if self.in_front() == behind => {
                self.turns(Turn::Shown { approved }, SHOWN);
                Ok(())
            }
            Turn::Return { approved } if is_over => {
                if approved {
                    let why = [
                        "not done: the window that it works in did not come back to the front",
                        "no se ha hecho: la ventana en la que trabaja no ha vuelto al frente",
                    ];
                    self.words.push(self.tongue.pick(why).into());
                }
                self.reply_with(false)
            }
            _ => Ok(()),
        }
    }

    fn settle(&mut self, approved: bool) -> Result<(), String> {
        match self.asked.as_ref().and_then(|asked| asked.behind) {
            Some(window) => {
                self.backends.desk.bring(window);
                self.turns(Turn::Return { approved }, COMES_BACK);
                Ok(())
            }
            None => self.reply_with(approved),
        }
    }

    fn turns(&mut self, turn: Turn, lasts: Duration) {
        let until = self.link.now() + lasts;
        if let Some(asked) = &mut self.asked {
            (asked.turn, asked.until, asked.types) = (turn, until, None);
        }
    }

    /// Nobody waits for an answer any more. Whoever has done it themselves is there already.
    pub(super) fn leave_the_question(&mut self) {
        let asked = self.asked.take();
        let asked = asked.filter(|asked| asked.question.matter != Matter::Theirs);
        if let Some(window) = asked.and_then(|asked| asked.behind) {
            self.backends.desk.bring(window);
            self.expect_a_change();
        }
    }

    fn reply_with(&mut self, approved: bool) -> Result<(), String> {
        if self.terms.mode == Mode::Drive && self.asked.is_some() {
            self.show_at_once()?;
        }
        if let Some(asked) = self.asked.take() {
            self.reply(asked.question.name, approved);
        }
        Ok(())
    }

    fn reply(&self, confirm_id: String, approved: bool) {
        let reply = ConfirmReply { confirm_id, approved };
        self.link.wire.tell(ev::CONFIRM_REPLY, &reply);
    }

    pub(super) fn write(&self, text: &str) {
        let text = InputTextAppend {
            text: text.into(),
            replay: None,
            spoken: None,
        };
        self.link.wire.tell(ev::INPUT_TEXT_APPEND, &text);
    }
}

/// People answer a terminal with one letter.
fn in_full(words: &str) -> &str {
    match words {
        "y" | "Y" => "yes",
        "s" | "S" => "sí",
        "n" | "N" => "no",
        words => words,
    }
}

//! A payment that they were asked about, until somebody knows what came of it, for an app
//! that shows that. Only the page says that it is paid: a click that went well does not.

use std::cell::{Cell, OnceCell};
use std::rc::Rc;

use dardo_gate::Reply;
use dardo_live::LOOK_AT_IT;
use dardo_protocol::brain::{Paid, PaymentBegan, PaymentEnded, PaymentSeen};
use dardo_protocol::ev;
use dardo_text::text::{capital, on_one_line};
use dardo_text::tongue::Tongue;

use super::wire::Wire;

// Why it is not paid.
const GONE: [&str; 2] = [
    "The payment is no longer on the screen.",
    "El pago ya no está en la pantalla.",
];
/// They said yes, and it was not pressed after all.
const NOT_PRESSED: [&str; 2] = ["I did not press the button.", "No he pulsado el botón."];
/// It was pressed, and nobody has said what came of it.
const UNCLEAR: [&str; 2] = ["I can't tell whether it was paid.", "No sé si se ha pagado."];
/// Why, in letters. It is a few words, and the page can say anything.
const WHY: usize = 160;
/// What the model is told that says what came of a payment.
pub const NOTHING_TO_PAY: &str = "they let no payment go, or you have said already what came of it";

/// How far it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Asked,
    /// They said that the money may go.
    LetGo,
    /// What pays was pressed.
    Pressed,
    /// The model has a picture of the screen since then.
    Seen,
    Over,
}

/// When nobody holds it any more, nobody will ever say what came of it.
pub struct Paying {
    wire: Rc<Wire>,
    /// What they are told things in.
    tongue: Tongue,
    /// Something was pressed to pay before it. Nobody knows what came of that, or the model has read that it was refused,
    /// and can be wrong about it.
    is_next: bool,
    /// Of the question about it, once they are asked.
    confirm_id: OnceCell<String>,
    stage: Cell<Stage>,
}

impl Paying {
    pub fn new(wire: Rc<Wire>, tongue: Tongue, is_next: bool) -> Paying {
        Paying {
            wire,
            tongue,
            is_next,
            confirm_id: OnceCell::new(),
            stage: Cell::new(Stage::Asked),
        }
    }

    pub fn asks(&self, confirm_id: &str) {
        self.confirm_id.get_or_init(|| confirm_id.into());
    }

    /// What they say to that question.
    pub fn hears(&self, reply: &Reply) {
        match reply {
            Reply::Yes | Reply::YesToAll(_) => {
                self.stage.set(Stage::LetGo);
                if let Some(confirm_id) = self.confirm_id.get().cloned() {
                    self.wire.tell(ev::PAYMENT_BEGAN, &PaymentBegan { confirm_id });
                }
            }
            // The page may have gone on because it is paid.
            Reply::Gone if self.is_next => self.ends(Paid::Unknown, None),
            Reply::Gone => self.ends(Paid::No, Some(self.tongue.pick(GONE))),
            Reply::No | Reply::Else(_) | Reply::Nothing => self.ends(Paid::No, None),
        }
    }

    /// A line is on its way to the app. Whether it is the one that they let go.
    pub fn is_pressed(&self) -> bool {
        let is_it = self.stage.get() == Stage::LetGo;
        if is_it {
            self.stage.set(Stage::Pressed);
        }
        is_it
    }

    /// A line does not go out after all.
    pub fn is_withdrawn(&self) {
        if self.stage.get() == Stage::LetGo {
            self.is_not_pressed();
        }
    }

    /// The app did not press it, and says so.
    pub fn is_not_pressed(&self) {
        self.ends(Paid::No, Some(self.tongue.pick(NOT_PRESSED)));
    }

    /// The model sees the screen.
    pub fn is_seen(&self) {
        if self.stage.get() == Stage::Pressed {
            self.stage.set(Stage::Seen);
            if let Some(confirm_id) = self.confirm_id.get().cloned() {
                self.wire.tell(ev::PAYMENT_SEEN, &PaymentSeen { confirm_id });
            }
        }
    }

    /// The model has looked, and says itself what there is to say, as that the bank wants a code
    /// from them. That is all they hear.
    pub fn is_told(&self) {
        if self.stage.get() == Stage::Seen {
            self.ends(Paid::Unknown, None);
        }
    }

    /// The work has come to its own end, and nobody was asked to look what came of this: what
    /// is said in the end is all there is.
    pub fn is_left(&self) {
        if self.stage.get() == Stage::Pressed {
            self.ends(Paid::Unknown, None);
        }
    }

    /// They are asked about the next one now, and that says what there is to say of this.
    pub fn is_followed(&self) {
        if let Stage::Pressed | Stage::Seen = self.stage.get() {
            self.ends(Paid::Unknown, None);
        }
    }

    /// It was pressed, and the model has not seen since what came of it.
    pub fn is_unseen(&self) -> bool {
        self.stage.get() == Stage::Pressed
    }

    /// The model says that the page has the order, or `why_not`. The error is for the model.
    pub fn is_paid(&self, why_not: Option<&str>) -> Result<(), &'static str> {
        match self.stage.get() {
            Stage::Seen => {
                self.ends(why_not.map_or(Paid::Yes, |_| Paid::No), why_not);
                Ok(())
            }
            Stage::Pressed => Err(LOOK_AT_IT),
            Stage::Asked | Stage::LetGo | Stage::Over => Err(NOTHING_TO_PAY),
        }
    }

    fn ends(&self, ended: Paid, why: Option<&str>) {
        let was = self.stage.replace(Stage::Over);
        let Some(confirm_id) = self.confirm_id.get().filter(|_| was != Stage::Over).cloned() else {
            return;
        };
        let why = why.map(|why| capital(&on_one_line(why, WHY)));
        let ended = PaymentEnded { confirm_id, ended, why };
        self.wire.tell(ev::PAYMENT_ENDED, &ended);
    }
}

impl Drop for Paying {
    fn drop(&mut self) {
        match self.stage.get() {
            // Also when they have stopped it: it was too late for that.
            Stage::Pressed | Stage::Seen => self.ends(Paid::Unknown, Some(self.tongue.pick(UNCLEAR))),
            Stage::Asked | Stage::LetGo | Stage::Over => self.ends(Paid::No, None),
        }
    }
}

//! The port for the client: it runs the lines and says what it sees.

use std::rc::Rc;
use std::sync::Arc;

use dardo_kernel::Frame;
use dardo_lines::{Command, Element, Point};
use futures_util::future::{LocalBoxFuture, ready};

use crate::clocks::Marks;
use crate::reaction::Posted;

/// What the client last said about itself.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// The name of the app in front.
    pub front_app: Option<String>,
    /// The client read it after the last line that moved keyboard focus: the
    /// focus is there, or nobody can say where.
    pub is_new: bool,
    /// The element with keyboard focus, if no line moved focus since.
    pub focus: Option<Arc<Element>>,
    /// The keys and buttons that are down.
    pub held: Vec<String>,
}

/// Names one line on the wire.
pub type LineId = u64;

/// A part of the screen, for the clipboard.
pub struct Copied {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// A checked line, ready to run.
pub struct Line<'a> {
    pub id: LineId,
    pub cmd: &'a Command,
    /// The frame the model saw when it wrote the line.
    pub frame: &'a Rc<Frame>,
    /// What a `copy` puts on the clipboard.
    pub picture: Option<Copied>,
    /// Set accessibility focus or fail: no click or keys at the element's
    /// centre instead. The gate let the line through on that condition.
    pub ax_only: bool,
    /// It is there to send what is written, and that has to leave its field.
    pub sends: bool,
    /// One message goes out by it, and not all of them have words.
    pub is_a_message: bool,
    /// They were asked or told that money goes out by it.
    pub pays: bool,
    /// It acts in a window of Dardo itself, and the gate has checked it for
    /// that.
    pub own: bool,
    /// What it acts on, if anybody knows.
    pub on: Option<&'a Element>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ran {
    pub posted: Posted,
    /// The app an `open` brought, by the name it shows.
    pub opened: Option<String>,
    /// What an `open` or a `tab` is about did not come to the front, since
    /// Background is on.
    pub stayed_behind: bool,
    /// What an `open` was to open was open already, and is in front now.
    pub was_open: bool,
    /// What a list says since the line picked something in its menu.
    pub chosen: Option<String>,
}

pub trait Hands {
    fn report(&self) -> Report;

    /// A line is about to be checked. The client may fly to where it will
    /// act; nothing is posted yet.
    fn begin(&self, cmd: &Command, frame: &Frame) -> LineId;

    /// What a click there would press, when the client can tell.
    fn under(&self, at: Point, frame: &Frame) -> LocalBoxFuture<'static, Option<Arc<Element>>>;

    /// The command of a closed menu, by the way to it, when the client can tell.
    fn command(&self, way: String) -> LocalBoxFuture<'static, Option<Arc<Element>>>;

    /// What has the keys now, when the client can tell.
    fn keys(&self) -> LocalBoxFuture<'static, Option<Arc<Element>>>;

    /// Whether it can tell what is at these places, or what has the keys when there are
    /// none: that it says nothing then means that nothing is there. Without this, nobody
    /// knows.
    fn can_tell(&self, _places: &[Point]) -> bool {
        false
    }

    /// Whether the model may write to them: it has seen that this is their chat, or
    /// somebody named them. If not, it may once it has looked. Without this,
    /// nobody says.
    fn knows(&self, _reader: &str) -> bool {
        true
    }

    /// Who may have their message already, of a list of them that the user said yes to: it
    /// is still open there. The model looks before it writes to anybody else, and is told
    /// so once. Without this, nobody has.
    fn may_have_theirs(&self) -> Option<String> {
        None
    }

    /// Whether this was pressed to pay already, and nobody knows what came of it. The model
    /// looks before it presses it again, and is told so once. Without this, it was not.
    /// `pays`: money may go out by it now.
    fn may_be_paid_by<'a>(&'a self, _button: &'a Element, _pays: bool) -> LocalBoxFuture<'a, bool> {
        Box::pin(ready(false))
    }

    /// Who gets the next message of such a list, when the model has not looked since a line
    /// can have brought another chat. What does not say itself who reads it can be of
    /// somebody else. Without this, the model has looked.
    fn unseen_chat_of(&self) -> Option<String> {
        None
    }

    /// The user is saying something. It ends when it is known what, or that it was nothing, and
    /// after a while in any case. `None`: they are not. Without this, nobody hears them.
    fn they_talk(&self) -> Option<LocalBoxFuture<'_, ()>> {
        None
    }

    /// What an app asks that was not there yet on this picture, when the client can
    /// tell.
    fn app_asks(&self, _since: &Frame) -> Option<String> {
        None
    }

    /// Post a line and wait until the client ran it. It is posted before the
    /// first `await`, so nothing can come between the last check and it.
    fn run<'a>(&'a self, line: Line<'a>) -> LocalBoxFuture<'a, Result<Ran, String>>;

    /// A line that began was never posted: take its preview back.
    fn withdraw(&self, id: LineId);

    /// How long each step of a line took. Again when more is known.
    fn clocks(&self, id: LineId, marks: &Marks);
}

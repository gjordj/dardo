//! One element of whatever app, asked for alone. Which one it is says
//! [`crate::uia::alone`].
//!
//! Nobody waits for an app that hangs: every question has a thread of its own,
//! and what has not come by then is no answer. Windows gives up on such an app
//! soon after, and so the thread ends, too.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use dardo_console::plan::Mapping;
use dardo_console::privacy::AxNode;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation2, IUIAutomationCacheRequest, IUIAutomationElement, IUIAutomationTreeWalker,
    TreeScope, TreeScope_Children, TreeScope_Element,
};

use super::{err, flag, known, parts, request};
use crate::uia::alone::{Outwards, clicked, focused};
use crate::uia::{Patterns, UiaElement, control, property};
use crate::win::probe;

/// The brain waits for twice as long, and the answer has to get there.
const WITHIN: Duration = Duration::from_millis(150);
/// Of one call into an app, in milliseconds.
const CALL_WITHIN: u32 = 150;
/// How far out from an element the desktop is looked for: a page has many groups
/// in each other. What is further out may be a dialog that nobody saw.
const DEPTH: usize = 100;
/// Elements of a dialog that are read for what it asks.
const PARTS: usize = 80;

#[derive(Clone, Copy)]
pub(super) enum Question {
    /// What a click there presses. A pixel of the screens.
    At(POINT),
    /// What has the keys.
    Focus,
}

/// In the pixels of the picture.
pub(super) fn answer(question: Question, picture: Mapping) -> Option<AxNode> {
    let (tell, told) = mpsc::channel();
    let asks = move || tell.send(look(question, picture));
    thread::Builder::new().spawn(asks).ok()?;
    told.recv_timeout(WITHIN).ok()?
}

fn look(question: Question, picture: Mapping) -> Option<AxNode> {
    let eyes = Eyes::open().ok()?;
    let around = eyes.around(question)?;
    let start_time = probe::memo_start_time();
    let node = match question {
        Question::At(_) => clicked(&around, &start_time),
        Question::Focus => focused(&around, &start_time),
    }?;
    Some(AxNode {
        rect: picture.to_picture(node.rect.map(|side| side as f64)),
        ..node
    })
}

/// UI Automation for one question, that waits for no app for long.
struct Eyes {
    uia: IUIAutomation2,
    walker: IUIAutomationTreeWalker,
    /// What an element is, without its names.
    kind: IUIAutomationCacheRequest,
    named: IUIAutomationCacheRequest,
    /// And with what is right in it.
    whole: IUIAutomationCacheRequest,
}

impl Eyes {
    fn open() -> Result<Eyes, String> {
        // SAFETY: COM is there for every thread once `win::init` has run.
        let uia: IUIAutomation2 =
            unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) }.map_err(err("CUIAutomation8"))?;
        // SAFETY: settings of the object that was just made.
        let walker = unsafe {
            uia.SetConnectionTimeout(CALL_WITHIN).map_err(err("timeout"))?;
            uia.SetTransactionTimeout(CALL_WITHIN).map_err(err("timeout"))?;
            uia.ControlViewWalker().map_err(err("walker"))?
        };
        let with_children = TreeScope(TreeScope_Element.0 | TreeScope_Children.0);
        let kind = [&property::KIND[..], &property::TAKES].concat();
        let named = [&kind[..], &property::NAMES].concat();
        Ok(Eyes {
            kind: request(&uia, TreeScope_Element, &kind)?,
            named: request(&uia, TreeScope_Element, &named)?,
            whole: request(&uia, with_children, &named)?,
            uia,
            walker,
        })
    }

    /// What the question is about first, and all that it is in, as far as a password
    /// field. `None`: one of them does not answer, and nobody knows what is around it.
    fn around(&self, question: Question) -> Option<Around<'_>> {
        // SAFETY: calls on the client of this thread.
        let first = unsafe {
            match question {
                Question::At(place) => self.uia.ElementFromPointBuildCache(place, &self.kind),
                Question::Focus => self.uia.GetFocusedElementBuildCache(&self.kind),
            }
        };
        let mut all = vec![first.ok()?];
        while !known(&all[all.len() - 1]).is_password {
            // SAFETY: an element from this thread's client.
            match unsafe { self.walker.GetParentElementBuildCache(&all[all.len() - 1], &self.kind) } {
                Ok(outer) if all.len() < DEPTH => all.push(outer),
                // The desktop is in nothing.
                Err(nothing) if nothing.code().is_ok() => break,
                _ => return None,
            }
        }
        Some(Around {
            kinds: all.iter().map(kind).collect(),
            all,
            eyes: self,
        })
    }

    /// With its names, and with what is in it until `left` is used up.
    fn whole(&self, of: &IUIAutomationElement, left: &mut usize) -> Option<UiaElement> {
        // SAFETY: an element from this thread's client.
        let of = unsafe { of.BuildUpdatedCache(&self.whole) }.ok()?;
        let mut whole = known(&of);
        for part in parts(&of) {
            if *left == 0 {
                break;
            }
            *left -= 1;
            let itself = known(&part);
            // Nothing is in a text, and what is in a password field is asked for
            // by nobody.
            let is_all = itself.is_password || itself.control_type == control::TEXT;
            whole.children.push(match is_all {
                true => itself,
                false => self.whole(&part, left)?,
            });
        }
        Some(whole)
    }
}

/// With what a click on it does.
fn kind(of: &IUIAutomationElement) -> UiaElement {
    let has = |id| flag(of, id) == Some(true);
    UiaElement {
        patterns: Patterns {
            invoke: has(property::HAS_INVOKE),
            toggle: has(property::HAS_TOGGLE),
            selection_item: has(property::HAS_SELECTION_ITEM),
            value: has(property::HAS_VALUE) && flag(of, property::VALUE_IS_READ_ONLY) == Some(false),
            ..Patterns::default()
        },
        ..known(of)
    }
}

struct Around<'a> {
    eyes: &'a Eyes,
    all: Vec<IUIAutomationElement>,
    kinds: Vec<UiaElement>,
}

impl Outwards for Around<'_> {
    fn kinds(&self) -> &[UiaElement] {
        &self.kinds
    }

    fn named(&self, nth: usize) -> Option<UiaElement> {
        // SAFETY: an element from this thread's client.
        let named = unsafe { self.all.get(nth)?.BuildUpdatedCache(&self.eyes.named) };
        Some(known(&named.ok()?))
    }

    fn whole(&self, nth: usize) -> Option<UiaElement> {
        let mut left = PARTS;
        self.eyes.whole(self.all.get(nth)?, &mut left)
    }
}

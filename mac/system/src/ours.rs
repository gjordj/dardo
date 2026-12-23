//! What accessibility says of Freefall's own windows. Only its main thread can
//! tell: another one would wait for that, with accessibility locked for
//! everybody.

use std::any::Any;
use std::sync::Arc;
use std::time::Duration;

use objc2::MainThreadMarker;

use crate::element::{Answer, Attribute, Element, Handle, Unanswered};
use crate::main_thread::ask_on_main;
use crate::place::Point;

/// What each window has as its identifier that lies over the screen for the
/// user: with the companion, a question, an answer.
pub const OVERLAY_ID: &str = "freefall.overlay";

/// An element of this very process. No press goes to it: one through
/// accessibility counts as the user's. The app says nothing of what lies over the
/// screen, where their Yes and their Stop are.
pub struct Ours {
    element: Handle,
    /// How long the main thread may be at something else.
    patience: Duration,
}

impl Ours {
    pub fn new(element: Handle, patience: Duration) -> Ours {
        Ours { element, patience }
    }

    /// `None`: it is still to come.
    fn on_main<T: Send + 'static>(&self, call: impl FnOnce(&Handle) -> T + Send + 'static) -> Option<T> {
        if MainThreadMarker::new().is_some() {
            return Some(call(&self.element));
        }
        let element = self.element.clone();
        ask_on_main(self.patience, move |_| call(&element))
    }
}

impl Element for Ours {
    fn pid(&self) -> i32 {
        self.element.pid()
    }

    fn ask(&self, names: &[&str]) -> Vec<Answer<Attribute>> {
        let (wanted, patience) = (
            names.iter().map(|name| name.to_string()).collect::<Vec<_>>(),
            self.patience,
        );
        let answers = self.on_main(move |element| {
            let names: Vec<_> = wanted.iter().map(String::as_str).collect();
            let answers = element.ask(&names).into_iter();
            answers
                .map(|answer| Ok(answer?.and_then(|value| found_in(element, value, patience))))
                .collect()
        });
        answers.unwrap_or_else(|| vec![Err(Unanswered::NoReply); names.len()])
    }

    fn can_set(&self, name: &str) -> bool {
        let name = name.to_string();
        self.on_main(move |element| element.can_set(&name)).unwrap_or_default()
    }

    fn set(&self, name: &str, value: Attribute) -> bool {
        let name = name.to_string();
        // Late is not never.
        self.on_main(move |element| element.set(&name, value)).unwrap_or(true)
    }

    fn actions(&self) -> Vec<String> {
        Vec::new()
    }

    fn perform(&self, _: &str) -> bool {
        false
    }

    fn at(&self, point: Point) -> Option<Handle> {
        let patience = self.patience;
        self.on_main(move |element| {
            let found = element.at(point).filter(|found| !is_over_the_screen(found))?;
            Some(Arc::new(Ours::new(found, patience)) as Handle)
        })?
    }

    fn is(&self, other: &dyn Element) -> bool {
        self.element.is(other)
    }

    /// Whoever compares two of them wants what is in here.
    fn as_any(&self) -> &dyn Any {
        self.element.as_any()
    }
}

/// `None`: there is nothing that anybody may know of.
fn found_in(asked: &Handle, value: Attribute, patience: Duration) -> Option<Attribute> {
    let is_app = || asked.text("AXRole").as_deref() == Some("AXApplication");
    let ours = |found: Handle| Arc::new(Ours::new(found, patience)) as Handle;
    Some(match value {
        Attribute::Element(found) if is_app() && is_over_the_screen(&found) => return None,
        Attribute::Element(found) => Attribute::Element(ours(found)),
        Attribute::Elements(mut found) => {
            if is_app() {
                found.retain(|found| !is_over_the_screen(found));
            }
            Attribute::Elements(found.into_iter().map(ours).collect())
        }
        value => value,
    })
}

fn is_over_the_screen(element: &Handle) -> bool {
    element.clone().outwards().any(|(_, facts)| facts.id == OVERLAY_ID)
}

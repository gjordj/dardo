//! Whether a page is in front in its window, or in a tab behind another one. No page says that of itself, but its app
//! says what is at a place.

use std::time::Duration;

use dardo_system::{Answer, Attribute, Handle, Rect, Unanswered};

use super::ask::{WEB_AREA, ask, element, place_of};
use crate::budget::after;

/// At so many places of a page its app is asked what is there, until one tells which page it is: a field can be scrolled
/// away.
const PLACES: usize = 3;
/// No app needs so long to say that nothing is at a place. One that is busy says nothing either, once nobody waits for it
/// any more: `PATIENCE` in `mac.rs`.
const BUSY: Duration = Duration::from_millis(300);

/// What a field is in.
#[derive(Clone)]
pub(super) struct Within {
    window: Handle,
    /// The outermost page around it. `None`: it is in none.
    outermost: Option<Handle>,
    /// The nearest one, or else the window.
    pub nearest: Handle,
}

impl Within {
    pub fn window(window: &Handle) -> Within {
        Within {
            window: window.clone(),
            outermost: None,
            nearest: window.clone(),
        }
    }

    /// For what is on that page of it.
    pub fn on(&self, page: &Handle) -> Within {
        Within {
            window: self.window.clone(),
            outermost: self.outermost.clone().or_else(|| Some(page.clone())),
            nearest: page.clone(),
        }
    }

    pub fn is_in_a_page(&self) -> bool {
        self.outermost.is_some()
    }

    /// Whether both are in the same tab, or in none.
    pub fn is_with(&self, other: &Within) -> bool {
        match (&self.outermost, &other.outermost) {
            (Some(one), Some(other)) => one.is(&**other),
            (one, other) => one.is_none() && other.is_none(),
        }
    }
}

/// The pages of an app. Each is asked for once.
pub(super) struct Tabs<'a> {
    app: &'a Handle,
    /// After such a silence it is busy.
    busy: Duration,
    known: Vec<(Within, Option<bool>)>,
}

impl<'a> Tabs<'a> {
    pub fn of(app: &'a Handle) -> Tabs<'a> {
        Tabs {
            app,
            busy: BUSY,
            known: vec![],
        }
    }

    /// Whether the page that is `within` is in front. `fields`: those that are known on it. `Ok(None)`: nobody says so,
    /// or it is in no page.
    pub fn is_in_front(&mut self, within: &Within, fields: impl Iterator<Item = &'a Handle>) -> Answer<bool> {
        let Some(page) = &within.outermost else {
            return Ok(None);
        };
        if let Some((_, is_in_front)) = self.known.iter().find(|(known, _)| known.is_with(within)) {
            return Ok(*is_in_front);
        }
        let says = |place: Result<Rect, Unanswered>| match self.there(place?)? {
            Some(there) => is_on(page, &within.window, there),
            None => Ok(None),
        };
        // One that its page has removed says no place and does not count: a code can have had a box for each digit.
        let places = fields.filter_map(|field| place_of(field).transpose());
        let is_in_front = places
            .take(PLACES)
            .find_map(|place| says(place).transpose())
            .transpose()?;
        self.known.push((within.clone(), is_in_front));
        Ok(is_in_front)
    }

    /// What its app says is at that place. It says nothing where nothing is, and nothing either while it is busy.
    fn there(&self, place: Rect) -> Answer<Handle> {
        let is_late = after(self.busy);
        let there = self.app.at(place.center());
        let hangs = || matches!(self.app.ask(&["AXRole"]).first(), Some(Err(Unanswered::NoReply)));
        match there {
            // After a long silence no picture waits for the answer to another question.
            None if is_late() || hangs() => Err(Unanswered::NoReply),
            there => Ok(there),
        }
    }
}

/// Whether what is at a place is on that page, and not on another one of the same window. `Ok(None)`: it is on none, as a
/// bar of the browser that a field was scrolled under, or in another window that lies over this one.
fn is_on(page: &Handle, window: &Handle, there: Handle) -> Answer<bool> {
    let (mut is_on_another, mut is_in_the_window) = (false, false);
    let mut next = Some(there);
    while let Some(around) = next {
        if around.is(&**page) {
            return Ok(Some(true));
        }
        is_in_the_window |= around.is(&**window);
        let [role, parent] = ask(&around, ["AXRole", "AXParent"]);
        is_on_another |= matches!(role, Ok(Some(Attribute::Text(role))) if role == WEB_AREA);
        next = match element(parent) {
            // It is gone by now, and nobody knows what it was in.
            Err(Unanswered::Failed) => return Ok(None),
            parent => parent?,
        };
    }
    Ok((is_on_another && is_in_the_window).then_some(false))
}

#[cfg(test)]
mod tests;

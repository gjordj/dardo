//! What a tab or a window of a terminal shows, for as long as somebody watches it. Its text is read where it is, also
//! while another tab is on, and nothing of it is kept but a sum.

use std::hash::{DefaultHasher, Hash, Hasher};

use dardo_lines::clean;
use dardo_lines::session::{end_of, holds, stands};
use dardo_protocol::brain::Stands;
use dardo_system::{Answer, Attribute, Desk, Handle, Process, Unanswered};

/// What the text of a terminal is in.
const TEXT: &str = "AXTextArea";
/// What that can be in.
const AROUND: [&str; 4] = ["AXGroup", "AXSplitGroup", "AXScrollArea", "AXOpaqueProviderGroup"];
/// The most elements of a window to look at before its text.
const MOST: usize = 150;

pub struct Watched {
    app: Process,
    /// Its text.
    field: Handle,
    /// The tab, or the window when it has none.
    titled: Handle,
    /// As it was called last.
    name: String,
    /// Of what it showed last.
    sum: Option<u64>,
}

/// How it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub name: String,
    pub stands: Stands,
    pub changed: bool,
    /// The keys of its app go there.
    pub has_keys: bool,
    /// What somebody asked about is written there alone.
    pub holds: Option<bool>,
}

impl Watched {
    pub(crate) fn new(app: Process, field: Handle, titled: Handle, name: &str) -> Watched {
        Watched {
            app,
            field,
            titled,
            name: name.into(),
            sum: None,
        }
    }

    /// Of its app.
    pub fn pid(&self) -> i32 {
        self.app.pid
    }

    pub(crate) fn field(&self) -> &Handle {
        &self.field
    }

    /// Both are the same tab or window.
    pub fn is(&self, other: &Watched) -> bool {
        self.field.is(&*other.field)
    }

    /// `None`: its app is busy, and says nothing now. `written`: somebody wants to know whether that is written there.
    pub fn look(&mut self, desk: &dyn Desk, written: Option<&str>) -> Option<Look> {
        let shown = match desk.process(self.app.pid) == Some(self.app) {
            true => text_of(&self.field).ok()?,
            false => None,
        };
        let Some(shown) = shown else {
            return Some(Look {
                name: self.name.clone(),
                stands: Stands::Gone,
                changed: false,
                has_keys: false,
                holds: None,
            });
        };
        if let Some(name) = name_of(&self.titled) {
            self.name = name;
        }
        let mut sum = DefaultHasher::new();
        end_of(&shown).hash(&mut sum);
        let sum = Some(sum.finish());
        let has_keys = desk.elements(self.app.pid).focused();
        Some(Look {
            name: self.name.clone(),
            stands: stands(&shown),
            changed: std::mem::replace(&mut self.sum, sum) != sum,
            has_keys: has_keys.is_some_and(|focused| focused.is(&*self.field)),
            holds: written.map(|written| holds(&shown, written)),
        })
    }
}

/// `Ok(None)`: it is gone. The error: its app does not say.
pub(crate) fn text_of(field: &Handle) -> Answer<String> {
    let mut asked = field.ask(&["AXRole", "AXValue"]).into_iter();
    let mut next = || match asked.next() {
        Some(Err(Unanswered::Failed)) | None => Ok(None),
        Some(said) => said,
    };
    let (role, text) = (next()?, next()?);
    Ok(role.map(|_| text.and_then(Attribute::text).unwrap_or_default()))
}

/// The text in a window: of several beside each other the one that has the keys, or else the first.
pub(crate) fn text_in(window: &Handle, app: &Handle) -> Option<Handle> {
    let is_text = |element: &Handle| element.text("AXRole").as_deref() == Some(TEXT);
    let is_there = |element: &Handle| element.element("AXWindow").is_some_and(|its| its.is(&**window));
    if let Some(focused) = app.focused().filter(|focused| is_text(focused) && is_there(focused)) {
        return Some(focused);
    }
    let mut left = window.children();
    left.reverse();
    let mut looked = 0;
    while let Some(element) = left.pop().filter(|_| looked < MOST) {
        looked += 1;
        match element.text("AXRole").as_deref() {
            Some(TEXT) => return Some(element),
            Some(role) if AROUND.contains(&role) => left.extend(element.children().into_iter().rev()),
            _ => {}
        }
    }
    None
}

fn name_of(titled: &Handle) -> Option<String> {
    let names = titled.read(&["AXTitle", "AXDescription"]).into_iter().flatten();
    let mut names = names.filter_map(Attribute::text).map(|name| clean(&name));
    names.find(|name| !name.is_empty())
}

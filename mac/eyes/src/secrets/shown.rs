//! The password fields that were found. A page makes a plain field of one to show what is in it, and what it is called
//! may not say so: it hides the same as before, until its page is gone.

use std::sync::{Mutex, MutexGuard, PoisonError};

use dardo_system::{Facts, Handle, Rect, Unanswered};

/// More than all pages that somebody has open.
const MOST: usize = 64;
/// Rounding alone moves a field by less.
const NEAR: f64 = 1.0;

/// Nothing is asked of an app while the lock is held.
pub(crate) struct Shown(Mutex<Vec<Field>>);

struct Field {
    /// The page or the window that it is in.
    page: Handle,
    element: Handle,
    facts: Facts,
}

impl Field {
    /// Some pages put another field in its place to show it.
    fn is(&self, element: &Handle, facts: &Facts) -> bool {
        let is_in_its_place = || {
            self.element.pid() == element.pid()
                && names(&self.facts) == names(facts)
                && self
                    .facts
                    .area
                    .zip(facts.area)
                    .is_some_and(|(one, other)| is_near(one, other))
        };
        self.element.is(&**element) || is_in_its_place()
    }
}

fn names(facts: &Facts) -> [&str; 6] {
    let Facts {
        title,
        label,
        placeholder,
        help,
        id,
        inside,
        ..
    } = facts;
    [title, label, placeholder, help, id, inside]
}

fn is_near(one: Rect, other: Rect) -> bool {
    let differences = [one.x - other.x, one.y - other.y, one.w - other.w, one.h - other.h];
    differences.iter().all(|difference| difference.abs() <= NEAR)
}

impl Shown {
    pub const fn new() -> Shown {
        Shown(Mutex::new(Vec::new()))
    }

    /// This one is for a password, as it is now.
    pub fn note(&self, page: &Handle, element: &Handle, facts: Facts) {
        let mut fields = self.fields();
        let found = Field {
            page: page.clone(),
            element: element.clone(),
            facts,
        };
        let known = fields.iter().position(|field| field.is(element, &found.facts));
        // The one that was noted last is the last one.
        let too_many = (fields.len() == MOST).then_some(0);
        if let Some(at) = known.or(too_many) {
            fields.remove(at);
        }
        fields.push(found);
    }

    /// What an element is, and one that was for a password still is.
    pub fn as_it_was(&self, element: &Handle, facts: Facts) -> Facts {
        let is_known = facts.can_hide() && self.fields().iter().any(|field| field.is(element, &facts));
        match is_known {
            true => facts.as_a_secret(),
            false => facts,
        }
    }

    /// Those of that app whose page is gone. A page in a tab behind is not.
    pub fn forget_the_gone(&self, app: i32) {
        let pages: Vec<Handle> = self
            .fields()
            .iter()
            .filter(|field| field.element.pid() == app)
            .map(|field| field.page.clone())
            .collect();
        for page in pages {
            if matches!(page.ask(&["AXRole"]).first(), Some(Err(Unanswered::Failed))) {
                self.fields().retain(|field| !field.page.is(&*page));
            }
        }
    }

    fn fields(&self) -> MutexGuard<'_, Vec<Field>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_system::testing::FakeElement;

    use super::*;

    const APP: i32 = 42;
    const PLACE: Rect = Rect::new(10.0, 20.0, 100.0, 22.0);

    fn field(place: Rect) -> Arc<FakeElement> {
        FakeElement::new("AXTextField").of(APP).placed(place)
    }

    fn page() -> Arc<FakeElement> {
        FakeElement::new("AXWebArea")
    }

    fn note(shown: &Shown, page: &Arc<FakeElement>, field: &Arc<FakeElement>) {
        let (page, field): (Handle, Handle) = (page.clone(), field.clone());
        let facts = field.facts().unwrap();
        shown.note(&page, &field, facts);
    }

    fn has(shown: &Shown, field: &Arc<FakeElement>) -> bool {
        let field: Handle = field.clone();
        shown.as_it_was(&field, field.facts().unwrap()).is_secret()
    }

    #[test]
    fn it_is_the_same_one_wherever_it_moves_and_the_one_in_its_place() {
        let (shown, page, password) = (Shown::new(), page(), field(PLACE));
        note(&shown, &page, &password);
        let _ = password.clone().placed(Rect::new(10.0, 400.0, 100.0, 22.0));
        assert!(has(&shown, &password), "the page was scrolled");
        assert!(has(&shown, &field(Rect::new(10.4, 20.0, 100.0, 21.5))));
        for (what, other) in [
            ("elsewhere", field(Rect::new(10.0, 60.0, 100.0, 22.0))),
            ("called something else", field(PLACE).titled("Email")),
            ("of another app", field(PLACE).of(7)),
            ("nowhere", FakeElement::new("AXTextField").of(APP)),
        ] {
            assert!(!has(&shown, &other), "{what}");
        }
    }

    #[test]
    fn it_is_known_until_its_page_is_gone() {
        let (shown, page, password) = (Shown::new(), page(), field(PLACE));
        note(&shown, &page, &password);
        note(&shown, &page, &password);
        assert_eq!(shown.fields().len(), 1);
        shown.forget_the_gone(APP);
        let _ = page.clone().silent_on("AXRole", Unanswered::NoReply);
        shown.forget_the_gone(APP);
        assert!(has(&shown, &password), "its app is busy");
        let _ = page.silent_on("AXRole", Unanswered::Failed);
        shown.forget_the_gone(APP + 1);
        assert!(has(&shown, &password), "another app was looked at");
        shown.forget_the_gone(APP);
        assert!(!has(&shown, &password));
    }

    #[test]
    fn it_does_not_grow_without_end() {
        let (shown, page) = (Shown::new(), page());
        let fields: Vec<_> = (0..MOST + 1)
            .map(|at| field(Rect::new(0.0, 30.0 * at as f64, 100.0, 22.0)))
            .collect();
        for field in &fields {
            note(&shown, &page, field);
        }
        assert!(!has(&shown, &fields[0]) && fields[1..].iter().all(|field| has(&shown, field)));
    }
}

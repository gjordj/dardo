//! The fields that were found to hide something. A page makes a plain field of one for a password to show what is in it,
//! and what it is called may not say so: it hides the same as before, until its page is gone. And "Month" was one of a
//! card only beside the number of that card.

use std::mem::take;
use std::sync::{Mutex, MutexGuard, PoisonError};

use dardo_lines::secrets::Secret;
use dardo_system::{Facts, Handle, Rect, Unanswered};

use super::ask::{WEB_AREA, area, ask};
use super::names::Names;

/// More than all pages that somebody has open.
const MOST: usize = 64;
/// Rounding alone moves a field by less.
const NEAR: f64 = 1.0;

/// Nothing is asked of an app while a lock is held.
pub(crate) struct Shown {
    fields: Mutex<Vec<Field>>,
    names: Mutex<Names>,
}

pub(super) struct Field {
    /// The page or the window that it is in.
    page: Handle,
    element: Handle,
    /// They say what it hides.
    facts: Facts,
    /// There are no dots in it, so that it can be read on the screen.
    is_open: bool,
    /// The last look found it. A page in a tab behind is not in its window.
    is_there: bool,
}

impl Field {
    pub fn new(page: Handle, element: Handle, facts: Facts, is_open: bool) -> Field {
        Field {
            page,
            element,
            facts,
            is_open,
            is_there: true,
        }
    }

    /// A page that Dardo does not look into. It is as long as all that is on it: what it is in shows how much of it
    /// is to see.
    pub fn whole(page: Handle, facts: Facts) -> Field {
        let around = page.element("AXParent").unwrap_or_else(|| page.clone());
        Field::new(page, around, facts.hiding(Secret::Password), true)
    }

    fn is_page(&self) -> bool {
        self.facts.role == WEB_AREA
    }

    fn is_open_in(&self, app: i32) -> bool {
        self.is_open && self.is_there && self.element.pid() == app
    }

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
        Shown {
            fields: Mutex::new(Vec::new()),
            names: Mutex::new(Names::new()),
        }
    }

    /// For a look at that app. Whoever takes them brings them back with [`Shown::saw`].
    pub(super) fn names(&self, app: i32) -> Names {
        take(&mut *self.names.lock().unwrap_or_else(PoisonError::into_inner)).next(app)
    }

    /// What a look through that app found. `is_whole`: it came to the end.
    pub(super) fn saw(&self, app: i32, names: Names, found: Vec<Field>, is_whole: bool) {
        *self.names.lock().unwrap_or_else(PoisonError::into_inner) = names;
        let mut fields = self.fields();
        // One of another look that took longer than this one is from before.
        for field in fields.iter_mut().filter(|field| is_whole && field.element.pid() == app) {
            field.is_there = false;
        }
        for found in found {
            fields.retain(|field| !field.is(&found.element, &found.facts));
            fields.push(found);
        }
        // The ones that were found last are the last ones.
        let too_many = fields.len().saturating_sub(MOST);
        fields.drain(..too_many);
    }

    /// What an element is, and what it was found to hide it still hides.
    pub fn as_it_was(&self, element: &Handle, facts: Facts) -> Facts {
        let can_hide = facts.can_hide() || facts.is_list();
        let known = || {
            let fields = self.fields();
            let known = fields.iter().find(|field| field.is(element, &facts))?;
            known.facts.hides()
        };
        match can_hide.then(known).flatten() {
            Some(what) => facts.hiding(what),
            None => facts,
        }
    }

    /// Where those of that app are at this moment that can be read on the screen: a page scrolls faster than anybody
    /// looks through it. Nothing is asked where there is none, and that is nearly always.
    pub fn open(&self, app: i32) -> Result<Vec<Rect>, Unanswered> {
        let fields = self.fields();
        let open: Vec<Handle> = fields
            .iter()
            .filter(|field| field.is_open_in(app))
            .map(|field| field.element.clone())
            .collect();
        drop(fields);
        let mut places = vec![];
        for element in open {
            let [position, size] = ask(&element, ["AXPosition", "AXSize"]);
            match area(position, size) {
                Ok(area) => places.extend(area),
                // It is gone.
                Err(Unanswered::Failed) => {}
                Err(why) => return Err(why),
            }
        }
        Ok(places)
    }

    /// Whether there is one to ask for.
    pub fn has_open(&self, app: i32) -> bool {
        self.fields().iter().any(|field| field.is_open_in(app))
    }

    /// Whether it is on a page that Dardo does not look into. Nothing is asked of an app that shows none.
    pub fn is_on_a_closed_page(&self, element: &Handle) -> bool {
        let app = element.pid();
        let pages: Vec<Handle> = self
            .fields()
            .iter()
            .filter(|field| field.is_page() && field.is_open_in(app))
            .map(|field| field.page.clone())
            .collect();
        let is_one = |around: &Handle| pages.iter().any(|page| page.is(&**around));
        !pages.is_empty() && element.clone().outwards().any(|(around, _)| is_one(&around))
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
        self.fields.lock().unwrap_or_else(PoisonError::into_inner)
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
        shown.saw(APP, Names::new(), vec![found(page, field)], false);
    }

    /// For a password, and it can be read.
    fn found(page: &Arc<FakeElement>, field: &Arc<FakeElement>) -> Field {
        let (page, field): (Handle, Handle) = (page.clone(), field.clone());
        let facts = field.facts().unwrap().hiding(Secret::Password);
        Field::new(page, field, facts, true)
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
    fn what_was_beside_a_card_is_still_of_it_and_a_list_as_well() {
        let shown = Shown::new();
        for month in [field(PLACE), FakeElement::new("AXPopUpButton").of(APP).placed(PLACE)] {
            let element: Handle = month.titled("Month");
            let facts = || element.facts().unwrap();
            assert_eq!(shown.as_it_was(&element, facts()).hides(), None);
            let of_a_card = Field::new(page(), element.clone(), facts().hiding(Secret::Card), true);
            shown.saw(APP, Names::new(), vec![of_a_card], true);
            assert_eq!(shown.as_it_was(&element, facts()).hides(), Some(Secret::Card));
            shown.fields().clear();
        }
    }

    #[test]
    fn only_those_that_can_be_read_are_asked_where_they_are_now() {
        let (shown, page) = (Shown::new(), page());
        let (open, dots, elsewhere) = (field(PLACE), field(PLACE).titled("Again"), field(PLACE).of(7));
        let with_dots = Field {
            is_open: false,
            ..found(&page, &dots)
        };
        shown.saw(
            APP,
            Names::new(),
            vec![found(&page, &open), with_dots, found(&page, &elsewhere)],
            true,
        );
        let reads = |field: &Arc<FakeElement>| field.reads();
        let before = [&dots, &elsewhere].map(reads);
        let below = Rect::new(10.0, 500.0, 100.0, 22.0);
        let _ = open.clone().placed(below);
        assert_eq!(shown.open(APP), Ok(vec![below]));
        assert_eq!([&dots, &elsewhere].map(reads), before);
        assert!(shown.has_open(APP) && !shown.has_open(8));
        assert_eq!(shown.open(8), Ok(vec![]));
        // Its app is busy, so nobody knows whether a picture shows it.
        let _ = open.clone().silent_on("AXPosition", Unanswered::NoReply);
        assert_eq!(shown.open(APP), Err(Unanswered::NoReply));
        let _ = open.clone().silent_on("AXPosition", Unanswered::Failed);
        assert_eq!(shown.open(APP), Ok(vec![]), "it is gone");
        // Another tab is in front of its page.
        shown.saw(APP, Names::new(), vec![], false);
        assert!(shown.has_open(APP), "nobody looked through all of it");
        shown.saw(APP, Names::new(), vec![], true);
        assert!(!shown.has_open(APP));
        assert!(has(&shown, &open), "and it is one still");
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

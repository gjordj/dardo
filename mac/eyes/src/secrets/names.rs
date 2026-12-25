//! What the fields of an app are called, from one look at it to the next. A long form has sixty of them and is looked at
//! twice a second, and each question goes to its app and back.

use dardo_system::{Facts, Handle, Rect};

/// So many of those that are known are asked again in each look, and others in the next one: a page can give a field
/// another name.
const AGAIN: usize = 8;

#[derive(Default)]
pub(super) struct Names {
    app: i32,
    /// Its number.
    look: usize,
    /// Those of the last look, in the order in which they were found.
    before: Vec<(Handle, Facts)>,
    now: Vec<(Handle, Facts)>,
}

impl Names {
    pub const fn new() -> Names {
        Names {
            app: 0,
            look: 0,
            before: Vec::new(),
            now: Vec::new(),
        }
    }

    /// For the next look, which is at that app.
    pub fn next(self, app: i32) -> Names {
        Names {
            app,
            look: self.look + 1,
            before: if self.app == app { self.now } else { vec![] },
            now: vec![],
        }
    }

    /// `kind`: its role, its subrole and where it is, as they are now. `None`: it does not say.
    pub fn of(&mut self, element: &Handle, kind: &Facts) -> Option<Facts> {
        let at = self.now.len();
        let is_it = |known: &&(Handle, Facts)| known.0.is(&**element);
        // Nearly always it is the same one as the last time.
        let same = self.before.get(at).filter(is_it);
        let known = same.or_else(|| self.before.iter().find(is_it));
        let turns = self.before.len().div_ceil(AGAIN).max(1);
        let is_its_turn = at / AGAIN == self.look % turns;
        let looks_the_same = |known: &Facts| known.subrole == kind.subrole && size(known) == size(kind);
        let facts = match known {
            Some((_, known)) if !is_its_turn && looks_the_same(known) => Facts {
                area: kind.area,
                ..known.clone()
            },
            _ => element.facts()?,
        };
        self.now.push((element.clone(), facts.clone()));
        Some(facts)
    }
}

/// A page that scrolls moves all of its fields.
fn size(facts: &Facts) -> Option<(f64, f64)> {
    facts.area.map(|Rect { w, h, .. }| (w, h))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use dardo_system::testing::FakeElement;

    use super::*;

    const APP: i32 = 42;

    fn field(n: usize) -> Arc<FakeElement> {
        let field = FakeElement::new("AXTextField").titled(&format!("Question {n}"));
        field.placed(Rect::new(10.0, 30.0 * n as f64, 200.0, 20.0))
    }

    /// Looks at all of them once, and says how many were asked.
    fn look(names: Names, app: i32, fields: &[Arc<FakeElement>]) -> (Names, usize) {
        let mut names = names.next(app);
        let asked = |field: &Arc<FakeElement>| {
            let element: Handle = field.clone();
            let kind = element.facts().unwrap();
            let before = field.reads();
            assert_eq!(names.of(&element, &kind), Some(kind));
            field.reads() - before
        };
        let asked = fields.iter().map(asked).sum();
        (names, asked)
    }

    #[test]
    fn a_long_form_is_asked_once_and_then_a_few_at_a_time() {
        let fields: Vec<_> = (0..60).map(field).collect();
        let (mut names, first) = look(Names::new(), APP, &fields);
        assert_eq!(first, 60);
        let mut asked = vec![];
        for _ in 0..8 {
            let (next, again) = look(names, APP, &fields);
            names = next;
            asked.push(again);
        }
        asked.sort();
        assert_eq!(asked, [4, 8, 8, 8, 8, 8, 8, 8], "and all of them in four seconds");
        assert_eq!(look(names, 7, &fields).1, 60, "another app");
    }

    #[test]
    fn another_one_and_one_that_looks_different_are_asked_at_once() {
        let mut fields: Vec<_> = (0..60).map(field).collect();
        let (names, _) = look(Names::new(), APP, &fields);
        let _wider = fields[50].clone().placed(Rect::new(10.0, 1500.0, 300.0, 20.0));
        let _lower = fields[51].clone().placed(Rect::new(10.0, 1700.0, 200.0, 20.0));
        fields.insert(40, field(99));
        // Two more than those whose turn it is.
        assert_eq!(look(names, APP, &fields).1, 10);
    }

    #[test]
    fn a_short_form_is_asked_each_time() {
        let fields: Vec<_> = (0..AGAIN).map(field).collect();
        let (names, _) = look(Names::new(), APP, &fields);
        assert_eq!(look(names, APP, &fields).1, AGAIN);
    }
}

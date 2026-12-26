//! What holds a picture when an app is too busy to say where its fields are that can be read. Nothing asks for a password
//! then, and nobody has to close anything.

use dardo_system::{Rect, Unanswered};

use super::focus::{Focus, Keys, Scope, unsaid};
use super::shown::Shown;
use crate::hold::Hold;

/// What has the keys, and where the fields are at this moment that can be read.
pub(super) fn with_open(focus: Focus, scope: Scope, keys: &dyn Keys, shown: &Shown) -> (Focus, Vec<Rect>) {
    match scope.app().map_or(Ok(vec![]), |app| shown.open(&keys.app_of(app))) {
        Ok(open) => (focus, open),
        Err(why) => (nowhere(why, keys.are_secret()), vec![]),
    }
}

/// The same when no answer came in time.
pub(super) fn late(scope: Scope, shown: &Shown, are_secret: bool) -> (Focus, Vec<Rect>) {
    let focus = match scope.app().is_some_and(|app| shown.has_open(app)) {
        true => nowhere(Unanswered::NoReply, are_secret),
        false => unsaid(Hold::FocusUnknown, are_secret),
    };
    (focus, vec![])
}

/// Of a field that can be read nobody knows where it is by now. This passes by itself, but whoever types a secret has to
/// hear of that.
fn nowhere(why: Unanswered, are_secret: bool) -> Focus {
    Focus::Unsure(match Hold::from(why) {
        Hold::FocusUnknown if !are_secret => Hold::AppIsBusy,
        why => why,
    })
}

#[cfg(test)]
mod tests {
    use std::slice;
    use std::sync::Arc;

    use dardo_system::testing::FakeElement;
    use dardo_system::{Attribute, Handle};

    use super::super::ask::WEB_AREA;
    use super::super::focus::find;
    use super::super::focus::testing::FakeKeys;
    use super::super::scan::{ELEMENTS, scan};
    use super::*;
    use crate::budget::Budget;
    use crate::budget::testing::never;

    const APP: i32 = 42;
    const PLACE: Rect = Rect::new(10.0, 20.0, 100.0, 22.0);

    /// A page with a field of that name, and somebody has looked through it.
    fn page_with(name: &str) -> (FakeKeys, Arc<FakeElement>, Shown) {
        let element = |role| FakeElement::new(role).of(APP);
        let field = element("AXTextField").titled(name).placed(PLACE);
        let page = element(WEB_AREA).around(slice::from_ref(&field));
        let window = element("AXWindow").around(&[page]);
        let app = element("AXApplication").with("AXWindows", Attribute::Elements(vec![window]));
        let (keys, shown) = (FakeKeys::with(&app), Shown::new());
        let app: Handle = app;
        scan(&app, Budget::new(ELEMENTS, &never), &shown);
        (keys, field, shown)
    }

    /// Why no picture leaves, and what is black in one.
    fn told((focus, open): (Focus, Vec<Rect>)) -> (Option<Hold>, Vec<Rect>) {
        match focus {
            Focus::Harmless => (None, open),
            Focus::Unsure(hold) => (Some(hold), open),
            _ => panic!("nothing in it has the keys"),
        }
    }

    #[test]
    fn a_page_that_is_busy_is_no_question_for_a_password() {
        let scope = Scope::App(APP);
        for (name, secret, hides, held) in [
            ("Card number", false, vec![PLACE], Some(Hold::AppIsBusy)),
            ("Card number", true, vec![PLACE], Some(Hold::FocusUnknown)),
            ("Email", false, vec![], None),
            ("Email", true, vec![], Some(Hold::FocusUnknown)),
        ] {
            let (keys, field, shown) = page_with(name);
            let keys = FakeKeys { secret, ..keys };
            let picture = || told(with_open(find(scope, &keys), scope, &keys, &shown));
            assert_eq!(picture(), (None, hides.clone()), "{name}, {secret}: it answers");
            assert_eq!(told(late(scope, &shown, secret)), (held, vec![]), "{name}, {secret}");
            // It says at once what has the keys, and hangs after that.
            let _ = field.silent_on("AXPosition", Unanswered::NoReply);
            let held = held.filter(|_| !hides.is_empty());
            assert_eq!(picture(), (held, vec![]), "{name}, {secret}");
        }
    }

    #[test]
    fn whoever_may_not_ask_hears_of_that() {
        let (keys, field, shown) = page_with("Card number");
        let _ = field.silent_on("AXPosition", Unanswered::NotAllowed);
        let picture = with_open(Focus::Harmless, Scope::App(APP), &keys, &shown);
        assert_eq!(told(picture), (Some(Hold::NoAccess), vec![]));
    }
}

//! What a model and the user hear of an app that opened behind their windows.
//! In Background none comes to the front, and who asked to see it sees nothing.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use dardo_language::Texts;

/// For a model, beside the line that opened it. The switch has no name here: it would pass on the English one, and
/// their windows can be in another language.
pub const STAYED_BEHIND: &str = "ok, but it stays behind the other windows: Background is on. No line brings it to the \
                                 front. Work in it there. To see it, the user turns off, in the menu of Dardo, that it \
                                 works behind their windows: tell them that once, if they asked to see it";

/// For the same, when the user was told already.
pub const WHY_BEHIND: &str = "That is open, but behind the other windows: Background is on, and no line brings it to \
                              the front. To see it, the user turns off, in the menu of Dardo, that it works behind \
                              their windows.";

/// For the user, where no model says it. Who `knows` why they do not see it
/// hears no more than that it is there. `windows`: the texts of theirs, where the switch
/// has its name.
pub fn told_behind(texts: &Texts, windows: &Texts, knows: bool) -> &'static str {
    match knows {
        true => texts.meanwhile.is_open,
        false => for_good(texts.meanwhile.is_open_behind(windows.menu_box.works_behind)),
    }
}

/// It stays, as those texts do that have no gap. There are no more of them than pairs of
/// languages.
fn for_good(told: String) -> &'static str {
    static TOLD: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut all = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&there) = all.get(told.as_str()) {
        return there;
    }
    let told: &'static str = told.leak();
    all.insert(told);
    told
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;
    use dardo_language::writing::as_typed;

    use super::*;

    fn texts(code: &str) -> &'static Texts {
        Written::of(code).unwrap().texts()
    }

    /// Their menu said "Work behind my windows", and they were told to look for something else.
    #[test]
    fn the_switch_has_the_name_that_they_see() {
        for (speaks, windows, told) in [
            (
                "es",
                "en",
                "Está abierto, pero detrás de tus ventanas. Para verlo, desactiva «Work behind my windows» en el menú \
                 de Dardo.",
            ),
            (
                "es",
                "es",
                "Está abierto, pero detrás de tus ventanas. Para verlo, desactiva «Trabajar detrás de mis ventanas» en \
                 el menú de Dardo.",
            ),
            (
                "en",
                "de",
                "It is open, but behind your windows. To see it, turn “Hinter meinen Fenstern arbeiten” off in the \
                 menu of Dardo.",
            ),
        ] {
            let told_now = || told_behind(texts(speaks), texts(windows), false);
            assert_eq!(told_now(), told);
            assert!(std::ptr::eq(told_now(), told_now()), "it is kept once");
        }
        assert_eq!(told_behind(texts("es"), texts("en"), true), "Está abierto.");
    }

    #[test]
    fn every_language_has_a_place_for_that_name() {
        for speaks in Written::all() {
            for windows in [speaks, Written::ENGLISH] {
                let name = as_typed(windows.texts().menu_box.works_behind);
                let told = as_typed(told_behind(speaks.texts(), windows.texts(), false));
                assert_eq!(told.matches(&name).count(), 1, "{speaks:?}: {told}");
            }
        }
    }
}

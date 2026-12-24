//! What a model and the user hear of an app that opened behind their windows.
//! In Background none comes to the front, and who asked to see it sees nothing.

use freefall_text::tongue::Tongue;

/// For a model, beside the line that opened it.
pub const STAYED_BEHIND: &str = "ok, but it stays behind the other windows: Background is on. No line brings it to the \
                                 front. Work in it there. To see it, the user turns \"Work behind my windows\" off in \
                                 the menu of Freefall: tell them that once, if they asked to see it";

/// For the same, when the user was told already.
pub const WHY_BEHIND: &str = "That is open, but behind the other windows: Background is on, and no line brings it to \
                              the front. The user can turn \"Work behind my windows\" off in the menu of Freefall.";

/// For the user, where no model says it. Who `knows` why they do not see it
/// hears no more than that it is there.
pub fn told_behind(tongue: Tongue, knows: bool) -> &'static str {
    if knows {
        return tongue.pick(["It is open.", "Está abierto."]);
    }
    tongue.pick([
        "It is open, but behind your windows. To see it, turn “Work behind my windows” off in the menu of Freefall.",
        "Está abierto, pero detrás de tus ventanas. Para verlo, desactiva «Work behind my windows» en el menú de \
         Freefall.",
    ])
}

//! Why no picture leaves the Mac, in the words of the brain and of the user.

/// Dardo cannot rule out that a password would be in the picture, or cannot read
/// any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hold {
    /// Nobody lets Dardo use accessibility, so it sees no password field.
    NoAccess,
    /// Some program takes a password, and an app did not say what has the keys.
    FocusUnknown,
    /// A password field has them, and nobody knows where it is.
    NoBounds,
    /// A web page has them and does not say which of its fields.
    PageUnknown,
    PageTooLarge,
    /// Its browser shows nothing of the page to accessibility.
    PageHidden,
    /// The app or the display changed, and the camera did not go with it.
    CannotFollow,
    /// macOS sends pictures, and none of them can be read.
    Unreadable,
}

impl Hold {
    /// For the brain: `frames_held` of `client.state`.
    pub fn reason(self) -> &'static str {
        match self {
            Hold::NoAccess => "frame held: Accessibility is off, so password fields cannot be hidden",
            Hold::FocusUnknown => {
                "frame held: something asks for a password and does not say where; escape, open and tab work meanwhile"
            }
            Hold::NoBounds => "frame held: focused password field has no bounds",
            Hold::PageUnknown => "frame held: the focused field in a web page could not be checked",
            Hold::PageTooLarge => "frame held: the web page is too large to check for password fields",
            Hold::PageHidden => "frame held: the web page shows no content to Accessibility",
            Hold::CannotFollow => "frame held: the capture could not follow the app or the display, trying again",
            Hold::Unreadable => "frame held: macOS sends pictures of the screen that cannot be read",
        }
    }

    /// For the user, next to the pointer: what it is and what helps. In English
    /// and in Spanish.
    pub fn advice(self) -> [&'static str; 2] {
        match self {
            Hold::NoAccess => [
                "Allow Accessibility to share the screen",
                "Permite Accesibilidad para compartir la pantalla",
            ],
            Hold::FocusUnknown => [
                "Something asks for a password, so Dardo does not look at the screen. Close it to go on, or say \
                 “escape”.",
                "Algo pide una contraseña, así que Dardo no mira la pantalla. Ciérralo para seguir, o di «escape».",
            ],
            Hold::NoBounds => [
                "Screen paused: a password field is focused",
                "Pantalla en pausa: estás en un campo de contraseña",
            ],
            Hold::PageUnknown => [
                "Dardo can't check this page for password fields. Click into the page to continue.",
                "Dardo no puede ver si esta página pide una contraseña. Haz clic en la página para seguir.",
            ],
            Hold::PageTooLarge => [
                "This page is too large to check for password fields. Click into a field to continue.",
                "Esta página es demasiado grande para ver si pide una contraseña. Haz clic en un campo para seguir.",
            ],
            Hold::PageHidden => [
                "Dardo can't see this page's content, so it can't check it for password fields.",
                "Dardo no ve el contenido de esta página, así que no sabe si pide una contraseña.",
            ],
            Hold::CannotFollow => [
                "Dardo could not follow the app to another place and tries again. If that does not help, quit and open \
                 Dardo again.",
                "Dardo no ha podido seguir a la app a otro sitio y lo intenta otra vez. Si no lo consigue, cierra \
                 Dardo y ábrelo de nuevo.",
            ],
            Hold::Unreadable => [
                "macOS sends pictures of your screen that Dardo cannot read.",
                "macOS manda imágenes de tu pantalla que Dardo no puede leer.",
            ],
        }
    }

    /// It does not pass by itself, so there is no use in waiting before
    /// anybody hears of it.
    pub(crate) fn needs_help(self) -> bool {
        matches!(self, Hold::NoAccess | Hold::CannotFollow)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const ALL: [Hold; 8] = [
        Hold::NoAccess,
        Hold::FocusUnknown,
        Hold::NoBounds,
        Hold::PageUnknown,
        Hold::PageTooLarge,
        Hold::PageHidden,
        Hold::CannotFollow,
        Hold::Unreadable,
    ];

    #[test]
    fn every_reason_is_one_the_brain_takes() {
        assert_eq!(HashSet::from(ALL.map(Hold::reason)).len(), ALL.len());
        for hold in ALL {
            let reason = hold.reason();
            assert!(reason.starts_with("frame held: ") && reason.len() <= 200, "{reason}");
            assert!(reason.chars().all(|c| c == ' ' || c.is_ascii_graphic()), "{reason}");
        }
    }

    #[test]
    fn the_user_hears_of_a_password_field_only_when_there_is_one() {
        assert_eq!(HashSet::from(ALL.map(Hold::advice)).len(), ALL.len());
        for hold in ALL {
            let [english, spanish] = hold.advice();
            assert_eq!(english.contains("a password field"), hold == Hold::NoBounds);
            assert_eq!(spanish.contains("un campo de contraseña"), hold == Hold::NoBounds);
        }
        assert!(Hold::PageUnknown.advice()[0].contains("Click into the page"));
        assert!(Hold::CannotFollow.advice()[0].ends_with("quit and open Dardo again."));
        assert!(
            !Hold::PageHidden.advice()[0].contains("Click into"),
            "it would not help"
        );
    }
}

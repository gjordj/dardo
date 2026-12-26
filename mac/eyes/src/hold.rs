//! Why no picture leaves the Mac, in the words of the brain.

/// Dardo cannot rule out that a password would be in the picture, or cannot read
/// any.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hold {
    /// Nobody lets Dardo use accessibility, so it sees no password field.
    NoAccess,
    /// Some program takes a password, and an app did not say what has the keys.
    FocusUnknown,
    /// Nobody types a password. The app has a field that can be read, and did not say in time where that is.
    AppIsBusy,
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
            Hold::AppIsBusy => {
                "frame held: the app in front is busy and has a field that nobody may see; it is looked at again as soon \
                 as it answers"
            }
            Hold::NoBounds => "frame held: focused password field has no bounds",
            Hold::PageUnknown => "frame held: the focused field in a web page could not be checked",
            Hold::PageTooLarge => "frame held: the web page is too large to check for password fields",
            Hold::PageHidden => "frame held: the web page shows no content to Accessibility",
            Hold::CannotFollow => "frame held: the capture could not follow the app or the display, trying again",
            Hold::Unreadable => "frame held: macOS sends pictures of the screen that cannot be read",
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

    const ALL: [Hold; 9] = [
        Hold::NoAccess,
        Hold::FocusUnknown,
        Hold::AppIsBusy,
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
}

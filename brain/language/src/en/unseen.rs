use crate::unseen::Texts;

pub const TEXTS: Texts = Texts {
    none_came: "macOS lets Dardo see your screen, but no picture of it has come.",
    cannot_be_read: "macOS sends pictures of your screen that Dardo cannot read.",
    still_works: "What does not need to see it still works, such as opening an app.",

    asked: "I asked for a picture",
    asked_for: |picture, screen| format!("I asked for a picture of {picture} of a screen of {screen}"),
    none_in: |asked, seconds| format!("{asked}: none came in {seconds} seconds"),
    came_unreadable: |asked| format!("{asked}: what came cannot be read"),
    asked_again: "macOS failed to record the screen, and I asked again",

    sees_now: "I see your screen now.",

    needs_accessibility: "Allow Accessibility to share the screen",
    something_asks: "Something asks for a password, so Dardo does not look at the screen. Close it to go on, or say \
                     “escape”.",
    in_a_password_field: "Screen paused: a password field is focused",
    page_unknown: "Dardo can't check this page for password fields. Click into the page to continue.",
    page_too_large: "This page is too large to check for password fields. Click into a field to continue.",
    page_hidden: "Dardo can't see this page's content, so it can't check it for password fields.",
    cannot_follow: "Dardo could not follow the app to another place and tries again. If that does not help, quit and \
                    open Dardo again.",
};

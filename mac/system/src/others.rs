//! Whether anybody else finds a window of Dardo in a picture of the screen: in a
//! screenshot, a recording or a screen that is shared.

use objc2_app_kit::{NSWindow, NSWindowSharingType};

/// As one of any app, or not at all. It says nothing of what the model sees: its
/// pictures have only those of Dardo's own windows that the eyes let in.
pub fn show_to_others(window: &NSWindow, on: bool) {
    let sharing = match on {
        true => NSWindowSharingType::ReadOnly,
        false => NSWindowSharingType::None,
    };
    if window.sharingType() != sharing {
        window.setSharingType(sharing);
    }
}

//! The windows that the agent opens, as the user asks it to.

use freefall_lines::itself::Part;
use objc2_app_kit::NSWindow;

use super::App;
use crate::own::Window;

pub struct Asked {
    pub part: Part,
    /// The user has it before them. Otherwise it takes nothing from what they
    /// have there.
    pub in_front: bool,
    /// Hears the number that macOS has for the window. `None`: it does not open.
    pub tell: Box<dyn FnOnce(Option<u32>) + Send>,
}

impl App {
    pub fn answer(&self, asked: Asked) {
        let window = self.open_part(asked.part, asked.in_front);
        self.follow(true);
        (asked.tell)(window.and_then(|window| self.host.number(window)));
    }

    fn open_part(&self, part: Part, in_front: bool) -> Option<&NSWindow> {
        let window = match part {
            Part::Settings => Window::Settings,
            Part::History => Window::History,
            Part::MyWords => Window::MyWords,
            // It is gone as soon as the user is elsewhere, and they are.
            Part::Menu if !in_front => return None,
            Part::Menu => return self.open_box(),
        };
        Some(self.open(window, in_front))
    }
}

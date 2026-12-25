//! The windows that hold the pages.

mod frame;
pub mod icon;
mod long_page;
mod many_pages;
pub mod menu;
mod menu_box;
mod one_page;

use std::rc::Rc;

use objc2_app_kit::{NSButton, NSWindow};

pub use frame::Frame;
pub use icon::Icon;
use long_page::LongPage;
pub use many_pages::ManyPages;
pub use menu_box::MenuBox;
pub use one_page::OnePage;

/// A window has closed.
pub type Moved = Rc<dyn Fn()>;

/// The button that has the keyboard there. AppKit does it only for who has turned on
/// that Tab goes from button to button. `false`: none has it.
fn press(window: &NSWindow) -> bool {
    let lit = window.firstResponder().and_then(|lit| lit.downcast::<NSButton>().ok());
    if let Some(lit) = &lit {
        // SAFETY: nobody else is told.
        unsafe { lit.performClick(None) };
    }
    lit.is_some()
}

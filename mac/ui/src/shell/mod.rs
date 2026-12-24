//! The windows that hold the pages.

mod frame;
mod icon;
mod long_page;
mod many_pages;
pub mod menu;
mod menu_box;
mod one_page;

use std::rc::Rc;

pub use frame::Frame;
pub use icon::Icon;
use long_page::LongPage;
pub use many_pages::ManyPages;
pub use menu_box::MenuBox;
pub use one_page::OnePage;

/// A window has closed.
pub type Moved = Rc<dyn Fn()>;

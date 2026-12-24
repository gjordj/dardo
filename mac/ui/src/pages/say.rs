//! What one can say to it, and what comes of that.

use dardo_app::View;

use crate::own::Own;
use crate::page::Page;

pub fn page(_view: &View, _own: &Own) -> Page {
    Page::default()
}

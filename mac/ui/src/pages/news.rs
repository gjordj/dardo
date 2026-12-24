//! What every version brought, the newest one first.

use dardo_app::View;

use crate::own::Own;
use crate::page::Page;

pub fn page(_view: &View, _own: &Own) -> Page {
    Page::default()
}

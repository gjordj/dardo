//! The one renderer: a page on the screen. AppKit moves the keyboard, the mouse
//! and VoiceOver through it, and all of its looks are ours.

mod arrows;
mod aside;
mod button;
mod control;
mod dart;
mod drawn;
mod faces;
mod field;
mod glass;
mod ground;
mod icon;
mod keys;
mod list;
mod look;
mod make;
mod marks;
mod menu;
mod mirror;
mod photo;
mod phrase;
mod pictured;
mod plates;
mod row;
mod sheet;
mod signs;
mod stepper;
mod symbols;
mod target;
mod tile;
mod ways;
mod well;
mod words;

use dardo_stage::shapes;

pub use arrows::{Arrow, arrow};
pub use aside::Aside;
pub use field::editor;
pub use glass::{Glass, pane, plate_of};
pub use icon::{Sign, icon};
pub use list::List;
pub use mirror::{is_from_right, seen, turn};
pub use plates::ROUND;
pub use sheet::{Floor, Sheet};
pub use target::{Act, Target};

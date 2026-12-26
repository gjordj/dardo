//! What is on the screen, as layers. Here nothing is decided: the layers copy
//! what the scene, the motion and the layout say.

mod answers;
mod asking;
mod bar;
mod beam;
mod bitmap;
mod burning;
mod cancel;
mod canvas;
mod cap;
mod capped;
mod capsule;
mod companion;
mod copied;
mod drawings;
mod drawn;
mod entry;
mod figure;
mod fuse;
mod glass;
#[cfg(any(test, feature = "testing"))]
mod icon;
mod keyed;
mod lines;
#[cfg(any(test, feature = "testing"))]
mod logo;
mod looping;
mod mirror;
mod outline;
mod page;
mod parts;
mod pay_card;
#[cfg(any(test, feature = "testing"))]
mod picture;
mod pixels;
mod place;
#[cfg(feature = "testing")]
mod rendered;
mod ribbon;
mod rings;
mod room;
mod round;
mod row;
mod speech;
mod spot;
mod swap;
mod telling;
mod text;
mod title;
mod typeset;
mod underlined;
mod words;

pub(crate) use bar::Bar;
pub(crate) use canvas::{Canvas, at_once, colour, cut, dye, locate, warm};
pub(crate) use cap::SIDE as CAP;
pub(crate) use capped::Capped;
pub(crate) use companion::Companion;
pub(crate) use copied::copied;
pub(crate) use drawings::Drawings;
pub(crate) use entry::{Entry, SIGN, WORDS, is_from_right};
pub(crate) use glass::{Around, Glass, Pane};
#[cfg(any(test, feature = "testing"))]
pub(crate) use icon::{ICON, icon};
pub(crate) use keyed::keyed;
#[cfg(any(test, feature = "testing"))]
pub(crate) use logo::logo;
pub use mirror::{mirrored, upright};
pub(crate) use outline::Outline;
#[cfg(test)]
pub(crate) use outline::holds;
pub(crate) use page::{Inks, begins, page};
pub(crate) use parts::sign;
#[cfg(any(test, feature = "testing"))]
pub(crate) use picture::picture;
#[cfg(test)]
pub(crate) use picture::{coloured, covered, painted};
#[cfg(any(test, feature = "testing"))]
pub(crate) use place::grown;
pub(crate) use place::{laid, point, rect};
#[cfg(feature = "testing")]
pub(crate) use rendered::Sheet;
pub(crate) use rings::Rings;
pub(crate) use row::row;
pub(crate) use spot::Button;
pub use text::{Setting, Text, letters_as_they_are, spoken};
pub(crate) use title::title;
pub(crate) use typeset::Typeset;
pub(crate) use underlined::underlines;
pub(crate) use words::{Style, Words};

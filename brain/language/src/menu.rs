//! The menu of the program: nobody sees it, but AppKit finds there what ⌘V means, and
//! VoiceOver reads it.

#[derive(Debug)]
pub struct Texts {
    pub settings: &'static str,
    pub quit: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub cut: &'static str,
    pub copy: &'static str,
    pub paste: &'static str,
    pub select_all: &'static str,
    pub close: &'static str,
}

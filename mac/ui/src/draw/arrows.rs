//! The keys that go from one thing to the next.

use objc2_app_kit::{
    NSDownArrowFunctionKey, NSEvent, NSLeftArrowFunctionKey, NSRightArrowFunctionKey, NSUpArrowFunctionKey,
};

/// Where one points to: 1 is right, or down, and -1 the other way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Across(i8),
    Down(i8),
}

/// `None`: it is another key.
pub fn arrow(event: &NSEvent) -> Option<Arrow> {
    let key = event.charactersIgnoringModifiers()?.to_string();
    let key = u32::from(key.chars().next()?);
    let arrows = [
        (NSRightArrowFunctionKey, Arrow::Across(1)),
        (NSLeftArrowFunctionKey, Arrow::Across(-1)),
        (NSDownArrowFunctionKey, Arrow::Down(1)),
        (NSUpArrowFunctionKey, Arrow::Down(-1)),
    ];
    let (_, arrow) = arrows.into_iter().find(|(code, _)| *code == key)?;
    Some(arrow)
}

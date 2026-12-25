//! What a phrase asks for, as command lines.

use dardo_kernel::Frame;
use dardo_lines::buttons::Name;
use dardo_lines::itself::{Part, part_of};
use dardo_lines::keys::{combo, copies_the_screen, is_media, is_screenshot};
use dardo_lines::links::link_error;
use dardo_lines::{MAX_OPENED, Point, Reach, Tab, Verb, quote};
use dardo_text::text::len;
use dardo_text::tongue::Tongue;

use crate::Dictation;
use crate::not_done::in_words;

#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    /// An app or a folder by its name, what lies at a path, a web page or a mail
    /// draft.
    Open(String),
    Tab(Tab),
    /// Word for word.
    Type(Dictation),
    /// What was written before goes, with Return: only where that sends it.
    Send {
        /// "Send" can be the start of "send the report".
        may_go_on: bool,
    },
    /// Keys pressed together, such as `cmd+shift+t`.
    Press(String),
    Scroll(Reach),
    Click,
    DoubleClick,
    RightClick,
    /// A click on the control that is called so, in one of the ways to read its name.
    Button(Vec<Name>),
    /// The same with a switch, unless it is on already, or off.
    Switch(Vec<Name>, bool),
    /// What the agent itself shows goes away.
    Clear,
    /// What the agent could not do goes to who makes it.
    Report,
    /// What an app asks in front of the user goes away. `any`: also when there is
    /// something to write in it. No words mean only this: they stop everything
    /// first.
    Cancel {
        any: bool,
    },
}

impl Intent {
    /// The keys for the sound and for a picture of the screen need none, nor
    /// does what the agent itself shows. What is to be cancelled is in front,
    /// wherever the last line worked.
    pub fn needs_an_app(&self) -> bool {
        match self {
            Intent::Press(keys) => {
                !combo(keys, false).is_some_and(|keys| keys.iter().all(|key| is_media(key)) || is_screenshot(&keys))
            }
            Intent::Clear | Intent::Report | Intent::Cancel { .. } => false,
            _ => true,
        }
    }

    /// It is about what the screen shows, so nobody does it while it cannot be
    /// seen. A text goes where the caret is.
    pub fn needs_the_screen(&self) -> bool {
        self.needs_an_app()
            && !matches!(
                self,
                Intent::Type(_) | Intent::Send { .. } | Intent::Open(_) | Intent::Tab(_)
            )
    }

    /// Whether it does no harm when the user had not finished: "next song" was
    /// the start of "next song by Rosalía".
    pub fn is_harmless(&self) -> bool {
        match self {
            // "What's new" was the start of "what's new in Paris", and what is no
            // window comes up over what they look at.
            Intent::Open(name) => !part_of(name).is_some_and(Part::is_no_window),
            Intent::Tab(_) | Intent::Scroll(_) => true,
            // What they had in the clipboard would be gone.
            Intent::Press(keys) if combo(keys, false).is_some_and(|keys| copies_the_screen(&keys)) => false,
            Intent::Press(_) | Intent::Clear => !self.needs_an_app(),
            Intent::Type(_)
            | Intent::Send { .. }
            | Intent::Click
            | Intent::DoubleClick
            | Intent::RightClick
            | Intent::Button(_)
            | Intent::Switch(..)
            | Intent::Report
            | Intent::Cancel { .. } => false,
        }
    }

    /// The lines that do it on this frame. `pointer`: the pixel of the frame
    /// that the user points at, or where the control is that they named, when it
    /// is known. A click needs it. Without it, a scroll lands in the middle.
    pub fn lines(&self, frame: &Frame, pointer: Option<Point>) -> Result<Vec<String>, InstantError> {
        let (width, height) = (i64::from(frame.width), i64::from(frame.height));
        let pointer = pointer.filter(|(x, y)| (0..width).contains(x) && (0..height).contains(y));
        let at_pointer = || match pointer {
            Some((x, y)) => Ok(format!("{x} {y}")),
            None => Err(InstantError::NoPointer),
        };
        let line = match self {
            Intent::Open(name) => match link_error(name) {
                Some(why) => return Err(InstantError::Address(why)),
                None if len(name) > MAX_OPENED => return Err(InstantError::LongAddress),
                None => format!("open {}", quote(name)),
            },
            Intent::Tab(tab) => Verb::Tab(tab.clone()).to_string(),
            Intent::Type(dictation) => {
                let line = format!("type {}", quote(&dictation.text));
                let sends = dictation.is_sent.then(|| "press return".into());
                return Ok([Some(line), sends].into_iter().flatten().collect());
            }
            Intent::Send { .. } => "press return".into(),
            Intent::Press(keys) => format!("press {keys}"),
            Intent::Scroll(by) => {
                let (at, by) = (pointer.unwrap_or((width / 2, height / 2)), by.clone());
                Verb::Scroll { at, by }.to_string()
            }
            Intent::Click | Intent::Button(_) | Intent::Switch(..) => format!("click {}", at_pointer()?),
            Intent::DoubleClick => format!("double {}", at_pointer()?),
            Intent::RightClick => format!("click {} right", at_pointer()?),
            Intent::Clear => "clear".into(),
            Intent::Report => "report".into(),
            Intent::Cancel { any } => Verb::Cancel { any: *any }.to_string(),
        };
        Ok(vec![line])
    }
}

/// Why it cannot run here, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstantError {
    /// `open` does not take this address.
    Address(String),
    LongAddress,
    NoPointer,
}

impl InstantError {
    /// `tongue`: the one of the user.
    pub fn told(&self, tongue: Tongue) -> String {
        match self {
            InstantError::Address(why) => in_words(why, tongue).into(),
            InstantError::LongAddress => {
                let [has_more, letters] = tongue.pick([
                    ["open address exceeds", "characters"],
                    ["la dirección tiene más de", "caracteres"],
                ]);
                format!("{has_more} {MAX_OPENED} {letters}")
            }
            InstantError::NoPointer => tongue
                .pick([
                    "Point at what to click, then hold the talk keys and say “click”: the pointer is not over the \
                     screen Dardo sees.",
                    "Pon el puntero encima, mantén las teclas de hablar y di «clic»: el puntero no está en la \
                     pantalla que ve Dardo.",
                ])
                .into(),
        }
    }
}

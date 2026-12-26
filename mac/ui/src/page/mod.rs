//! What a window shows, as a value: rows of words and controls. Two pages are
//! equal when they look the same.

mod control;
mod list;
mod phrase;
mod sign;

use dardo_language::Texts;
use dardo_stage::keys::Keys;

use crate::own::Own;
pub use control::*;
pub use list::{Entry, Group};
pub use phrase::*;
pub use sign::Sign;

/// From top to bottom.
#[derive(Clone, PartialEq, Default)]
pub struct Page(pub Vec<Row>);

impl<const N: usize> From<[Row; N]> for Page {
    fn from(rows: [Row; N]) -> Page {
        Page(rows.into())
    }
}

/// Words at the left and controls at the right edge. Without words, a field
/// takes the whole line.
#[derive(Clone, PartialEq, Default)]
pub struct Row {
    /// The room above it.
    pub gap: Gap,
    pub ground: Ground,
    /// Before the words, for what they are about.
    pub sign: Option<Sign>,
    /// It is about the row above it, and its words stand under those of that one,
    /// which has a sign.
    pub is_under: bool,
    pub mark: Option<Mark>,
    /// What one hears of the mark, or of the picture.
    pub heard: &'static str,
    pub words: String,
    /// After the words, as they are on the keyboard and as one hears them, and what goes
    /// on after them.
    pub keys: Option<(Keys, String)>,
    pub then: String,
    /// The path of a small one. The row is that, and has no words.
    pub picture: Option<String>,
    pub style: Style,
    /// They are a sentence: the row is as high as its lines.
    pub wraps: bool,
    /// They are the user's, or have the one line of a title: what has no room there is
    /// cut. All others go on in the next line, for another language has longer ones.
    pub is_cut: bool,
    /// Small, at the right, before the controls. On the window itself it goes
    /// on after the words.
    pub note: String,
    /// More of it, for whoever rests the pointer on the row.
    pub tip: String,
    /// The words can be clicked.
    pub press: Option<Do<()>>,
    pub controls: Vec<Control>,
    /// They stand where words would begin.
    pub leads: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gap {
    /// One of a list, or about the row above it.
    None,
    #[default]
    Usual,
    /// Something else begins here.
    Wide,
}

/// What a row lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ground {
    /// On one plate with those around it, up to where something else begins.
    #[default]
    Plate,
    /// On the window itself.
    Window,
    /// The same, over the plate that it names.
    Head,
}

/// How words look. There are three sizes of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Style {
    Title,
    #[default]
    Body,
    /// As large as the rest, where there is nothing yet.
    Pale,
    Label,
}

/// What a row says without words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Runs,
    Done,
    Failed,
    /// The dart, in the light of what the words say.
    Dart(Light),
}

impl Mark {
    /// The words beside a dart say what that says.
    fn heard(self, texts: &Texts) -> &'static str {
        let says = &texts.spoken;
        match self {
            Mark::Runs => says.marked_goes_on,
            Mark::Done => says.marked_done,
            Mark::Failed => says.marked_not_done,
            Mark::Dart(_) => "",
        }
    }
}

pub fn title(words: impl Into<String>) -> Row {
    Row {
        style: Style::Title,
        wraps: true,
        ..line(words).loose()
    }
}

pub fn line(words: impl Into<String>) -> Row {
    Row {
        words: words.into(),
        ..Row::default()
    }
}

/// It has the line for itself: nothing else tells how wide it can be.
pub fn sentence(words: impl Into<String>) -> Row {
    line(words).wrapped()
}

/// What one could do, where there is nothing yet.
pub fn pale(words: impl Into<String>) -> Row {
    Row {
        style: Style::Pale,
        ..line(words)
    }
}

/// Small, for what matters less.
pub fn label(words: impl Into<String>) -> Row {
    Row {
        style: Style::Label,
        ..line(words)
    }
}

/// What the plate under it is about.
pub fn heading(words: impl Into<String>) -> Row {
    let ground = Ground::Head;
    Row { ground, ..label(words) }
}

/// Of a page, on the one line that it has. A control stands at the other end of it.
pub fn head(words: impl Into<String>) -> Row {
    Row {
        style: Style::Title,
        ..line(words).loose().cut()
    }
}

/// Controls with no words before them.
pub fn bare(control: Control) -> Row {
    line("").with(control)
}

/// Of what the row above it is about, by its path. When there is no such file any
/// more, nobody sees that something is missing.
pub fn picture(path: impl Into<String>, texts: &Texts) -> Row {
    Row {
        picture: Some(path.into()),
        heard: texts.spoken.picture,
        ..line("").leading().close()
    }
}

impl Row {
    pub fn with(mut self, mut control: Control) -> Row {
        if control.name.is_empty() {
            control.name.clone_from(&self.words);
        }
        self.controls.push(control);
        self
    }

    /// On one line, that nobody can click.
    pub fn keyed(self, keys: Keys, then: impl Into<String>, texts: &Texts) -> Row {
        let heard = keys.words(texts);
        Row {
            keys: Some((keys, heard)),
            then: then.into(),
            ..self.cut()
        }
    }

    pub fn wrapped(self) -> Row {
        Row { wraps: true, ..self }
    }

    /// Its words stay on one line.
    pub fn cut(self) -> Row {
        let is_cut = true;
        Row { is_cut, ..self }
    }

    pub fn apart(self) -> Row {
        let gap = Gap::Wide;
        Row { gap, ..self }
    }

    pub fn close(self) -> Row {
        let gap = Gap::None;
        Row { gap, ..self }
    }

    /// On no plate.
    pub fn loose(self) -> Row {
        let ground = Ground::Window;
        Row { ground, ..self }
    }

    pub fn leading(self) -> Row {
        Row { leads: true, ..self }
    }

    pub fn signed(self, sign: Sign) -> Row {
        Row {
            sign: Some(sign),
            ..self
        }
    }

    pub fn under(self) -> Row {
        let is_under = true;
        Row { is_under, ..self }
    }

    pub fn marked(self, mark: Mark, texts: &Texts) -> Row {
        Row {
            mark: Some(mark),
            heard: mark.heard(texts),
            ..self
        }
    }

    pub fn noted(self, note: impl Into<String>) -> Row {
        let note = note.into();
        Row { note, ..self }
    }

    pub fn hinted(self, tip: impl Into<String>) -> Row {
        let tip = tip.into();
        Row { tip, ..self }
    }

    pub fn opens(self, press: impl Fn(&mut Own) + 'static) -> Row {
        let press = Some(Do::new(move |(), own| press(own)));
        Row { press, ..self }
    }
}

//! Words with their looks, measured.

use std::cell::OnceCell;
use std::ops::Range;

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSColor, NSFont, NSForegroundColorAttributeName, NSMutableParagraphStyle, NSParagraphStyleAttributeName,
    NSWritingDirection,
};
use objc2_core_text::{CTTypesetter, kCTRunDelegateAttributeName};
use objc2_foundation::{NSAttributedString, NSMutableAttributedString, NSRange, NSString};

use super::room::room;
use super::typeset::Typeset;
use crate::answer::Run;
use crate::colour::Colour;
use crate::geometry::Size;
use crate::lettering::{self, BODY, CODE, HEADING, LARGE, LONG_SUM, Letters, SMALL, SUM, Weight};
use crate::shapes::Ink;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    /// What the companion says, to read at a glance.
    Large,
    /// In that, what one can say or press.
    Said,
    /// Over a part of an answer.
    Heading,
    /// To read.
    Body,
    /// To press.
    Strong,
    /// Beside a drawing.
    Label,
    Code,
    /// The largest thing on the card of a payment, and a long one.
    Sum,
    LongSum,
}

impl Style {
    /// What a text of more than one line can be in.
    pub const ALL: [Style; 7] = [
        Style::Large,
        Style::Said,
        Style::Heading,
        Style::Body,
        Style::Strong,
        Style::Label,
        Style::Code,
    ];

    pub fn letters(self) -> Letters {
        match self {
            Style::Large | Style::Said => LARGE,
            Style::Heading => HEADING,
            Style::Body | Style::Strong => BODY,
            Style::Label => SMALL,
            Style::Code => CODE,
            Style::Sum => SUM,
            Style::LongSum => LONG_SUM,
        }
    }

    pub fn font(self, is_italic: bool) -> Retained<NSFont> {
        let weight = match self {
            Style::Large | Style::Body => Weight::Regular,
            Style::Said | Style::Strong | Style::Label => Weight::Medium,
            Style::Heading | Style::Sum | Style::LongSum => Weight::Strong,
            Style::Code => return lettering::code(),
        };
        lettering::font(self.letters(), weight, is_italic)
    }

    /// Of a part of a text in this one. Only a text to read has code.
    fn part(self, part: &Run) -> Retained<NSFont> {
        match part {
            Run { code: true, .. } if self == Style::Body => lettering::code(),
            Run { bold: true, .. } => lettering::font(self.letters(), Weight::Strong, part.italic),
            _ => self.font(part.italic),
        }
    }
}

pub(crate) fn colour(colour: Colour) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(colour.r, colour.g, colour.b, colour.a)
}

impl Ink for Colour {
    fn color(&self) -> Retained<NSColor> {
        colour(*self)
    }
}

pub(crate) struct Words {
    text: Retained<NSMutableAttributedString>,
    /// The first of them.
    pub letters: Letters,
    /// Whether one reads the text that they are a line of from the right. `None`: they are all of it.
    of_right: Option<bool>,
    line: OnceCell<Typeset>,
}

impl Words {
    pub fn new(text: &str, style: Style, ink: Colour) -> Words {
        let run = Run {
            text: text.to_owned(),
            ..Run::default()
        };
        Words::marked(&[run], style, ink, ink)
    }

    /// With their bold and italic parts, and with code. What is bold is
    /// `stressed` with an ink of its own.
    pub fn marked(runs: &[Run], style: Style, ink: Colour, stressed: Colour) -> Words {
        let text = NSMutableAttributedString::new();
        for run in runs {
            let part = lettering::written(&run.text, style.letters(), &style.part(run));
            let ink = colour(if run.bold { stressed } else { ink });
            // SAFETY: a colour is what this attribute takes, and the range is
            // all of the part.
            unsafe {
                part.addAttribute_value_range(NSForegroundColorAttributeName, &ink, NSRange::new(0, part.length()))
            };
            text.appendAttributedString(&part);
        }
        Words {
            text,
            letters: style.letters(),
            of_right: None,
            line: OnceCell::new(),
        }
    }

    /// As a line of a text that one reads from that side, whatever this line begins with. Before
    /// they are measured.
    pub fn read(mut self, is_from_right: bool) -> Words {
        let style = NSMutableParagraphStyle::new();
        style.setBaseWritingDirection(match is_from_right {
            true => NSWritingDirection::RightToLeft,
            false => NSWritingDirection::LeftToRight,
        });
        // SAFETY: a style is what this attribute takes, and the range is all of the text.
        unsafe {
            let all = NSRange::new(0, self.text.length());
            self.text
                .addAttribute_value_range(NSParagraphStyleAttributeName, &style, all)
        };
        self.of_right = Some(is_from_right);
        self
    }

    /// At which side they stand: a line in English letters alone does so too in a text in Arabic.
    pub fn stand_right(&self) -> bool {
        self.of_right.unwrap_or_else(|| self.typeset().is_from_right())
    }

    pub fn join(&mut self, more: &Words) {
        self.text.appendAttributedString(&more.text);
        self.line.take();
    }

    /// Another ink for some of their letters. Before they are measured.
    pub fn tint(&self, letters: Range<usize>, ink: Colour) {
        let text = self.text.string().to_string();
        let units = |letters: usize| text.chars().take(letters).map(char::len_utf16).sum::<usize>();
        let (from, to) = (units(letters.start), units(letters.end));
        // SAFETY: a colour is what this attribute takes, and the range is
        // inside of the text.
        unsafe {
            let part = NSRange::new(from, to.saturating_sub(from));
            self.text
                .addAttribute_value_range(NSForegroundColorAttributeName, &colour(ink), part)
        };
    }

    /// In place of that letter there is only room, so wide. Before they are
    /// measured.
    pub fn make_room(&self, letter: char, width: f64) {
        let Some(at) = self.find(letter) else { return };
        // SAFETY: this attribute takes what `room` makes, and the range is
        // inside of the text.
        unsafe {
            let name = kCTRunDelegateAttributeName.as_ref();
            self.text
                .addAttribute_value_range(name, (*room(width)).as_ref(), NSRange::new(at, 1))
        };
    }

    /// From where to where that goes. `None`: there is no such letter.
    pub fn room(&self, letter: char) -> Option<Range<f64>> {
        let at = self.find(letter)?;
        self.typeset().span(at..at + 1)
    }

    /// As `NSString` counts them.
    fn find(&self, letter: char) -> Option<usize> {
        let text = self.text.string().to_string();
        text.find(letter).map(|at| text[..at].encode_utf16().count())
    }

    pub fn text(&self) -> &NSMutableAttributedString {
        &self.text
    }

    /// All of them on one line.
    pub fn typeset(&self) -> &Typeset {
        self.line.get_or_init(|| {
            let line = Typeset::new(&self.text);
            match self.of_right {
                Some(false) => line.read_from_the_left(),
                Some(true) | None => line,
            }
        })
    }

    /// The same when there is so much room, or as many as fit there and dots.
    pub fn fitted(&self, width: f64) -> Typeset {
        let line = self.typeset();
        let last = self.text.length().saturating_sub(1);
        if last == 0 || line.width() <= width + 0.01 {
            return line.clone();
        }
        // SAFETY: the place is inside of the text, and the null pointer is for
        // what is not wanted. What comes of it is a look.
        let dots = unsafe {
            let look = self.text.attributesAtIndex_effectiveRange(last, std::ptr::null_mut());
            NSAttributedString::initWithString_attributes(
                NSAttributedString::alloc(),
                &NSString::from_str("…"),
                Some(&look),
            )
        };
        line.shortened(width, &Typeset::new(&dots))
    }

    /// What they fill on one line, which is never longer than that.
    pub fn line(&self, longest: f64) -> Size {
        Size::new(self.typeset().width().ceil().min(longest), self.letters.pitch)
    }

    /// As they break into lines of that width. Each keeps the space it ends
    /// with.
    pub fn lines(&self, width: f64) -> Vec<String> {
        // SAFETY: a typesetter is made of an attributed text.
        let breaks = unsafe { CTTypesetter::with_attributed_string((**self.text).as_ref()) };
        let text = self.text.string();
        let units: Vec<u16> = text.to_string().encode_utf16().collect();
        let mut lines = Vec::new();
        let mut next = 0;
        while next < units.len() {
            // SAFETY: the place is inside of the text.
            let long = unsafe { breaks.suggest_line_break(next as isize, width) };
            let line = NSRange::new(next, of_whole_words(&units[next..], long.max(1) as usize));
            lines.push(text.substringWithRange(line).to_string());
            next += line.length;
        }
        lines
    }
}

/// So much of the rest is on a line that could have `long` of it. Korean goes on in the next one
/// with a whole word, as in the windows of the system. Core Text breaks it like Chinese, anywhere.
fn of_whole_words(rest: &[u16], long: usize) -> usize {
    const BLANK: u16 = b' ' as u16;
    let is_hangul = |unit: &u16| matches!(unit, 0xac00..=0xd7a3);
    let is_inside = rest.get(long).is_some_and(is_hangul) && rest[long - 1] != BLANK;
    let blank = rest[..long].iter().rposition(|unit| *unit == BLANK);
    blank.filter(|_| is_inside).map_or(long, |blank| blank + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::WHITE;

    #[test]
    fn a_quote_stays_with_its_words() {
        for (text, opens, closes) in [
            (
                "Säg ”remember that I like short answers” (kom ihåg att jag gillar korta svar)",
                '”',
                '”',
            ),
            ("Dardo کی سیٹنگز کے لیے ”open Dardo's settings“ کہیں", '”', '“'),
            (
                "Tippe danach „press Save“ oder „press Cancel“: Dardo macht weiter",
                '„',
                '“',
            ),
        ] {
            for wide in 120..320 {
                let lines = Words::new(text, Style::Body, WHITE).lines(f64::from(wide));
                let is_right = lines.iter().map(|line| line.trim()).all(|line| {
                    let is_quoted = |sign| line.starts_with(sign) && !line[3..].starts_with(char::is_alphanumeric);
                    !line.ends_with(&format!(" {opens}")) && line != opens.to_string() && !is_quoted(closes)
                });
                assert!(is_right, "{wide}: {lines:?}");
            }
        }
    }

    #[test]
    fn korean_breaks_between_words_and_chinese_anywhere() {
        let lines = |text: &str, wide: f64| Words::new(text, Style::Body, WHITE).lines(wide);
        let korean = "Control 키를 두 번 누르면 음소거, Dardo의 “메모 열어 줘”라고 다시 말하면 해제예요";
        for wide in 90..320 {
            let set = lines(korean, f64::from(wide));
            let (_, all_but_the_last) = set.split_last().unwrap();
            assert!(
                all_but_the_last.iter().all(|line| line.ends_with(' ')),
                "{wide}: {set:?}"
            );
            assert_eq!(set.concat(), korean);
        }
        assert!(
            lines("음소거해제예요음소거", 60.0).len() > 1,
            "a word that is longer than a line"
        );
        assert!(lines("记住我喜欢简短的回答", 60.0).len() > 1);
    }
}

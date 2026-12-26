//! The card of a list: a line for each part of it, and how many do not fit there.
//! What is new has a title, and so has what the user has to do. What waits for the
//! end of something short is only as wide as its words.

use std::iter::{once, repeat};
use std::rc::Rc;
use std::time::Instant;

use dardo_language::{Texts, spoken};
use dardo_system::{Point, Rect};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAccessibility, NSAccessibilityStaticTextRole};
use objc2_foundation::NSString;
use objc2_quartz_core::CALayer;

use super::button::{Button, HEIGHT};
use super::buttons::Buttons;
use super::card::{SIDE, TOP};
#[cfg(any(test, feature = "testing"))]
use super::pictured::{pictured, windowed};
use super::plate::Plate;
use crate::announcer::said;
use crate::geometry::{Size, moved, side};
use crate::layout::{CARD, WIDE, room};
use crate::lettering::{BODY, HEADING};
use crate::life::Presence;
use crate::list::{Kind, List, Step};
use crate::paint::{Canvas, Entry, SIGN, Style, WORDS, Words, is_from_right, keyed, rect, row, title};
use crate::sheet::Sheet;
use crate::theme::Look;
use crate::touch::Touch;

/// How the parts of a list are laid out.
struct Form {
    /// The first line is so far from the top, and the last one from the bottom.
    above: f64,
    under: f64,
    /// From one line to the next.
    between: f64,
    /// Before the signs, and after the words.
    before: f64,
    after: f64,
    round: f64,
}

/// The first line is beside the button that closes it.
const LIST: Form = Form {
    above: CARD - BODY.pitch / 2.0,
    under: CARD - BODY.pitch / 2.0,
    between: 7.0,
    before: SIDE,
    after: SIDE,
    round: CARD,
};
/// It has a title.
const NEWS: Form = Form {
    above: 12.0,
    under: 16.0,
    between: 9.0,
    ..LIST
};
/// Of what the user has to do. The button that closes it is beside its title.
const THEIRS: Form = Form { above: 9.5, ..LIST };
/// Of what waits for the end of something short. One part of it is as high as
/// its two round ends.
const SHORT: Form = Form {
    above: SHORT_ROUND - BODY.pitch / 2.0,
    under: SHORT_ROUND - BODY.pitch / 2.0,
    between: 5.0,
    before: 13.0,
    after: 17.0,
    round: SHORT_ROUND,
};
const SHORT_ROUND: f64 = 18.0;
/// There the button that closes it takes the place of the first sign.
const SHORT_CROSS: f64 = 18.0;
/// Over the line that says how to talk to it. That is none of the others.
const APART: f64 = 13.0;
/// Of a part, at most. It has fewer where they would not all fit on the display.
const LINES: usize = 2;
/// Of a step, and of what is new. A step can be a message with the name of whoever gets it, and the
/// user says yes to the words that they see. What is new can have what to say in two languages.
const AT_LENGTH: usize = 3;

pub(crate) struct Checklist {
    pub plate: Plate,
    /// The one that closes it.
    buttons: Buttons,
    /// That is in the place of the first sign.
    is_short: bool,
    /// One sees that one all the time: nobody has asked for this list.
    is_news: bool,
    /// Each on a view of its own, which VoiceOver finds.
    entries: Vec<(Entry, Retained<Sheet>)>,
}

impl Checklist {
    /// For that display. `words`: for what is on it besides its lines. `tell` hears what
    /// the user does with it.
    pub fn new(
        main: MainThreadMarker,
        canvas: Canvas,
        list: &List,
        words: &Texts,
        display: Rect,
        tell: Rc<dyn Fn(Touch)>,
    ) -> Checklist {
        let large = canvas.zoomed();
        let is_short = list.is_short();
        let form = match list.kind {
            Kind::Steps => LIST,
            Kind::Short => SHORT,
            Kind::Theirs => THEIRS,
            Kind::News { .. } => NEWS,
        };
        let right = list.says().filter(|says| is_from_right(says)).count();
        let is_from_right = 2 * right > list.steps.len();
        let cross = large.sharp(match list.kind {
            Kind::Short => {
                let sign = moved(SIGN, form.before, form.above).center();
                Size::new(SHORT_CROSS, SHORT_CROSS).around(sign)
            }
            Kind::Theirs => {
                let middle = Point::new(WIDE - TOP - HEIGHT / 2.0, form.above + HEADING.pitch / 2.0);
                Size::new(HEIGHT, HEIGHT).around(middle)
            }
            Kind::Steps | Kind::News { .. } => Rect::new(WIDE - TOP - HEIGHT, TOP, HEIGHT, HEIGHT),
        });
        let widest = WIDE - form.before - form.after;
        // The first one is beside the button.
        let first = match list.kind {
            Kind::Steps => cross.x - 7.0 - form.before,
            Kind::Short | Kind::Theirs | Kind::News { .. } => widest,
        };
        let set = |lines: usize| -> Vec<Entry> {
            let set = list.says().zip(once(first).chain(repeat(widest)));
            set.map(|(says, wide)| Entry::new(large, says, wide, lines, is_from_right))
                .collect()
        };
        let most = match list.kind {
            Kind::Steps | Kind::News { .. } => AT_LENGTH,
            Kind::Short | Kind::Theirs => LINES,
        };
        let mut entries = set(most);
        for fewer in (1..most).rev() {
            if form.high(&entries) * canvas.zoom() > room(display).h {
                entries = set(fewer);
            }
        }
        let mut wide = WIDE;
        if is_short {
            let widest = entries.iter().map(Entry::narrowest).fold(0.0, f64::max).ceil();
            entries.iter_mut().for_each(|entry| entry.narrow(widest));
            wide = form.before + widest + form.after;
        }

        let mut column = Column {
            main,
            canvas: large,
            wide,
            is_from_right,
            lines: Vec::new(),
            high: form.above,
        };
        let over = match list.kind {
            Kind::News { title: says, talk } => Some((says, title(large, says, widest, is_from_right, talk.is_none()))),
            Kind::Theirs => {
                let says = words.list.title;
                let title = Words::new(says, Style::Heading, large.look.stressed());
                Some((says, row(large, &title, widest, is_from_right)))
            }
            Kind::Steps | Kind::Short => None,
        };
        if let Some((says, (layer, size))) = over {
            let line = column.put(&layer, size, form.before);
            line.setAccessibilityLabel(Some(&NSString::from_str(says)));
            column.high += form.between;
        }
        let entries = entries.into_iter().map(|entry| {
            let line = column.put(&entry.layer, entry.size, form.before);
            column.high += form.between;
            (entry, line)
        });
        let entries: Vec<_> = entries.collect();
        if list.more > 0 {
            let says = words.list.more(list.more as u64);
            let pale = Words::new(&says, Style::Body, large.look.pale());
            let (layer, size) = row(large, &pale, widest - WORDS, is_from_right);
            let line = column.put(&layer, size, form.before + WORDS);
            line.setAccessibilityLabel(Some(&NSString::from_str(&says)));
            column.high += form.between;
        }
        column.high -= form.between;
        if let Kind::News { talk: Some(talk), .. } = list.kind {
            let (layer, size) = keyed(large, talk);
            column.high += APART;
            let line = column.put(&layer, size, form.before + WORDS);
            line.setAccessibilityLabel(Some(&NSString::from_str(&talk.text.concat())));
        }
        let on = column.sheet(form.under);
        let closes = list.closes.clone();
        let says = match list.kind {
            // Nobody is to think that it is not done then.
            Kind::Short => words.on_screen.hide_list,
            Kind::Theirs => words.list.close,
            Kind::Steps | Kind::News { .. } => words.on_screen.dismiss_list,
        };
        let close = Button::new(main, large, cross.w, says, move |_| tell(closes.clone()));
        close.show("xmark");
        close.setFrame(rect(side(cross, wide, is_from_right)));
        on.addSubview(&close);
        let plate = Plate::new(main, canvas, &on, form.round);
        plate.say(match list.kind {
            Kind::Theirs => words.list.title,
            _ => words.spoken.list,
        });
        let buttons = Buttons::new(vec![close]);
        let is_news = matches!(list.kind, Kind::News { .. });
        if is_news {
            buttons.show(1.0);
        }
        Checklist {
            plate,
            buttons,
            is_short,
            is_news,
            entries,
        }
    }

    /// How far each part is. `says`: what who cannot see it hears of that. Returns when
    /// it looks different the next time by itself.
    pub fn show(&mut self, list: &List, says: &spoken::Texts, now: Instant) -> Option<Instant> {
        let mut turns = false;
        for ((entry, line), step) in self.entries.iter_mut().zip(&list.steps) {
            let Step { part, was, .. } = *step;
            if entry.part() != Some(part) {
                let heard = said(part, step.says, says);
                line.setAccessibilityLabel(Some(&NSString::from_str(&heard)));
            }
            turns |= entry.show(part, was, now);
            entry.run(list.is_going_on);
        }
        turns.then_some(now)
    }

    /// `is_on`: the user has the pointer on it. `there`: how its button was, also
    /// on the list before this one. Returns when it looks different the next time
    /// by itself.
    pub fn follow(&mut self, is_on: bool, there: &mut Presence, look: Look, now: Instant) -> Option<Instant> {
        if self.is_news {
            return None;
        }
        let changes = self.buttons.follow(is_on, there, look, now);
        self.cover(there.opacity(now));
        changes
    }

    fn cover(&mut self, share: f64) {
        if let Some((first, _)) = self.entries.first_mut().filter(|_| self.is_short) {
            first.cover(share);
        }
    }

    /// For a picture: as when the pointer is on it.
    #[cfg(any(test, feature = "testing"))]
    pub fn point(&mut self) {
        self.buttons.show(1.0);
        self.cover(1.0);
    }

    /// For a picture: a layer that shows it.
    #[cfg(any(test, feature = "testing"))]
    pub fn picture(&self, main: MainThreadMarker, canvas: Canvas) -> Retained<CALayer> {
        let _window = windowed(main, &self.plate.view, self.plate.size);
        pictured(&self.plate.view, canvas)
    }
}

impl Form {
    fn high(&self, entries: &[Entry]) -> f64 {
        let lines: f64 = entries.iter().map(|entry| entry.size.h + self.between).sum();
        self.above + lines - self.between + self.under
    }
}

/// Lines one under the other, each on a view of its own.
struct Column {
    main: MainThreadMarker,
    canvas: Canvas,
    wide: f64,
    is_from_right: bool,
    lines: Vec<Retained<Sheet>>,
    /// The next one begins there.
    high: f64,
}

impl Column {
    /// `before`: so far from where one begins to read.
    fn put(&mut self, layer: &CALayer, size: Size, before: f64) -> Retained<Sheet> {
        let line = Sheet::new(self.main, size);
        let area = side(size.at(before, self.high), self.wide, self.is_from_right);
        line.setFrame(rect(self.canvas.sharp(area)));
        line.show(layer);
        line.setAccessibilityElement(true);
        // SAFETY: a constant of AppKit.
        line.setAccessibilityRole(Some(unsafe { NSAccessibilityStaticTextRole }));
        self.high += size.h;
        self.lines.push(line.clone());
        line
    }

    /// All of them on a view that is as high, with so much under the last one.
    fn sheet(self, under: f64) -> Retained<Sheet> {
        let on = Sheet::new(self.main, Size::new(self.wide, self.high + under));
        self.lines.iter().for_each(|line| on.addSubview(line));
        on
    }
}

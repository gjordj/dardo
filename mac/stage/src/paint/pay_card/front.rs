//! The front of the card: who gets it, what for and how much, and beside that Dardo's arrow with
//! its echo.

use dardo_protocol::Payment;
use dardo_system::Rect;
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CALayer};

use super::arrow::Arrow;
use super::echo::{self, Around, Echo};
use super::pose::Pose;
use super::{AREA, inks, written};
use crate::geometry::Size;
use crate::layout::ROUND;
use crate::pace::part;
use crate::paint::canvas::{Canvas, colour, cut, locate};
use crate::paint::place::rect;
use crate::payment::Beat;
use crate::theme::{Look, WHITE};

/// The echo is faint where words are: so much of it at such a share of the width.
const FAINT: [(f64, f64); 3] = [(0.06, 0.10), (0.38, 0.24), (0.60, 1.0)];
/// A sum that goes on beyond that has it faint all along, from there down.
const LONG: f64 = 0.60 * super::SIZE.w;
const BELOW: [(f64, f64); 2] = [(0.61, 1.0), (0.70, 0.24)];

pub(super) struct Front {
    pub layer: Retained<CALayer>,
    warm: Echo,
    cold: Echo,
    arrow: Arrow,
    gleam: Retained<CAGradientLayer>,
    /// It goes by itself: it is blue from the start.
    counts: bool,
}

impl Front {
    pub fn new(canvas: Canvas, (payment, about): (&Payment, &str), counts: bool, around: &Around) -> Front {
        let look = canvas.look;
        let (words, ends) = written::front(canvas, payment, about);
        let [warm, cold] = [inks::warm(look), inks::cold(look)].map(|light| Echo::new(canvas, around, &light));
        let echo = faint(canvas, [&warm, &cold]);
        let aside = canvas.group();
        aside.setFrame(rect(AREA));
        aside.addSublayer(&echo);
        if ends > LONG {
            cut(&aside, &fades(canvas, &BELOW, (0.0, 1.0)));
        }
        let gleam = inks::gleam(canvas, false);
        let arrow = Arrow::new(canvas);

        let face = side(canvas);
        for sheet in inks::front(canvas) {
            face.addSublayer(&sheet);
        }
        face.addSublayer(&aside);
        face.addSublayer(&gleam);
        face.addSublayer(&arrow.layer);
        for words in words {
            face.addSublayer(&words);
        }
        face.addSublayer(&rim(canvas, look.rim()));
        let layer = canvas.group();
        layer.setFrame(rect(AREA));
        layer.addSublayer(&face);
        layer.addSublayer(&edge(canvas));
        Front {
            layer,
            warm,
            cold,
            arrow,
            gleam,
            counts,
        }
    }

    pub fn show(&self, beat: &Beat, pose: &Pose, is_still: bool) {
        let blue = match beat.yes {
            _ if self.counts => 1.0,
            Some(yes) => part(yes, 0.1, 0.4),
            None => 0.0,
        };
        let rests = match beat.rests {
            _ if is_still => 1.0,
            Some(rests) => part(rests, 0.0, 1.0),
            None => 0.0,
        };
        self.warm.layer.setHidden(blue == 1.0);
        self.cold.layer.setHidden(blue == 0.0);
        if blue < 1.0 {
            self.warm.show(|line| echo::amber(line, beat, blue, rests));
        }
        if blue > 0.0 {
            self.cold.show(|line| echo::blue(line, beat, blue, self.counts, rests));
        }
        let grey = beat.off.map_or(0.0, |off| part(off, 0.0, 0.3));
        // It leans on its way while it waits.
        let waits = (1.0 - rests) * (1.0 - blue.max(grey)) * f64::from(u8::from(beat.pays.is_none()));
        let sways = 1.6 * waits * (beat.up * std::f64::consts::TAU / 2.6).sin();
        self.arrow.show(blue, grey, sways);
        self.gleam.setPosition(aside(&self.gleam, pose.gleam));
    }
}

/// Echoes behind words.
pub(super) fn faint<'a>(canvas: Canvas, echoes: impl IntoIterator<Item = &'a Echo>) -> Retained<CALayer> {
    let behind = canvas.group();
    behind.setFrame(rect(AREA));
    for echo in echoes {
        behind.addSublayer(&echo.layer);
    }
    cut(&behind, &fades(canvas, &FAINT, (1.0, 0.0)));
    behind
}

/// A side of the card, on which all of it ends at its edge.
pub(super) fn side(canvas: Canvas) -> Retained<CALayer> {
    let side = canvas.group();
    side.setFrame(rect(AREA));
    side.setCornerRadius(ROUND);
    side.setMasksToBounds(true);
    side
}

/// The light on its edge, from its top to its bottom.
pub(super) fn rim(canvas: Canvas, light: [crate::colour::Colour; 3]) -> Retained<CAGradientLayer> {
    let rim = canvas.gradient(AREA, &light, (0.5, 0.0), (0.5, 1.0));
    let line = canvas.group();
    line.setFrame(rect(AREA));
    line.setCornerRadius(ROUND);
    line.setBorderColor(Some(&colour(WHITE)));
    line.setBorderWidth(1.0);
    cut(&rim, &line);
    rim
}

/// Around it, against what is as light as it. A dark one has only its shadow there, unless
/// they want more contrast.
pub(super) fn edge(canvas: Canvas) -> Retained<CALayer> {
    let (ink, width) = match canvas.look {
        look if look.is_strong => look.edge(),
        look @ Look { is_dark: false, .. } => (look.ink().faded(0.20), 0.5),
        _ => (WHITE.faded(0.0), 0.5),
    };
    let edge = canvas.group();
    edge.setFrame(rect(AREA.grown(width)));
    edge.setCornerRadius(ROUND + width);
    edge.setBorderColor(Some(&colour(ink)));
    edge.setBorderWidth(width);
    edge
}

/// How much is seen of something along one way: shares of the card, and of what is there.
fn fades(canvas: Canvas, how: &[(f64, f64)], to: (f64, f64)) -> Retained<CAGradientLayer> {
    let shares: Vec<_> = how.iter().map(|(_, share)| WHITE.faded(*share)).collect();
    let mask = canvas.gradient(AREA, &shares, (0.0, 0.0), to);
    locate(&mask, &how.iter().map(|(place, _)| *place).collect::<Vec<f64>>());
    mask
}

/// Where the middle of a light is that begins so far to the right.
pub(super) fn aside(light: &CALayer, by: f64) -> objc2_core_foundation::CGPoint {
    let Size { w, h } = Size::new(light.bounds().size.width, AREA.h);
    let area = Rect::new(by, 0.0, w, h);
    crate::paint::place::point(area.center())
}

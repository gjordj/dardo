//! What stops what is about to happen: a word to say, or a key. One can press
//! either on the screen. The light in it is the time that is left.

use std::time::Instant;

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_core_foundation::CGPoint;
use objc2_quartz_core::{CAGradientLayer, CALayer};

use super::burning::Burning;
use super::canvas::{Canvas, colour, cut, shade};
use super::place::rect;
use super::spot::{Button, Spot};
use super::words::{Style, Words};
use crate::brand::KEY_EDGE;
use crate::colour::Colour;
use crate::geometry::Size;
use crate::keys::{Cap, Keys, SMALL};
use crate::layout::WIDEST;
use crate::notice::Stops;
use crate::theme::{Glow, Look, WHITE};
use crate::wait::Wait;

/// Of the word, and of the line that it is in. A key is a little less high.
pub(super) const HIGH: f64 = 28.0;
/// Before the word and after it.
const SIDE: f64 = 12.0;
/// So far the light falls on the rest.
const FALLS: f64 = 18.0;
/// The upper part of it is lit from above.
const ABOVE: f64 = 5.0;

/// Its places are from its own top left corner.
pub(crate) struct Cancel {
    /// It shines beyond its edge.
    pub layer: Retained<CALayer>,
    pub size: Size,
    /// All of it in the light, up to where that ends.
    lit: Retained<CALayer>,
    /// From there on.
    falls: Option<Retained<CAGradientLayer>>,
    burning: Burning,
    /// How round it is, and the colour of its words.
    round: f64,
    ink: Colour,
}

impl Cancel {
    pub fn new(canvas: Canvas, stops: &Stops) -> Cancel {
        match &stops.key {
            Some(key) => Cancel::key(canvas, key),
            None => Cancel::word(canvas, stops.how[1]),
        }
    }

    /// The same as in every other line, and over it the one in the light.
    fn key(canvas: Canvas, key: &Cap) -> Cancel {
        let keys = Keys::Together(vec![key.clone()]);
        let size = Size::new(SMALL.width(&keys), SMALL.high);
        let area = size.at(0.0, 0.0);
        let lit = canvas.group();
        begins(&lit, area);
        lit.setMasksToBounds(true);
        lit.addSublayer(&canvas.lit_keys(&keys, area));
        // The light falls on the rest of the key.
        let light = canvas.group();
        shade(&light, glow(canvas.look));
        light.addSublayer(&lit);
        let layer = canvas.group();
        layer.addSublayer(&canvas.keys(&keys, area));
        layer.addSublayer(&light);
        Cancel {
            layer,
            size,
            lit,
            falls: None,
            burning: Burning::new(canvas),
            round: SMALL.round,
            ink: canvas.look.ink(),
        }
    }

    fn word(canvas: Canvas, word: &str) -> Cancel {
        let look = canvas.look;
        let words = |ink| Words::new(word, Style::Said, ink);
        let line = words(WHITE).line(WIDEST);
        let size = Size::new(canvas.whole(line.w) + 2.0 * SIDE, HIGH);
        let area = size.at(0.0, 0.0);
        let at = line.around(area.center());
        let across = |area: Rect, colours: &[_]| canvas.gradient(area, colours, (0.0, 0.5), (1.0, 0.5));
        let down = |area: Rect, colours: &[_]| canvas.gradient(area, colours, (0.5, 0.0), (0.5, 1.0));
        let (light, white) = look.fill(None);

        let falls = across(Rect::default(), &[light[1].faded(0.45), light[1].faded(0.0)]);
        begins(&falls, Rect { w: FALLS, ..area });
        let lit = canvas.group();
        begins(&lit, area);
        lit.setMasksToBounds(true);
        lit.addSublayer(&across(area, &light));
        lit.addSublayer(&down(Rect { h: ABOVE, ..area }, &[WHITE.faded(0.26), WHITE.faded(0.0)]));
        lit.addSublayer(&canvas.line(&words(white), at));

        let face = canvas.group();
        face.setFrame(rect(area));
        face.setCornerRadius(HIGH / 2.0);
        face.setMasksToBounds(true);
        face.setBackgroundColor(Some(&colour(look.ink().faded(0.15))));
        face.addSublayer(&falls);
        face.addSublayer(&canvas.line(&words(look.ink()), at));
        face.addSublayer(&lit);

        let edge = down(area, &KEY_EDGE.map(|edge| look.tint(edge)));
        let line = canvas.group();
        line.setFrame(rect(area));
        line.setCornerRadius(HIGH / 2.0);
        line.setBorderColor(Some(&colour(WHITE)));
        line.setBorderWidth(1.0);
        cut(&edge, &line);

        let layer = canvas.group();
        shade(&layer, glow(look));
        layer.addSublayer(&face);
        layer.addSublayer(&edge);
        Cancel {
            layer,
            size,
            lit,
            falls: Some(falls),
            burning: Burning::new(canvas),
            round: HIGH / 2.0,
            ink: WHITE,
        }
    }

    /// Where it is pressed.
    pub fn spot(&self, canvas: Canvas, area: Rect) -> Spot {
        Spot::new(canvas, Button::Cancel, area, self.round, self.ink)
    }

    /// It burns by itself until somebody holds it.
    pub fn show(&mut self, wait: &Wait, now: Instant) {
        if let Some(burn) = self.burning.next(wait, now) {
            let ends = |lit: f64| self.size.w * lit;
            burn.moves(&self.lit, "bounds.size.width", ends);
            if let Some(falls) = &self.falls {
                burn.moves(falls, "position.x", ends);
            }
        }
    }
}

/// Its places count from its left end, wherever its right one is.
fn begins(layer: &CALayer, area: Rect) {
    layer.setAnchorPoint(CGPoint::new(0.0, 0.0));
    layer.setFrame(rect(area));
}

fn glow(look: Look) -> Glow {
    let ([light, _], _) = look.fill(None);
    Glow::new(light.faded(0.6), 10.0, 0.0)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::paint::coloured;
    use crate::testing::{SAY_CANCEL, press_esc};
    use crate::theme::Look;

    fn canvas(is_dark: bool) -> Canvas {
        Canvas {
            look: Look {
                is_dark,
                ..Look::default()
            },
            scale: 2.0,
            still_at: Some(Duration::ZERO),
        }
    }

    /// Whether three places along it are in the light, so long after it began to
    /// burn for four seconds. `down`: in a row where nothing is written.
    fn is_lit(cancel: &mut Cancel, ms: u64, down: usize) -> [bool; 3] {
        let start = Instant::now();
        let wait = Wait::new(Duration::from_secs(4), start);
        cancel.show(&wait, start + Duration::from_millis(ms));
        let (pixels, wide) = coloured(&cancel.layer, cancel.size, 2.0);
        let row = &pixels[wide * down..wide * (down + 1)];
        // The light is much bluer than red.
        [0.15, 0.8, 0.9].map(|share| {
            let [blue, _, red, covered] = row[(share * wide as f64) as usize];
            covered > 250 && blue > red.saturating_add(60)
        })
    }

    const BURNS: [(u64, [bool; 3]); 3] = [(0, [true; 3]), (2000, [true, false, false]), (4000, [false; 3])];

    #[test]
    fn it_is_as_wide_as_its_word_and_lit_as_long_as_there_is_time() {
        let word = Words::new("“cancel”", Style::Said, WHITE).line(WIDEST).w;
        for is_dark in [false, true] {
            for (ms, lit) in BURNS {
                let mut cancel = Cancel::new(canvas(is_dark), &SAY_CANCEL);
                assert!(cancel.size.w - word >= 24.0 && cancel.size.w - word < 25.0);
                assert_eq!(is_lit(&mut cancel, ms, 50), lit, "{is_dark} after {ms}");
            }
        }
    }

    #[test]
    fn a_key_is_as_any_other_once_its_light_has_gone() {
        let stops = press_esc();
        let keys = Keys::Together(stops.key.iter().cloned().collect());
        let size = Size::new(SMALL.width(&keys), SMALL.high);
        for is_dark in [false, true] {
            let canvas = canvas(is_dark);
            for (ms, lit) in BURNS {
                let mut cancel = Cancel::new(canvas, &stops);
                assert_eq!(cancel.size, size);
                assert_eq!(is_lit(&mut cancel, ms, 12), lit, "{is_dark} after {ms}");
                let [this, usual] =
                    [&cancel.layer, &canvas.keys(&keys, size.at(0.0, 0.0))].map(|layer| coloured(layer, size, 2.0).0);
                assert_eq!(this == usual, ms == 4000, "{is_dark} after {ms}");
            }
        }
    }
}

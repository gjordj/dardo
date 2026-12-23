//! The word that stops what is about to happen: one says it, or presses it.
//! The light in it is the time that is left.

use std::time::Instant;

use freefall_system::Rect;
use objc2::rc::Retained;
use objc2_core_foundation::CGPoint;
use objc2_quartz_core::{CAGradientLayer, CALayer};

use super::burning::Burning;
use super::canvas::{Canvas, colour, cut, shade};
use super::place::rect;
use super::words::{Style, Words};
use crate::brand::KEY_EDGE;
use crate::geometry::Size;
use crate::layout::WIDEST;
use crate::theme::{Glow, WHITE};
use crate::wait::Wait;

const HIGH: f64 = 28.0;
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
    /// The word in the light, up to where that ends.
    lit: Retained<CALayer>,
    /// From there on.
    falls: Retained<CAGradientLayer>,
    burning: Burning,
}

impl Cancel {
    pub fn new(canvas: Canvas, word: &str) -> Cancel {
        let look = canvas.look;
        let words = |ink| Words::new(word, Style::Said, ink);
        let line = words(WHITE).line(WIDEST);
        let size = Size::new(canvas.whole(line.w) + 2.0 * SIDE, HIGH);
        let area = size.at(0.0, 0.0);
        let at = line.around(area.center());
        let across = |area: Rect, colours: &[_]| canvas.gradient(area, colours, (0.0, 0.5), (1.0, 0.5));
        let down = |area: Rect, colours: &[_]| canvas.gradient(area, colours, (0.5, 0.0), (0.5, 1.0));
        let (light, white) = look.fill(None);
        let begins = |layer: &CALayer, area: Rect| {
            layer.setAnchorPoint(CGPoint::new(0.0, 0.0));
            layer.setFrame(rect(area));
        };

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
        shade(&layer, Glow::new(light[0].faded(0.6), 10.0, 0.0));
        layer.addSublayer(&face);
        layer.addSublayer(&edge);
        Cancel {
            layer,
            size,
            lit,
            falls,
            burning: Burning::new(canvas),
        }
    }

    /// It burns by itself until somebody holds it.
    pub fn show(&mut self, wait: &Wait, now: Instant) {
        if let Some(burn) = self.burning.next(wait, now) {
            let ends = |lit: f64| self.size.w * lit;
            burn.moves(&self.lit, "bounds.size.width", ends);
            burn.moves(&self.falls, "position.x", ends);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::paint::coloured;
    use crate::theme::Look;

    #[test]
    fn it_is_as_wide_as_its_word_and_lit_as_long_as_there_is_time() {
        let start = Instant::now();
        for is_dark in [false, true] {
            let look = Look {
                is_dark,
                ..Look::default()
            };
            let canvas = Canvas {
                look,
                scale: 2.0,
                still_at: Some(Duration::ZERO),
            };
            let word = Words::new("“cancel”", Style::Said, WHITE).line(WIDEST).w;
            for (ms, lit) in [(0, [true; 3]), (2000, [true, false, false]), (4000, [false; 3])] {
                let mut cancel = Cancel::new(canvas, "“cancel”");
                assert!(cancel.size.w - word >= 24.0 && cancel.size.w - word < 25.0);
                let wait = Wait::new(Duration::from_secs(4), start);
                cancel.show(&wait, start + Duration::from_millis(ms));
                let (pixels, wide) = coloured(&cancel.layer, cancel.size, 2.0);
                // Under the word, where the light is much bluer than red.
                let row = &pixels[wide * 50..wide * 51];
                let is_lit = |share: f64| {
                    let [blue, _, red, covered] = row[(share * wide as f64) as usize];
                    covered > 250 && blue > red.saturating_add(60)
                };
                assert_eq!([0.15, 0.8, 0.9].map(is_lit), lit, "{is_dark} after {ms}");
            }
        }
    }
}

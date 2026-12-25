//! The card on which Dardo asks for a payment: who gets how much and what for, and what came of
//! it. It is a thing: it leans to the pointer, lifts while Dardo pays, and turns over once the
//! page says that it has the order. What there is to say to it hangs below.

mod arrow;
mod back;
mod burns;
mod echo;
mod front;
mod inks;
mod pose;
mod written;

use std::time::Instant;

use dardo_system::{Point, Rect};
use objc2::rc::Retained;
use objc2_quartz_core::{CALayer, CATransformLayer};

use self::back::Back;
use self::burns::Burns;
use self::front::Front;
use self::pose::{Pose, lifted, pose, seen_from_afar, still, turned, turned_over};
use super::canvas::{Canvas, shade};
use super::capsule::Capsule;
use super::glass::Pane;
use super::outline::Outline;
use super::place::{point, rect};
use super::spot::Button;
use crate::colour::Colour;
use crate::geometry::{Size, moved};
use crate::layout::{self, ROUND};
use crate::life::earliest;
use crate::pace::{COMES, mix, part};
use crate::payment::Paying;
use crate::scene::Says;
use crate::theme::{BLACK, Glow};

pub(crate) const SIZE: Size = Size::new(340.0, 214.0);
const AREA: Rect = Rect::new(0.0, 0.0, SIZE.w, SIZE.h);
/// The middle of its arrow, and of the tick on its other side.
const ARROW: Point = Point::new(252.0, 100.0);
/// Its light comes from there: a share of the width, at its upper edge.
const GLEAMS: (f64, f64) = (110.0 / SIZE.w, 0.0);
/// From its middle to either side: it is as thick as two of these.
const THICK: f64 = 3.0;
/// So far the pointer can be for it to lean all the way, across and up or down.
const REACH: Size = Size::new(480.0, 330.0);
/// How fast it follows.
const FOLLOWS: f64 = 9.0;
const LONGEST_STEP: f64 = 1.0 / 30.0;

pub(crate) struct PayCard {
    pub layer: Retained<CALayer>,
    canvas: Canvas,
    display: Rect,
    card: Option<Card>,
    /// What there is to say to it, and what is said meanwhile. All of it comes a little later.
    capsule: Capsule,
    below: Retained<CALayer>,
    /// From their yes on nothing of it is in the way of Dardo's own click.
    asks: bool,
    /// Whether what is said below it can be pressed: also what else it asks, while it pays.
    takes: bool,
}

struct Card {
    /// Of which payment, by when it came up, and since when these words are on it.
    up: Instant,
    since: Instant,
    /// Where it lies, however it leans.
    area: Rect,
    layer: Retained<CALayer>,
    shadow: Retained<CALayer>,
    /// It moves and grows. What is on it turns, seen from in front of it.
    body: Retained<CALayer>,
    turns: Retained<CATransformLayer>,
    front: Front,
    back: Back,
    burns: Burns,
    /// To where the pointer is, when that was, and whether it is on its way there.
    leans: ((f64, f64), Option<Instant>),
    turns_to_it: bool,
}

impl PayCard {
    pub fn new(canvas: Canvas, display: Rect) -> PayCard {
        let layer = canvas.group();
        let below = canvas.group();
        let capsule = Capsule::new(canvas);
        below.addSublayer(&capsule.layer);
        layer.addSublayer(&below);
        PayCard {
            layer,
            canvas,
            display,
            card: None,
            capsule,
            below,
            asks: false,
            takes: false,
        }
    }

    /// `middle`: of the companion, where it goes to. Returns when it looks different the next
    /// time by itself.
    pub fn show(
        &mut self,
        paying: Option<&Paying>,
        says: Option<&Says>,
        middle: Point,
        pointer: Point,
        now: Instant,
    ) -> Option<Instant> {
        self.asks = paying.is_some_and(Paying::asks);
        self.takes = says.is_some_and(|says| self.asks || !matches!(says, Says::Payment(..)));
        let Some(paying) = paying else {
            if let Some(old) = self.card.take() {
                old.layer.removeFromSuperlayer();
            }
            return self.capsule.show(None, middle, self.display, now);
        };
        let there = self.card.as_ref().filter(|card| card.up == paying.up);
        if there.is_none_or(|card| card.since != paying.since) {
            // It stays where it came up, also when the companion flies on.
            let area = there.map(|card| card.area);
            let zoom = self.canvas.zoom();
            let area = area.unwrap_or_else(|| layout::pay_card(SIZE.times(zoom), middle, self.display, zoom));
            let new = Card::new(self.canvas, paying, self.canvas.sharp(area));
            self.layer.addSublayer(&new.layer);
            if let Some(old) = self.card.replace(new) {
                old.layer.removeFromSuperlayer();
            }
        }
        let card = self.card.as_mut()?;
        card.show(self.canvas, paying, says, pointer, now);
        let turns = card.turns_to_it.then_some(now);

        let is_still = self.canvas.look.is_still;
        let (up, area) = (paying.beat(now).up, card.area);
        let comes = if is_still {
            part(up, 0.0, 0.15)
        } else {
            part(up, 0.16, 0.30)
        };
        let rises = if is_still {
            0.0
        } else {
            mix(14.0, 0.0, COMES.at(part(up, 0.12, 0.40)))
        };
        // It goes with the card, and what is still said is by the companion again.
        let says = says.filter(|_| comes > 0.0 && paying.beat(now).goes.is_none());
        self.below.setOpacity(comes as f32);
        let (display, zoom) = (self.display, self.canvas.zoom());
        let place = |size| moved(layout::below(size, area, display, zoom), 0.0, rises * zoom);
        let next = self.capsule.hang(says, true, place, now);
        earliest([next, turns, paying.changes(now)])
    }

    /// Where the card is, as it lies.
    pub fn area(&self) -> Option<Rect> {
        self.card.as_ref().map(|card| card.area)
    }

    /// Where the screen is seen through glass: the card is none.
    pub fn pane(&self) -> Option<Pane> {
        let pane = self.capsule.pane()?;
        Some(Pane {
            opacity: pane.opacity * f64::from(self.below.opacity()),
            ..pane
        })
    }

    /// Whether a payment waits there for their yes, or for its time.
    pub fn asks(&self) -> bool {
        self.asks
    }

    pub fn buttons(&self) -> impl Iterator<Item = (Button, Rect)> {
        self.capsule.buttons().filter(|_| self.takes)
    }

    pub fn hover(&self, on: Option<Button>) {
        self.capsule.hover(on);
    }
}

impl Card {
    fn new(canvas: Canvas, paying: &Paying, area: Rect) -> Card {
        let canvas = canvas.zoomed();
        let about = (&paying.payment, &*paying.in_short());
        let front = Front::new(
            canvas,
            about,
            paying.stops.is_some(),
            &echo::around(&arrow::places(), ARROW),
        );
        let back = Back::new(canvas, &paying.payment, paying.words.paid);
        let burns = Burns::new(canvas);

        let turns = CATransformLayer::layer();
        turns.setFrame(rect(AREA));
        for place in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            let plate = inks::plate(canvas);
            plate.setCornerRadius(ROUND);
            plate.setTransform(lifted(place));
            turns.addSublayer(&plate);
        }
        for (side, place) in [(&back.layer, turned_over(THICK)), (&front.layer, lifted(THICK))] {
            side.setTransform(place);
            side.setDoubleSided(false);
            turns.addSublayer(side);
        }
        burns.layer.setTransform(lifted(THICK + 0.5));
        burns.layer.setDoubleSided(false);
        turns.addSublayer(&burns.layer);

        let body = canvas.group();
        body.setBounds(rect(AREA));
        body.setSublayerTransform(seen_from_afar());
        body.addSublayer(&turns);
        let shadow = canvas.group();
        shadow.setBounds(rect(AREA));
        let cast = match canvas.look.is_dark {
            true => BLACK.faded(0.62),
            false => Colour::hex(0x262C60).faded(0.34),
        };
        shade(&shadow, Glow::new(cast, 20.0, 16.0));
        shadow.setShadowPath(Some(Outline::new().rounded(AREA, ROUND).path()));
        let layer = canvas.group();
        layer.addSublayer(&shadow);
        layer.addSublayer(&body);
        Card {
            up: paying.up,
            since: paying.since,
            area,
            layer,
            shadow,
            body,
            turns,
            front,
            back,
            burns,
            leans: ((0.0, 0.0), None),
            turns_to_it: false,
        }
    }

    fn show(&mut self, canvas: Canvas, paying: &Paying, says: Option<&Says>, pointer: Point, now: Instant) {
        let beat = paying.beat(now);
        let is_still = canvas.look.is_still;
        let pose = match is_still {
            true => still(&beat),
            false => pose(&beat, self.lean(pointer, canvas.still_at.is_some(), now)),
        };
        self.lie(&pose, canvas.zoom(), is_still);
        self.front.show(&beat, &pose, is_still);
        // Nobody sees the one behind.
        let is_paid = beat.paid.is_some();
        self.back.layer.setHidden(!is_paid);
        if is_paid {
            self.back.show(&beat, is_still);
        }
        let wait = match says {
            Some(Says::Payment(paying, Some(wait))) if paying.stops.is_some() && beat.off.is_none() => Some(*wait),
            _ => None,
        };
        self.burns.show(wait, part(beat.up, 0.1, 0.4), now);
    }

    fn lie(&self, pose: &Pose, zoom: f64, is_still: bool) {
        let middle = self.area.center();
        self.layer.setOpacity(pose.seen as f32);
        self.body.setPosition(point(middle.moved(0.0, pose.down * zoom)));
        self.body.setAffineTransform(super::place::grown(pose.size * zoom));
        // Whichever side one sees is where it is as large as it is.
        let mut turned = turned(pose.tips, pose.turns);
        turned.m43 = -THICK;
        self.turns.setTransform(turned);
        if is_still {
            self.back.layer.setTransform(lifted(THICK + 0.2));
            self.back.layer.setOpacity(pose.back as f32);
        }
        self.shadow
            .setPosition(point(middle.moved(0.0, pose.shadow.down * zoom)));
        let mut wide = super::place::grown(zoom);
        wide.a *= pose.shadow.wide;
        wide.d *= pose.shadow.high;
        self.shadow.setAffineTransform(wide);
    }

    /// Softly to where the pointer is, from -1 to 1.
    fn lean(&mut self, pointer: Point, is_picture: bool, now: Instant) -> (f64, f64) {
        let to = toward(pointer, self.area);
        let (at, last) = self.leans;
        let passed = last.map_or(0.0, |last| now.saturating_duration_since(last).as_secs_f64());
        let way = if is_picture {
            1.0
        } else {
            1.0 - (-FOLLOWS * passed.min(LONGEST_STEP)).exp()
        };
        let mut at = (mix(at.0, to.0, way), mix(at.1, to.1, way));
        self.turns_to_it = (at.0 - to.0).hypot(at.1 - to.1) > 0.002;
        if !self.turns_to_it {
            at = to;
        }
        self.leans = (at, Some(now));
        at
    }
}

/// Where the pointer is from the middle of the card, to the right and up. One that is far away is
/// at something else, and then it lies flat.
fn toward(pointer: Point, card: Rect) -> (f64, f64) {
    let middle = card.center();
    let (x, y) = ((pointer.x - middle.x) / REACH.w, (middle.y - pointer.y) / REACH.h);
    let near = (2.0 - x.abs().max(y.abs())).clamp(0.0, 1.0);
    (x.clamp(-1.0, 1.0) * near, y.clamp(-1.0, 1.0) * near)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::payment::tests::{WORDS, coffee};
    use crate::theme::Look;

    fn canvas(is_still: bool) -> Canvas {
        Canvas {
            look: Look {
                is_still,
                ..Look::default()
            },
            scale: 2.0,
            still_at: None,
        }
    }

    #[test]
    fn it_leans_to_a_pointer_that_is_near() {
        let card = Rect::new(100.0, 100.0, 340.0, 214.0);
        let at = |x: f64, y: f64| toward(card.center().moved(x, y), card);
        assert_eq!(at(0.0, 0.0), (0.0, 0.0));
        assert_eq!((at(240.0, 0.0), at(0.0, -165.0)), ((0.5, 0.0), (0.0, 0.5)));
        assert_eq!(at(-480.0, 0.0), (-1.0, 0.0), "no more than so");
        assert_eq!(
            (at(-720.0, 0.0).0, at(1000.0, 90.0).0),
            (-0.5, 0.0),
            "flat again far away"
        );
    }

    #[test]
    fn it_paints_until_it_has_turned_to_the_pointer_and_then_rests() {
        let start = Instant::now();
        let paying = Paying::new((coffee(), "Pay?".into()), WORDS, None, None, start);
        for (is_still, turns) in [(false, true), (true, false)] {
            let mut card = PayCard::new(canvas(is_still), Rect::new(0.0, 0.0, 1200.0, 800.0));
            let mut show = |x: f64, ms: u64| {
                let (says, now) = (Says::Payment(&paying, None), start + Duration::from_millis(ms));
                let (middle, pointer) = (Point::new(300.0, 300.0), Point::new(x, 400.0));
                card.show(Some(&paying), Some(&says), middle, pointer, now)
            };
            // Nobody was at it for a while: its light stands still.
            for n in 0..90 {
                show(400.0, 40_000 + 16 * n);
            }
            assert_eq!(show(700.0, 42_000).is_some(), turns, "without motion it never leans");
            for n in 0..90 {
                show(700.0, 42_016 + 16 * n);
            }
            assert_eq!(show(700.0, 44_000), None, "it is there");
        }
    }

    #[test]
    fn another_language_is_on_the_same_place() {
        let start = Instant::now();
        let mut card = PayCard::new(canvas(false), Rect::new(0.0, 0.0, 1200.0, 800.0));
        let first = Paying::new((coffee(), "Pay?".into()), WORDS, None, None, start);
        card.show(Some(&first), None, Point::new(300.0, 300.0), Point::default(), start);
        let area = card.area();
        let later = start + Duration::from_secs(1);
        let again = Paying::new((coffee(), "¿Pago?".into()), WORDS, None, Some(&first), later);
        card.show(Some(&again), None, Point::new(700.0, 500.0), Point::default(), later);
        assert!(area.is_some() && card.area() == area);
        card.show(None, None, Point::new(700.0, 500.0), Point::default(), later);
        assert_eq!(card.area(), None);
    }
}

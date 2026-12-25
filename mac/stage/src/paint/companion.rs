//! The companion on a display, with all that is around it.

use std::time::{Duration, Instant};

use dardo_system::{Point, Rect};
use objc2::rc::Retained;
use objc2_quartz_core::{CAGradientLayer, CALayer};

use super::canvas::Canvas;
use super::capsule::Capsule;
use super::figure::Figure;
use super::glass::Pane;
use super::pay_card::PayCard;
use super::place::{grown, point, posed};
use super::ribbon::Ribbon;
use super::round::Round;
use super::spot::Button;
use super::swap::Leaving;
use crate::dart::{MIDDLE, TIP};
use crate::geometry::Size;
use crate::layout;
use crate::life::earliest;
use crate::mood::Mood;
use crate::motion::Body;
use crate::scene::Scene;

/// How wide the light gets where it clicked, and when it is done.
const RIPPLE: f64 = 56.0;
const BURST: f64 = 96.0;

pub(crate) struct Companion {
    pub layer: Retained<CALayer>,
    canvas: Canvas,
    display: Rect,
    ribbon: Ribbon,
    ripple: Retained<CAGradientLayer>,
    burst: Retained<CAGradientLayer>,
    capsule: Capsule,
    /// What it asks for a payment on. While that is there, all that is said is below it.
    pay_card: PayCard,
    stop: Round,
    offline: Round,
    /// Holds the figure, and for a moment the one before.
    body: Retained<CALayer>,
    figure: Option<(Mood, Figure)>,
    /// Since when a light runs through it. It is one light, whatever it does meanwhile.
    lit: Option<Instant>,
    leaving: Leaving,
    /// The middle of it. One that has gone fades where it was.
    middle: Point,
}

impl Companion {
    pub fn new(canvas: Canvas, display: Rect) -> Companion {
        let layer = canvas.over(display);
        let ribbon = Ribbon::new(canvas);
        let [ripple, burst] = [RIPPLE, BURST].map(|wide| pulse(canvas, wide));
        let capsule = Capsule::new(canvas);
        let pay_card = PayCard::new(canvas, display);
        let (stop, offline) = (Round::stop(canvas), Round::offline(canvas));
        let body = canvas.group();
        let light: [&CALayer; 3] = [&ribbon.layer, &ripple, &burst];
        for part in light
            .into_iter()
            .chain([&*capsule.layer, &pay_card.layer, &stop.layer, &body, &offline.layer])
        {
            layer.addSublayer(part);
        }
        Companion {
            layer,
            canvas,
            display,
            ribbon,
            ripple,
            burst,
            capsule,
            pay_card,
            stop,
            offline,
            body,
            figure: None,
            lit: None,
            leaving: Leaving::default(),
            middle: Point::default(),
        }
    }

    /// Returns when it looks different the next time by itself.
    pub fn show(&mut self, scene: &Scene, body: &Body, now: Instant) -> Option<Instant> {
        let middle = |tip: Point| tip.moved(MIDDLE.x - TIP.x, MIDDLE.y - TIP.y);
        // It turns around its middle: its tip is not where its light would end.
        let trail: Vec<Point> = body.trail.iter().map(|tip| middle(*tip)).collect();
        self.ribbon.show(&trail);
        if body.is_shown {
            self.middle = middle(body.pose.tip);
        }
        let goes_to = scene.trip.as_ref().and_then(|trip| trip.to);
        let goes_to = goes_to.map_or(self.middle, middle);
        let middle = self.middle;
        show_pulse(&self.ripple, body.ripple);
        show_pulse(&self.burst, body.burst.map(|share| (middle, share)));
        self.show_figure(body.is_shown.then(|| scene.moods.at(now).mood), body, middle, now);
        let (says, paying) = (scene.says(now), scene.paying(now));
        let (beside, below) = match paying {
            Some(_) => (None, says.as_ref()),
            None => (says.as_ref(), None),
        };
        let says = self.capsule.show(beside, middle, self.display, now);
        let pays = self.pay_card.show(paying, below, goes_to, body.pointer, now);
        let stop = layout::stop(middle, self.display, self.canvas.zoom());
        let stops = self.stop.show(scene.stops().filter(|_| body.is_shown), stop, now);
        let offline = layout::offline(middle, self.display, self.canvas.zoom());
        let is_offline = scene.offline().filter(|_| body.is_shown);
        let offline = self.offline.show(is_offline, offline, now);
        let moods = scene.moods.changes(now);
        earliest([says, pays, stops, offline, moods, self.leaving.sweep(now)])
    }

    fn show_figure(&mut self, mood: Option<Mood>, body: &Body, middle: Point, now: Instant) {
        if self.figure.as_ref().map(|(mood, _)| *mood) != mood {
            let is_lit = mood.is_some_and(Mood::has_light);
            self.lit = is_lit.then(|| self.lit.unwrap_or(now));
            let ran = self
                .lit
                .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
            let new = mood.map(|mood| (mood, Figure::new(self.canvas, mood, ran)));
            let old = std::mem::replace(&mut self.figure, new);
            let [old, new] = [&old, &self.figure].map(|one| one.as_ref().map(|(_, figure)| &*figure.layer));
            self.leaving.swap(self.canvas, &self.body, old, new, now);
        }
        self.body.setPosition(point(middle.moved(body.shake, 0.0)));
        self.body.setAffineTransform(posed(body.pose.tilt, body.pose.scale));
        if let Some((_, figure)) = &self.figure {
            figure.hear(self.canvas, body.voice);
        }
    }

    /// Where the screen is seen through glass.
    pub fn panes(&self) -> impl Iterator<Item = Pane> {
        let says = self.capsule.pane().into_iter().chain(self.pay_card.pane());
        says.chain(self.stop.pane()).chain(self.offline.pane())
    }

    /// Where the glass is with what it says or asks.
    pub fn says(&self) -> Option<Rect> {
        let pane = self.pay_card.pane().or_else(|| self.capsule.pane());
        pane.map(|pane| pane.area)
    }

    /// What of it can be pressed, all of it.
    pub fn pressed(&self) -> Option<Rect> {
        let question = self.capsule.buttons().next().and_then(|_| self.capsule.pane());
        let payment = self.pay_card.buttons().next().and_then(|_| self.pay_card.pane());
        let glass = payment.or(question).map(|pane| pane.area);
        glass.or(self.stop.area)
    }

    /// The card of a payment, as long as there is one.
    pub fn card(&self) -> Option<Rect> {
        self.pay_card.area()
    }

    /// Where a click is not for what is behind it: what can be pressed, and the card of a payment
    /// that asks, on which it does nothing.
    pub fn catches(&self) -> impl Iterator<Item = Rect> {
        let card = self.card().filter(|_| self.pay_card.asks());
        [self.pressed(), card].into_iter().flatten()
    }

    /// Its buttons, and where they are.
    pub fn buttons(&self) -> impl Iterator<Item = (Button, Rect)> {
        let stop = self.stop.area.map(|area| (Button::Stop, area));
        self.capsule.buttons().chain(self.pay_card.buttons()).chain(stop)
    }

    /// `on`: the button that the pointer is on.
    pub fn hover(&self, on: Option<Button>) {
        self.capsule.hover(on);
        self.pay_card.hover(on);
    }
}

/// A ring of light, as wide as it gets, around where it is placed.
fn pulse(canvas: Canvas, wide: f64) -> Retained<CAGradientLayer> {
    let [_, near, middle, far, _] = canvas.look.light(Mood::Done);
    let ring = [
        far.faded(0.0),
        far.faded(0.05),
        far.faded(0.20),
        middle.faded(0.55),
        near,
        near.faded(0.0),
    ];
    canvas.radial(Size::new(wide, wide).around(Point::default()), &ring)
}

/// How far it is, from 0 to 1: fast at first, and fainter all the time.
fn show_pulse(ring: &CAGradientLayer, state: Option<(Point, f64)>) {
    ring.setHidden(state.is_none());
    if let Some((at, share)) = state {
        ring.setPosition(point(at));
        ring.setAffineTransform(grown(1.0 - 0.85 * (1.0 - share).powi(3)));
        ring.setOpacity((1.0 - share * share) as f32);
    }
}

#[cfg(test)]
mod tests {
    use dardo_protocol::Label;
    use objc2_foundation::ns_string;
    use objc2_quartz_core::CAMediaTiming;
    use tokio::sync::watch;

    use super::*;
    use crate::choices::Choices;
    use crate::motion::Motion;
    use crate::payment::tests::{WORDS, coffee};
    use crate::stage::Stage;
    use crate::theme::Look;

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        companion: Companion,
        motion: Motion,
        start: Instant,
        pointer: Point,
    }

    impl World {
        fn new() -> World {
            let start = Instant::now();
            let canvas = Canvas {
                look: Look::default(),
                scale: 2.0,
                still_at: None,
            };
            let (stage, scene) = Stage::new(Choices::default(), start);
            World {
                stage,
                scene,
                companion: Companion::new(canvas, Rect::new(0.0, 0.0, 1200.0, 800.0)),
                motion: Motion::default(),
                start,
                pointer: Point::new(300.0, 300.0),
            }
        }

        fn at(&self, ms: u64) -> Instant {
            self.start + Duration::from_millis(ms)
        }

        /// Returns when it looks different the next time.
        fn show(&mut self, ms: u64) -> Option<u128> {
            let now = self.at(ms);
            let scene = self.scene.borrow();
            let body = self.motion.step(&scene, self.pointer, false, now);
            let next = self.companion.show(&scene, &body, now);
            next.map(|next| (next - self.start).as_millis())
        }

        fn figures(&self) -> usize {
            // SAFETY: nobody else changes them.
            unsafe { self.companion.body.sublayers() }.map_or(0, |all| all.count())
        }

        fn buttons(&self) -> Vec<Button> {
            self.companion.buttons().map(|(button, _)| button).collect()
        }

        /// So many milliseconds the light had run when this figure came. `None`: none runs
        /// through it.
        fn light(&self) -> Option<f64> {
            let (_, figure) = self.companion.figure.as_ref()?;
            Some((run(&figure.layer)? * 1000.0).round())
        }
    }

    /// Where the light in this layer began.
    fn run(layer: &CALayer) -> Option<f64> {
        // SAFETY: nobody changes them meanwhile.
        let (light, within) = unsafe {
            let light = layer.animationForKey(ns_string!("transform.translation.x"));
            (light, layer.sublayers())
        };
        let within = || within?.iter().find_map(|layer| run(&layer));
        light.map(|light| light.timeOffset()).or_else(within)
    }

    #[test]
    fn its_light_comes_from_under_it_whichever_way_it_flies() {
        for to in [(900.0, 320.0), (20.0, 320.0), (320.0, 20.0), (320.0, 700.0)] {
            let mut world = World::new();
            world.show(0);
            world.stage.fly(Point::new(to.0, to.1), world.at(0));
            // It turns on its way, and has landed at the last of these.
            for ms in [50, 120, 200, 260] {
                world.show(ms);
                let Companion { ribbon, body, .. } = &world.companion;
                assert!(!ribbon.layer.isHidden(), "to {to:?} at {ms}");
                let (from, area, middle) = (ribbon.layer.startPoint(), ribbon.layer.frame(), body.position());
                let from = (
                    area.origin.x + from.x * area.size.width,
                    area.origin.y + from.y * area.size.height,
                );
                let off = (from.0 - middle.x).hypot(from.1 - middle.y);
                assert!(off < 0.01, "to {to:?} at {ms}: {off:.1} beside it");
            }
        }
    }

    #[test]
    fn another_mood_fades_in_and_then_it_rests() {
        let mut world = World::new();
        world.stage.label(Label::Paused, world.at(0));
        world.show(0);
        assert_eq!(world.show(1000), Some(1000), "the button that stops it comes");
        assert_eq!(world.show(1200), None, "its movements go on by themselves");
        world.stage.label(Label::Working, world.at(1200));
        assert_eq!((world.show(1200), world.figures()), (Some(1380), 2));
        assert_eq!((world.show(1380), world.figures()), (None, 1));
    }

    #[test]
    fn its_light_runs_on_from_one_mood_to_the_next() {
        let mut world = World::new();
        world.stage.microphone(true, world.at(0));
        world.show(0);
        assert_eq!(world.light(), None);
        // They have finished, a line runs, and the model writes the next one.
        world.stage.thinks(true, world.at(1000));
        world.show(1000);
        assert_eq!(world.light(), Some(0.0));
        world.stage.label(Label::Working, world.at(3100));
        world.stage.thinks(false, world.at(3100));
        world.show(3100);
        assert_eq!(world.light(), Some(2100.0));
        world.stage.label(Label::Listening, world.at(3600));
        world.stage.thinks(true, world.at(3600));
        world.show(3600);
        assert_eq!(world.light(), Some(2600.0));
        world.stage.thinks(false, world.at(5000));
        world.show(5000);
        assert_eq!(world.light(), None);
        world.stage.thinks(true, world.at(6000));
        world.show(6000);
        assert_eq!(world.light(), Some(0.0), "this is another one");
        world.show(8000);
        assert!(world.buttons().is_empty(), "there is nothing to stop");
    }

    #[test]
    fn a_payment_has_its_card_with_the_words_below_it() {
        let mut world = World::new();
        world.stage.ask_to_pay(coffee(), "Pay?".into(), WORDS, world.at(0));
        world.show(0);
        world.show(1000);
        assert_eq!(world.buttons(), [Button::Yes, Button::No]);
        let (card, words) = (world.companion.card().unwrap(), world.companion.pressed().unwrap());
        assert_eq!((card.w, card.h, words.y - card.bottom()), (340.0, 214.0, 16.0));
        assert!((words.center().x - card.center().x).abs() <= 0.5);
        let panes: Vec<Rect> = world.companion.panes().map(|pane| pane.area).collect();
        assert_eq!(panes, [words], "the card itself is no glass");
        world.stage.fly(Point::new(900.0, 600.0), world.at(1000));
        world.show(1000);
        world.show(1500);
        assert_eq!(world.companion.card(), Some(card), "it stays where it came up");
        assert_eq!(world.companion.catches().collect::<Vec<_>>(), [words, card]);
        world.stage.pays(world.at(1500));
        world.show(1500);
        assert_eq!((world.buttons(), world.companion.catches().count()), (vec![], 0));
        assert_eq!(
            world.companion.card(),
            Some(card),
            "it is there, and Dardo clicks through it"
        );
    }

    #[test]
    fn what_else_it_asks_while_it_pays_is_answered_below_the_card() {
        let mut world = World::new();
        world.stage.ask_to_pay(coffee(), "Pay?".into(), WORDS, world.at(0));
        world.show(0);
        world.stage.pays(world.at(1000));
        world.show(1000);
        world.stage.ask("Type the code", Duration::from_secs(9), world.at(3000));
        world.show(3000);
        world.show(3500);
        assert_eq!(world.buttons(), [Button::No, Button::Yes]);
        let (card, words) = (world.companion.card().unwrap(), world.companion.pressed().unwrap());
        assert_eq!(words.y - card.bottom(), 16.0);
        assert_eq!(world.companion.catches().collect::<Vec<_>>(), [words]);
    }

    #[test]
    fn only_what_takes_a_while_has_a_button_that_stops_it() {
        let mut world = World::new();
        world.stage.label(Label::Working, world.at(0));
        world.show(0);
        assert_eq!((world.show(500), world.companion.pressed()), (Some(800), None));
        world.show(800);
        assert_eq!(world.buttons(), [Button::Stop]);
        world.stage.label(Label::Listening, world.at(900));
        world.show(900);
        assert_eq!(world.companion.pressed(), None, "at once, although it still fades");
    }

    #[test]
    fn a_sign_beside_it_says_all_the_time_that_there_is_no_internet() {
        let mut world = World::new();
        world.stage.offline(Some("No internet"), world.at(0));
        world.show(0);
        world.show(5000);
        assert_eq!(world.show(6000), None, "nothing is painted while it stays so");
        let panes: Vec<Rect> = world.companion.panes().map(|pane| pane.area).collect();
        assert_eq!(panes, [Rect::new(338.0, 305.0, 19.0, 19.0)], "in its corner");
        assert_eq!(world.companion.pressed(), None, "there is nothing to press");

        world.stage.label(Label::Working, world.at(6000));
        world.show(6000);
        world.show(7000);
        world.show(7200);
        assert_eq!(
            (world.companion.panes().count(), world.buttons()),
            (2, vec![Button::Stop])
        );

        world.stage.offline(None, world.at(8000));
        world.show(8000);
        assert_eq!(world.companion.panes().count(), 1, "at once");
    }

    #[test]
    fn one_that_goes_fades_where_it_was_with_all_that_is_beside_it() {
        let mut world = World::new();
        world.stage.choose(Choices {
            companion: false,
            ..Choices::default()
        });
        world.show(0);
        assert_eq!((world.figures(), world.companion.panes().count()), (0, 0));

        world.stage.offline(Some("No internet"), world.at(1000));
        world.show(1000);
        world.show(4660);
        assert_eq!((world.show(5000), world.figures()), (None, 1), "it was read");
        assert_eq!(world.companion.panes().count(), 1, "the sign is there as long as it is");
        let place = world.companion.body.position();
        world.pointer = Point::new(900.0, 300.0);
        assert_eq!((world.show(5660), world.figures()), (Some(5660), 1));
        assert_eq!(world.companion.panes().count(), 0, "it is not there any more");
        assert_eq!(world.companion.body.position(), place);
        assert_eq!((world.show(5840), world.figures()), (None, 0), "nobody sees it");
    }

    #[test]
    fn a_question_has_two_answers_on_its_glass() {
        let mut world = World::new();
        world.stage.label(Label::Working, world.at(0));
        world.show(2000);
        world.stage.ask("Press Send", Duration::from_secs(5), world.at(2000));
        world.show(2000);
        assert_eq!(world.show(2500), None, "its light runs out by itself");
        assert_eq!(world.buttons(), [Button::No, Button::Yes]);
        let glass = world.companion.pressed().unwrap();
        for (button, area) in world.companion.buttons() {
            assert_eq!(glass.with(area), glass, "{button:?}");
        }
        let around = |area: Rect| (area.y - glass.y, glass.bottom() - area.bottom());
        let (_, yes) = world.companion.buttons().last().unwrap();
        assert_eq!(around(yes), (glass.right() - yes.right(), glass.right() - yes.right()));
    }

    #[test]
    fn the_screen_is_blurred_where_there_is_glass() {
        let mut world = World::new();
        world.show(0);
        assert_eq!(world.companion.panes().count(), 0);
        world.stage.label(Label::Working, world.at(0));
        world.stage.say("Opening it", world.at(0));
        world.show(0);
        world.show(1000);
        world.show(1200);
        let panes: Vec<_> = world.companion.panes().collect();
        assert_eq!((panes.len(), panes[1].area), (2, world.companion.pressed().unwrap()));
        assert!(
            panes
                .iter()
                .all(|pane| pane.opacity == 1.0 && pane.round == pane.area.h / 2.0)
        );
        world.stage.label(Label::Listening, world.at(1300));
        world.stage.say("", world.at(1300));
        world.show(1300);
        world.show(1600);
        assert_eq!(world.companion.panes().count(), 0);
    }
}

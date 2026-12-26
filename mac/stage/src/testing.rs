//! For tests: what is shown, as somebody who looks at the screen can tell it.

use std::borrow::Cow;
use std::rc::Rc;
use std::time::{Duration, Instant};

use dardo_language::{Texts, texts};
use dardo_protocol::brain::{PlanUpdated, StepWhy};
use dardo_system::{Display, Point, Rect};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_core_foundation::CGRect;
use objc2_quartz_core::CALayer;

use crate::answer::plain;
use crate::board::Mark;
use crate::choices::TextSize;
use crate::colour::{self, Colour};
use crate::geometry::Size;
use crate::keys::{Cap, Keys};
use crate::layout::{corner, is_free, middle, places};
use crate::list::{Kind, List, Part, Step};
use crate::motion::Motion;
use crate::notice::Stops;
use crate::overlay::{Card, Checklist, Single};
#[cfg(feature = "testing")]
use crate::paint::Sheet;
use crate::paint::{self, Around, Canvas, Companion, Drawings, ICON, Rings, at_once, picture, point, rect};
use crate::payment::Came;
use crate::scene::Scene;
use crate::shape::Shape;
use crate::small::Sight;
use crate::taken::Taken;
use crate::theme::Look;
use crate::underline::grown;

/// A list as the brain sends it. `+`: the user asked for that part while the
/// agent was at something else. `-`: nobody does it.
pub fn to_do(steps: &[&str], done: usize) -> PlanUpdated {
    let begin_with = |mark| {
        let places = steps.iter().enumerate();
        places
            .filter(move |(_, step)| step.starts_with(mark))
            .map(|(place, _)| place)
    };
    let skipped = |step| StepWhy {
        step,
        ..StepWhy::default()
    };
    PlanUpdated {
        added: begin_with('+').collect(),
        skipped: begin_with('-').map(skipped).collect(),
        steps: steps
            .iter()
            .map(|step| step.trim_start_matches(['+', '-']).into())
            .collect(),
        done,
        ..PlanUpdated::default()
    }
}

/// How one stops what goes by itself.
pub const SAY_CANCEL: Stops = Stops {
    how: ["Say ", " to cancel"],
    by: Cow::Borrowed("“cancel”"),
    key: None,
    done: "Canceled",
};

/// The same while nobody hears them.
pub fn press_esc() -> Stops {
    Stops {
        how: ["Press ", " to cancel"],
        by: "Esc".into(),
        key: Some(Cap {
            sign: None,
            name: "esc".into(),
        }),
        ..SAY_CANCEL
    }
}

/// How well two colours can be told apart, from 1 to 21, as WCAG counts it.
pub fn contrast(this: u32, that: u32) -> f64 {
    colour::contrast(Colour::hex(this), Colour::hex(that))
}

/// What somebody who looks at the screen can tell, for tests.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Read {
    /// The user does not want the companion all the time, and nothing calls it.
    pub is_hidden: bool,
    /// What it is doing, in a word, or what the question is about. Empty:
    /// nothing.
    pub pill: String,
    /// All of it, also while its letters still come.
    pub bubble: Option<String>,
    /// The keys that are seen in it, in place of what they are called.
    pub keys: Option<Keys>,
    /// What the user can do next, also while something else is said.
    pub hint: Option<String>,
    /// What the question is about.
    pub asks: Option<String>,
    /// What its two buttons say: a no, and a yes.
    pub answers: Option<[&'static str; 2]>,
    /// What it does by itself after a while, and how to stop that.
    pub notice: Option<(String, String)>,
    /// What the card of a payment shows: "asks", "counts", "pays", "paid", "cancelled",
    /// "failed", or "goes" when nobody can tell. `None`: there is no card.
    pub payment: Option<&'static str>,
    /// How long the question or the notice waits still.
    pub left: Option<Duration>,
    /// There is a sign that there is no internet.
    pub is_offline: bool,
    /// The parts of what the agent does, and how many are done.
    pub plan: Option<(Vec<String>, usize)>,
    /// What the user has to do, on its card, and whether that is done.
    pub to_do: Option<Vec<(String, bool)>>,
    /// What is small in the corner while its card is not there.
    pub small: Option<String>,
    /// What somebody does first, and whether they have.
    pub first_steps: Option<Vec<(String, bool)>>,
    /// What the user can do to try what is new, and whether they have.
    pub whats_new: Option<Vec<(String, bool)>>,
    /// How they can talk to it, as it says there while nobody hears them.
    pub talk: Option<String>,
    /// The picture of the screen that went into the clipboard.
    pub copied: Option<Vec<u8>>,
    /// How many drawings there are.
    pub drawings: usize,
    /// What did not work, and what was tried for it, a line for each.
    pub failed: Option<String>,
    /// Where the companion was sent.
    pub goes_to: Option<Point>,
    /// How loud the user speaks.
    pub voice: f64,
    /// How large the letters are.
    pub text_size: TextSize,
}

impl Scene {
    pub fn read(&self, now: Instant) -> Read {
        let is_hidden = !self.choices.companion && !self.is_called(now);
        Read {
            is_hidden,
            pill: match &self.question {
                Some(question) => question.asks.about.clone(),
                None if is_hidden => String::new(),
                None => self.moods.at(now).says(texts(self.choices.shown_in)).to_owned(),
            },
            bubble: self.speech(now).map(|bubble| bubble.text.clone()),
            keys: (self.speech(now))
                .and_then(|bubble| bubble.named.as_ref())
                .map(|named| named.keys.clone()),
            hint: self.hint.as_ref().map(|hint| hint.text.clone()),
            asks: self.question.as_ref().map(|question| question.asks.about.clone()),
            answers: (self.question.as_ref()).map(|question| [question.asks.no, question.asks.yes]),
            notice: (self.notice.as_ref()).map(|notice| (notice.about.clone(), notice.stops.in_words())),
            payment: self.paying(now).map(|paying| match paying.end(now) {
                Some((Came::Paid, _)) => "paid",
                Some((Came::Cancelled, _)) => "cancelled",
                Some((Came::Failed, _)) => "failed",
                Some((Came::Unknown, _)) => "goes",
                None if !paying.is_asked(now) => "pays",
                None if paying.stops.is_some() => "counts",
                None => "asks",
            }),
            left: self.wait().and_then(|wait| wait.left(now)),
            is_offline: self.offline().is_some(),
            plan: self.plan.as_ref().and_then(|plan| plan.list(now)).map(|list| {
                let lines = lines(&list);
                let done = lines.iter().filter(|(_, is_done)| *is_done).count();
                (lines.into_iter().map(|(says, _)| says).collect(), done)
            }),
            to_do: self.to_do(now).map(|list| lines(&list)),
            small: self.small(Sight::default(), now).map(|small| {
                let count = small.count.map(|count| format!(" {count}"));
                format!("{}{}", small.says, count.unwrap_or_default())
            }),
            first_steps: (self.first_steps.as_ref())
                .and_then(|first| first.list(now))
                .map(|list| lines(&list)),
            whats_new: self.news(now).map(|list| lines(&list)),
            talk: self.news(now).and_then(|list| match list.kind {
                Kind::News { talk, .. } => talk.map(|talk| talk.text.concat()),
                _ => None,
            }),
            copied: (self.copied.as_ref())
                .filter(|copied| !copied.life.is_gone(now))
                .map(|copied| copied.picture.to_vec()),
            drawings: self.marks.iter().filter(|mark| !mark.life.is_gone(now)).count(),
            failed: (self.card(now).filter(|mark| mark.drawing.shape == Shape::Failure))
                .map(|mark| plain(&mark.drawing.words)),
            goes_to: self.trip.as_ref().and_then(|trip| trip.to),
            voice: self.voice,
            text_size: self.choices.text_size,
        }
    }
}

/// Each line of it, and whether that is done.
fn lines(list: &List) -> Vec<(String, bool)> {
    let line = |step: &Step| (step.says.to_owned(), step.part == Part::Done);
    list.steps.iter().map(line).collect()
}

/// The app's icon, so many pixels wide: the bytes of a PNG.
pub fn icon(pixels: u32) -> Vec<u8> {
    let scale = f64::from(pixels) / ICON.w;
    let canvas = Canvas {
        look: Look::default(),
        scale,
        still_at: Some(Duration::ZERO),
    };
    at_once(|| picture(&paint::icon(canvas, pixels <= 32), scale))
}

/// The logo, so many pixels to each of its points: the bytes of a PNG.
pub fn logo(is_dark: bool, scale: f64) -> Vec<u8> {
    let canvas = Canvas {
        look: Look {
            is_dark,
            ..Look::default()
        },
        scale,
        still_at: Some(Duration::ZERO),
    };
    at_once(|| picture(&paint::logo(canvas), scale))
}

/// What is by the companion, in motion: one moment after the other, painted as the screen paints
/// it. Nothing comes on the screen.
#[cfg(feature = "testing")]
pub struct Film {
    canvas: Canvas,
    companion: Companion,
    motion: Motion,
    pointer: Retained<CALayer>,
    sheet: Sheet,
    start: Instant,
}

#[cfg(feature = "testing")]
impl Film {
    /// `size`: of the picture, in points. From its upper left corner all places on the `display`
    /// count, of which it shows a part. `has_desk`: it lies on a wallpaper, else on nothing.
    pub fn new(size: (f64, f64), display: Rect, scale: f64, has_desk: bool, looks: FilmLooks, start: Instant) -> Film {
        let canvas = Canvas {
            look: Look {
                is_dark: looks.is_dark,
                is_strong: looks.is_strong,
                is_still: looks.is_still,
                is_opaque: looks.is_opaque,
                text_size: looks.text_size,
            },
            scale,
            still_at: None,
        };
        let (companion, pointer, sheet) = at_once(|| {
            let companion = Companion::new(canvas, display);
            let pointer = canvas.pointer();
            companion.layer.addSublayer(&pointer);
            let size = Size::new(size.0, size.1);
            let desk = canvas.desk(size.at(0.0, 0.0), has_desk);
            // The desk counts from its bottom.
            let corner = Rect {
                y: size.h - display.bottom(),
                ..display
            };
            companion.layer.setFrame(rect(corner));
            desk.addSublayer(&companion.layer);
            (companion, pointer, Sheet::new(&desk, size, scale))
        });
        Film {
            canvas,
            companion,
            motion: Motion::default(),
            pointer,
            sheet,
            start,
        }
    }

    /// Behind all of it: a picture file, as large as this.
    pub fn lies_on(&self, file: &[u8]) {
        at_once(|| self.sheet.lies_on(file));
    }

    /// What there is to see by now.
    pub fn show(&mut self, scene: &Scene, pointer: Point, now: Instant) {
        self.sheet.passed((now - self.start).as_secs_f64());
        at_once(|| {
            self.pointer.setPosition(point(pointer));
            let body = self.motion.step(scene, pointer, self.canvas.look.is_still, now);
            self.companion.show(scene, &body, now);
        });
    }

    /// The bytes of a PNG.
    pub fn picture(&self) -> Vec<u8> {
        self.sheet.picture()
    }
}

/// What they have chosen in the settings of their Mac, and how large they want to read.
#[cfg(feature = "testing")]
#[derive(Debug, Clone, Copy, Default)]
pub struct FilmLooks {
    pub is_dark: bool,
    pub is_strong: bool,
    pub is_still: bool,
    pub is_opaque: bool,
    pub text_size: TextSize,
}

/// A picture of what is over a wallpaper, made without a window.
#[derive(Debug, Clone, Copy)]
pub struct Shot {
    /// The part of the screens in it, as if that was a display.
    pub area: Rect,
    pub pointer: Point,
    pub is_dark: bool,
    /// Increase Contrast.
    pub is_strong: bool,
    /// Pixels to a point.
    pub scale: f64,
    /// So many points of a long answer are above what shows of it.
    pub scrolled: f64,
    /// What goes on by itself is as it is that long after it began.
    pub goes_on: Duration,
    /// Else it is clear, to lay it on another one.
    pub has_desk: bool,
    /// Without the companion one sees the rest better.
    pub has_companion: bool,
}

impl Shot {
    /// The bytes of a PNG.
    pub fn paint(&self, scene: &Scene, now: Instant) -> Vec<u8> {
        let canvas = Canvas {
            look: Look {
                is_dark: self.is_dark,
                is_strong: self.is_strong,
                text_size: scene.choices.text_size,
                ..Look::default()
            },
            scale: self.scale,
            still_at: Some(self.goes_on),
        };
        at_once(|| {
            let desk = canvas.desk(self.area, self.has_desk);
            let body = Motion::default().step(scene, self.pointer, false, now);
            let display = Display {
                id: 1,
                area: self.area,
                scale: canvas.scale,
            };
            let mut rings = Rings::new(canvas, display);
            rings.show(scene, now);
            desk.addSublayer(&rings.layer);
            let mut drawings = Drawings::new(canvas, display);
            drawings.arrange(scene, None, now);
            let mut taken = drawings.taken();
            let words = texts(scene.choices.shown_in);
            let place = |size: Size| taken.best(places(size, self.area, None));
            let list = self.list(canvas, scene.list(now), words, place, now);
            let news = |size: Size| Some(middle(size, self.area));
            let news = self.list(canvas, scene.news(now), words, news, now);
            taken.list = list.as_ref().map(|(area, _)| *area);
            let place = |size: Size| taken.best(places(size, self.area, taken.list));
            let to_do = self.list(canvas, scene.to_do(now), words, place, now);
            if let Some((area, _)) = &to_do {
                let above = taken.list.replace(*area);
                taken.words.extend(above);
            }
            let card = self.card(canvas, scene, &taken, now);
            drawings.show(scene, card.as_ref().map(|(number, area, _)| (*number, *area)), now);
            let hovered = drawings.at(self.pointer, now);
            drawings.hover(hovered.map(|(number, _)| number));
            desk.addSublayer(&drawings.layer);
            let cards = [&list, &to_do, &news].map(|list| list.as_ref().map(|(area, _)| *area));
            let cards = cards.into_iter().chain([card.as_ref().map(|(_, area, _)| *area)]);
            let cards: Vec<Rect> = cards.flatten().collect();
            let copied = scene.copied.as_ref();
            let copied = copied.and_then(|new| paint::copied(canvas, &new.picture, self.area, &cards));
            let small = self.small(canvas, scene, words, &cards, now);
            let small = small.filter(|_| copied.is_none()).into_iter().flatten();
            let lists = list.into_iter().chain(to_do).chain(news).flat_map(|(_, list)| list);
            let cards = small.chain(lists).chain(card.map(|(_, _, card)| card));
            for card in cards.chain(copied) {
                desk.addSublayer(&card);
            }
            if self.has_companion {
                let mut companion = Companion::new(canvas, self.area);
                companion.show(scene, &body, now);
                desk.addSublayer(&companion.layer);
            }
            picture(&desk, canvas.scale)
        })
    }

    /// The answer, whose window is never shown: its number, and where it is.
    fn card(
        &self,
        canvas: Canvas,
        scene: &Scene,
        taken: &Taken,
        now: Instant,
    ) -> Option<(u64, Rect, Retained<CALayer>)> {
        let mark = scene.card(now)?;
        let Mark { number, drawing, .. } = &**mark;
        let main = MainThreadMarker::new().expect("AppKit makes a card only on the main thread");
        let words = texts(scene.choices.shown_in);
        let card = Card::new(main, canvas, words, *number, drawing, self.area, Rc::new(|_| {}));
        let area = card.place(drawing.shape.bounds(), self.area, taken);
        // One sees the buttons of a card that the pointer is on.
        if area.contains(self.pointer) {
            card.buttons.show(1.0);
        }
        card.underline(grown(mark.life.seen_with(canvas.look).arrived(), now));
        let layer = card.picture(main, canvas, self.scrolled);
        layer.setFrame(self.on_desk(area));
        Some((*number, area, layer))
    }

    /// A list, whose window is never shown: where it is, what is around it, and
    /// itself.
    fn list(
        &self,
        canvas: Canvas,
        list: Option<List>,
        words: &Texts,
        place: impl FnOnce(Size) -> Option<Rect>,
        now: Instant,
    ) -> Option<(Rect, [Retained<CALayer>; 2])> {
        let list = list?;
        let life = list.life;
        let main = MainThreadMarker::new().expect("AppKit makes a card only on the main thread");
        let mut card = Checklist::new(main, canvas, &list, words, self.area, Rc::new(|_| {}));
        card.show(&list, &words.spoken, now);
        let area = place(card.plate.size)?;
        if area.contains(self.pointer) {
            card.point();
        }
        let layers = self.lay(canvas, &card.plate.around(canvas), card.picture(main, canvas), area);
        for layer in &layers {
            layer.setOpacity(life.opacity(now) as f32);
        }
        Some((area, layers))
    }

    /// What is small in the corner. `cards`: it is never under one.
    fn small(
        &self,
        canvas: Canvas,
        scene: &Scene,
        words: &Texts,
        cards: &[Rect],
        now: Instant,
    ) -> Option<[Retained<CALayer>; 2]> {
        let small = scene.small(Sight::default(), now)?;
        let main = MainThreadMarker::new().expect("AppKit makes a card only on the main thread");
        let mut single = Single::new(main, canvas, &small, words, Rc::new(|_| {}));
        single.show(&small, now);
        let area = corner(single.plate.size, self.area);
        if area.contains(self.pointer) {
            single.point();
        }
        let layers = self.lay(canvas, &single.plate.around(canvas), single.picture(main, canvas), area);
        is_free(area, cards).then_some(layers)
    }

    /// A card there, and under it what is around it.
    fn lay(&self, canvas: Canvas, around: &Around, card: Retained<CALayer>, area: Rect) -> [Retained<CALayer>; 2] {
        card.setFrame(self.on_desk(area));
        around.layer.setPosition(point(Point::new(area.x, area.y)));
        let on = canvas.over(self.area);
        on.addSublayer(&around.layer);
        [on, card]
    }

    /// The desk counts from its bottom.
    fn on_desk(&self, area: Rect) -> CGRect {
        let (x, y) = (area.x - self.area.x, self.area.bottom() - area.bottom());
        rect(Rect::new(x, y, area.w, area.h))
    }
}

#[cfg(test)]
pub(crate) use lines::{drawing, drawn, line};

/// Lines of the agent, as the brain sends them.
#[cfg(test)]
mod lines {
    use std::time::Instant;

    use dardo_lines::testing::{element, line_on};
    use dardo_lines::{Command, Verb, drawing};
    use dardo_system::testing::FakeDesk;
    use dardo_system::{Desk, Display, Mapping};

    use crate::choices::Choices;
    use crate::landing::Landing;
    use crate::scene::Scene;
    use crate::stage::Stage;

    /// A line in the numbers of a picture, or about `#1`, which is a button.
    pub fn line(text: &str) -> Command {
        line_on(text, &element("AXButton", "Save"))
    }

    pub fn drawing(text: &str) -> drawing::Drawing {
        match line(text).verb {
            Verb::Draw(drawing) => drawing,
            other => panic!("{text} draws nothing: {other:?}"),
        }
    }

    /// All of them drawn at once on the first display, in its points.
    pub fn drawn(lines: &[&str], now: Instant) -> (Scene, Display) {
        let desk = FakeDesk::new();
        let display = desk.displays()[0];
        let picture = Mapping {
            width: display.area.w as u32,
            height: display.area.h as u32,
            display: display.id,
            area: display.area,
        };
        let (mut stage, scene) = Stage::new(Choices::default(), now);
        for text in lines {
            let landing = Landing::find(&desk, &line(text), Some(picture), None, None, |_| Vec::new());
            stage.draw(landing, now).unwrap();
        }
        let scene = scene.borrow().clone();
        (scene, display)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_protocol::Label;

    use super::*;
    use crate::choices::Choices;
    use crate::stage::Stage;

    #[test]
    fn it_tells_what_is_on_the_screen() {
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        let (mut stage, scene) = Stage::new(Choices::default(), start);
        let read = |seconds: u64| scene.borrow().read(at(seconds));
        assert_eq!(read(0), Read::default());

        stage.label(Label::Working, at(0));
        stage.say("Opening it.", at(0));
        stage.fly(Point::new(3.0, 4.0), at(0));
        stage.level(0.5);
        let working = Read {
            pill: "Working".into(),
            bubble: Some("Opening it.".into()),
            goes_to: Some(Point::new(3.0, 4.0)),
            voice: 0.5,
            ..Read::default()
        };
        assert_eq!(read(0), working);
        assert_eq!(read(60).bubble, None, "it is gone by then");

        stage.ask("Press Send", Duration::from_secs(5), at(1));
        let asked = read(1);
        assert_eq!(
            (asked.pill.as_str(), asked.asks.as_deref()),
            ("Press Send", Some("Press Send"))
        );
        stage.notice("Send “Hi” to Ana", SAY_CANCEL, Duration::from_secs(3), at(2));
        let told = Some(("Send “Hi” to Ana".to_owned(), "Say “cancel” to cancel".to_owned()));
        assert_eq!((read(2).asks, read(2).notice), (None, told));
        assert_eq!(read(4).left, Some(Duration::from_secs(1)));
        stage.answered(true, at(2));
        let answered = read(2);
        assert_eq!((answered.pill.as_str(), answered.notice), ("Working", None));
    }

    #[test]
    fn who_does_not_want_the_companion_all_the_time_misses_nothing() {
        let start = Instant::now();
        let read = |companion: bool| {
            let choices = Choices {
                companion,
                ..Choices::default()
            };
            let (mut stage, scene) = Stage::new(choices, start);
            let mut read = vec![scene.borrow().read(start)];
            stage.label(Label::Working, start);
            stage.say("Opening it.", start);
            read.push(scene.borrow().read(start));
            stage.offline(Some("No internet"), start);
            stage.ask("Press Send", Duration::from_secs(5), start);
            read.push(scene.borrow().read(start));
            read
        };
        let (with, without) = (read(true), read(false));
        assert_eq!(with[1..], without[1..]);
        assert_eq!([&with[0], &without[0]].map(|read| read.is_hidden), [false, true]);
    }
}

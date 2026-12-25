//! All that is over the screen now, window by window.

use std::rc::Rc;
use std::time::Instant;

use dardo_system::{Display, OwnWindows, Point, Rect};
use objc2::MainThreadMarker;

use super::answer::OnAnswer;
use super::catcher::{Catcher, Clicked};
use super::companion::OnCompanion;
use super::copied::OnCopied;
use super::cover::Cover;
use super::list::{ACTS, OnList, Site};
use super::panel::{Level, Setting, Window};
use super::small::{Around, OnSmall, Place};
use super::voice_over::{self, announce};
use crate::announcer::Announcer;
use crate::choices::Choices;
use crate::geometry::display_of;
use crate::life::earliest;
use crate::motion::{Body, Motion};
use crate::paint::{Drawings, Rings};
use crate::press::Target;
use crate::scene::{Says, Scene};
use crate::taken::Taken;
use crate::theme::Look;
use crate::touch::{Touch, Waits};

pub(super) struct Windows {
    setting: Setting,
    motion: Motion,
    companion: Option<OnCompanion>,
    rings: Vec<Sheet<Rings>>,
    drawings: Vec<Sheet<Drawings>>,
    /// What the agent goes through, in a corner.
    list: OnList,
    /// What the user has to do, below that.
    to_do: OnList,
    /// In the middle.
    news: OnList,
    answer: OnAnswer,
    copied: Option<OnCopied>,
    /// What is small in the corner while its card is not there.
    small: OnSmall,
    /// Each display, as the Mac has it now.
    around: Vec<Around>,
    catcher: Catcher,
    announcer: Announcer,
    /// What the pointer is on.
    over: Option<Waits>,
    hears: Hears,
    /// Those with drawings that the pictures for the model show.
    seen: Vec<u32>,
}

/// Who hears what the user does.
#[derive(Clone)]
pub(super) struct Hears {
    pub touch: Rc<dyn Fn(Touch)>,
    /// With VoiceOver.
    pub press: voice_over::Press,
    pub click: Clicked,
}

struct Sheet<Painter> {
    cover: Cover,
    painter: Painter,
}

impl Windows {
    /// None is there before the first [`renew`](Windows::renew).
    pub fn new(marker: MainThreadMarker, own: OwnWindows, is_unseen: bool, hears: Hears) -> Windows {
        Windows {
            setting: Setting {
                marker,
                own,
                look: Look::default(),
                shown_in: Choices::default().shown_in,
                in_screenshots: Choices::default().in_screenshots,
                displays: Rc::default(),
                is_unseen,
            },
            motion: Motion::default(),
            companion: None,
            rings: Vec::new(),
            drawings: Vec::new(),
            list: OnList::default(),
            to_do: OnList::default(),
            news: OnList::default(),
            answer: OnAnswer::default(),
            copied: None,
            small: OnSmall::default(),
            around: Vec::new(),
            catcher: Catcher::new(hears.click.clone()),
            announcer: Announcer::default(),
            over: None,
            hears,
            seen: Vec::new(),
        }
    }

    /// The Mac may look different now. `around`: the main display first.
    pub fn renew(&mut self, look: Look, around: Vec<Around>) {
        let look = Look {
            text_size: self.setting.look.text_size,
            ..look
        };
        let displays: Rc<[Display]> = around.iter().map(|around| around.display).collect();
        self.around = around;
        if self.setting.look != look || self.setting.displays != displays {
            self.setting.displays = displays;
            self.wear(look);
        }
    }

    /// All of them are made again, to look like that.
    fn wear(&mut self, look: Look) {
        self.setting.look = look;
        self.companion = None;
        self.rings.clear();
        self.drawings.clear();
        self.list.clear();
        self.to_do.clear();
        self.news.clear();
        self.answer.clear();
        self.copied = None;
        self.small.clear();
        self.catcher.lie(&self.setting, None);
    }

    /// Returns when it looks different the next time by itself.
    pub fn show(&mut self, scene: &Scene, pointer: Point, now: Instant) -> Option<Instant> {
        let Choices {
            text_size,
            in_screenshots,
            shown_in,
            ..
        } = scene.choices;
        let look = Look {
            text_size,
            ..self.setting.look
        };
        let there = &mut self.setting;
        if (there.look, there.in_screenshots, there.shown_in) != (look, in_screenshots, shown_in) {
            (there.in_screenshots, there.shown_in) = (in_screenshots, shown_in);
            self.wear(look);
        }
        let body = self.motion.step(scene, pointer, self.setting.look.is_still, now);
        let companion = self.show_companion(scene, &body, now);
        let rings = self.show_rings(scene, now);
        // Words make room for the answer that is there, and a new answer for
        // the words. Then those know what is around it.
        self.arrange_drawings(scene, now);
        let taken = |display| taken(&self.drawings, display);
        let (setting, touch) = (&self.setting, &self.hears.touch);
        let site = Site {
            setting,
            scene,
            touch,
            near: body.pose.tip,
            pointer,
            taken: &taken,
        };
        let news = self.news.show(scene.news(now), &site, now);
        let list = self.list.show(scene.list(now), &site, now);
        // One goes below the other: what the user has to do, and then the answer.
        let steps = [self.list.area()];
        let below = |display| under(&steps, taken(display), display);
        let site = Site { taken: &below, ..site };
        let to_do = self.to_do.show(scene.to_do(now), &site, now);
        let both = [self.list.area(), self.to_do.area()];
        let below = |display| under(&both, taken(display), display);
        let answer = self.answer.show(scene, setting, touch, below, now);
        let lists = earliest([news, list, to_do]);
        let copied = self.show_copied(scene, body.pose.tip, now);
        let drawings = self.show_drawings(scene, now);
        if let Some(new) = self.announcer.read(scene, now) {
            announce(self.setting.marker, &new);
        }
        let says = self.announcer.changes(scene, now);
        earliest([body.changes, companion, lists, answer, copied, rings, drawings, says])
    }

    /// What is small in the corner, on the display where the user is. `pointer`: where
    /// they have it. `None`: Dardo took it there. Returns when it looks different the
    /// next time by itself.
    pub fn show_small(&mut self, scene: &Scene, pointer: Option<Point>, now: Instant) -> Option<Instant> {
        let displays = &self.setting.displays;
        let home = pointer.and_then(|place| display_of(place, displays));
        let home = home.or_else(|| self.small.home());
        let mut around = self.around.iter();
        let around = around.find(|around| home.is_none_or(|home| home == around.display));
        let around = *around?;
        let small = scene.small(around.sight, now);
        if small.is_none() && self.small.home().is_none() {
            return None;
        }
        let words = self.companion.iter().flat_map(OnCompanion::areas);
        // That lies in the same corner for a moment, unless a card is there.
        let copied = self.copied.as_ref().map(|_| around.display.area);
        let drawn = taken(&self.drawings, around.display);
        let acts = scene.trip.as_ref().and_then(|trip| trip.to);
        let acts = acts.map(|at| Rect::at(at).grown(ACTS));
        let there = self.cards().chain(words).chain(copied).chain(acts);
        let taken: Vec<Rect> = there.chain(drawn.words).chain(drawn.shapes).collect();
        let place = Place {
            setting: &self.setting,
            touch: &self.hears.touch,
            around,
            pointer,
            taken: &taken,
        };
        self.small.show(small.as_ref(), &place, now)
    }

    /// `near`: where the companion is. It comes up on that display.
    fn show_copied(&mut self, scene: &Scene, near: Point, now: Instant) -> Option<Instant> {
        let Some(new) = scene.copied.as_ref().filter(|copied| !copied.life.is_gone(now)) else {
            self.copied = None;
            return None;
        };
        if !self.copied.as_ref().is_some_and(|shown| shown.is_of(new)) {
            let home = display_of(near, &self.setting.displays)?;
            let cards: Vec<Rect> = self.cards().collect();
            self.copied = OnCopied::new(&self.setting, new, home, &cards);
        }
        self.copied.as_mut()?.show(new.life, self.setting.look, now)
    }

    /// Where each of them is.
    fn cards(&self) -> impl Iterator<Item = Rect> {
        let answer = self.answer.area().map(|(_, area)| area);
        let cards = [self.list.area(), self.to_do.area(), self.news.area(), answer];
        cards.into_iter().flatten()
    }

    fn show_companion(&mut self, scene: &Scene, body: &Body, now: Instant) -> Option<Instant> {
        let display = display_of(body.pose.tip, &self.setting.displays);
        if body.is_shown && self.companion.as_ref().map(|shown| shown.cover.display) != display {
            self.companion = display.map(|display| OnCompanion::new(&self.setting, display));
        }
        let shown = self.companion.as_mut()?;
        let next = shown.show(scene, body, &self.setting, &self.hears.press, now);
        if !body.is_shown && next.is_none() {
            // By now it has faded.
            self.companion = None;
        }
        next
    }

    fn show_rings(&mut self, scene: &Scene, now: Instant) -> Option<Instant> {
        let make = |display| {
            let painter = Rings::new(self.setting.canvas(display), display);
            let cover = Cover::new(&self.setting, Level::Drawings, display, &painter.layer);
            Sheet { cover, painter }
        };
        let is_on = |display| Rings::are_on(scene, display, now);
        keep(&mut self.rings, &self.setting.displays, is_on, make);
        let mut next = None;
        for Sheet { cover, painter } in &mut self.rings {
            next = earliest([next, painter.show(scene, now)]);
            cover.window.show();
        }
        next
    }

    fn arrange_drawings(&mut self, scene: &Scene, now: Instant) {
        let make = |display| {
            let painter = Drawings::new(self.setting.canvas(display), display);
            let cover = Cover::new(&self.setting, Level::Drawings, display, &painter.layer);
            Sheet { cover, painter }
        };
        let is_on = |display| Drawings::are_on(scene, display, now);
        keep(&mut self.drawings, &self.setting.displays, is_on, make);
        for Sheet { painter, .. } in &mut self.drawings {
            painter.arrange(scene, self.answer.area(), now);
        }
    }

    fn show_drawings(&mut self, scene: &Scene, now: Instant) -> Option<Instant> {
        let mut next = None;
        for Sheet { cover, painter } in &mut self.drawings {
            next = earliest([next, painter.show(scene, self.answer.area(), now)]);
            cover.tell_notes(painter.notes(), &self.setting);
            cover.window.show();
        }
        next
    }

    /// `pointer`: where the user has it. `None`: Dardo took it there, and
    /// its clicks are for the apps. Returns when it looks different the next
    /// time by itself.
    pub fn hover(&mut self, scene: &Scene, pointer: Option<Point>, now: Instant) -> Option<Instant> {
        let on = pointer.and_then(|place| self.at(place, now));
        let drawing = match on {
            Some((Target::Drawing(number), _)) => Some(number),
            _ => None,
        };
        for sheet in &mut self.drawings {
            sheet.painter.hover(drawing);
        }
        let button = match on {
            Some((Target::Pill(button), _)) => button,
            _ => None,
        };
        if let Some(companion) = &self.companion {
            companion.hover(button);
        }
        self.catcher.lie(&self.setting, on.map(|(_, area)| area));
        self.list.catch(pointer);
        self.to_do.catch(pointer);
        self.news.catch(pointer);
        let is_on_pill = matches!(on, Some((Target::Pill(_), _)));
        let over = pointer.and_then(|place| self.waits(scene, place, is_on_pill, now));
        if self.over != over {
            self.over = over;
            (self.hears.touch)(Touch::Over(over));
        }
        self.tell_seen(scene);
        let look = self.setting.look;
        let answer = self.answer.hover(matches!(over, Some(Waits::Answer(_))), look, now);
        let list = self.list.hover(over == Some(Waits::List), look, now);
        let to_do = self.to_do.hover(over == Some(Waits::ToDo), look, now);
        let news = self.news.hover(over == Some(Waits::News), look, now);
        let small = self.small.hover(pointer, &self.setting, now);
        earliest([answer, list, to_do, news, small])
    }

    /// What the pointer is on there, and does not go meanwhile.
    fn waits(&self, scene: &Scene, place: Point, is_on_pill: bool, now: Instant) -> Option<Waits> {
        // Of what goes by itself only a payment waits for the pointer.
        let is_asked = scene.question.is_some() || scene.asks_to_pay();
        if let Some(wait) = scene.wait().filter(|_| is_on_pill && is_asked) {
            return Some(Waits::Question(wait.since));
        }
        let answer = self.answer.area().filter(|(_, area)| area.contains(place));
        if let Some((number, _)) = answer {
            return Some(Waits::Answer(number));
        }
        if self.list.is_held(place) {
            return Some(Waits::List);
        }
        if self.to_do.is_held(place) {
            return Some(Waits::ToDo);
        }
        if self.news.is_held(place) {
            return Some(Waits::News);
        }
        self.companion.as_ref().filter(|shown| shown.says_at(place))?;
        to_read(scene, now).map(Waits::Words)
    }

    /// What there is to press at a place, and how much around it is on that
    /// too.
    pub fn at(&self, place: Point, now: Instant) -> Option<(Target, Rect)> {
        let pill = self.companion.as_ref().and_then(|shown| shown.at(place));
        // A card lies over the drawings, and takes its clicks itself.
        let is_on_card = self.cards().any(|card| card.contains(place)) || self.small.is_at(place);
        if pill.is_some() || is_on_card {
            return pill;
        }
        let drawing = self.drawings.iter().find_map(|sheet| sheet.painter.at(place, now));
        drawing.map(|(number, area)| (Target::Drawing(number), area))
    }

    fn tell_seen(&mut self, scene: &Scene) {
        let covers = self.drawings.iter().map(|sheet| &sheet.cover.window);
        let drawn_on = covers.chain(self.answer.window()).map(Window::number);
        let seen: Vec<_> = drawn_on.filter(|_| scene.choices.drawings_seen).collect();
        if seen != self.seen {
            self.setting.own.draw_on(seen.iter().copied());
            self.seen = seen;
        }
    }

    /// Whether it matters when the pointer comes to a place, or leaves it. That is
    /// all that what is small in the corner has to know.
    pub fn has_small(&self) -> bool {
        self.small.home().is_some()
    }

    /// Whether the pointer has come to that now, or left it.
    pub fn feels(&self, pointer: Point) -> bool {
        self.small.feels(pointer, &self.setting.displays)
    }

    /// Whether each step of the pointer matters.
    pub fn follows_pointer(&self, scene: &Scene, now: Instant) -> bool {
        let companion = self.companion.as_ref();
        self.motion.is_shown && scene.follows_pointer(scene.moods.at(now).mood, now)
            || companion.is_some_and(OnCompanion::has_pill)
            || companion.is_some() && to_read(scene, now).is_some()
            || self.cards().next().is_some()
            || !self.drawings.is_empty()
    }

    /// Where most of it moves. `None`: there is no display at all.
    pub fn display(&self) -> Option<Display> {
        let companion = self.companion.as_ref().map(|shown| shown.cover.display);
        companion
            .or_else(|| self.drawings.first().map(|sheet| sheet.cover.display))
            .or_else(|| self.setting.displays.first().copied())
    }

    /// The main display.
    pub fn main(&self) -> Rect {
        self.setting.main()
    }
}

/// When the words by the companion came up, if they are there to be read.
fn to_read(scene: &Scene, now: Instant) -> Option<Instant> {
    match scene.says(now)? {
        Says::Bubble(bubble) if bubble.is_to_read() => Some(bubble.up),
        _ => None,
    }
}

/// The same with these lists, of which the last one is the lowest: an answer goes
/// below that, and over none of them.
fn under(lists: &[Option<Rect>], mut taken: Taken, display: Display) -> Taken {
    let there = lists
        .iter()
        .flatten()
        .filter(|list| display.area.contains(list.center()));
    for list in there {
        let above = taken.list.replace(*list);
        taken.words.extend(above);
    }
    taken
}

/// What the agent has drawn on a display.
fn taken(drawings: &[Sheet<Drawings>], display: Display) -> Taken {
    let there = drawings.iter().find(|sheet| sheet.cover.display == display);
    there.map(|sheet| sheet.painter.taken()).unwrap_or_default()
}

/// One for each display where there is something to paint.
fn keep<Painter>(
    sheets: &mut Vec<Sheet<Painter>>,
    displays: &[Display],
    is_on: impl Fn(Display) -> bool,
    make: impl Fn(Display) -> Sheet<Painter>,
) {
    sheets.retain(|sheet| is_on(sheet.cover.display));
    for display in displays {
        if is_on(*display) && !sheets.iter().any(|sheet| sheet.cover.display == *display) {
            sheets.push(make(*display));
        }
    }
}

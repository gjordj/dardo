//! What there is to show, as a value.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dardo_language::texts;
use dardo_system::{Display, Point, Rect};

use crate::board::Mark;
use crate::bubble::{Bubble, Voice};
use crate::choices::Choices;
use crate::copied::Copied;
use crate::life::Life;
use crate::list::List;
use crate::mood::{Mood, Moods};
use crate::notice::Notice;
use crate::payment::Paying;
use crate::plan::{Plan, ToDo, ends};
use crate::question::Question;
use crate::small::{Sight, Small};
use crate::their_list::TheirList;
use crate::to_try::ToTry;
use crate::touch::Waits;
use crate::wait::Wait;

/// Between where the companion lands and the first of its ink.
pub(crate) const BREATH: Duration = Duration::from_millis(50);

/// What the [`Overlay`](crate::Overlay) paints. The [`Stage`](crate::Stage)
/// makes a new one each time something happens; what changes with time alone
/// follows from the moments in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub(crate) choices: Choices,
    pub(crate) moods: Moods,
    pub(crate) question: Option<Question>,
    /// Never together with a question.
    pub(crate) notice: Option<Notice>,
    /// The payment that either of them is about, and then what came of it. The last one, also
    /// when nobody sees it any more.
    pub(crate) paying: Option<Paying>,
    pub(crate) bubble: Option<Bubble>,
    pub(crate) hint: Option<Bubble>,
    /// The last one, also when nobody sees it any more.
    pub(crate) plan: Option<Plan>,
    /// The first and the last words of those that they had closed when another one took their
    /// place.
    pub(crate) closed_plans: BTreeSet<[String; 2]>,
    /// What the user has to do. `None`: nobody has said it yet.
    pub(crate) to_do: Option<TheirList>,
    /// They do not want to see now what is small in the corner.
    pub(crate) is_small_hidden: bool,
    /// The last one, also when nobody sees it any more.
    pub(crate) first_steps: Option<ToTry>,
    /// The same.
    pub(crate) whats_new: Option<ToTry>,
    /// The same.
    pub(crate) copied: Option<Copied>,
    pub(crate) trip: Option<Trip>,
    /// How loud the user speaks, from 0 to 1.
    pub(crate) voice: f64,
    pub(crate) rings: Arc<[Ring]>,
    pub(crate) marks: Arc<[Arc<Mark>]>,
}

/// What is by the companion: one thing at a time.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Says<'a> {
    /// May the agent do that?
    Question(&'a Question),
    /// It does that after a while.
    Notice(&'a Notice),
    /// What there is to say to a payment. All else of it is on its card.
    Payment(&'a Paying, Option<&'a Wait>),
    /// Words, also a few about what went wrong.
    Bubble(Cow<'a, Bubble>),
}

impl Scene {
    /// A question comes first, and an error is often told in full too.
    pub(crate) fn says(&self, now: Instant) -> Option<Says<'_>> {
        let paying = self.paying(now);
        if let Some(paying) = paying.filter(|paying| paying.is_asked(now)) {
            return Some(Says::Payment(paying, self.wait()));
        }
        if let Some(question) = &self.question {
            return Some(Says::Question(question));
        }
        if let Some(notice) = &self.notice {
            return Some(Says::Notice(notice));
        }
        if let Some(paying) = paying.filter(|paying| paying.says(now).is_some()) {
            return Some(Says::Payment(paying, None));
        }
        if let Some(bubble) = self.speech(now) {
            return Some(Says::Bubble(Cow::Borrowed(bubble)));
        }
        if let Some(state) = self.moods.warns(now) {
            let words = Bubble::new(&state.words, Voice::Warns, None, state.since);
            return Some(Says::Bubble(Cow::Owned(words)));
        }
        self.hint.as_ref().map(|hint| Says::Bubble(Cow::Borrowed(hint)))
    }

    /// The payment whose card is there.
    pub(crate) fn paying(&self, now: Instant) -> Option<&Paying> {
        self.paying.as_ref().filter(|paying| !paying.is_gone(now))
    }

    /// Whether what it wants to do is a payment.
    pub(crate) fn asks_to_pay(&self) -> bool {
        self.paying.as_ref().is_some_and(Paying::asks)
    }

    /// Something else comes in its place.
    pub(crate) fn leave_payment(&mut self, now: Instant) {
        if let Some(paying) = self.paying.as_mut().filter(|paying| paying.asks()) {
            paying.leaves(now);
        }
    }

    /// `None`: nobody says anything now.
    pub(crate) fn speech(&self, now: Instant) -> Option<&Bubble> {
        self.bubble.as_ref().filter(|bubble| !bubble.is_over(now))
    }

    /// The answer that has a window of its own.
    pub(crate) fn card(&self, now: Instant) -> Option<&Arc<Mark>> {
        let is_there = |mark: &&Arc<Mark>| mark.drawing.is_answer() && !mark.life.is_gone(now);
        self.marks.iter().find(is_there)
    }

    /// The parts of what the agent does, while there is a list of them. What
    /// somebody does first has time.
    pub(crate) fn list(&self, now: Instant) -> Option<List<'_>> {
        let plan = self.plan.as_ref().and_then(|plan| plan.list(now));
        plan.or_else(|| self.first_steps.as_ref()?.list(now))
    }

    pub(crate) fn news(&self, now: Instant) -> Option<List<'_>> {
        self.whats_new.as_ref()?.list(now)
    }

    /// All that the user has to do, while they see the card of it.
    pub(crate) fn to_do(&self, now: Instant) -> Option<List<'_>> {
        self.to_do.as_ref()?.list(now)
    }

    /// What is small in the corner: the step that the agent is at when they do not
    /// see all of them, or else the first thing that they have to do.
    pub(crate) fn small(&self, sight: Sight, now: Instant) -> Option<Small<'_>> {
        if !self.choices.list_in_corner || self.is_small_hidden || !sight.has_room() {
            return None;
        }
        let words = &texts(self.choices.shown_in).list;
        let step = self.plan.as_ref().and_then(|plan| plan.small(words, now));
        step.or_else(|| self.to_do.as_ref()?.small(now))
    }

    /// What the pointer is on waits for it.
    pub(crate) fn point(&mut self, on: Option<Waits>, now: Instant) {
        if let Some(question) = &mut self.question {
            let is_on = on == Some(Waits::Question(question.wait.since));
            question.point(is_on, now);
        }
        let words = match on {
            Some(Waits::Words(up)) => Some(up),
            _ => None,
        };
        let is_asked = self.wait().is_some_and(|wait| on == Some(Waits::Question(wait.since)));
        if let Some(paying) = &mut self.paying {
            paying.point(is_asked || words.is_some(), now);
            if let Some(notice) = self.notice.as_mut().filter(|_| paying.asks()) {
                notice.wait.hold(paying.is_held(), now);
            }
        }
        if let Some(bubble) = &mut self.bubble {
            bubble.point(words == Some(bubble.up), now);
        }
        self.moods.point(words, now);
        let is_on_list = on == Some(Waits::List);
        if let Some(plan) = &mut self.plan {
            plan.point(is_on_list, now);
        }
        if let Some(first) = &mut self.first_steps {
            first.point(is_on_list, now);
        }
        if let Some(new) = &mut self.whats_new {
            new.point(on == Some(Waits::News), now);
        }
        if let Some(to_do) = &mut self.to_do {
            to_do.point(on == Some(Waits::ToDo), now);
        }
    }

    /// Nobody reads any more what the agent said, what went wrong and what it
    /// has left off.
    pub(crate) fn hush(&mut self) {
        self.bubble.take_if(|bubble| bubble.is_to_read());
        self.moods.forget();
        if let Some(plan) = &mut self.plan {
            plan.user_begins();
        }
    }

    /// This list comes now, with so many of it done. One that they have closed is remembered
    /// when it makes room for another: messages are open for their yes, and that is no wish to
    /// see the first one again. Returns whether this is such a one, and is back.
    pub(crate) fn makes_room_for(&mut self, steps: &[ToDo], done: usize) -> bool {
        let Some(ends) = ends(steps) else {
            return false;
        };
        let there = self.plan.as_ref();
        // One with nothing done can be what they ask for now, once more. That they see.
        let goes_on = done > 0 || there.is_some_and(Plan::came_between);
        let was_closed = self.closed_plans.remove(&ends);
        let closed = there.filter(|plan| plan.is_put_away()).and_then(Plan::ends);
        self.closed_plans.extend(closed.filter(|closed| *closed != ends));
        was_closed && goes_on
    }

    pub(crate) fn close_plan(&mut self) {
        if let Some(plan) = &mut self.plan {
            plan.close();
        }
    }

    /// Something of it did not work.
    pub(crate) fn give_up_plan(&mut self) {
        if let Some(plan) = &mut self.plan {
            plan.give_up();
        }
    }

    pub(crate) fn open_plan(&mut self, now: Instant) {
        if let Some(plan) = &mut self.plan {
            plan.open(now);
        }
    }

    pub(crate) fn close_to_do(&mut self) {
        if let Some(to_do) = &mut self.to_do {
            to_do.close();
        }
    }

    pub(crate) fn close_first_steps(&mut self) {
        if let Some(first) = &mut self.first_steps {
            first.close();
        }
    }

    pub(crate) fn close_whats_new(&mut self) {
        if let Some(new) = &mut self.whats_new {
            new.close();
        }
    }

    /// How long it waits with what it wants to do. `None`: it wants nothing.
    pub(crate) fn wait(&self) -> Option<&Wait> {
        let asks = self.question.as_ref().map(|question| &question.wait);
        asks.or_else(|| self.notice.as_ref().map(|notice| &notice.wait))
    }

    fn wants(&self) -> bool {
        self.wait().is_some()
    }

    /// From when on there is a button that stops the agent. What it wants to
    /// do has its own way to stop it.
    pub(crate) fn stops(&self) -> Option<Instant> {
        self.moods.stops().filter(|_| !self.wants())
    }

    /// From when on there is a sign that there is no internet.
    pub(crate) fn offline(&self) -> Option<Instant> {
        self.moods.without_internet().map(|state| state.since)
    }

    /// Whether the companion has something to tell or to do. Who does not want
    /// it beside the pointer all the time has it then: nobody else would tell
    /// them.
    pub(crate) fn is_called(&self, now: Instant) -> bool {
        self.says(now).is_some() || self.paying(now).is_some() || !self.moods.rests(now)
    }

    /// At work it stays where it acts, a question does not run away from the
    /// pointer that is about to answer it, and a notice stands still to be read.
    /// The card of a payment lies where it does until that has gone.
    pub(crate) fn follows_pointer(&self, mood: Mood, now: Instant) -> bool {
        let is_busy = self.wants() || self.paying(now).is_some() || matches!(mood, Mood::Working | Mood::Asking);
        self.choices.follows_pointer && !is_busy
    }
}

/// The companion goes somewhere by itself.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Trip {
    pub since: Instant,
    /// `None`: back to the pointer.
    pub to: Option<Point>,
    pub does: Does,
    /// How long it waits there for the user to see it.
    pub stays: Duration,
}

/// What it does there.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Does {
    /// It lands with a ripple, as a click does.
    Act,
    /// Nothing yet: whether it may act is being checked.
    Wait,
    /// It draws along these points from then on.
    Ink {
        points: Arc<[Point]>,
        since: Instant,
        lasts: Duration,
    },
}

/// Around what the brain looks at.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ring {
    pub number: u64,
    /// A frame if not.
    pub is_round: bool,
    pub area: Rect,
    pub home: Display,
    /// Only inside of these.
    pub clip: Option<Arc<[Rect]>>,
    pub life: Life,
}

impl Trip {
    /// Where it is while it draws, and a while after that.
    pub fn still_at(&self, now: Instant) -> Option<Point> {
        match &self.does {
            Does::Ink { points, since, lasts } if now < *since + *lasts + self.stays => points.last().copied(),
            _ => None,
        }
    }
}

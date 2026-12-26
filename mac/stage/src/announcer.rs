//! What is said to who cannot see the companion.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use dardo_language::{Texts, spoken, texts};
use dardo_protocol::Payment;

use crate::answer::plain;
use crate::life::earliest;
use crate::list::{Kind, List, Part, Step, Talk};
use crate::mood::{Mood, State};
use crate::paint::Button;
use crate::payment::{Came, Paying};
use crate::scene::Scene;

/// Between two that can wait. The one between them is not said.
const APART: Duration = Duration::from_millis(1500);
/// More of what is in the pill can come after a moment. It is said once none
/// has for so long.
const QUIET: Duration = Duration::from_millis(600);

#[derive(Default)]
pub(crate) struct Announcer {
    mood: Option<Mood>,
    /// Of what it wants to do, by when that came up, it said this one.
    told: Option<Instant>,
    /// Of the answer in the pill, and of the one on a card.
    heard: [Heard; 2],
    /// The list in the corner, the one in the middle, and what the user has to do,
    /// each as it was when it was said last.
    listed: [Option<Listed>; 3],
    /// It said that there is no internet since then.
    offline: Option<Instant>,
    /// It said what came of a payment, by when one saw that.
    paid: Option<Instant>,
    said: Option<Instant>,
}

/// Of the answer that came up then, so many letters have been said.
type Heard = Option<(Instant, usize)>;

struct Listed {
    since: Instant,
    /// Each line by its place, and whether that was done. Of a long list those that
    /// one has seen so far.
    steps: BTreeMap<usize, (String, bool)>,
}

/// What the agent says, to read.
struct Answer<'a> {
    text: &'a str,
    /// When it came up. Its words can be more since.
    up: Instant,
    /// When it is said, if no more of it comes until then.
    due: Instant,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Announcement {
    pub words: String,
    /// It does not wait for what is being said.
    pub is_urgent: bool,
}

impl Announcer {
    /// What of the scene is new since the last time.
    pub fn read(&mut self, scene: &Scene, now: Instant) -> Option<Announcement> {
        let texts = texts(scene.choices.shown_in);
        let state = scene.moods.at(now);
        // Before it hears they would talk to nobody. Nothing is said of that,
        // and that there is no internet is said in full. In a conversation it thinks after
        // every sentence, also after those that are for somebody else in the room.
        let is_quiet = matches!(state.mood, Mood::Waking | Mood::Offline | Mood::StillOffline)
            || state.mood == Mood::Thinking && scene.moods.stops().is_none();
        let mood = Some(state.mood).filter(|_| !is_quiet).or(self.mood);
        let before = std::mem::replace(&mut self.mood, mood);
        let wants = wants(scene);
        let told = std::mem::replace(&mut self.told, wants.as_ref().map(|(since, _)| *since));
        let is_urgent = self.told.is_some() && self.told != told;
        let is_new = before.is_some() && before != self.mood;
        let is_soon = now < self.calm(now);
        let words = match wants {
            Some((_, words)) if is_urgent => words,
            // It waits, and that was said.
            Some(_) => return None,
            // It says more than the mood that comes with it.
            None if self.unpaid(scene, now).is_some() => {
                let (since, words) = self.unpaid(scene, now)?;
                self.paid = Some(since);
                words
            }
            None => match self.unsaid(scene, now) {
                Some((place, answer, said)) if answer.due <= now => {
                    self.heard[place] = Some((answer.up, answer.text.chars().count()));
                    plain(&answer.text.chars().skip(said).collect::<String>())
                }
                _ if is_soon => return None,
                unsaid => match (self.untold(scene), self.unlisted(scene, now)) {
                    (Some(offline), _) => {
                        self.offline = Some(offline.since);
                        in_words(offline, texts)
                    }
                    (None, Some((place, listed, words))) => {
                        self.listed[place] = Some(listed);
                        words
                    }
                    (None, None) if is_new && unsaid.is_none() => in_words(&state, texts),
                    (None, None) => return None,
                },
            },
        };
        self.said = Some(now);
        Some(Announcement { words, is_urgent })
    }

    /// When it has something to say although nothing happens until then.
    pub fn changes(&self, scene: &Scene, now: Instant) -> Option<Instant> {
        // All of it waits for what the user says to a question.
        if scene.wait().is_some() {
            return None;
        }
        let answer = self.unsaid(scene, now).map(|(_, answer, _)| answer.due);
        let offline = self.untold(scene).map(|_| self.calm(now));
        let list = self.unlisted(scene, now).map(|_| self.calm(now));
        earliest([answer, offline, list])
    }

    /// From then on it can say what can wait.
    fn calm(&self, now: Instant) -> Instant {
        self.said.map_or(now, |said| (said + APART).max(now))
    }

    /// What came of a payment, when that has not been said. Why it did not work is said as all
    /// that goes wrong.
    fn unpaid(&self, scene: &Scene, now: Instant) -> Option<(Instant, String)> {
        let paying = scene.paying(now)?;
        let (came, since) = paying.end(now).filter(|(_, since)| self.paid != Some(*since))?;
        let words = match (came, &paying.payment.amount) {
            (Came::Paid, Some(amount)) => texts(scene.choices.shown_in).spoken.paid(amount),
            (Came::Paid, None) => paying.words.paid.into(),
            (Came::Cancelled, _) => paying.words.cancelled.into(),
            (Came::Failed | Came::Unknown, _) => return None,
        };
        Some((since, words))
    }

    /// That there is no internet, when that has not been said.
    fn untold<'a>(&self, scene: &'a Scene) -> Option<&'a State> {
        let offline = scene.moods.without_internet();
        offline.filter(|state| self.offline != Some(state.since))
    }

    /// The first list with something that has not been said, and where it is.
    fn unlisted(&self, scene: &Scene, now: Instant) -> Option<(usize, Listed, String)> {
        let texts = texts(scene.choices.shown_in);
        let there = [scene.list(now), scene.news(now), scene.to_do(now)];
        let mut there = there.into_iter().zip(&self.listed).enumerate();
        there.find_map(|(place, (list, told))| {
            let list = list?;
            let told = told.as_ref().filter(|told| told.since == list.since);
            let words = match list.kind {
                Kind::Theirs => unsaid_of_theirs(&list, told, texts),
                _ => unsaid_of(&list, told, texts),
            }?;
            Some((place, Listed::with(told, &list), words))
        })
    }

    /// The first answer that has not been said to its end, where that is, and
    /// how much of it has been.
    fn unsaid<'a>(&self, scene: &'a Scene, now: Instant) -> Option<(usize, Answer<'a>, usize)> {
        let there = answers(scene, now).into_iter().zip(self.heard).enumerate();
        let unsaid = there.filter_map(|(place, (answer, heard))| {
            let answer = answer?;
            let same = heard.filter(|(up, _)| *up == answer.up);
            let said = same.map_or(0, |(_, letters)| letters);
            (said < answer.text.chars().count()).then_some((place, answer, said))
        });
        unsaid.min_by_key(|(_, answer, _)| answer.up)
    }
}

/// All that is to do, or what is done since it was told. `None`: nothing.
fn unsaid_of(list: &List, told: Option<&Listed>, texts: &Texts) -> Option<String> {
    // Until it hears them it is too early for all of it.
    if list.steps.iter().any(|step| step.part == Part::Loads) {
        return None;
    }
    let told = told.filter(|told| told.is_of(list));
    let new = in_lines(list, |step| match told {
        Some(told) => step.part == Part::Done && !told.is_done(step),
        None => !step.part.is_over(),
    })?;
    Some(match (told, list.kind) {
        (Some(_), _) => texts.spoken.done(&new),
        (None, Kind::News { title, talk }) => {
            let talk = talk.map(|Talk { text, .. }| format!("\n{}", text.concat()));
            format!("{title}\n{new}{}", talk.unwrap_or_default())
        }
        (None, _) => texts.spoken.to_do(&with_the_others(new, list, texts)),
    })
}

/// The user knows what was on theirs: only what they put on it or have done, and all
/// of it when they want to see that.
fn unsaid_of_theirs(list: &List, told: Option<&Listed>, texts: &Texts) -> Option<String> {
    let unsaid = |part: Part| {
        in_lines(list, |step| {
            // It is marked only for a moment.
            let was = step.was.map(|(was, _)| was);
            let is_so = step.part == part || (was == Some(part) && step.part != Part::Done);
            is_so && !told.is_some_and(|told| told.has(step))
        })
    };
    let says = &texts.spoken;
    match (unsaid(Part::New), unsaid(Part::Done)) {
        (Some(new), Some(done)) => Some(format!("{}\n{}", says.to_do(&new), says.done(&done))),
        (Some(new), None) => Some(says.to_do(&new)),
        (None, Some(done)) => Some(says.done(&done)),
        (None, None) if told.is_some() => None,
        (None, None) => Some(says.to_do(&with_the_others(in_lines(list, |_| true)?, list, texts))),
    }
}

/// Of a list, one under the other. `None`: it has none of those.
fn in_lines(list: &List, counts: impl Fn(&Step) -> bool) -> Option<String> {
    let lines: Vec<&str> = list
        .steps
        .iter()
        .filter(|step| counts(step))
        .map(|step| step.says)
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// And how many there are that one does not see.
fn with_the_others(lines: String, list: &List, texts: &Texts) -> String {
    match list.more {
        0 => lines,
        more => format!("{lines}\n{}", texts.list.more(more as u64)),
    }
}

impl Listed {
    /// What was told of it goes on with that.
    fn with(told: Option<&Listed>, list: &List) -> Listed {
        let told = told.filter(|told| told.is_of(list));
        let mut steps = told.map(|told| told.steps.clone()).unwrap_or_default();
        steps.extend(list.steps.iter().map(|step| {
            let is_done = step.part == Part::Done;
            (step.place, (step.says.to_owned(), is_done))
        }));
        Listed {
            since: list.since,
            steps,
        }
    }

    /// Whether it is still that list. Of a long one one sees other lines then.
    fn is_of(&self, list: &List) -> bool {
        let is_long = list.more > 0;
        let is_same = |step: &Step| match self.steps.get(&step.place) {
            Some((says, _)) => says == step.says,
            None => is_long,
        };
        (is_long || self.steps.len() == list.steps.len()) && list.steps.iter().all(is_same)
    }

    fn is_done(&self, step: &Step) -> bool {
        self.steps.get(&step.place).is_some_and(|(_, is_done)| *is_done)
    }

    /// The same words, done as that or not, wherever they were.
    fn has(&self, step: &Step) -> bool {
        let is_done = step.part == Part::Done;
        self.steps
            .values()
            .any(|told| (&*told.0, told.1) == (step.says, is_done))
    }
}

/// In the pill, and on a card. When the app reads them aloud, there is nothing
/// left to say.
fn answers(scene: &Scene, now: Instant) -> [Option<Answer<'_>>; 2] {
    if scene.choices.speaks {
        return [None, None];
    }
    let pill = scene.speech(now).filter(|bubble| bubble.is_to_read());
    let pill = pill.map(|bubble| Answer {
        text: &bubble.text,
        up: bubble.up,
        due: bubble.since + QUIET,
    });
    let card = scene.card(now).and_then(|mark| {
        let there = mark.life.arrived()?;
        Some(Answer {
            text: &mark.drawing.words,
            up: there,
            due: there,
        })
    });
    [pill, card]
}

/// What it wants to do, and when that came up.
fn wants(scene: &Scene) -> Option<(Instant, String)> {
    let says = &texts(scene.choices.shown_in).spoken;
    let paying = scene.paying.as_ref().filter(|paying| paying.asks());
    let asks = scene.question.as_ref().map(|question| {
        let words = paying.map_or_else(|| question.asks.about.clone(), payment);
        (question.wait.since, says.dardo(&words))
    });
    asks.or_else(|| {
        let notice = scene.notice.as_ref()?;
        let stops = notice.stops.in_words();
        Some((notice.wait.since, says.dardo_and_more(&stops, &notice.about)))
    })
}

/// A line of a list, and how far it is.
pub(crate) fn said(part: Part, step: &str, says: &spoken::Texts) -> String {
    match part.heard(says) {
        Some(how_far) => says.line(how_far, step),
        None => step.to_owned(),
    }
}

fn in_words(state: &State, texts: &Texts) -> String {
    match state.says(texts) {
        "" => texts.spoken.idle.to_owned(),
        words => texts.spoken.dardo(words),
    }
}

/// What the buttons by the companion are for.
pub(crate) fn buttons(scene: &Scene, now: Instant) -> String {
    match wants(scene) {
        Some((_, wants)) => wants,
        None => in_words(&scene.moods.at(now), texts(scene.choices.shown_in)),
    }
}

/// All that is on the card of a payment, and what there is to say to it, one under the other: each only when what it is
/// about does not say it already.
fn payment(paying: &Paying) -> String {
    let (about, words) = (&*paying.about, paying.words);
    let Payment { amount, to, what } = &paying.payment;
    let more = [to, what, amount].into_iter().flatten().map(String::as_str);
    let mut lines: Vec<&str> = more.filter(|part| !about.contains(part)).collect();
    lines.push(about);
    let [before, between, after] = words.say;
    let to_say = [before, words.yes, between, words.no, after].concat();
    if !about.contains(words.yes) {
        lines.push(&to_say);
    }
    lines.join("\n")
}

/// What a button by the companion is called.
pub(crate) fn name(scene: &Scene, button: Button) -> &'static str {
    let says = &texts(scene.choices.shown_in).spoken;
    let payment = scene.paying.as_ref().filter(|paying| paying.asks());
    let theirs = scene.question.as_ref().map(|question| &question.asks);
    let theirs = theirs.filter(|asks| asks.is_theirs).map(|asks| [asks.no, asks.yes]);
    let words = payment.map(|paying| [paying.words.no, paying.words.yes]).or(theirs);
    match (button, words) {
        (Button::Yes, Some([_, yes])) => yes,
        (Button::No | Button::Cancel, Some([no, _])) => no,
        (Button::Stop, _) => says.stop,
        (Button::No, None) => says.no,
        (Button::Cancel, None) => says.cancel,
        (Button::Yes, None) => says.yes,
    }
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;
    use dardo_protocol::Label;
    use dardo_system::testing::FakeDesk;
    use tokio::sync::watch;

    use super::*;
    use crate::choices::Choices;
    use crate::keys::{Cap, Keys};
    use crate::landing::Landing;
    use crate::payment::tests::{WORDS, coffee};
    use crate::question::Asks;
    use crate::stage::Stage;
    use crate::testing::{SAY_CANCEL, line, to_do};
    use crate::to_try::{FirstSteps, WhatsNew};
    use crate::touch::Touch;

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        announcer: Announcer,
        start: Instant,
    }

    impl World {
        fn new() -> World {
            let start = Instant::now();
            let (stage, scene) = Stage::new(Choices::default(), start);
            let mut world = World {
                stage,
                scene,
                announcer: Announcer::default(),
                start,
            };
            assert_eq!(world.said(0), None, "nothing has happened yet");
            world
        }

        fn at(&self, ms: u64) -> Instant {
            self.start + Duration::from_millis(ms)
        }

        /// On a card.
        fn answer(&mut self, text: &str, ms: u64) {
            let line = line(&format!("answer \"{text}\""));
            let landing = Landing::find(&FakeDesk::new(), &line, None, None, None, |_| Vec::new());
            self.stage.draw(landing, self.at(ms)).unwrap();
        }

        /// What it says then, and whether that is urgent.
        fn said(&mut self, ms: u64) -> Option<(String, bool)> {
            let now = self.at(ms);
            let said = self.announcer.read(&self.scene.borrow(), now);
            said.map(|said| (said.words, said.is_urgent))
        }

        /// When it says something by itself.
        fn next(&self, ms: u64) -> Option<Instant> {
            self.announcer.changes(&self.scene.borrow(), self.at(ms))
        }
    }

    fn calmly(words: &str) -> Option<(String, bool)> {
        Some((words.to_owned(), false))
    }

    fn at_once(words: &str) -> Option<(String, bool)> {
        Some((words.to_owned(), true))
    }

    #[test]
    fn it_says_what_changes_and_what_it_wants_at_once() {
        let mut world = World::new();
        world.stage.label(Label::Working, world.at(0));
        assert_eq!(world.said(0), calmly("Dardo: Working"));
        assert_eq!(world.said(100), None, "once");
        world.stage.label(Label::Paused, world.at(200));
        assert_eq!(world.said(200), None, "too soon after the last one");

        world.stage.label(Label::Asking, world.at(300));
        world.stage.ask("Press Send", Duration::from_secs(5), world.at(300));
        let asked = at_once("Dardo: Press Send");
        assert_eq!(world.said(300), asked, "also right after another");
        assert_eq!(world.said(2500), None, "nor that it waits, which is the same");

        let buttons = |world: &World, ms: u64| super::buttons(&world.scene.borrow(), world.at(ms));
        assert_eq!(buttons(&world, 2500), "Dardo: Press Send");

        world.stage.answered(true, world.at(3000));
        assert_eq!(buttons(&world, 3000), "Dardo: Working");
        world.stage.done(world.at(3000));
        assert_eq!(world.said(3000), calmly("Dardo: Done"));
        world.stage.error("No connection to the brain", world.at(5000));
        assert_eq!(world.said(5000), calmly("Dardo: No connection to the brain"));
        world.stage.label(Label::Listening, world.at(5100));
        assert_eq!(world.said(9600), calmly("Dardo is idle"));
        world.stage.hears(false, world.at(12_000));
        world.stage.microphone(true, world.at(12_000));
        assert_eq!(world.said(12_000), None, "they would talk to nobody");
        world.stage.hears(true, world.at(12_800));
        assert_eq!(world.said(12_800), calmly("Dardo: Listening"));
        for hears in [false, true] {
            world.stage.hears(hears, world.at(14_500));
            assert_eq!(world.said(14_500), None, "their headset is called once more");
        }

        let lasts = Duration::from_secs(3);
        world
            .stage
            .notice("Send “Hi” to Ana", SAY_CANCEL, lasts, world.at(14_600));
        let told = "Dardo: Send “Hi” to Ana. Say “cancel” to cancel";
        assert_eq!(world.said(14_600), at_once(told), "with how to stop it");
        assert_eq!(buttons(&world, 14_600), told);
        assert_eq!(world.said(20_000), None, "once");
    }

    #[test]
    fn it_does_not_say_that_the_model_thinks_about_what_they_said() {
        let mut world = World::new();
        world.stage.microphone(true, world.at(0));
        assert_eq!(world.said(0), calmly("Dardo: Listening"));
        world.stage.thinks(true, world.at(5000));
        assert_eq!(world.said(5000), None, "they may talk to somebody in the room");
        world.stage.label(Label::Working, world.at(8000));
        world.stage.thinks(false, world.at(8000));
        assert_eq!(world.said(8000), calmly("Dardo: Working"));
        world.stage.label(Label::Listening, world.at(11_000));
        world.stage.thinks(true, world.at(11_000));
        assert_eq!(world.said(11_000), None, "there is more to do");
        assert_eq!(buttons(&world.scene.borrow(), world.at(11_000)), "Dardo: Thinking");
        world.stage.thinks(false, world.at(14_000));
        assert_eq!(world.said(14_000), calmly("Dardo: Listening"));
    }

    #[test]
    fn it_does_not_say_what_was_left() {
        let mut world = World::new();
        world
            .stage
            .leaves("and then she said no", "It was for somebody else", world.at(0));
        assert_eq!((world.said(3000), world.next(3000)), (None, None));
    }

    #[test]
    fn it_says_all_of_a_payment_and_what_came_of_it() {
        let asks = |world: &mut World, about: &str, ms: u64| {
            world.stage.ask_to_pay(coffee(), about.into(), WORDS, world.at(ms));
        };
        let mut world = World::new();
        asks(&mut world, "Pay 18,40 €?", 0);
        let asked = "Dardo: Tostado\n2 bags of coffee\nPay 18,40 €?\nSay yes, pay or cancel";
        assert_eq!(world.said(0), at_once(asked));
        assert_eq!(world.said(3000), None, "once");
        world.stage.pays(world.at(4000));
        world.said(4000);
        world.stage.paid(world.at(9000));
        assert_eq!(world.said(9000), calmly("Paid: 18,40 €"));
        assert_eq!(world.said(10_600), None, "once, and not that it is done as well");

        asks(&mut world, "Pay 18,40 € to Tostado? Say “yes, pay”", 20_000);
        let asked = "Dardo: 2 bags of coffee\nPay 18,40 € to Tostado? Say “yes, pay”";
        assert_eq!(world.said(20_000), at_once(asked), "nothing twice");
        world.stage.touched(&Touch::No, world.at(23_000));
        world.said(23_000);
        assert_eq!(world.said(23_650), calmly("Canceled"));
    }

    #[test]
    fn the_buttons_of_a_payment_are_called_as_what_there_is_to_say() {
        let mut world = World::new();
        let names = |world: &World| [Button::Yes, Button::No].map(|button| name(&world.scene.borrow(), button));
        world.stage.ask("Press Send", Duration::from_secs(5), world.at(0));
        assert_eq!(names(&world), ["Yes", "No"]);
        world.stage.ask_to_pay(coffee(), "Pay?".into(), WORDS, world.at(100));
        assert_eq!(names(&world), ["yes, pay", "cancel"]);
    }

    /// It wants nothing of them.
    #[test]
    fn what_only_they_can_do_is_said_as_it_stands_on_its_card() {
        let mut world = World::new();
        let theirs = Asks {
            about: "Marca la casilla".into(),
            no: "Déjalo",
            yes: "Ya está",
            is_theirs: true,
        };
        world.stage.ask(theirs, None::<Duration>, world.at(0));
        assert_eq!(world.said(0), at_once("Dardo: Marca la casilla"));
        let names = [Button::Yes, Button::No].map(|button| name(&world.scene.borrow(), button));
        assert_eq!(names, ["Ya está", "Déjalo"]);
    }

    #[test]
    fn it_says_once_that_there_is_no_internet_whatever_it_does() {
        const OFFLINE: &str = "No internet. I'll go on when it's back.";
        let mut world = World::new();
        world.stage.microphone(true, world.at(0));
        assert_eq!(world.said(0), calmly("Dardo: Listening"));
        world.stage.offline(Some(OFFLINE), world.at(500));
        assert_eq!(world.said(500), None, "too soon after the last one");
        assert_eq!(world.next(500), Some(world.at(1500)), "it does not get lost");
        let told = calmly("Dardo: No internet. I'll go on when it's back.");
        assert_eq!(world.said(1500), told);
        assert_eq!((world.said(9000), world.next(9000)), (None, None), "once");
        world.stage.offline(None, world.at(10_000));
        assert_eq!(world.said(10_000), None, "it listens as before");

        world.stage.microphone(false, world.at(12_000));
        assert_eq!(world.said(12_000), calmly("Dardo is idle"));
        world.stage.mute(true);
        for (label, ms) in [
            (Label::Listening, 20_000),
            (Label::Paused, 30_000),
            (Label::Working, 40_000),
        ] {
            world.stage.offline(None, world.at(ms));
            world.stage.label(label, world.at(ms));
            world.said(ms);
            world.stage.offline(Some(OFFLINE), world.at(ms + 5000));
            assert_eq!(world.said(ms + 5000), told, "{label:?}");
        }
    }

    #[test]
    fn it_says_an_answer_once_and_not_piece_by_piece() {
        let mut world = World::new();
        world.stage.transcript("When is it?", world.at(0));
        assert_eq!(world.said(700), None, "these are the user's own words");
        world.stage.say("It is at", world.at(1000));
        assert_eq!(world.said(1000), None, "it goes on");
        world.stage.say("It is at **four**, in `Room 2`.", world.at(1500));
        assert_eq!(world.said(1600), None);
        assert_eq!(world.next(1600), Some(world.at(2100)));
        assert_eq!(world.said(2100), calmly("It is at four, in Room 2."));
        assert_eq!(world.next(2100), None, "once");
        world
            .stage
            .say("It is at **four**, in `Room 2`. With Ana.", world.at(2700));
        assert_eq!(world.said(3300), calmly("With Ana."));

        world.stage.transcript("And after that?", world.at(4000));
        world.stage.say("It is at", world.at(5000));
        assert_eq!(world.said(5600), calmly("It is at"), "that is another answer");

        world.stage.choose(Choices {
            speaks: true,
            ..Choices::default()
        });
        world.stage.say("It is at five.", world.at(6000));
        world.answer("At five, in Room 2.", 6100);
        assert_eq!(world.said(6600), None, "the app says it itself");
    }

    #[test]
    fn it_says_an_answer_on_a_card_too() {
        let mut world = World::new();
        // Too long for the pill: right after its words there is a card.
        world
            .stage
            .say("## Today\n- **10:00** Budget\n- 16:00 Design", world.at(0));
        world.answer(r"## Today\n- **10:00** Budget\n- 16:00 Design", 40);
        assert_eq!(world.next(40), Some(world.at(190)), "once it is there");
        assert_eq!(world.said(190), calmly("Today\n- 10:00 Budget\n- 16:00 Design"));
        assert_eq!((world.said(900), world.next(900)), (None, None), "once");

        world.stage.say("Here is **tomorrow**.", world.at(1000));
        world.answer("Nothing yet.", 1100);
        assert_eq!(world.said(1300), None, "first what came first");
        assert_eq!(world.said(1600), calmly("Here is tomorrow."));
        assert_eq!(world.next(1600), Some(world.at(1250)), "then the other");
        assert_eq!(world.said(1610), calmly("Nothing yet."));
        assert_eq!((world.said(9000), world.next(9000)), (None, None));
    }

    #[test]
    fn it_says_what_did_not_work_and_what_was_tried() {
        let mut world = World::new();
        let tried = ["Open it: gone", "Look for it"].map(String::from);
        let landing = Landing::of_failure(&FakeDesk::new(), "I cannot find it.", &tried);
        world.stage.draw(landing, world.at(0)).unwrap();
        let said = "I cannot find it.\n- Open it: gone\n- Look for it";
        assert_eq!((world.said(0), world.said(150)), (None, calmly(said)));
        assert_eq!((world.said(9000), world.next(9000)), (None, None), "once");
    }

    #[test]
    fn it_says_the_list_once_and_then_what_is_done() {
        let mut world = World::new();
        let three = |done| to_do(&["Find it", "Copy it", "Send it"], done);
        world.stage.label(Label::Working, world.at(0));
        world.stage.plan(&three(0), world.at(0));
        assert_eq!(
            world.said(0),
            calmly("To do: Find it\nCopy it\nSend it"),
            "more than a mood"
        );
        assert_eq!((world.said(5000), world.next(5000)), (None, None), "once");
        world.stage.plan(&three(1), world.at(6000));
        assert_eq!(world.said(6000), calmly("Done: Find it"));
        world.stage.plan(&three(2), world.at(6100));
        assert_eq!(world.said(6100), None, "too soon after the last one");
        world.stage.plan(&three(3), world.at(6200));
        assert_eq!(world.next(6200), Some(world.at(7500)));
        assert_eq!(world.said(7500), calmly("Done: Copy it\nSend it"));
        assert_eq!((world.said(9500), world.next(9500)), (None, None));

        world.stage.plan(&three(0), world.at(20_000));
        assert_eq!(
            world.said(20_000),
            calmly("To do: Find it\nCopy it\nSend it"),
            "it is another list"
        );
        world
            .stage
            .plan(&to_do(&["Find it", "+Ask for it"], 1), world.at(22_000));
        assert_eq!(
            world.said(22_000),
            calmly("To do: Ask for it"),
            "it has other parts now"
        );

        world.stage.touched(&Touch::DismissPlan, world.at(23_000));
        world.stage.plan(&three(2), world.at(24_000));
        assert_eq!(world.said(24_000), None, "they have closed it");
    }

    #[test]
    fn of_a_long_list_it_says_what_is_done_and_not_all_that_comes_up() {
        let mut world = World::new();
        let steps: Vec<String> = (1..=17).map(|number| format!("Step {number}")).collect();
        let steps: Vec<&str> = steps.iter().map(String::as_str).collect();
        world.stage.label(Label::Working, world.at(0));
        world.stage.plan(&to_do(&steps, 0), world.at(0));
        let (said, _) = world.said(0).unwrap();
        assert!(
            said.starts_with("To do: Step 1\nStep 2\n") && said.ends_with("\nStep 12\n5 more"),
            "{said}"
        );
        for done in 1..=17_u32 {
            let ms = u64::from(done) * 5000;
            world.stage.plan(&to_do(&steps, done as usize), world.at(ms));
            assert_eq!(world.said(ms), calmly(&format!("Done: Step {done}")));
            assert_eq!(world.next(ms + 100), None, "nothing of what one sees now is new");
        }
    }

    #[test]
    fn it_says_what_they_put_on_their_list_and_what_they_have_done() {
        let mut world = World::new();
        let list = |world: &mut World, all: &[&str], ms: u64| {
            let all: Vec<String> = all.iter().map(|one| (*one).into()).collect();
            world.stage.to_do(&all, world.at(ms));
        };
        list(&mut world, &["Buy milk"], 0);
        assert_eq!((world.said(0), world.next(0)), (None, None), "they knew that");
        list(&mut world, &["Buy milk", "Call Ana"], 5000);
        assert_eq!(world.said(5000), calmly("To do: Call Ana"));
        assert_eq!((world.said(9000), world.next(9000)), (None, None), "once");
        list(&mut world, &["Buy milk", "Call Ana", "Book the court"], 10_000);
        world.stage.ask("Press Send", Duration::from_secs(9), world.at(10_000));
        assert_eq!(world.said(10_000), at_once("Dardo: Press Send"));
        world.stage.answered(true, world.at(14_000));
        assert_eq!(
            world.said(14_000),
            calmly("To do: Book the court"),
            "it is marked no more"
        );
        list(&mut world, &["Call Ana", "Book the court"], 30_000);
        assert_eq!(world.said(30_000), calmly("Done: Buy milk"));
        list(&mut world, &["Call Ana", "Buy bread"], 32_000);
        assert_eq!(world.said(32_000), calmly("To do: Buy bread\nDone: Book the court"));

        assert!(world.stage.show_to_do(world.at(50_000)));
        assert_eq!(world.said(50_000), calmly("To do: Call Ana\nBuy bread"), "all of it");
        assert_eq!((world.said(55_000), world.next(55_000)), (None, None));
    }

    #[test]
    fn it_says_what_is_new_and_what_they_have_tried_of_it() {
        let new = |tried, talk| WhatsNew {
            title: "What’s new".into(),
            tries: ["Say “one”", "Say “two”"].map(|says| (says.into(), tried)).into(),
            talk,
        };
        let mut world = World::new();
        world.stage.whats_new(Some(&new(false, None)), world.at(0));
        assert_eq!(world.said(0), calmly("What’s new\nSay “one”\nSay “two”"));
        assert_eq!((world.said(5000), world.next(5000)), (None, None), "once");
        world.stage.whats_new(Some(&new(true, None)), world.at(6000));
        assert_eq!(world.said(6000), calmly("Done: Say “one”\nSay “two”"));

        let mut world = World::new();
        let talk = Talk {
            text: ["Press ", "Control twice", " to talk"].map(String::from),
            keys: Keys::Twice(Cap {
                sign: Some('⌃'),
                name: "control".into(),
            }),
        };
        world.stage.whats_new(Some(&new(false, Some(talk))), world.at(0));
        let all = "What’s new\nSay “one”\nSay “two”\nPress Control twice to talk";
        assert_eq!(world.said(0), calmly(all));
    }

    #[test]
    fn it_says_both_lists_one_after_the_other() {
        let mut world = World::new();
        let first = |waits: Option<&str>, tried| FirstSteps {
            waits: waits.map(String::from),
            tries: vec![("Say “open Notes”".into(), tried)],
        };
        let new = |tried| WhatsNew {
            title: "What’s new".into(),
            tries: vec![("Say “one”".into(), tried)],
            talk: None,
        };
        world.stage.first_steps(Some(&first(Some("62%"), false)), world.at(0));
        assert_eq!(
            (world.said(0), world.next(0)),
            (None, None),
            "nobody would hear them yet"
        );
        world.stage.first_steps(Some(&first(None, false)), world.at(0));
        world.stage.whats_new(Some(&new(false)), world.at(0));
        assert_eq!(world.said(0), calmly("To do: Say “open Notes”"));
        assert!(world.next(0).is_some(), "there is more to say");
        assert_eq!(world.said(10_000), calmly("What’s new\nSay “one”"));
        world.stage.whats_new(Some(&new(true)), world.at(20_000));
        assert_eq!(world.said(20_000), calmly("Done: Say “one”"));
        world.stage.first_steps(Some(&first(None, true)), world.at(21_000));
        assert_eq!(world.said(22_000), calmly("Done: Say “open Notes”"));
        assert_eq!((world.said(30_000), world.next(30_000)), (None, None));
    }

    #[test]
    fn what_is_done_waits_for_what_matters_more() {
        let mut world = World::new();
        let steps = |done| to_do(&["Find it", "Send it"], done);
        world.stage.label(Label::Working, world.at(0));
        world.stage.plan(&steps(0), world.at(0));
        world.said(0);
        world.stage.say("I have it.", world.at(2000));
        world.stage.plan(&steps(1), world.at(2600));
        assert_eq!(world.said(2600), calmly("I have it."), "first the answer");
        assert_eq!(world.next(2600), Some(world.at(4100)));
        world.stage.ask("Send it", Duration::from_secs(60), world.at(3000));
        assert_eq!(world.said(3000), at_once("Dardo: Send it"));
        assert_eq!((world.said(5000), world.next(5000)), (None, None));
        world.stage.answered(true, world.at(6000));
        assert_eq!(world.said(6000), calmly("Done: Find it"));
    }

    #[test]
    fn a_question_comes_before_an_answer() {
        let mut world = World::new();
        world.stage.say("It is at four.", world.at(0));
        world
            .stage
            .ask("Send it to Ana", Duration::from_secs(60), world.at(100));
        assert_eq!(world.said(100), at_once("Dardo: Send it to Ana"));
        assert_eq!(world.said(900), None);
        assert_eq!(world.next(900), None, "nothing happens until they answer");
        world.stage.answered(true, world.at(1000));
        assert_eq!(world.said(1000), calmly("It is at four."));
    }

    #[test]
    fn it_says_all_of_it_in_the_language_of_the_windows() {
        let mut world = World::new();
        let says = Written::of("es").unwrap().texts();
        world.stage.choose(Choices {
            shown_in: Written::of("es"),
            ..Choices::default()
        });
        world.stage.label(Label::Working, world.at(0));
        assert_eq!(world.said(0), calmly("Dardo: Trabajando"));
        let steps = |done| to_do(&["Busca el tren", "Compra el billete"], done);
        world.stage.plan(&steps(0), world.at(2000));
        assert_eq!(world.said(2000), calmly("Por hacer: Busca el tren\nCompra el billete"));
        world.stage.plan(&steps(1), world.at(4000));
        assert_eq!(world.said(4000), calmly("Hecho: Busca el tren"));
        for (part, heard) in [
            (Part::Done, "Compra el billete, hecho"),
            (Part::ToCome, "Compra el billete"),
        ] {
            assert_eq!(super::said(part, "Compra el billete", &says.spoken), heard);
        }
        world.stage.label(Label::Listening, world.at(6000));
        world.stage.touched(&Touch::DismissPlan, world.at(6000));
        assert_eq!(world.said(6000), calmly("Dardo no hace nada"));
    }

    #[test]
    fn an_answer_says_more_than_a_mood() {
        let mut world = World::new();
        let all = "The model took too long, so I stopped. Say it once more.";
        world.stage.error("Took too long, so I stopped", world.at(100));
        world.stage.say(all, world.at(100));
        assert_eq!(world.said(100), None, "that is in it too");
        assert_eq!(world.said(700), calmly(all));
    }
}

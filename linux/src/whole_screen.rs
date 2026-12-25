//! `Accessibility` for a session of the whole screen: what a click at a place
//! would press, and what has the keys. A thread asks the apps, as each of them
//! can hang.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use dardo_console::backend::{Accessibility, Deed};
use dardo_console::plan::Mapping;
use dardo_console::privacy::{AxNode, ProcessProbe, TargetBinding};
use dardo_protocol::brain::AxElement;

use crate::atspi::{Shown, Source, focus, target_apps, under};

/// Nobody waits for an answer any longer.
pub const TELLS_WITHIN: Duration = Duration::from_millis(150);

/// Where the windows are, on a desktop that says it.
pub trait Windows {
    /// The one that a click there goes to.
    fn window_at(&mut self, place: [i32; 2]) -> Option<Shown>;
    /// The one that gets the keys.
    fn window_in_front(&mut self) -> Option<Shown>;
}

/// Who asks the apps.
pub struct Reader {
    pub src: Box<dyn Source>,
    /// `None`: the desktop does not say where a window is, and on Wayland not
    /// even its app knows it.
    pub windows: Option<Box<dyn Windows>>,
    pub probe: Box<dyn ProcessProbe>,
}

#[derive(Debug, Clone, Copy)]
enum Question {
    /// What a click there would press.
    At([i32; 2]),
    /// What has the keys.
    Keys,
}

struct Asked {
    number: u64,
    question: Question,
    picture: Mapping,
    /// Until when somebody waits for the answer.
    end: Instant,
}

impl Reader {
    fn answer(&mut self, asked: &Asked) -> Option<AxNode> {
        let (src, probe) = (self.src.as_mut(), self.probe.as_ref());
        src.until(asked.end);
        match asked.question {
            Question::At(place) => {
                let window = self.windows.as_mut()?.window_at(place)?;
                let apps = target_apps(src, window.owner, probe).ok()?;
                under(src, probe, &apps, &window, place, &asked.picture)
            }
            Question::Keys => {
                let front = match &mut self.windows {
                    Some(windows) => Some(windows.window_in_front()?),
                    None => None,
                };
                focus(src, probe, front.as_ref(), &asked.picture)
            }
        }
    }
}

pub struct WholeScreen {
    questions: Sender<Asked>,
    answers: Receiver<(u64, Option<AxNode>)>,
    asked: u64,
}

impl WholeScreen {
    /// `open` is done by the thread, as it takes a while. Without a reader
    /// nobody can say anything, and the session goes on.
    pub fn start(open: impl FnOnce() -> Result<Reader, String> + Send + 'static) -> WholeScreen {
        let (questions, asked) = channel::<Asked>();
        let (tell, answers) = channel();
        let read = move || {
            let Ok(mut reader) = open() else { return };
            for asked in asked {
                let is_late = Instant::now() >= asked.end;
                let answer = if is_late { None } else { reader.answer(&asked) };
                if tell.send((asked.number, answer)).is_err() {
                    return;
                }
            }
        };
        let _ = thread::Builder::new().name("dardo-elements".into()).spawn(read);
        WholeScreen {
            questions,
            answers,
            asked: 0,
        }
    }

    fn ask(&mut self, question: Question, picture: &Mapping) -> Option<AxNode> {
        self.asked += 1;
        let end = Instant::now() + TELLS_WITHIN;
        let asked = Asked {
            number: self.asked,
            question,
            picture: *picture,
            end,
        };
        self.questions.send(asked).ok()?;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            // One of before can come late.
            match self.answers.recv_timeout(left).ok()? {
                (number, answer) if number == self.asked => return answer,
                _ => {}
            }
        }
    }
}

impl Accessibility for WholeScreen {
    /// Of the whole screen nobody lists the elements.
    fn tree(&mut self, _: TargetBinding, _: &Mapping) -> Result<Vec<AxNode>, String> {
        Ok(vec![])
    }

    fn act(&mut self, _: TargetBinding, _: &AxElement, _: &Deed) -> Result<(), String> {
        Err("no_target_app".into())
    }

    fn at(&mut self, place: [f64; 2], picture: &Mapping) -> Result<Option<AxNode>, String> {
        let [x, y] = place.map(|side| side.floor() as i64);
        let (x, y) = picture.to_global((x, y));
        Ok(self.ask(Question::At([x.floor() as i32, y.floor() as i32]), picture))
    }

    fn focus(&mut self, picture: &Mapping) -> Result<Option<AxNode>, String> {
        Ok(self.ask(Question::Keys, picture))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atspi::testing::{APP, FakeBus, alive, obj};

    const OTHER: TargetBinding = TargetBinding { pid: 20, start_time: 9 };
    const PICTURE: Mapping = Mapping {
        region: [0.0, 0.0, 800.0, 600.0],
        frame: [400, 300],
    };

    /// The window of the fixture, and one of another app to the right of it that
    /// has the keys.
    struct TwoWindows;

    impl Windows for TwoWindows {
        fn window_at(&mut self, [x, _]: [i32; 2]) -> Option<Shown> {
            let shown = |owner, area| Shown {
                owner,
                inside: area,
                whole: area,
            };
            match x {
                100..500 => Some(shown(APP, [100, 100, 400, 300])),
                500..700 => Some(shown(OTHER, [500, 100, 200, 300])),
                _ => None,
            }
        }

        fn window_in_front(&mut self) -> Option<Shown> {
            self.window_at([500, 100])
        }
    }

    fn reader(windows: Option<Box<dyn Windows>>) -> Reader {
        let mut bus = FakeBus::fixture();
        bus.set("/name", 12);
        bus.keys = Some(obj(":1.5", "/name"));
        Reader {
            src: Box::new(bus),
            windows,
            probe: Box::new(alive()),
        }
    }

    fn answer(reader: &mut Reader, question: Question) -> Option<String> {
        let asked = Asked {
            number: 1,
            question,
            picture: PICTURE,
            end: Instant::now(),
        };
        reader.answer(&asked)?.title
    }

    #[test]
    fn the_app_whose_window_is_there_is_asked() {
        let mut reader = reader(Some(Box::new(TwoWindows)));
        let mut at = |place| answer(&mut reader, Question::At(place));
        assert_eq!(at([120, 180]).as_deref(), Some("Go"));
        assert_eq!(at([510, 180]), None, "it has a window of another app there");
        assert_eq!(at([20, 180]), None, "no window");
        assert_eq!(answer(&mut reader, Question::Keys), None, "another app is in front");
    }

    #[test]
    fn where_nobody_says_where_a_window_is_nobody_knows_what_a_click_presses() {
        assert_eq!(answer(&mut reader(None), Question::At([120, 180])), None);
    }

    #[test]
    fn an_answer_that_comes_late_is_not_taken_for_the_next_one() {
        let (questions, asked) = channel();
        let (tell, answers) = channel();
        let mut screen = WholeScreen {
            questions,
            answers,
            asked: 4,
        };
        let called = |title: &str| AxNode {
            title: Some(title.into()),
            ..AxNode::default()
        };
        tell.send((4, Some(called("Cancel")))).unwrap();
        tell.send((5, Some(called("Delete")))).unwrap();
        // The middle of that pixel, as the session gives it.
        let found = screen.at([60.5, 90.5], &PICTURE).unwrap().unwrap();
        assert_eq!(found.title.as_deref(), Some("Delete"));
        let asked = asked.recv().unwrap();
        assert!(matches!(asked.question, Question::At([121, 181])) && asked.number == 5);
    }

    #[test]
    fn without_accessibility_nobody_can_say_and_nothing_ends() {
        let mut screen = WholeScreen::start(|| Err("no bus".into()));
        assert_eq!(screen.at([60.5, 90.5], &PICTURE), Ok(None));
        assert_eq!(screen.focus(&PICTURE), Ok(None));
    }
}

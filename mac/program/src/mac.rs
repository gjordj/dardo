//! This Mac, for the app.

use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use dardo_app::{Guard, Running};
use dardo_eyes::{Eyes, Options, Seen, Sight};
use dardo_hands::{
    Hands, Itself, Layout, MacWorkspace, Quartz, Runner, Stops, Stroke, Takeover, Tap, Tell, Tolerance, names_open_now,
};
use dardo_kernel::config::Words;
use dardo_lines::itself::Part;
use dardo_system::{Desk, Internet, OwnWindows, Window};
use dardo_ui::Asked;
use dardo_voice::{Access, Permission};
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
use objc2_foundation::{NSLocale, NSString};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

pub struct Mac {
    desk: Arc<dyn Desk>,
    own: OwnWindows,
    hands: Rc<Hands>,
    /// Where the eyes note down what they switch on in other apps.
    note: PathBuf,
    leaving: Leaving,
}

/// `asks`: where our own windows open.
pub fn hands(layout: Layout, own: OwnWindows, asks: UnboundedSender<Asked>) -> io::Result<Hands> {
    Hands::start(move || {
        let desk = desk();
        let poster = Quartz::new(desk.clone(), layout);
        let workspace = MacWorkspace::new(desk.clone(), Box::new(Asks(asks)));
        Runner::new(desk, own, Box::new(poster), Box::new(workspace))
    })
}

/// The windows are on the main thread, and the hands on theirs.
struct Asks(UnboundedSender<Asked>);

impl Itself for Asks {
    fn open(&self, part: Part, in_front: bool, tell: Tell) {
        // When nobody is there any more `tell` is gone too, and that says it.
        let _ = self.0.send(Asked::Open { part, in_front, tell });
    }

    fn cancel(&self, tell: Box<dyn FnOnce(bool) + Send>) {
        let _ = self.0.send(Asked::Cancel(tell));
    }
}

fn desk() -> Arc<dyn Desk> {
    Arc::new(dardo_system::Mac)
}

impl Mac {
    pub fn new(hands: Hands, own: OwnWindows, note: PathBuf) -> Mac {
        dardo_eyes::undo_a_crash(&note);
        Mac {
            desk: desk(),
            own,
            hands: Rc::new(hands),
            note,
            leaving: Leaving::default(),
        }
    }
}

impl dardo_app::Mac for Mac {
    fn desk(&self) -> Arc<dyn Desk> {
        self.desk.clone()
    }

    fn hands(&self) -> Rc<Hands> {
        self.hands.clone()
    }

    fn watch(&self, sight: Sight) -> (Running, UnboundedReceiver<Seen>) {
        let options = Options {
            note: Some(self.note.clone()),
            ..Options::default()
        };
        let work = self.hands.work();
        let acted = Box::new(move || work.last());
        let (eyes, seen) = dardo_eyes::watch(sight, options, self.desk.clone(), self.own.clone(), acted);
        let watching = Watching {
            eyes: Some(eyes),
            leaving: self.leaving.clone(),
        };
        (Box::new(watching), seen)
    }

    fn guard(&self) -> Result<(Rc<dyn Guard>, UnboundedReceiver<Takeover>), String> {
        let (tap, takeovers) = Tap::start(self.hands.brake())?;
        Ok((Rc::new(Listening(tap)), takeovers))
    }

    fn access(&self, permission: Permission) -> Access {
        permission.access()
    }

    fn allow(&self, permission: Permission) {
        permission.allow();
    }

    fn open_settings(&self, permission: Permission) {
        permission.open_settings();
    }

    fn apps(&self) -> Vec<String> {
        dardo_hands::installed_apps()
    }

    fn read_open(&self, into: &Words) {
        let (desk, into) = (self.desk.clone(), into.clone());
        thread::spawn(move || into.set(names_open_now(&*desk, None)));
    }

    fn clicks(&self) -> u32 {
        dardo_system::clicks()
    }

    fn is_locked(&self) -> bool {
        dardo_system::is_locked()
    }

    fn asks(&self) -> bool {
        self.desk.windows().iter().any(Window::is_a_question_of_macos)
    }

    fn internet(&self) -> (Running, UnboundedReceiver<bool>) {
        let (told, news) = unbounded_channel();
        let running = Internet::watch(move |is_there| {
            let _ = told.send(is_there);
        });
        (Box::new(running), news)
    }

    fn copy(&self, text: &str) {
        let clipboard = NSPasteboard::generalPasteboard();
        clipboard.clearContents();
        // SAFETY: a name of the system, there for as long as the program runs.
        let kind = unsafe { NSPasteboardTypeString };
        clipboard.setString_forType(&NSString::from_str(text), kind);
    }

    fn browse(&self, page: &str) {
        dardo_system::browse(page);
    }

    fn macos(&self) -> String {
        dardo_update::macos().unwrap_or_default()
    }

    fn languages(&self) -> Vec<String> {
        let languages = NSLocale::preferredLanguages();
        languages.iter().map(|language| language.to_string()).collect()
    }
}

struct Watching {
    eyes: Option<Eyes>,
    leaving: Leaving,
}

impl Drop for Watching {
    fn drop(&mut self) {
        if let Some(eyes) = self.eyes.take() {
            self.leaving.start(|| eyes.close());
        }
    }
}

/// Eyes put back what they switched on in other apps, and nobody waits for
/// that before the app ends: before the last of these is gone.
#[derive(Clone, Default)]
struct Leaving(Rc<Threads>);

#[derive(Default)]
struct Threads(RefCell<Vec<JoinHandle<()>>>);

impl Leaving {
    fn start(&self, close: impl FnOnce() + Send + 'static) {
        let mut threads = self.0.0.borrow_mut();
        threads.retain(|one| !one.is_finished());
        // Without a thread to wait on, they are told to leave all the same.
        threads.extend(thread::Builder::new().name("leaving".into()).spawn(close));
    }
}

impl Drop for Threads {
    fn drop(&mut self) {
        for one in self.0.take() {
            let _ = one.join();
        }
    }
}

struct Listening(Tap);

impl Guard for Listening {
    fn heed(&self, stops: Stops) {
        self.0.heed(stops);
    }

    fn tolerate(&self, tolerance: Tolerance) {
        self.0.tolerate(tolerance);
    }

    fn talk_with(&self, modifiers: Option<u64>) {
        self.0.talk_with(modifiers);
    }

    fn leave(&self, ours: Vec<Stroke>) {
        self.0.leave(ours);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use dardo_lines::itself;

    use super::*;

    #[test]
    fn what_the_hands_want_of_our_windows_goes_to_them() {
        let (asks, mut asked) = unbounded_channel();
        let asks = Asks(asks);
        asks.open(Part::History, false, Box::new(|_| {}));
        asks.cancel(Box::new(|_| {}));
        let opens = |asked| {
            matches!(
                asked,
                Asked::Open {
                    part: Part::History,
                    in_front: false,
                    ..
                }
            )
        };
        assert!(asked.try_recv().is_ok_and(opens));
        assert!(matches!(asked.try_recv(), Ok(Asked::Cancel(_))));
    }

    #[test]
    fn the_app_does_not_end_before_the_eyes_have_closed() {
        let is_closed = Arc::new(AtomicBool::new(false));
        let (closed, leaving) = (is_closed.clone(), Leaving::default());
        let of_the_eyes = leaving.clone();
        of_the_eyes.start(move || {
            thread::sleep(Duration::from_millis(20));
            closed.store(true, Ordering::Relaxed);
        });
        drop(leaving);
        assert!(!is_closed.load(Ordering::Relaxed), "somebody else may close some");
        drop(of_the_eyes);
        assert!(is_closed.load(Ordering::Relaxed));
    }

    /// The brain asks before it changes something in the app of this name.
    #[test]
    fn the_brain_and_the_package_have_one_name_for_dardo() {
        let package = include_str!("../package/Info.plist");
        let (_, id) = package.split_once("<key>CFBundleIdentifier</key>").unwrap();
        assert!(
            id.trim_start()
                .starts_with(&format!("<string>{}</string>", itself::BUNDLE))
        );
    }
}

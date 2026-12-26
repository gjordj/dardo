//! Hears the user's mouse and keyboard, whatever app they are for, and
//! never touches what it hears.

use std::cell::{OnceCell, RefCell};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use dardo_system::{EVENT_TAG, Point};
use objc2_core_foundation::{
    CFAbsoluteTimeGetCurrent, CFMachPort, CFRetained, CFRunLoop, CFRunLoopTimer, CFRunLoopTimerContext,
    kCFRunLoopCommonModes,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventFlags, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventTapProxy,
    CGEventType,
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::brake::Brake;
use crate::layout::Stroke;
use crate::takeover::{Arbiter, Stops, Tolerance, Touch, Verdict};
use crate::twice::{ControlTwice, Together, Twice};

const ESCAPE: i64 = 53;

/// In seconds. Another key of a shortcut comes sooner after its modifiers, and
/// whoever begins to talk has said nothing yet.
const A_MOMENT: f64 = 0.3;
/// A date that never comes, in seconds.
const NEVER: f64 = 1e10;

const REFUSED: &str = "cannot hear the mouse and the keyboard (allow Accessibility or Input Monitoring)";
const SWITCHED_OFF: &str = "macOS lets Dardo listen to the mouse and the keyboard, but keeps that switched off. In \
                            System Settings > Privacy & Security > Input Monitoring, remove Dardo from the list, or \
                            turn it off and on again. Then open Dardo again.";

const HEARD: [CGEventType; 10] = [
    CGEventType::KeyDown,
    CGEventType::FlagsChanged,
    CGEventType::LeftMouseDown,
    CGEventType::RightMouseDown,
    CGEventType::OtherMouseDown,
    CGEventType::LeftMouseDragged,
    CGEventType::RightMouseDragged,
    CGEventType::OtherMouseDragged,
    CGEventType::ScrollWheel,
    CGEventType::MouseMoved,
];

/// The modifiers of a shortcut, and nothing about which side of the keyboard.
const OF_SHORTCUTS: u64 = CGEventFlags::MaskShift.0
    | CGEventFlags::MaskControl.0
    | CGEventFlags::MaskAlternate.0
    | CGEventFlags::MaskCommand.0;

/// All of them.
const MODIFIERS: u64 = OF_SHORTCUTS | CGEventFlags::MaskAlphaShift.0 | CGEventFlags::MaskSecondaryFn.0;

/// What the session hears of it. The hands have stopped by then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takeover {
    /// The Esc key, each time: whatever is said or shown goes.
    Escape,
    Interrupt,
    StopAll,
    /// Control, for the second time in a row. This alone stops nothing.
    Control(Twice),
    /// The modifiers alone that they talk with. These stop nothing either.
    Modifiers(Twice),
}

/// Listens from its own thread until it is dropped.
pub struct Tap {
    heeded: Arc<Heeded>,
    run_loop: RunLoop,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Heeded {
    stops: Mutex<Stops>,
    tolerance: Mutex<Tolerance>,
    /// The modifiers alone that they talk with. 0: they talk with other keys.
    talk: AtomicU64,
    /// What they press for this program itself.
    ours: Mutex<Vec<Stroke>>,
}

impl Heeded {
    fn is_ours(&self, key: &CGEvent) -> bool {
        let code = CGEvent::integer_value_field(Some(key), CGEventField::KeyboardEventKeycode);
        let flags = CGEvent::flags(Some(key)).0 & OF_SHORTCUTS;
        let ours = self.ours.lock().unwrap_or_else(PoisonError::into_inner);
        ours.iter().any(|one| i64::from(one.code) == code && one.flags == flags)
    }
}

struct RunLoop(CFRetained<CFRunLoop>);

// SAFETY: a run loop may be stopped from any thread, and nothing else is done
// with this one.
unsafe impl Send for RunLoop {}

impl Tap {
    /// `brake`: of the hands. It is pulled before anybody hears of it.
    pub fn start(brake: Brake) -> Result<(Tap, UnboundedReceiver<Takeover>), &'static str> {
        let heeded = Arc::new(Heeded::default());
        let (told, takeovers) = unbounded_channel();
        let (started, start) = mpsc::channel();
        let ear = heeded.clone();
        let listen = move || {
            let ears = Ears::new(ear, brake, told);
            let run_loop = ears.open();
            let is_open = run_loop.is_ok();
            let _ = started.send(run_loop);
            if is_open {
                CFRunLoop::run();
                ears.close();
            }
        };
        let thread = thread::Builder::new().name("takeover".into()).spawn(listen);
        let thread = thread.map_err(|_| REFUSED)?;
        let run_loop = start.recv().unwrap_or(Err(REFUSED))?;
        let tap = Tap {
            heeded,
            run_loop,
            thread: Some(thread),
        };
        Ok((tap, takeovers))
    }

    /// Whether there is something now that the user can interrupt, and with what.
    pub fn heed(&self, stops: Stops) {
        *self.heeded.stops.lock().unwrap_or_else(PoisonError::into_inner) = stops;
    }

    pub fn tolerate(&self, tolerance: Tolerance) {
        *self.heeded.tolerance.lock().unwrap_or_else(PoisonError::into_inner) = tolerance;
    }

    /// `modifiers`: what an event says while those are down that they talk with,
    /// when they come alone.
    pub fn talk_with(&self, modifiers: Option<u64>) {
        self.heeded.talk.store(modifiers.unwrap_or_default(), Ordering::Relaxed);
    }

    /// `ours`: what they press for this program itself. It takes nothing over.
    pub fn leave(&self, ours: Vec<Stroke>) {
        *self.heeded.ours.lock().unwrap_or_else(PoisonError::into_inner) = ours;
    }
}

impl Drop for Tap {
    fn drop(&mut self) {
        self.run_loop.0.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// On the thread of the tap.
struct Ears {
    heeded: Arc<Heeded>,
    brake: Brake,
    told: UnboundedSender<Takeover>,
    since: Instant,
    arbiter: RefCell<Arbiter>,
    control: RefCell<ControlTwice>,
    together: RefCell<Together>,
    /// It goes off when those have waited for a moment.
    timer: OnceCell<CFRetained<CFRunLoopTimer>>,
    port: OnceCell<CFRetained<CFMachPort>>,
}

impl Ears {
    fn new(heeded: Arc<Heeded>, brake: Brake, told: UnboundedSender<Takeover>) -> Ears {
        Ears {
            heeded,
            brake,
            told,
            since: Instant::now(),
            arbiter: RefCell::default(),
            control: RefCell::default(),
            together: RefCell::default(),
            timer: OnceCell::new(),
            port: OnceCell::new(),
        }
    }

    fn open(&self) -> Result<RunLoop, &'static str> {
        let (run_loop, is_on) = self.listen().ok_or(REFUSED)?;
        keep(is_on, || self.close())?;
        Ok(run_loop)
    }

    /// And whether macOS has switched it on.
    fn listen(&self) -> Option<(RunLoop, bool)> {
        let mask = HEARD.iter().fold(0, |mask, kind| mask | 1 << kind.0);
        // SAFETY: `self` stays where it is until the run loop of this thread
        // ends, and with it the calls.
        let port = unsafe {
            CGEvent::tap_create(
                CGEventTapLocation::SessionEventTap,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                mask,
                Some(hear),
                std::ptr::from_ref(self).cast_mut().cast(),
            )
        }?;
        let source = CFMachPort::new_run_loop_source(None, Some(&port), 0)?;
        let run_loop = CFRunLoop::current()?;
        // SAFETY: a name of the system, there for as long as the program runs.
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
        self.add_timer(&run_loop)?;
        CGEvent::tap_enable(&port, true);
        let is_on = CGEvent::tap_is_enabled(&port);
        self.port.set(port).ok()?;
        Some((RunLoop(run_loop), is_on))
    }

    /// One for all the times that they wait. Whoever wants it to go off gives it
    /// another date, and only one that repeats can have that again and again.
    fn add_timer(&self, run_loop: &CFRunLoop) -> Option<()> {
        let mut context = CFRunLoopTimerContext {
            version: 0,
            info: std::ptr::from_ref(self).cast_mut().cast(),
            retain: None,
            release: None,
            copyDescription: None,
        };
        // SAFETY: `self` stays where it is until the run loop of this thread
        // ends, and with it the calls. The timer keeps a copy of the rest.
        let timer = unsafe { CFRunLoopTimer::new(None, NEVER, NEVER, 0, 0, Some(waited), &raw mut context) }?;
        // SAFETY: a name of the system, there for as long as the program runs.
        run_loop.add_timer(Some(&timer), unsafe { kCFRunLoopCommonModes });
        self.timer.set(timer).ok()
    }

    fn close(&self) {
        if let Some(timer) = self.timer.get() {
            timer.invalidate();
        }
        if let Some(port) = self.port.get() {
            CGEvent::tap_enable(port, false);
            port.invalidate();
        }
    }

    fn hear(&self, kind: CGEventType, event: &CGEvent) {
        if matches!(
            kind,
            CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput
        ) {
            // The Mac gives up on a tap that was slow once.
            if let Some(port) = self.port.get() {
                CGEvent::tap_enable(port, true);
            }
            return;
        }
        let touch = match touch(kind, event) {
            None => return,
            Some(Touch::Key) if self.heeded.is_ours(event) => Touch::Ours,
            Some(touch) => touch,
        };
        let at = self.since.elapsed().as_secs_f64();
        let stops = *self.heeded.stops.lock().unwrap_or_else(PoisonError::into_inner);
        let tolerance = *self.heeded.tolerance.lock().unwrap_or_else(PoisonError::into_inner);
        let verdict = self
            .arbiter
            .borrow_mut()
            .observe(touch, at, stops.counts(touch), tolerance);
        if verdict != Verdict::Nothing {
            self.brake.pull();
        }
        let escape = (touch == Touch::Escape).then_some(Takeover::Escape);
        let takeover = match verdict {
            Verdict::Nothing => None,
            Verdict::Interrupt => Some(Takeover::Interrupt),
            Verdict::StopAll => Some(Takeover::StopAll),
        };
        let control = self.control.borrow_mut().observe(touch, at).map(Takeover::Control);
        let modifiers = self.modifiers(touch).iter().copied().map(Takeover::Modifiers);
        for told in escape.into_iter().chain(takeover).chain(control).chain(modifiers) {
            let _ = self.told.send(told);
        }
    }

    /// What comes of those that they talk with.
    fn modifiers(&self, touch: Touch) -> &'static [Twice] {
        let mut together = self.together.borrow_mut();
        let waited = together.waits();
        let comes = together.observe(touch, self.heeded.talk.load(Ordering::Relaxed));
        if !waited
            && together.waits()
            && let Some(timer) = self.timer.get()
        {
            timer.set_next_fire_date(CFAbsoluteTimeGetCurrent() + A_MOMENT);
        }
        comes
    }

    fn waited(&self) {
        if let Some(comes) = self.together.borrow_mut().waited() {
            let _ = self.told.send(Takeover::Modifiers(comes));
        }
    }
}

/// macOS may give a tap that stays off whoever enables it, and no error: seen
/// with a permission that was from another signature of the app. It hears nothing.
fn keep(is_on: bool, close: impl FnOnce()) -> Result<(), &'static str> {
    if is_on {
        return Ok(());
    }
    close();
    Err(SWITCHED_OFF)
}

/// `None`: ours, or nothing that counts.
fn touch(kind: CGEventType, event: &CGEvent) -> Option<Touch> {
    let event = Some(event);
    let field = |field| CGEvent::integer_value_field(event, field);
    if field(CGEventField::EventSourceUserData) == EVENT_TAG {
        return None;
    }
    match kind {
        CGEventType::KeyDown => match field(CGEventField::KeyboardEventKeycode) {
            // For as long as it is held, it is pressed once.
            ESCAPE => (field(CGEventField::KeyboardEventAutorepeat) == 0).then_some(Touch::Escape),
            _ => Some(Touch::Key),
        },
        CGEventType::FlagsChanged => Some(Touch::Modifiers(CGEvent::flags(event).0 & MODIFIERS)),
        CGEventType::MouseMoved => {
            let at = CGEvent::location(event);
            Some(Touch::Motion(Point::new(at.x, at.y)))
        }
        kind if HEARD.contains(&kind) => Some(Touch::Mouse),
        _ => None,
    }
}

unsafe extern "C-unwind" fn hear(
    _: CGEventTapProxy,
    kind: CGEventType,
    event: NonNull<CGEvent>,
    ears: *mut c_void,
) -> *mut CGEvent {
    // SAFETY: the tap was opened with it, and it outlives the run loop that
    // makes these calls.
    let ears = unsafe { &*ears.cast::<Ears>() };
    // SAFETY: the event is there for as long as this call.
    ears.hear(kind, unsafe { event.as_ref() });
    event.as_ptr()
}

unsafe extern "C-unwind" fn waited(_: *mut CFRunLoopTimer, ears: *mut c_void) {
    // SAFETY: the timer was made with it, and it outlives the run loop that
    // makes these calls.
    let ears = unsafe { &*ears.cast::<Ears>() };
    ears.waited();
}

#[cfg(test)]
mod tests {
    use objc2_core_foundation::{CGPoint, kCFRunLoopDefaultMode};
    use objc2_core_graphics::CGMouseButton;

    use super::*;

    fn key(code: u16) -> CFRetained<CGEvent> {
        CGEvent::new_keyboard_event(None, code, true).unwrap()
    }

    fn mouse(kind: CGEventType) -> CFRetained<CGEvent> {
        let at = CGPoint { x: 10.0, y: 20.0 };
        CGEvent::new_mouse_event(None, kind, at, CGMouseButton::Left).unwrap()
    }

    #[test]
    fn a_tap_that_stays_off_is_closed_and_the_user_hears_what_to_do() {
        let mut is_closed = false;
        assert_eq!(keep(true, || is_closed = true), Ok(()));
        assert!(!is_closed);
        let why = keep(false, || is_closed = true).unwrap_err();
        assert!(is_closed);
        assert!(why.contains("Privacy & Security > Input Monitoring"), "{why}");
    }

    #[test]
    fn an_event_is_reduced_to_what_counts() {
        assert_eq!(touch(CGEventType::KeyDown, &key(53)), Some(Touch::Escape));
        assert_eq!(touch(CGEventType::KeyDown, &key(0)), Some(Touch::Key));
        let (press, moved) = (CGEventType::LeftMouseDown, CGEventType::MouseMoved);
        assert_eq!(touch(press, &mouse(press)), Some(Touch::Mouse));
        assert_eq!(touch(moved, &mouse(moved)), Some(Touch::Motion(Point::new(10.0, 20.0))));
        assert_eq!(touch(CGEventType::KeyUp, &key(0)), None);
        let shift = key(56);
        // As a keyboard remapper sends it: the left one, and not coalesced.
        CGEvent::set_flags(Some(&shift), CGEventFlags(CGEventFlags::MaskShift.0 | 0x102));
        let held = Touch::Modifiers(CGEventFlags::MaskShift.0);
        assert_eq!(touch(CGEventType::FlagsChanged, &shift), Some(held));
    }

    #[test]
    fn esc_that_is_held_is_pressed_once() {
        let repeated = |code: u16| {
            let again = key(code);
            CGEvent::set_integer_value_field(Some(&again), CGEventField::KeyboardEventAutorepeat, 1);
            touch(CGEventType::KeyDown, &again)
        };
        assert_eq!((repeated(53), repeated(0)), (None, Some(Touch::Key)));
    }

    #[test]
    fn ours_are_nobodys_hand() {
        let ours = key(53);
        CGEvent::set_integer_value_field(Some(&ours), CGEventField::EventSourceUserData, EVENT_TAG);
        assert_eq!(touch(CGEventType::KeyDown, &ours), None);
    }

    #[test]
    fn the_hands_have_stopped_when_the_session_hears_of_it() {
        let (told, mut takeovers) = unbounded_channel();
        let brake = Brake::default();
        let ears = Ears::new(Arc::default(), brake.clone(), told);
        let ticket = brake.ticket();
        ears.hear(CGEventType::KeyDown, &key(0));
        assert!(ticket.holds() && takeovers.try_recv().is_err(), "nothing to interrupt");
        ears.hear(CGEventType::KeyDown, &key(53));
        assert_eq!(takeovers.try_recv(), Ok(Takeover::Escape));
        assert!(ticket.holds());
        *ears.heeded.stops.lock().unwrap() = Stops::All;
        ears.hear(CGEventType::KeyDown, &key(0));
        assert_eq!(takeovers.try_recv(), Ok(Takeover::Interrupt));
        assert!(!ticket.holds());
        let ticket = brake.ticket();
        ears.hear(CGEventType::KeyDown, &key(53));
        assert_eq!(
            [takeovers.try_recv(), takeovers.try_recv()],
            [Ok(Takeover::Escape), Ok(Takeover::StopAll)]
        );
        assert!(!ticket.holds());

        *ears.heeded.stops.lock().unwrap() = Stops::Nothing;
        let ticket = brake.ticket();
        let control = key(59);
        for flags in [CGEventFlags::MaskControl, CGEventFlags(0), CGEventFlags::MaskControl] {
            CGEvent::set_flags(Some(&control), flags);
            ears.hear(CGEventType::FlagsChanged, &control);
        }
        assert_eq!(takeovers.try_recv(), Ok(Takeover::Control(Twice::Down)));
        assert!(ticket.holds());
    }

    /// With their own keys for it, as with Control twice.
    #[test]
    fn whoever_mutes_it_while_it_works_stops_nothing() {
        const M: u16 = 46;
        let (told, mut takeovers) = unbounded_channel();
        let brake = Brake::default();
        let ears = Ears::new(Arc::default(), brake.clone(), told);
        *ears.heeded.stops.lock().unwrap() = Stops::All;
        let option = CGEventFlags::MaskAlternate;
        let press = |code: u16, flags: u64| {
            let pressed = key(code);
            CGEvent::set_flags(Some(&pressed), CGEventFlags(flags));
            ears.hear(CGEventType::KeyDown, &pressed);
        };
        let ticket = brake.ticket();
        *ears.heeded.ours.lock().unwrap() = vec![Stroke {
            code: M,
            flags: option.0,
        }];
        let modifier = key(58);
        for flags in [option, CGEventFlags(0)] {
            CGEvent::set_flags(Some(&modifier), flags);
            ears.hear(CGEventType::FlagsChanged, &modifier);
        }
        // As a keyboard sends it: the left one, with Caps Lock on.
        press(M, option.0 | CGEventFlags::MaskAlphaShift.0 | 0x120);
        assert!(ticket.holds() && takeovers.try_recv().is_err());
        for (code, flags) in [(M, 0), (M, option.0 | CGEventFlags::MaskShift.0), (M + 1, option.0)] {
            let ticket = brake.ticket();
            press(code, flags);
            assert!(!ticket.holds(), "{code} with {flags:x} is for the app in front");
            assert_eq!(takeovers.try_recv(), Ok(Takeover::Interrupt));
        }
    }

    #[test]
    fn modifiers_alone_are_told_of_once_they_have_been_down_for_a_moment() {
        let (told, mut takeovers) = unbounded_channel();
        let ears = Ears::new(Arc::default(), Brake::default(), told);
        ears.add_timer(&CFRunLoop::current().unwrap()).unwrap();
        let both = CGEventFlags(CGEventFlags::MaskAlternate.0 | CGEventFlags::MaskCommand.0);
        ears.heeded.talk.store(both.0, Ordering::Relaxed);
        let hold = |flags: CGEventFlags| {
            let modifier = key(55);
            CGEvent::set_flags(Some(&modifier), flags);
            ears.hear(CGEventType::FlagsChanged, &modifier);
        };
        for _ in 0..2 {
            hold(both);
            assert!(takeovers.try_recv().is_err(), "a shortcut may begin like that");
            let told = (0..100).find_map(|_| {
                // SAFETY: a name of the system, there for as long as the program
                // runs.
                CFRunLoop::run_in_mode(unsafe { kCFRunLoopDefaultMode }, A_MOMENT / 3.0, false);
                takeovers.try_recv().ok()
            });
            assert_eq!(told, Some(Takeover::Modifiers(Twice::Down)));
            hold(CGEventFlags(0));
            assert_eq!(takeovers.try_recv(), Ok(Takeover::Modifiers(Twice::Up)));
        }
        ears.close();
    }
}

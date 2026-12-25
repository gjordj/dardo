//! The hands of Drive mode: what they look at before and while they post
//! something, and what they hold. What only Windows can say or do is a
//! [`Desktop`], so a test can be one.

use dardo_console::backend::Input;
use dardo_console::plan::{Held, PlannedEvent};
use dardo_console::privacy::TargetBinding;
use dardo_protocol::Mode;

use super::drive::{HeldLayout, drive};
use super::guard::{
    has_moved, held_vks, keep_out_of_our_terminal, keep_within_reach, modifier_guard, require_on_target,
};
use super::records::{Record, VirtualScreen, let_go_records, release_records};
use super::typing::TypingWatch;

/// The mouse, the keyboard and the windows of a computer, one call each. A window
/// and a keyboard layout are known by their numbers.
pub trait Desktop {
    /// Whoever holds that key.
    fn is_down(&self, vk: u16) -> bool;
    /// The window in front.
    fn front(&self) -> isize;
    /// The window, or a part of it, is that of the terminal that this program runs in.
    fn is_our_terminal(&self, window: isize) -> bool;
    fn pointer(&self) -> (f64, f64);
    fn window_at(&self, x: f64, y: f64) -> isize;
    fn is_of(&self, window: isize, target: TargetBinding) -> bool;
    /// The program of the window, when it runs as administrator and this one does
    /// not.
    fn above_us(&self, window: isize) -> Option<String>;
    fn screen(&self) -> VirtualScreen;
    /// The keyboard layout of a window.
    fn layout(&self, window: isize) -> isize;
    /// The key for a character on a layout, as `VkKeyScanExW` says it.
    fn key_for(&self, c: char, layout: isize) -> Option<i16>;
    /// How often the user pressed or scrolled something so far. `u64::MAX`:
    /// nobody sees that any more.
    fn user_input(&self) -> u64;
    /// Returns how many of them Windows took.
    fn send(&self, records: &[Record]) -> usize;
    fn sleep(&self, ms: u64);
}

#[derive(Default)]
pub struct Hands<D> {
    desktop: D,
    /// What the agent holds down: no modifier of the user, and let go of at the
    /// end.
    held: Held,
    /// The layout that these keys went down with.
    layout: HeldLayout<isize>,
}

impl<D: Desktop> Hands<D> {
    pub fn new(desktop: D) -> Hands<D> {
        Hands {
            desktop,
            held: Held::default(),
            layout: HeldLayout::default(),
        }
    }

    /// `target`: Private mode, and the pointer and the keys stay on that app.
    fn drive(&mut self, events: &[PlannedEvent], target: Option<TargetBinding>) -> Result<(), String> {
        let desktop = &self.desktop;
        let modifiers = |held: &Held| modifier_guard(&|vk| desktop.is_down(vk), &held_vks(held));
        modifiers(&self.held)?;
        let (in_front, pointer) = (desktop.front(), desktop.pointer());
        let is_ours = |x, y| desktop.is_our_terminal(desktop.window_at(x, y));
        keep_out_of_our_terminal(events, &self.held, desktop.is_our_terminal(in_front), pointer, &is_ours)?;
        let above = |x, y| desktop.above_us(desktop.window_at(x, y));
        keep_within_reach(events, pointer, &|| desktop.above_us(in_front), &above)?;
        if let Some(target) = target {
            let is_there = |x, y| desktop.is_of(desktop.window_at(x, y), target);
            let has_the_keys = desktop.is_of(in_front, target);
            require_on_target(events, pointer, &is_there, has_the_keys)?;
        }
        let layout = self.layout.for_batch(desktop.layout(in_front));
        // Looked at again before each character after the first: Esc, somebody who
        // takes over, a modifier that is held or another window in front end the
        // line within one pause.
        let (user_input, front) = (|| desktop.user_input(), || desktop.front());
        let takes_keys =
            |window| !desktop.is_our_terminal(window) && target.is_none_or(|target| desktop.is_of(window, target));
        let mut watch = TypingWatch::new(&user_input, &modifiers, &front, &takes_keys);
        let driven = drive(
            events,
            desktop.screen(),
            &|c| desktop.key_for(c, layout),
            &mut self.held,
            &mut |records| desktop.send(records),
            &mut |ms| desktop.sleep(ms),
            &mut |ms, held| {
                desktop.sleep(ms);
                watch.check(held)
            },
        );
        self.layout.after_batch(&self.held, layout);
        driven?;
        has_moved(events, desktop.pointer(), &above)
    }

    fn release_with(&mut self, records_for: Records) -> Result<Vec<String>, String> {
        if self.held.is_empty() {
            return Ok(vec![]);
        }
        let (desktop, names) = (&self.desktop, self.held.names());
        let layout = self.layout.for_release(desktop.layout(desktop.front()));
        let records = records_for(&self.held, desktop.screen(), &|c| desktop.key_for(c, layout));
        // Forgotten either way: to try a blocked release again would only repeat it.
        self.held.clear();
        if desktop.send(&records) < records.len() {
            return Err(format!("input: Windows blocked releasing {}", names.join(", ")));
        }
        Ok(names)
    }
}

type Records = fn(&Held, VirtualScreen, &dyn Fn(char) -> Option<i16>) -> Vec<Record>;

impl<D: Desktop> Input for Hands<D> {
    fn post(&mut self, events: &[PlannedEvent], mode: Mode, target: Option<TargetBinding>) -> Result<(), String> {
        match mode {
            Mode::Drive => self.drive(events, target),
            _ => Err("bad_command: these are the hands of Drive mode".into()),
        }
    }

    fn held(&self) -> Vec<String> {
        self.held.names()
    }

    fn release_all(&mut self) -> Result<Vec<String>, String> {
        self.release_with(release_records)
    }

    fn let_go(&mut self) -> Result<Vec<String>, String> {
        self.release_with(let_go_records)
    }
}

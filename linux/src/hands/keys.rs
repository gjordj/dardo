//! The keys that go down and up for a symbol, and the ones that Dardo lends to
//! what the user's keyboard has no key for.

use std::collections::VecDeque;
use std::mem;
use std::time::Duration;

use dardo_protocol::NotDone;

use super::Server;
use super::keyboard::{Keyboard, Stroke};

/// Until then an app may still have to look up what a key types.
const IS_READ: Duration = Duration::from_millis(50);

#[derive(Default)]
pub struct Keys {
    keyboard: Keyboard,
    /// What is down, by the symbol it went down for: it goes up as it went
    /// down, whatever the keyboard is by then.
    down: Vec<(u32, Stroke)>,
    /// Keys that type nothing. `None`: nobody has needed one.
    free: Option<Vec<u8>>,
    /// Those that type something now, the oldest first.
    lent: VecDeque<u8>,
    /// Of these, the ones that somebody may still have to look up.
    fresh: Vec<u8>,
}

impl Keys {
    /// The keyboard as it is now.
    pub fn read(&mut self, server: &mut impl Server) -> Result<(), String> {
        self.keyboard = server.keyboard()?;
        Ok(())
    }

    pub fn is_down(&self, key: u8) -> bool {
        self.down
            .iter()
            .any(|(_, stroke)| stroke.key == key || stroke.shift == Some(key))
    }

    pub fn press(&mut self, symbol: u32, server: &mut impl Server) -> Result<(), String> {
        let mut stroke = match self.keyboard.strokes(symbol).first() {
            Some(stroke) => *stroke,
            None => self.lend(symbol, server)?,
        };
        // Shift goes up with the one it went down for.
        stroke.shift = stroke.shift.filter(|shift| !self.is_down(*shift));
        self.down.push((symbol, stroke));
        if self.lent.contains(&stroke.key) {
            self.fresh.push(stroke.key);
        }
        if let Some(shift) = stroke.shift {
            server.key(shift, true)?;
        }
        server.key(stroke.key, true)
    }

    /// What Dardo does not hold stays as it is.
    pub fn let_up(&mut self, symbol: u32, server: &mut impl Server) -> Result<(), String> {
        let Some(at) = self.down.iter().rposition(|(held, _)| *held == symbol) else {
            return Ok(());
        };
        let (_, Stroke { key, shift }) = self.down.remove(at);
        server.key(key, false)?;
        shift.map_or(Ok(()), |shift| server.key(shift, false))
    }

    pub fn let_up_all(&mut self, server: &mut impl Server) -> Result<(), String> {
        while let Some((symbol, _)) = self.down.last() {
            self.let_up(*symbol, server)?;
        }
        Ok(())
    }

    fn lend(&mut self, symbol: u32, server: &mut impl Server) -> Result<Stroke, String> {
        let free = match &mut self.free {
            Some(free) => free,
            none => none.insert(server.free_keys()?),
        };
        let key = match free.pop() {
            Some(key) => key,
            None => self.take_back(server)?,
        };
        server.set_key(key, symbol)?;
        self.keyboard.set(key, symbol);
        self.lent.push_back(key);
        Ok(Stroke { key, shift: None })
    }

    /// The oldest one that nobody has to look up any more.
    fn take_back(&mut self, server: &mut impl Server) -> Result<u8, String> {
        if self.lent.iter().all(|key| self.fresh.contains(key)) {
            server.rest(IS_READ)?;
            self.fresh.clear();
        }
        let can_go = |key: &u8| !self.fresh.contains(key) && !self.is_down(*key);
        let at = self.lent.iter().position(can_go);
        at.and_then(|at| self.lent.remove(at))
            .ok_or_else(|| NotDone::BadCommand.saying("the keyboard has no key left for this character"))
    }

    /// The keyboard is again as the user had it. Only when nothing is down.
    pub fn give_back(&mut self, server: &mut impl Server) -> Result<(), String> {
        if self.lent.is_empty() {
            return Ok(());
        }
        server.rest(IS_READ)?;
        for key in mem::take(self).lent {
            server.set_key(key, 0)?;
        }
        server.rest(Duration::ZERO)
    }
}

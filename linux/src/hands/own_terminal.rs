//! The windows, and the one that Dardo itself runs in: what is typed there
//! would answer Dardo's own questions, so nothing of the agent goes to it.

use dardo_console::privacy::TargetBinding;

/// A pixel of all the screens together.
pub type Place = (i16, i16);

/// What X11 and Linux tell of the windows. A window is meant with its frame,
/// and 0 is none.
pub trait Owners {
    /// The one that gets a click there.
    fn window_at(&mut self, place: Place) -> Result<u32, String>;
    /// The one that gets the keys.
    fn window_in_front(&mut self) -> Result<u32, String>;
    /// Whose it is, if it says so.
    fn owner(&mut self, window: u32) -> Option<TargetBinding>;
    fn has_a_window(&mut self, pid: u32) -> bool;
    /// Shells and the like can run in it. Also when nobody can tell.
    fn may_be_a_terminal(&mut self, window: u32) -> bool;
    /// The programs above Dardo, the nearest first. `None`: it runs in no
    /// terminal.
    fn started_by(&mut self) -> Option<Vec<u32>>;
    /// The window that the environment says Dardo runs in. It can be an old
    /// one, above all in tmux.
    fn named(&mut self) -> Option<u32>;
}

/// The terminal that Dardo runs in.
#[derive(Debug, Default)]
pub struct OwnTerminal {
    /// All windows of this program: nobody tells which of them it is.
    program: Option<u32>,
    windows: Vec<u32>,
}

impl OwnTerminal {
    /// Asked as Dardo starts, while the user is still where they typed that.
    pub fn find(owners: &mut impl Owners) -> Result<OwnTerminal, String> {
        let Some(above) = owners.started_by() else {
            return Ok(OwnTerminal::default());
        };
        // The panel that opened the terminal is above Dardo, too.
        let program = above.into_iter().find(|pid| owners.has_a_window(*pid));
        let mut windows: Vec<u32> = owners.named().into_iter().collect();
        if program.is_none() {
            // Nobody tells, as with tmux in between: it is the one in front.
            windows.push(owners.window_in_front()?);
        }
        windows.retain(|window| *window != 0 && owners.may_be_a_terminal(*window));
        Ok(OwnTerminal { program, windows })
    }

    pub fn is(&self, window: u32, owners: &mut impl Owners) -> bool {
        let owner = owners.owner(window).map(|owner| owner.pid);
        self.windows.contains(&window) || (owner.is_some() && owner == self.program)
    }
}

/// Which of the windows it is, by the programs above Dardo, the nearest first:
/// of the nearest one that has any, the window that the environment names, else
/// the topmost. `windows`: each one and its program, the topmost first. `None`:
/// nobody can say, as with tmux in between.
pub fn window_of_the_terminal(windows: &[(u32, u32)], above: &[u32], named: Option<u32>) -> Option<u32> {
    let of = |program: &u32| -> Vec<u32> {
        let own = windows.iter().filter(|(_, owner)| owner == program);
        own.map(|(window, _)| *window).collect()
    };
    let own = above.iter().map(of).find(|own| !own.is_empty())?;
    named.filter(|named| own.contains(named)).or(own.first().copied())
}

/// Whether the program that has the keys is the terminal that Dardo runs in.
/// `above`: the programs above Dardo. `None`: it can be. An editor with a terminal
/// in it shows none itself, and with tmux in between no terminal is above Dardo.
pub fn is_the_terminal(program: u32, above: &[u32], may_be_a_terminal: bool) -> Option<bool> {
    let is_above = above.contains(&program);
    (is_above == may_be_a_terminal).then_some(is_above)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_of_the_terminal_is_known_after_they_have_gone_to_another() {
        let [shell, terminal, panel, browser] = [40, 30, 20, 10];
        let above = [shell, terminal, panel];
        let windows = [(1, browser), (2, terminal), (3, terminal), (4, panel)];
        for (named, window) in [
            (None, 2),
            (Some(3), 3),
            // Of where tmux or the desktop was started.
            (Some(1), 2),
            (Some(9), 2),
        ] {
            assert_eq!(
                window_of_the_terminal(&windows, &above, named),
                Some(window),
                "{named:?}"
            );
        }
        assert_eq!(
            window_of_the_terminal(&windows, &[shell], Some(3)),
            None,
            "tmux is above it"
        );
        assert_eq!(window_of_the_terminal(&[], &above, Some(3)), None);
    }

    #[test]
    fn the_program_with_the_keys_is_the_terminal_or_not_or_nobody_can_say() {
        let [shell, terminal, desktop, browser, other] = [40, 30, 20, 10, 5];
        let above = [shell, terminal, desktop];
        assert_eq!(is_the_terminal(terminal, &above, true), Some(true));
        assert_eq!(is_the_terminal(browser, &above, false), Some(false));
        assert_eq!(is_the_terminal(other, &above, true), None, "tmux can be in it");
        assert_eq!(is_the_terminal(desktop, &above, false), None, "it opened the terminal");
    }
}

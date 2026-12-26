//! What a session is opened with. Some of it can change while the session goes on.

use dardo_protocol::brain::{Capture, Platform, SessionCreate};
use dardo_protocol::{CAPABILITIES, Mode};

use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Where it works: with the user's mouse, or behind their windows.
    pub mode: Mode,
    /// It may use the user's mouse and keyboard.
    pub drive: bool,
    /// The only app it sees and works in. `None`: the whole screen.
    pub only_app: Option<String>,
    /// Nothing is sent, deleted or closed before the user says yes.
    pub ask_first: bool,
    /// What they say is done at once, though they may go on.
    pub ultra_fast: bool,
    /// What they asked for it does without a question: to send a message, to pay,
    /// to type a password that they gave.
    pub sends: bool,
    pub pays: bool,
    pub signs_in: bool,
    /// They want to see how much of their plan with Claude is used.
    pub limits: bool,
    /// The model finds its drawings in the pictures.
    pub drawings_seen: bool,
}

impl Plan {
    pub fn of(settings: &Settings) -> Plan {
        // The settings show no switch to pay or to type passwords then, and money goes
        // nowhere because of one that they do not see.
        let asks = settings.ask_first;
        Plan {
            mode: settings.mode,
            drive: settings.drive,
            only_app: settings.only_app.clone(),
            ask_first: asks,
            ultra_fast: settings.ultra_fast,
            sends: settings.sends,
            pays: settings.pays && !asks,
            signs_in: settings.signs_in && !asks,
            limits: settings.shows_limits,
            // Nothing of Dardo is in the pictures of one app.
            drawings_seen: settings.drawings_seen && settings.only_app.is_none(),
        }
    }

    /// The same, but it only says what it would do.
    pub fn rehearsed(self) -> Plan {
        Plan {
            mode: Mode::DryRun,
            ..self
        }
    }

    /// Whether a session with this one can go on with the other: only where it
    /// works and what it waits for may be different. Else it takes another session.
    pub fn can_become(&self, other: &Plan) -> bool {
        let changed = Plan {
            mode: other.mode,
            ask_first: other.ask_first,
            ultra_fast: other.ultra_fast,
            sends: other.sends,
            pays: other.pays,
            signs_in: other.signs_in,
            limits: other.limits,
            ..self.clone()
        };
        changed == *other && !self.mode.posts_nothing() && !other.mode.posts_nothing()
    }

    pub fn greeting(&self) -> SessionCreate {
        let modes = match self.mode {
            Mode::DryRun => vec![Mode::DryRun],
            _ => vec![Mode::DryRun, Mode::Background, Mode::Drive],
        };
        let mut can = CAPABILITIES.to_vec();
        can.extend([
            "ax.at",
            "ax.focus",
            "ax.app",
            "ax.kept",
            "ax.menus",
            "ax.watch",
            "cancel",
            "countdown",
            "orders",
            "payments",
            "tokens",
            "draw",
        ]);
        can.extend(self.drawings_seen.then_some("draw.visible"));
        SessionCreate {
            client: Some("Dardo.app".into()),
            modes,
            mode: self.mode,
            target_app: self.only_app.clone(),
            capabilities: Some(can.into_iter().map(String::from).collect()),
            drive_consent: Some(self.drive),
            capture: Some(match self.only_app {
                Some(_) => Capture::App,
                None => Capture::Screen,
            }),
            confirmations: Some(self.ask_first),
            platform: Some(Platform::Macos),
            app_notes: None,
            ultra_fast: Some(self.ultra_fast),
            sends: Some(self.sends),
            pays: Some(self.pays),
            signs_in: Some(self.signs_in),
            limits: Some(self.limits),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brain_hears_what_the_user_chose() {
        let settings = Settings {
            mode: Mode::Drive,
            drive: true,
            only_app: Some("Notes".into()),
            ask_first: true,
            ultra_fast: true,
            ..Settings::default()
        };
        let greeting = Plan::of(&settings).greeting();
        assert_eq!(
            (greeting.modes, greeting.mode),
            (vec![Mode::DryRun, Mode::Background, Mode::Drive], Mode::Drive)
        );
        assert_eq!(
            (greeting.drive_consent, greeting.confirmations, greeting.ultra_fast),
            (Some(true), Some(true), Some(true))
        );
        assert_eq!(
            (greeting.target_app, greeting.capture),
            (Some("Notes".into()), Some(Capture::App))
        );
        let can = greeting.capabilities.unwrap();
        for what in ["cancel", "orders", "payments", "tokens"] {
            assert!(can.contains(&what.to_owned()), "{what}");
        }
    }

    #[test]
    fn who_is_asked_before_is_also_asked_for_money_and_passwords() {
        for (ask_first, alone) in [(false, true), (true, false)] {
            let settings = Settings {
                ask_first,
                sends: false,
                pays: true,
                signs_in: true,
                ..Settings::default()
            };
            let greeting = Plan::of(&settings).greeting();
            assert_eq!(
                (greeting.sends, greeting.pays, greeting.signs_in),
                (Some(false), Some(alone), Some(alone))
            );
        }
        let greeting = Plan::of(&Settings::default()).greeting();
        assert_eq!(
            (greeting.sends, greeting.pays, greeting.signs_in),
            (Some(true), Some(false), Some(false)),
            "as from the start"
        );
    }

    #[test]
    fn it_sees_its_drawings_only_on_the_whole_screen() {
        let can = |change: &dyn Fn(&mut Settings)| {
            let mut settings = Settings::default();
            change(&mut settings);
            let can = Plan::of(&settings).greeting().capabilities.unwrap();
            can.into_iter()
                .filter(|name| name.starts_with("draw"))
                .collect::<Vec<_>>()
        };
        assert_eq!(can(&|_| {}), ["draw", "draw.visible"]);
        assert_eq!(can(&|settings| settings.drawings_seen = false), ["draw"]);
        assert_eq!(can(&|settings| settings.only_app = Some("Notes".into())), ["draw"]);
    }

    #[test]
    fn a_rehearsal_is_the_same_without_acting() {
        let plan = Plan::of(&Settings::default());
        let rehearsed = plan.clone().rehearsed();
        assert_eq!(rehearsed.greeting().modes, [Mode::DryRun]);
        assert_eq!(
            Plan {
                mode: plan.mode,
                ..rehearsed
            },
            plan
        );
    }
}

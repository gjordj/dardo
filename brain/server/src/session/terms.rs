//! What the app asked for when it connected, and what it may have.

use std::cell::Cell;
use std::collections::HashSet;
use std::mem::replace;

use dardo_gate::{Asks, May};
use dardo_kernel::{Config, Platform};
use dardo_protocol::Mode;
use dardo_protocol::brain::{Capture, SessionCreate, SessionUpdate};
use dardo_text::text::is_printable;
use tokio::sync::watch;

use super::reported::Reported;

const MAX_APP_NAME: usize = 256;

pub struct Terms {
    /// The app of this same program: what it asks for is what the user set
    /// in it. One from outside can only make the settings stricter.
    pub ours: bool,
    pub platform: Platform,
    /// The only app that input goes to.
    pub target_app: Option<String>,
    /// The frames show that app's windows and nothing else.
    pub private: bool,
    /// The user's notes about an app may go to the model.
    pub app_notes: bool,
    asks: Cell<Asks>,
    /// The settings of the brain want the user to be asked first.
    confirmations: bool,
    ultra_fast: Cell<bool>,
    may: Cell<May>,
    capabilities: HashSet<String>,
    modes: Vec<Mode>,
    drive_allowed: bool,
    mode: Cell<Mode>,
    consent: Cell<bool>,
    /// The user wants to see how much of their plan is used.
    pub limits: watch::Sender<bool>,
}

impl Terms {
    pub fn agree(asked: SessionCreate, ours: bool, config: &Config) -> Result<Terms, String> {
        let target_app = asked.target_app.filter(|app| !app.trim().is_empty());
        if let Some(app) = &target_app
            && !is_app_name(app)
        {
            return Err("invalid target_app".into());
        }
        let shows_app = match asked.capture {
            Some(capture) => capture == Capture::App,
            // An app from before this setting showed only its target.
            None => true,
        };
        let capabilities: HashSet<String> = asked.capabilities.into_iter().flatten().collect();
        let terms = Terms {
            ours,
            platform: asked.platform.unwrap_or_else(Platform::host),
            private: shows_app && target_app.is_some(),
            target_app,
            app_notes: config.app_notes && asked.app_notes != Some(false),
            asks: Cell::new(Asks::First),
            confirmations: config.confirmations,
            ultra_fast: Cell::new(false),
            may: Cell::default(),
            capabilities,
            modes: asked.modes,
            drive_allowed: ours || config.drive_allowed,
            mode: Cell::new(Mode::DryRun),
            consent: Cell::new(false),
            limits: watch::Sender::default(),
        };
        terms.consent(asked.drive_consent == Some(true));
        terms.update(SessionUpdate {
            mode: Some(asked.mode),
            confirmations: Some(asked.confirmations.unwrap_or(config.confirmations)),
            ultra_fast: asked.ultra_fast,
            sends: asked.sends,
            pays: asked.pays,
            signs_in: asked.signs_in,
            limits: asked.limits,
        })?;
        Ok(terms)
    }

    /// The user changed this. What is not there stays as it is.
    pub fn update(&self, changed: SessionUpdate) -> Result<(), String> {
        if let Some(waits) = changed.confirmations {
            // One from outside may want them, and not do without.
            let waits = waits || !self.ours && self.confirmations;
            self.asks.set(match (waits, self.can("countdown")) {
                (true, _) => Asks::First,
                (false, true) => Asks::Announces,
                (false, false) => Asks::Never,
            });
        }
        if let Some(ultra_fast) = changed.ultra_fast {
            self.ultra_fast.set(ultra_fast);
        }
        let may = self.may.get();
        self.may.set(May {
            sends: changed.sends.unwrap_or(may.sends),
            // They have to see it coming, to stop it.
            pays: changed
                .pays
                .map_or(may.pays, |pays| pays && self.ours && self.can("countdown")),
            signs_in: changed.signs_in.map_or(may.signs_in, |signs_in| signs_in && self.ours),
        });
        if let Some(limits) = changed.limits {
            self.limits.send_if_modified(|on| replace(on, limits) != limits);
        }
        changed.mode.map_or(Ok(()), |mode| self.switch(mode))
    }

    /// How the user hears of what they did not ask for.
    pub fn asks(&self) -> Asks {
        match self.asks.get() {
            Asks::Announces if self.is_ultra_fast() => Asks::AtOnce,
            asks => asks,
        }
    }

    /// What the user lets it do without asking them.
    pub fn may(&self) -> May {
        self.may.get()
    }

    /// What the user says is done at once, though they may go on.
    pub fn is_ultra_fast(&self) -> bool {
        self.ultra_fast.get()
    }

    /// The app can do this: `draw`, `ax.query`...
    pub fn can(&self, what: &str) -> bool {
        self.capabilities.contains(what)
    }

    /// With each frame the app sends what accessibility lists of its target.
    pub fn lists_elements(&self) -> bool {
        self.target_app.is_some() && self.can("ax.elements")
    }

    /// The one that input goes to. `None`: nobody knows it.
    pub fn app(&self, reported: &Reported) -> Option<String> {
        self.target_app.clone().or_else(|| reported.front_app())
    }

    pub fn mode(&self) -> Mode {
        self.mode.get()
    }

    pub fn switch(&self, mode: Mode) -> Result<(), String> {
        self.check(mode)?;
        self.mode.set(mode);
        Ok(())
    }

    pub fn check(&self, mode: Mode) -> Result<(), String> {
        if mode != Mode::DryRun && !self.modes.contains(&mode) {
            return Err("mode unavailable on this client".into());
        }
        if mode == Mode::Drive && !self.consent.get() {
            return Err("drive requires explicit app consent".into());
        }
        Ok(())
    }

    /// The user gives the agent the mouse and the keyboard, or takes them
    /// back.
    pub fn consent(&self, given: bool) {
        self.consent.set(given && self.drive_allowed);
    }

    /// Whether a model that replays a script, without looking at the screen,
    /// may act: only where no app the user works in can get its clicks.
    pub fn takes_scripts(&self, mode: Mode) -> bool {
        mode.posts_nothing() || (mode == Mode::Background && self.target_app.is_some())
    }
}

/// It can be the name of an app: it goes to the model and into the record.
pub fn is_app_name(name: &str) -> bool {
    is_printable(name) && name.chars().count() <= MAX_APP_NAME
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn agree(asked: Value, ours: bool, config: &Config) -> Result<Terms, String> {
        let mut all = json!({"mode": "dry-run", "modes": ["dry-run", "background", "drive"]});
        all.as_object_mut().unwrap().extend(asked.as_object().unwrap().clone());
        Terms::agree(serde_json::from_value(all).unwrap(), ours, config)
    }

    fn terms(asked: Value) -> Terms {
        agree(asked, true, &Config::default()).unwrap()
    }

    #[test]
    fn drive_needs_consent_that_counts() {
        let drive = json!({"mode": "drive", "drive_consent": true});
        let allowed = Config {
            drive_allowed: true,
            ..Config::default()
        };
        assert_eq!(terms(drive.clone()).mode(), Mode::Drive);
        assert!(agree(json!({"mode": "drive"}), true, &allowed).is_err());
        assert!(agree(drive.clone(), false, &Config::default()).is_err());
        let terms = agree(drive, false, &allowed).unwrap();
        terms.consent(false);
        assert!(terms.switch(Mode::Drive).is_err());
        assert!(terms.switch(Mode::DryRun).is_ok());
    }

    #[test]
    fn a_mode_the_app_does_not_have_is_refused_but_a_dry_run_never() {
        assert!(agree(json!({"mode": "guide"}), true, &Config::default()).is_err());
        assert!(agree(json!({"modes": []}), true, &Config::default()).is_ok());
    }

    #[test]
    fn an_app_from_outside_only_makes_the_settings_stricter() {
        let config = Config::default();
        let off = json!({"confirmations": false});
        assert_eq!(agree(off.clone(), true, &config).unwrap().asks(), Asks::Never);
        assert_eq!(agree(off, false, &config).unwrap().asks(), Asks::First);
        let unasked = Config {
            confirmations: false,
            app_notes: false,
            ..config
        };
        assert_eq!(agree(json!({}), false, &unasked).unwrap().asks(), Asks::Never);
        let strict = agree(json!({"confirmations": true, "app_notes": true}), false, &unasked).unwrap();
        assert!(strict.asks() == Asks::First && !strict.app_notes);
        assert!(!terms(json!({"app_notes": false})).app_notes);
        assert!(terms(json!({"ultra_fast": true})).is_ultra_fast() && !terms(json!({})).is_ultra_fast());
    }

    /// The three switches: what is not there stays as it is.
    #[test]
    fn the_user_lets_it_send_pay_and_type_a_password() {
        let may = |sends, pays, signs_in| May { sends, pays, signs_in };
        let as_ever = terms(json!({})).may();
        assert_eq!(as_ever, may(true, false, false), "an app from before the switches");
        let all = json!({"sends": false, "pays": true, "signs_in": true, "capabilities": ["countdown"]});
        let terms = terms(all.clone());
        assert_eq!(terms.may(), may(false, true, true));
        for (changed, then) in [
            (json!({"ultra_fast": true}), may(false, true, true)),
            (json!({"pays": false}), may(false, false, true)),
            (json!({"sends": true, "signs_in": false}), may(true, false, false)),
        ] {
            terms.update(serde_json::from_value(changed.clone()).unwrap()).unwrap();
            assert_eq!(terms.may(), then, "{changed}");
        }
        // One from outside only makes them stricter.
        let outside = agree(all, false, &Config::default()).unwrap();
        assert_eq!(outside.may(), may(false, false, false));
        // Nobody could stop it.
        let cannot_count = agree(json!({"pays": true}), true, &Config::default()).unwrap();
        assert!(!cannot_count.may().pays);
    }

    #[test]
    fn who_can_count_down_hears_of_what_nobody_asked_for() {
        for (confirmations, can, ultra_fast, asks) in [
            (false, json!(["countdown"]), false, Asks::Announces),
            (false, json!(["countdown"]), true, Asks::AtOnce),
            (false, json!(["ax.query"]), true, Asks::Never),
            (true, json!(["countdown"]), true, Asks::First),
        ] {
            let asked = json!({"confirmations": confirmations, "ultra_fast": ultra_fast, "capabilities": can});
            assert_eq!(terms(asked.clone()).asks(), asks, "{asked}");
        }
    }

    #[test]
    fn a_target_makes_the_session_private_unless_it_shows_the_screen() {
        for (asked, private) in [
            (json!({}), false),
            (json!({"target_app": "  "}), false),
            (json!({"capture": "app"}), false),
            (json!({"target_app": "Notes"}), true),
            (json!({"target_app": "Notes", "capture": "screen"}), false),
            (json!({"target_app": "Notes", "capture": "app"}), true),
        ] {
            assert_eq!(terms(asked.clone()).private, private, "{asked}");
        }
        for bad in ["a\nb".to_owned(), "x".repeat(257)] {
            assert!(agree(json!({"target_app": bad}), true, &Config::default()).is_err());
        }
    }

    #[test]
    fn a_script_never_reaches_an_app_in_use() {
        let (free, bound) = (terms(json!({})), terms(json!({"target_app": "Fixture"})));
        for (mode, bare, with_target) in [
            (Mode::DryRun, true, true),
            (Mode::Guide, true, true),
            (Mode::Background, false, true),
            (Mode::Drive, false, false),
        ] {
            assert_eq!(
                (free.takes_scripts(mode), bound.takes_scripts(mode)),
                (bare, with_target)
            );
        }
    }

    #[test]
    fn knows_what_the_app_can_do() {
        let terms = terms(json!({"capabilities": ["draw"]}));
        assert!(terms.can("draw") && !terms.can("ax.query"));
    }

    #[test]
    fn an_app_lists_the_elements_of_its_target_only() {
        for (target, can, lists) in [
            ("Notes", "ax.elements", true),
            ("Notes", "ax.query", false),
            ("", "ax.elements", false),
        ] {
            let terms = terms(json!({"target_app": target, "capabilities": [can]}));
            assert_eq!(terms.lists_elements(), lists, "{target} {can}");
        }
    }
}

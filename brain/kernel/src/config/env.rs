//! The environment variables, read once.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::ConfigError;

/// The environment as the brain found it at start.
#[derive(Clone, Default)]
pub struct Env(Arc<HashMap<String, String>>);

impl Env {
    pub fn from_process() -> Env {
        std::env::vars().collect()
    }

    /// The value of a variable that is set and not empty.
    pub fn get(&self, name: &str) -> Option<&str> {
        let mut all = self.iter();
        let found = all.find(|(given, _)| is_same_name(given, name, cfg!(windows)));
        found.map(|(_, value)| value).filter(|value| !value.is_empty())
    }

    /// How long something takes, by a variable with a number of milliseconds.
    /// No time at all when it is not set.
    pub fn milliseconds(&self, name: &str) -> Result<Duration, ConfigError> {
        let Some(raw) = self.get(name) else {
            return Ok(Duration::ZERO);
        };
        let ms = raw.trim().parse::<f64>().ok();
        ms.and_then(|ms| Duration::try_from_secs_f64(ms / 1000.0).ok())
            .ok_or_else(|| ConfigError::new(format!("{name} must be a number of milliseconds, got {raw:?}")))
    }

    /// A variable that says yes or no, if it is set. No other word is taken for
    /// one of them: nothing that keeps the user safe goes off by a slip.
    pub fn yes_or_no(&self, name: &str) -> Result<Option<bool>, ConfigError> {
        let Some(raw) = self.get(name) else {
            return Ok(None);
        };
        match raw.trim().to_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(Some(true)),
            "0" | "false" | "no" | "off" => Ok(Some(false)),
            _ => Err(ConfigError::new(format!("{name} must be yes or no, got {raw:?}"))),
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn home(&self) -> PathBuf {
        // On Windows a HOME comes from a Unix shell and may be somewhere else.
        let names = match cfg!(windows) {
            true => ["USERPROFILE", "HOME"],
            false => ["HOME", "USERPROFILE"],
        };
        let home = names.into_iter().find_map(|name| self.get(name));
        PathBuf::from(home.unwrap_or("."))
    }
}

/// On Windows PATH is called "Path", and whoever asks for either gets it.
pub fn is_same_name(one: &str, other: &str, on_windows: bool) -> bool {
    match on_windows {
        true => one.eq_ignore_ascii_case(other),
        false => one == other,
    }
}

impl FromIterator<(String, String)> for Env {
    fn from_iter<T: IntoIterator<Item = (String, String)>>(vars: T) -> Env {
        Env(Arc::new(vars.into_iter().collect()))
    }
}

/// Names only: the values may be keys.
impl fmt::Debug for Env {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Env({} variables)", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_does_not_tell_large_letters_from_small_ones_in_a_name() {
        for (one, other) in [
            ("Path", "PATH"),
            ("SystemRoot", "SYSTEMROOT"),
            ("https_proxy", "HTTPS_PROXY"),
        ] {
            assert!(
                is_same_name(one, other, true) && !is_same_name(one, other, false),
                "{one}"
            );
        }
        assert!(!is_same_name("PATHEXT", "PATH", true));
        assert!(is_same_name("PATH", "PATH", true) && is_same_name("PATH", "PATH", false));
    }

    #[test]
    fn a_variable_is_found_as_the_system_finds_it() {
        let vars = [("Path", "here"), ("EMPTY", "")].map(|(name, value)| (name.to_owned(), value.to_owned()));
        let env: Env = vars.into_iter().collect();
        assert_eq!(env.get("Path"), Some("here"));
        assert_eq!(env.get("PATH"), cfg!(windows).then_some("here"));
        assert_eq!((env.get("EMPTY"), env.get("ABSENT")), (None, None));
    }

    #[test]
    fn a_variable_may_say_how_long_something_takes() {
        let env: Env = [("A", " 250 "), ("B", "0.5"), ("C", ""), ("D", "soon"), ("E", "-5")]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        assert_eq!(env.milliseconds("A"), Ok(Duration::from_millis(250)));
        assert_eq!(env.milliseconds("B"), Ok(Duration::from_micros(500)));
        for not_set in ["C", "F"] {
            assert_eq!(env.milliseconds(not_set), Ok(Duration::ZERO));
        }
        for (name, value) in [("D", "soon"), ("E", "-5")] {
            let why = format!("{name} must be a number of milliseconds, got {value:?}");
            assert_eq!(env.milliseconds(name), Err(ConfigError::new(why)));
        }
    }
}

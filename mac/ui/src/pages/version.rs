//! What is known of a newer version than the one that runs.

use freefall_app::{Update, View};

/// To go on after the version. Nothing until somebody has looked.
pub fn news(view: &View) -> String {
    match &view.update {
        None => String::new(),
        Some(Update::UpToDate) => "Up to date".into(),
        Some(Update::Coming(release)) => format!("Updating to {}", release.version),
        Some(Update::Out(release)) => format!("{} is out", release.version),
        Some(Update::NoAnswer) => "Could not check for updates".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::samples::{ready, release, with_news};

    #[test]
    fn it_is_the_last_one_until_there_is_a_newer_one() {
        assert_eq!(news(&ready()), "", "nobody has looked yet");
        for (update, says) in [
            (Update::UpToDate, "Up to date"),
            (Update::Coming(release()), "Updating to 9.0.1"),
            (Update::Out(release()), "9.0.1 is out"),
            (Update::NoAnswer, "Could not check for updates"),
        ] {
            assert_eq!(news(&with_news(update)), says);
        }
    }
}

//! The Claude Code of the user, on a screen that is none. On Windows this is what
//! shows that a program is found there, trusted and talked to.

use std::fs;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use dardo_console::testing::KEY;
use dardo_protocol::Mode;
use dardo_windows::WINDOWS;

use crate::home;

#[test]
fn claude_code_of_the_user_does_what_they_ask_for() {
    let home = home(&["done \"One café\""]);
    let (told, end) = home.run(&WINDOWS, Mode::DryRun, &["--fake"]);
    assert_eq!(end, Ok(()), "{told:?}");
    // Nobody named a model, and it said that somebody is signed in.
    assert!(told[0].contains("this uses claude-code:"), "{told:?}");
    assert_eq!(told.last().map(String::as_str), Some("One café"));

    let started = fs::read_to_string(home.claude.with_extension("started")).unwrap();
    assert!(!started.contains(KEY), "{started}");
    let parts: Vec<&str> = started.split('\0').collect();
    let after = |name: &str| parts.iter().position(|part| *part == name).map(|n| parts[n + 1]);
    // An empty one arrives, and so does one of many lines with quotes in it.
    assert_eq!((after("--tools"), after("--setting-sources")), (Some(""), Some("")));
    let told = after("--system-prompt").unwrap();
    assert!(
        told.lines().count() > 20 && told.contains('"') && !told.contains('\r'),
        "{told}"
    );
    is_gone(Path::new(parts[0]));
}

/// It worked in a folder of its own, for as long as it was there.
fn is_gone(folder: &Path) {
    let name = folder.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("dardo-claude-"), "{name}");
    let too_late = Instant::now() + Duration::from_secs(5);
    while folder.exists() {
        assert!(Instant::now() < too_late, "{folder:?} is still there");
        sleep(Duration::from_millis(10));
    }
}

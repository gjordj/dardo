//! A newer version starts, or the old one is back. The shell is a real one,
//! and what opens the app only writes that down.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use freefall_http::testing::StubServer;
use freefall_system::Reopen;
use freefall_update::{Updater, Updates, start};

use crate::world::{World, tiny, version_of};

/// Version 1.0.1 has the place of 1.0.0, which waits, and the program of that
/// one is gone.
fn opened() -> World {
    let world = World::new();
    let home = world.home.path();
    fs::create_dir_all(world.other().parent().unwrap()).unwrap();
    fs::rename(world.app(), world.other()).unwrap();
    tiny("1.0.1").build(world.app().parent().unwrap());
    let note = world.folder().join("installed-1.0.1.json");
    fs::write(&note, r#"{"version":"1.0.1","why":"it did not start"}"#).unwrap();
    let open = home.join("open");
    fs::write(&open, "#!/bin/sh\necho \"$2\" >> \"$0ed\"\n").unwrap();
    fs::set_permissions(&open, fs::Permissions::from_mode(0o700)).unwrap();
    let mut program = Command::new("/usr/bin/true").spawn().unwrap();
    program.wait().unwrap();
    let reopen = Reopen {
        after: program.id(),
        with: open,
    };
    start(&reopen, &world.app(), &note, Duration::from_secs(1)).unwrap();
    world
}

/// How many times something opened the app.
fn times(world: &World) -> usize {
    let opened = fs::read_to_string(world.home.path().join("opened"));
    opened.unwrap_or_default().lines().count()
}

fn until_opened(world: &World, often: usize) {
    let start = Instant::now();
    while times(world) < often {
        assert!(start.elapsed() < Duration::from_secs(20), "{}", times(world));
        sleep(Duration::from_millis(10));
    }
}

/// It starts, but how it goes on nobody knows yet.
fn arrives(world: &World) -> Updater {
    until_opened(world, 1);
    // It takes a moment to start.
    sleep(Duration::from_millis(300));
    let updater = world.updater_of("1.0.1", &StubServer::start([]));
    assert!(updater.arrived().is_some());
    updater
}

/// The old one is, and knows what it does not have to try again.
fn is_back(world: &World) {
    until_opened(world, 2);
    assert_eq!(version_of(&world.app()).as_deref(), Some("1.0.0"));
    let skipped = fs::read_to_string(world.folder().join("skipped.json")).unwrap();
    assert!(skipped.contains("1.0.1"), "{skipped}");
    assert_eq!(world.updater(&StubServer::start([])).arrived(), None);
    for gone in ["failed", "before", "begun-1.0.1.json", "installed-1.0.1.json"] {
        assert!(!world.folder().join(gone).exists(), "{gone}");
    }
}

#[test]
fn a_version_that_settles_stays() {
    let world = opened();
    let updater = arrives(&world);
    // It has put another one in its place already, which did not start yet.
    let other = world.folder().join("installed-1.0.2.json");
    fs::write(&other, "{}").unwrap();
    // Longer than it may take to start.
    sleep(Duration::from_millis(1000));
    updater.settled();
    sleep(Duration::from_millis(1500));
    assert_eq!(times(&world), 1);
    assert_eq!(version_of(&world.app()).as_deref(), Some("1.0.1"));
    assert!(other.exists(), "only the one it waited for");
}

#[test]
fn a_version_that_does_not_start_goes_and_is_not_tried_again() {
    is_back(&opened());
}

#[test]
fn neither_does_one_stay_that_ends_at_once() {
    let world = opened();
    drop(arrives(&world));
    // Not even with a newer one that it has found.
    tiny("1.0.2").build(world.other().parent().unwrap());
    is_back(&world);
}

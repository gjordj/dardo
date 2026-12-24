//! Whoever has never used it is told what to do first, what it waits for, and
//! where it lives.

use dardo_hands::Place;

use super::updating::{pass, words};
use super::*;

const ICON: Point = Point::new(300.0, 24.0);
const SAYS: [&str; 4] = [
    "Say “open Notes”",
    "Say “write a shopping list”",
    "Mute me with Control twice, and twice again",
    "If something fails, say “report this”",
];

type Steps = Option<Vec<(String, bool)>>;

fn steps(world: &World) -> Steps {
    world.scene().first_steps
}

fn all(done: [bool; 4]) -> Steps {
    Some(SAYS.map(String::from).into_iter().zip(done).collect())
}

fn says(world: &World) -> Option<String> {
    world.scene().bubble
}

fn is_welcome(world: &World) -> bool {
    Settings::load(&settings_file(&world.places())).welcomed
}

/// Live hears somebody who has never told it anything.
async fn new_here() -> World {
    let mut world = World::live();
    world.settings.welcomed = false;
    let notes = Place::App("/Applications/Notes.app".into());
    world.mac.workspace.knows("notes", notes);
    world.mac.workspace.opens_in(EDITOR, "Notes");
    world.start();
    world.until(|view| view.doing.is_some()).await;
    settle().await;
    assert_eq!(steps(&world), None, "it does not hear them yet");
    world.speak(&[1]).await;
    lives(&world).await;
    world
}

/// And has no more to do of that.
async fn is_through() -> World {
    let world = new_here().await;
    world.touch(Touch::DismissFirstSteps).await;
    pass(&world, 2).await;
    world
}

async fn mutes(world: &World) {
    world.wish(Wish::Live(false)).await;
    world.wish(Wish::Live(true)).await;
    world.speak(&[1]).await;
    lives(world).await;
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_see_what_to_do_first_until_they_have_done_it() {
    let world = new_here().await;
    pass(&world, 3600).await;
    assert_eq!(steps(&world), all([false; 4]), "it has time");
    assert!(world.line("open \"Notes\"").await);
    assert_eq!(steps(&world), all([true, false, false, false]));
    world.wish(Wish::Live(false)).await;
    assert_eq!(steps(&world), all([true, false, false, false]), "it is still there");
    mutes(&world).await;
    assert_eq!(steps(&world), all([true, false, true, false]));
    world.see().await;
    world.line("type \"milk\"").await;
    assert_eq!(steps(&world), all([true, true, true, false]));
    assert!(world.line("report").await);
    assert_eq!(steps(&world), all([true; 4]));
    assert!(!world.view().seeks_icon, "they look at what it did");
    pass(&world, 20).await;
    assert_eq!((steps(&world), world.view().seeks_icon), (None, true));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn then_it_shows_them_once_where_it_lives() {
    let world = is_through().await;
    assert!(!is_welcome(&world) && world.view().seeks_icon);
    world.wish(Wish::Icon(Some(ICON))).await;
    assert_eq!(world.scene().goes_to, Some(ICON));
    assert_eq!(says(&world).as_deref(), Some("I live up here. Control twice mutes me."));
    assert!(is_welcome(&world) && !world.view().seeks_icon);
    pass(&world, 100).await;
    assert_eq!((steps(&world), world.view().seeks_icon), (None, false));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_goes_there_once_nobody_waits_for_it() {
    let world = new_here().await;
    world.touch(Touch::DismissFirstSteps).await;
    let looks = async || {
        pass(&world, 2).await;
        world.view().seeks_icon
    };
    world.say("say", json!({"text": "It is Tuesday."})).await;
    assert!(!looks().await, "they read it");
    world.task(1, "active", "Open Notes").await;
    assert!(!looks().await && !looks().await, "it has more to do");
    world.task(1, "done", "Open Notes").await;
    world.say("live.activity", json!({"who": "user", "active": true})).await;
    assert!(!looks().await, "they talk");
    world
        .say("live.activity", json!({"who": "user", "active": false}))
        .await;
    assert!(looks().await);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_says_there_is_so() {
    let control = Ok(TalkKey::ControlTwice);
    let theirs = Ok(TalkKey::Keys("option+cmd+k".parse().unwrap()));
    let taken = Err("Another app uses them.".to_owned());
    for (keys, live, says_so) in [
        (theirs, true, "I live up here. ⌥⌘K mutes me."),
        (taken, true, "I live up here."),
        (control, false, "I live up here."),
    ] {
        let world = is_through().await;
        let seen = keys.as_ref().ok().filter(|_| live).map(|keys| keys.keys(names()));
        world.wish(Wish::TalkKeys(keys)).await;
        world.change(move |settings| settings.live = live).await;
        world.wish(Wish::Icon(Some(ICON))).await;
        assert_eq!(says(&world).as_deref(), Some(says_so));
        assert_eq!((world.scene().keys, world.scene().goes_to), (seen, Some(ICON)));
    }
    // They have done it just now.
    let world = new_here().await;
    mutes(&world).await;
    world.touch(Touch::DismissFirstSteps).await;
    pass(&world, 20).await;
    world.wish(Wish::Icon(Some(ICON))).await;
    assert_eq!(says(&world).as_deref(), Some("I live up here."));
}

/// Beside a notch, a menu bar has room for a few.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_cannot_see_its_icon_learns_which_keys_open_its_menu() {
    for (language, says_so) in [
        ("en-GB", "My icon does not show in the menu bar. ⇧⌘Space opens my menu."),
        (
            "es-ES",
            "Mi icono no se ve en la barra de menús. ⇧⌘Espacio abre mi menú.",
        ),
    ] {
        let mut world = World::live();
        world.settings.welcomed = false;
        world.mac.languages.replace(vec![language.into()]);
        let world = world.hears().await;
        world.touch(Touch::DismissFirstSteps).await;
        pass(&world, 2).await;
        world.wish(Wish::Icon(None)).await;
        assert_eq!(says(&world).as_deref(), Some(says_so));
        let names = &texts(world.view().shown_in).keys.names;
        let opens = Keys::Together(Shortcut::open().caps(names));
        assert_eq!((world.scene().keys, world.scene().goes_to), (Some(opens), None));
        assert!(is_welcome(&world), "that is said once");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn the_keys_on_the_list_are_theirs() {
    let third = |world: &World| steps(world).unwrap().remove(2).0;
    let world = new_here().await;
    let theirs = TalkKey::Keys("option+cmd+k".parse().unwrap());
    world.wish(Wish::TalkKeys(Ok(theirs))).await;
    assert_eq!(third(&world), "Mute me with ⌥⌘K, and once again");
    world.wish(Wish::TalkKeys(Err("Another app uses them.".into()))).await;
    assert_eq!((steps(&world).unwrap().len(), third(&world)), (3, SAYS[3].into()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_knows_it_sees_nothing_of_this() {
    let world = World::hearing().await;
    world.task(1, "active", "Open Notes").await;
    world.task(1, "done", "Open Notes").await;
    pass(&world, 20).await;
    assert_eq!((steps(&world), world.view().seeks_icon), (None, false));
}

/// The same, and its speech model is not here yet.
async fn deaf() -> World {
    let mut world = World::live();
    world.settings.welcomed = false;
    world.brains.speech_models.replace(vec![speech_model(EAR, false)]);
    world.start();
    world.until(|view| view.download.is_some()).await;
    settle().await;
    world
}

/// The line over what they can do.
fn waits(world: &World) -> Option<String> {
    let mut steps = steps(world)?;
    (steps.len() > SAYS.len()).then(|| steps.remove(0).0)
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_it_waits_for_is_above_that() {
    let world = deaf().await;
    assert_eq!(waits(&world).as_deref(), Some("Getting ready to hear you, 0%"));
    assert_eq!(says(&world).as_deref(), Some("Dim: I can’t hear you yet"));
    let download = world.brains.download.take().unwrap();
    download.tell(0.624);
    settle().await;
    assert_eq!(waits(&world).as_deref(), Some("Getting ready to hear you, 62%"));

    world.internet(false).await;
    download.end(Err("no server answered".into()));
    settle().await;
    assert_eq!(
        waits(&world).as_deref(),
        Some("No internet. I'll go on when it's back.")
    );
    sleep(Duration::from_secs(11)).await;
    world.internet(true).await;
    let download = world.brains.download.take().unwrap();
    download.tell(0.63);
    settle().await;
    assert_eq!(
        waits(&world).as_deref(),
        Some("Getting ready to hear you, 63%"),
        "it is back"
    );
    world.brains.speech_models.replace(vec![speech_model(EAR, true)]);
    download.end(Ok(()));
    settle().await;
    world.speak(&[1]).await;
    lives(&world).await;
    assert_eq!(steps(&world), all([false; 4]));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_waits_with_that_when_they_have_more_to_do_or_know_it() {
    let without_a_model = || {
        let world = World::live();
        world.brains.speech_models.replace(vec![speech_model(EAR, false)]);
        world
    };
    let mut lacks = without_a_model();
    lacks.settings.welcomed = false;
    let access = (Permission::Accessibility, Access::NotAsked);
    lacks.mac.access.borrow_mut().extend([access]);
    for mut world in [without_a_model(), lacks] {
        world.start();
        world.until(|view| view.download.is_some()).await;
        settle().await;
        assert_eq!((steps(&world), says(&world)), (None, None));
    }
}

/// They have said nothing yet. So it is the language of their Mac.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_read_it_in_their_language() {
    for (language, says) in [("es-ES", "Di «abre Notas»"), ("en-GB", SAYS[0])] {
        let mut world = World::live();
        world.settings.welcomed = false;
        world.mac.languages.replace(vec![language.into()]);
        let world = world.hears().await;
        let first = |world: &World| steps(world).unwrap().remove(0).0;
        assert_eq!(first(&world), says);
        words(&world, "user", "¿Qué hora es en the office?").await;
        words(&world, "user", "What is the time in Madrid?").await;
        assert_eq!(first(&world), says, "it is one list to its end");
    }
}

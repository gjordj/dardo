//! No picture of the screen comes, though macOS lets it have one.

use dardo_system::Display;
use dardo_update::Update;
use dardo_update::testing::release;
use url::Url;

use super::updating::pass;
use super::*;

/// The display on the left, and what the eyes make of it.
const CARD: &str = "macOS lets Dardo see your screen, but no picture of it has come. What does not need to see it \
                    still works, such as opening an app.\n- I asked for a picture of 800 x 400 of a screen of 400 x \
                    200: none came in 10 seconds";

const SCREEN: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);

/// A session has just begun, and macOS asks them nothing.
async fn begun() -> World {
    let world = World::ready().await;
    world.mac.asks.set(false);
    world
}

/// They were told ten seconds later.
async fn unseen() -> World {
    let world = begun().await;
    pass(&world, 11).await;
    assert_eq!(world.failure().await, CARD);
    world
}

/// What `dardo doctor` reads.
fn no_picture(world: &World) -> bool {
    let (check, _) = AppCheck::load(&world.env.home()).unwrap();
    check.no_picture
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn after_ten_seconds_they_are_told_and_so_is_the_doctor() {
    let world = begun().await;
    pass(&world, 9).await;
    assert_eq!((world.scene().failed, no_picture(&world)), (None, false));
    pass(&world, 2).await;
    assert_eq!((&*world.failure().await, no_picture(&world)), (CARD, true));

    // Both sizes go into the report.
    world.touch(Touch::Report).await;
    let pages = world.mac.pages.take();
    let page = Url::parse(&pages[0]).unwrap();
    let (_, text) = page.query_pairs().last().unwrap();
    assert!(
        text.contains("a picture of 800 x 400 of a screen of 400 x 200"),
        "{text}"
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_told_in_their_language_and_aloud_if_they_want_that() {
    let mut world = World::new();
    world.mac.languages.replace(vec!["es-ES".into()]);
    world.mac.asks.set(false);
    world.settings.speaks = true;
    world.start();
    world.until(|view| view.doing.is_some()).await;
    world.mac.see(Seen::Lost {
        why: "Screen capture failed.".into(),
        again: true,
    });
    pass(&world, 11).await;
    let what = "macOS deja que Dardo vea tu pantalla, pero no ha llegado ninguna imagen. Lo que no necesita verla \
                funciona igual, como abrir una app.";
    let tried = "- He pedido una imagen de 800 x 400 de una pantalla de 400 x 200: no ha llegado ninguna en 10 \
                 segundos\n- macOS no ha podido grabar la pantalla, y se lo he vuelto a pedir";
    assert_eq!(world.failure().await, format!("{what}\n{tried}"));
    assert_eq!(*world.sound.read.borrow(), [what]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_is_told_once_a_picture_came() {
    let world = begun().await;
    pass(&world, 8).await;
    world.see().await;
    pass(&world, 60).await;
    assert_eq!((world.scene().failed, no_picture(&world)), (None, false));
}

/// No picture can come while it is so.
type Switch = dyn Fn(&FakeMac, bool);

/// Nothing is drawn then, or they have to look at something else first.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_misses_a_picture_that_could_not_come() {
    const DISPLAY: Display = Display {
        id: LEFT,
        area: SCREEN,
        scale: 2.0,
    };
    let ways: [(&str, &Switch); 3] = [
        ("the screen is locked", &|mac, is_so| mac.locked.set(is_so)),
        ("macOS asks them something", &|mac, is_so| mac.asks.set(is_so)),
        ("no display is awake", &|mac, is_so| {
            mac.desk.have_displays(match is_so {
                true => &[],
                false => &[DISPLAY],
            });
        }),
    ];
    for (way, set) in ways {
        let world = begun().await;
        pass(&world, 5).await;
        set(&world.mac, true);
        pass(&world, 60).await;
        assert_eq!(world.scene().failed, None, "{way}");
        // It has all its time once that is over.
        set(&world.mac, false);
        pass(&world, 8).await;
        assert_eq!(world.scene().failed, None, "{way}");
        pass(&world, 3).await;
        assert_eq!(world.failure().await, CARD, "{way}");
    }
}

/// It was closed, or it is on another desktop.
#[tokio::test(flavor = "local", start_paused = true)]
async fn an_app_without_a_window_has_no_picture() {
    let world = begun().await;
    world.change(|settings| settings.only_app = Some("Editor".into())).await;
    world.after_sessions(1).await;
    world.mac.desk.open_app(EDITOR, "Editor", "org.example.editor");
    pass(&world, 60).await;
    assert_eq!(world.scene().failed, None);
    world.mac.desk.open_window(1, EDITOR, SCREEN);
    pass(&world, 11).await;
    let card = world.failure().await;
    assert!(
        card.ends_with("\n- I asked for a picture: none came in 10 seconds"),
        "{card}"
    );
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_told_once_and_again_when_it_is_seen() {
    let world = unseen().await;
    world.touch(Touch::Clear).await;
    world.another_session().await;
    pass(&world, 60).await;
    assert_eq!((world.scene().failed, no_picture(&world)), (None, true));

    world.see().await;
    assert_eq!(world.scene().bubble.as_deref(), Some("I see your screen now."));
    assert!(!no_picture(&world));
    // Another time it may not come again.
    world.another_session().await;
    pass(&world, 11).await;
    assert_eq!(world.failure().await, CARD);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn a_picture_that_comes_late_takes_the_card_away() {
    let world = unseen().await;
    world.see().await;
    assert_eq!((world.scene().failed, no_picture(&world)), (None, false));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn that_none_can_be_read_is_on_the_same_card() {
    let world = begun().await;
    world.mac.see(Seen::Held(Hold::Unreadable));
    let card = "macOS sends pictures of your screen that Dardo cannot read. What does not need to see it still works, \
                such as opening an app.\n- I asked for a picture of 800 x 400 of a screen of 400 x 200: what came cannot \
                be read";
    assert_eq!((&*world.failure().await, no_picture(&world)), (card, true));
    world.touch(Touch::Clear).await;
    world.another_session().await;
    world.mac.see(Seen::Held(Hold::Unreadable));
    pass(&world, 60).await;
    assert_eq!(world.scene().failed, None, "they know it");
    world.see().await;
    assert_eq!(world.scene().bubble.as_deref(), Some("I see your screen now."));
}

/// It may be the version in which a picture comes.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_card_keeps_no_newer_version_away() {
    let world = unseen().await;
    world.updates.is_here.set(true);
    world.updates.tell(Update::Coming(release("1.2.3")));
    pass(&world, 20).await;
    assert_eq!(world.updates.installs.get(), 0, "they may be reading it");
    pass(&world, 60).await;
    assert_eq!(world.updates.installs.get(), 1);
}

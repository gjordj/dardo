//! What only the user can do: they see what it is, do it or leave it, and Dardo goes on.

use dardo_app::Settings;
use dardo_kernel::testing::Reply;
use dardo_protocol::brain::End;
use dardo_system::testing::FakeElement;
use dardo_system::{Attribute, Rect};

use super::world::{World, lines};
use super::{EDITOR, SCREEN, now};

const SAID: &str = "Rellena el formulario y envíalo.";

impl World {
    /// The box that asks whether they are a person, as the app and the screen show it.
    fn shows_the_box(&self, is_ticked: bool) {
        let element = |role| FakeElement::new(role).of(EDITOR);
        let tick = Attribute::Number(u8::from(is_ticked).into());
        let there = element("AXCheckBox")
            .titled("No soy un robot")
            .placed(Rect::new(70.0, 30.0, 20.0, 20.0));
        let window = element("AXWindow")
            .placed(SCREEN)
            .around(&[there.with("AXValue", tick)]);
        let app = element("AXApplication").with("AXWindows", Attribute::Elements(vec![window]));
        self.mac.desk.describe(EDITOR, app);
        self.is_ticked.set(is_ticked);
    }
}

/// All is filled in, and they see what is left for them.
async fn waits_for_them(replies: impl IntoIterator<Item = Reply>) -> World {
    let first = lines(
        0.6,
        0.0,
        [
            "theirs 40 20 \"Marca la casilla\"",
            "wait 500",
            "press tab",
            "DONE Enviado.",
        ],
    );
    let world = World::new(Settings::default(), "New note", [first].into_iter().chain(replies)).await;
    world.shows_the_box(false);
    world.says(SAID).await;
    world.is_asked().await;
    let read = world.scene.borrow().read(now());
    assert_eq!(read.asks.as_deref(), Some("Marca la casilla"));
    assert_eq!(read.answers, Some(["Déjalo", "Ya está"]));
    // The hands draw the ring, and it can come a moment later.
    world.sees(|read| read.drawings == 1).await;
    world.pass(5.0).await;
    assert!(world.did().is_empty(), "it waits, and does not press the box");
    assert_eq!(world.model.turns(), 1);
    world
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn it_goes_on_by_itself_once_they_have_ticked_it_or_say_so() {
    for said in [None, Some("Ya está.")] {
        let world = waits_for_them([]).await;
        match said {
            None => world.shows_the_box(true),
            Some(words) => world.says(words).await,
        }
        // Their hand goes on, away from the box.
        for _ in 0..100 {
            world.mac.moves_the_pointer();
            world.pass(0.02).await;
        }
        assert_eq!(world.does().await, ["tab"], "{said:?}");
        world.sees(|read| read.asks.is_none() && read.drawings == 0).await;
        world.ends(1).await;
        assert_eq!(world.orders(), [(SAID.into(), End::Done)], "{said:?}");
        assert_eq!(world.model.turns(), 1, "{said:?}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn nothing_goes_on_when_they_leave_it() {
    let world = waits_for_them([lines(0.6, 0.0, ["DONE Falta la casilla."])]).await;
    world.says("Déjalo.").await;
    world.comes(|| world.says_to_them("Falta la casilla.")).await;
    world.sees(|read| read.asks.is_none() && read.drawings == 0).await;
    world.pass(10.0).await;
    assert!(world.did().is_empty(), "nothing is sent");
    assert_eq!(world.model.turns(), 2);
}

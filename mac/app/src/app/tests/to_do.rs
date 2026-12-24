//! The user's own list on the screen: large when something on it is another, and
//! small in the corner at all other times.

use super::updating::pass;
use super::*;

/// What is on its card, and whether that is done.
fn large(world: &World) -> Vec<(String, bool)> {
    world.scene().to_do.unwrap_or_default()
}

fn small(world: &World) -> Option<String> {
    world.scene().small
}

fn line(says: &str, is_done: bool) -> (String, bool) {
    (says.to_owned(), is_done)
}

/// The brain hears of their list, as it does when they say it.
async fn hears(world: &World, change: impl FnOnce(&mut Vec<String>)) {
    world.brains.started()[0].to_do.change(change);
    world.say("say", json!({"text": "Done."})).await;
}

/// They told it that yesterday.
async fn with(all: &[&str]) -> World {
    let mut world = World::live();
    world.settings.to_do = all.iter().map(|one| (*one).into()).collect();
    world.hears().await
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_put_on_their_list_is_large_for_a_moment_and_then_small() {
    let world = with(&["Buy milk"]).await;
    assert_eq!((large(&world), small(&world)), (vec![], Some("Buy milk".into())));

    hears(&world, |all| all.push("Call Ana".into())).await;
    let both = vec![line("Buy milk", false), line("Call Ana", false)];
    assert_eq!((large(&world), small(&world)), (both, None));
    pass(&world, 8).await;
    assert_eq!((large(&world), small(&world)), (vec![], Some("Buy milk +1".into())));

    hears(&world, |all| all.retain(|one| one != "Buy milk")).await;
    let one = vec![line("Buy milk", true), line("Call Ana", false)];
    assert_eq!((large(&world), small(&world)), (one, None));
    pass(&world, 8).await;
    assert_eq!((large(&world), small(&world)), (vec![], Some("Call Ana".into())));

    hears(&world, Vec::clear).await;
    pass(&world, 8).await;
    assert_eq!((large(&world), small(&world)), (vec![], None));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_small_opens_and_goes_as_they_want() {
    let world = with(&["Buy milk"]).await;
    let milk = Some("Buy milk".to_owned());
    world.touch(Touch::OpenToDo).await;
    assert_eq!((large(&world), small(&world)), (vec![line("Buy milk", false)], None));
    world.touch(Touch::DismissToDo).await;
    assert_eq!((large(&world), small(&world)), (vec![], milk.clone()));

    world.touch(Touch::HideSmall).await;
    pass(&world, 60).await;
    assert_eq!(small(&world), None);
    hears(&world, |all| all.push("Call Ana".into())).await;
    pass(&world, 8).await;
    assert_eq!(small(&world), Some("Buy milk +1".into()), "it is another list now");

    world.change(|settings| settings.list_in_corner = false).await;
    assert_eq!(small(&world), None);
    world.change(|settings| settings.list_in_corner = true).await;
    assert_eq!(small(&world), Some("Buy milk +1".into()));
}

/// The card has all of it, and no bubble says it once more.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_can_ask_for_it() {
    let world = with(&["Buy milk", "Call Ana"]).await;
    assert!(world.line("open \"Dardo list\"").await);
    let both = vec![line("Buy milk", false), line("Call Ana", false)];
    assert_eq!((large(&world), world.scene().bubble), (both, None));
    pass(&world, 20).await;
    assert_eq!((large(&world), small(&world)), (vec![], Some("Buy milk +1".into())));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn who_has_nothing_on_it_is_told_so_and_who_listens_hears_it() {
    let world = World::ready().await;
    world.change(|settings| settings.speaks = true).await;
    let heard = || world.sound.read.borrow().last().cloned();
    for (asks, told) in [
        ("What do I have to do?", "Nothing is on your list"),
        ("¿Qué tengo que hacer?", "No tienes nada en tu lista"),
    ] {
        world.wish(Wish::Ask(asks.into())).await;
        assert!(world.line("open \"Dardo list\"").await);
        assert_eq!((world.scene().bubble, heard()), (Some(told.into()), Some(told.into())));
    }
    // The brain has put it there since the app last looked.
    world.wish(Wish::Ask("Apunta comprar leche y enséñamela".into())).await;
    world.brains.started()[0]
        .to_do
        .change(|all| all.push("Comprar leche".into()));
    assert!(world.line("open \"Dardo list\"").await);
    let milk = vec![line("Comprar leche", false)];
    assert_eq!((large(&world), world.scene().bubble), (milk, None));
    assert_eq!(heard().as_deref(), Some("Comprar leche"));
}

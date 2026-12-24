//! Other programs ask it for something, once they let them.

use super::*;

#[tokio::test(flavor = "local")]
async fn no_other_program_may_ask_before_they_let_it() {
    let world = World::ready().await;
    let may_ask = || world.brain().lets_programs_ask.get();
    assert!(!may_ask());
    for on in [true, false, true] {
        world.change(move |settings| settings.programs_ask = on).await;
        assert_eq!(may_ask(), on);
    }
    // So may they after another brain has taken its place.
    world.change(|settings| settings.model = Some(GEMINI.into())).await;
    assert_eq!(world.brains.started().len(), 2);
    assert!(may_ask());
}

#[tokio::test(flavor = "local")]
async fn claude_code_has_it_among_its_tools_when_they_want_that() {
    let world = World::ready().await;
    for _ in 0..2 {
        world.wish(Wish::AddToClaude).await;
        assert_eq!(world.brains.claude.added.get(), 1, "it is on its way");
    }
    world.brains.claude.end(Err("It takes too long."));
    settle().await;
    assert!(!world.view().added_to_claude);
    let says = world.scene().bubble.expect("it says so");
    assert!(says.contains("It takes too long."), "{says}");
    world.wish(Wish::AddToClaude).await;
    world.brains.claude.end(Ok(()));
    settle().await;
    assert!(world.view().added_to_claude);
}

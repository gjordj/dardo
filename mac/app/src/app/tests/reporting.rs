//! What went wrong, for who makes the app.

use url::Url;

use super::orders::over;
use super::updating::words;
use super::*;

const READ_IT: &str = "It’s public. Read it, then press Create.";
const NOTHING: &str = "Nothing failed, so I send nothing.";

async fn fails(world: &World) {
    let error = json!({"code": "failed", "message": "It is gone.", "tried": ["Look in Downloads: no"]});
    world.say("error", error).await;
    world.failure().await;
}

/// The title of each report that they have in front of them, and all that is
/// under it.
fn reports(world: &World) -> Vec<(String, String)> {
    let pages = world.mac.pages.take();
    let written = |page: String| {
        let page = Url::parse(&page).unwrap();
        let mut parts = page.query_pairs().map(|(_, part)| part.into_owned());
        (parts.next().unwrap(), parts.next().unwrap())
    };
    pages.into_iter().map(written).collect()
}

fn says(world: &World) -> Option<String> {
    world.scene().bubble
}

#[tokio::test(flavor = "local")]
async fn the_button_on_the_card_opens_the_report_and_takes_the_card_away() {
    let world = World::ready().await;
    fails(&world).await;
    world.touch(Touch::Report).await;
    let [(title, text)] = &reports(&world)[..] else {
        panic!("one page")
    };
    assert_eq!(title, "It is gone.");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["What I tried", "1. Look in Downloads: no"]);
    assert!(lines.contains(&"Dardo 1.2.3"), "{lines:?}");
    assert_eq!((world.scene().failed, says(&world).as_deref()), (None, Some(READ_IT)));
}

#[tokio::test(flavor = "local")]
async fn they_can_ask_for_it_when_there_is_no_card() {
    let world = World::ready().await;
    let mut order = over(20.0, "move this", "done");
    order["did"] = json!([{"line": "drag 10 10 90 90", "how": "nothing changed", "after_ms": 400}]);
    world.say("order.ended", order).await;
    assert!(world.line("report").await);
    let [(title, text)] = &reports(&world)[..] else {
        panic!("one page")
    };
    assert_eq!(title, "It did not do what I asked");
    assert!(text.starts_with("What it did\n1. "), "{text}");
    assert!(!text.contains("move this"), "nobody is told what they asked for");
}

#[tokio::test(flavor = "local")]
async fn when_nothing_was_done_there_is_nothing_to_report() {
    let world = World::ready().await;
    assert!(world.line("report").await);
    assert_eq!((reports(&world), says(&world).as_deref()), (vec![], Some(NOTHING)));
}

/// Nobody understood what they said, not even macOS.
#[tokio::test(flavor = "local", start_paused = true)]
async fn it_is_about_the_last_failure_that_they_were_told() {
    let world = World::ready().await;
    fails(&world).await;
    world.wish(Wish::Talk(true)).await;
    world.sound.speak(&[1, 2]);
    world.let_go().await;
    let error = json!({"code": "audio", "message": "Speech service timed out.", "speech_fallback": true});
    world.say("error", error).await;
    assert_eq!(world.scene().pill, "Speech service timed out.");
    assert!(world.line("report").await);
    let [(title, _)] = &reports(&world)[..] else {
        panic!("one page")
    };
    assert_eq!(title, "Speech service timed out.");
}

#[tokio::test(flavor = "local")]
async fn what_they_have_deleted_is_in_no_report() {
    let world = World::ready().await;
    world.see().await;
    world.line("type \"see you at eight\"").await;
    let record = |on: bool| Wish::Change(Box::new(move |settings| settings.record = on));
    for deletes in [Wish::Forget, record(false)] {
        world.wish(record(true)).await;
        fails(&world).await;
        world.wish(deletes).await;
        assert!(world.line("report").await);
        assert_eq!((reports(&world), says(&world).as_deref()), (vec![], Some(NOTHING)));
    }
    // The next failure may still say what it had written before.
    let error = json!({"code": "failed", "message": "I could not send see you at eight.", "tried": []});
    world.say("error", error).await;
    assert!(world.line("report").await);
    let [(title, _)] = &reports(&world)[..] else {
        panic!("one page")
    };
    assert_eq!(title, "I could not send 16 hidden letters.");
}

/// Their words were written down wrong, or were none at all.
#[tokio::test(flavor = "local")]
async fn the_card_is_in_a_language_of_their_mac() {
    for (languages, language, card) in [
        (&["en-US"][..], "", "That did not work"),
        (&["en-US", "es-US"], "", "Eso no ha funcionado"),
        (&["en-US"], "es", "Eso no ha funcionado"),
    ] {
        let mut world = World::live();
        let languages = languages.iter().map(|language| language.to_string()).collect();
        world.mac.languages.replace(languages);
        world.settings.language = language.into();
        let world = world.hears().await;
        for heard in ["Search Las Vegas hotels.", "Sí."] {
            words(&world, "user", heard).await;
            let error = json!({"code": "failed", "message": "", "tried": []});
            world.say("error", error).await;
            assert_eq!(world.failure().await, card, "{heard}");
        }
        let brain = world.brains.started().pop().unwrap();
        let next = brain.tongue.lock().pick(["That did not work", "Eso no ha funcionado"]);
        assert_eq!(next, card, "its next session goes on in it");
    }
}

#[tokio::test(flavor = "local")]
async fn what_it_wrote_into_an_app_is_not_in_it() {
    let world = World::ready().await;
    world.see().await;
    world.line("type \"see you at eight\"").await;
    let error = json!({"code": "failed", "message": "I could not send “see you at eight”.", "tried": []});
    world.say("error", error).await;
    world.failure().await;
    world.touch(Touch::Report).await;
    let [(title, text)] = &reports(&world)[..] else {
        panic!("one page")
    };
    assert!(!title.contains("eight") && !text.contains("eight"), "{title}\n{text}");
}

#[tokio::test(flavor = "local")]
async fn to_see_what_it_would_do_opens_no_page() {
    let world = World::ready().await;
    fails(&world).await;
    let before = world.brain().sessions();
    world.wish(Wish::Rehearse("report this".into())).await;
    world.after_sessions(before).await;
    assert!(world.line("report").await);
    assert_eq!(reports(&world), []);
}

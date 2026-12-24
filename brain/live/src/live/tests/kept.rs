//! What they want remembered: the next reply knows it, and so does the next conversation.

use super::*;

const HOLDS: &str = "[Dardo note] What the user told you to remember.";
const REMEMBER: &str = "remember \"My station is Riverside\"\nDONE Noted: your station is Riverside.";

/// They say the first of this, to a desk that keeps what they want.
async fn talk(said: &[&str], replies: &[&str]) -> Call {
    let call = Call::start(ok(said), replies.iter().copied()).await;
    call.world.desk.remembered.set(Some(vec![]));
    call.say().await;
    call
}

#[tokio::test(start_paused = true)]
async fn the_next_reply_knows_it_and_is_told_once() {
    LocalSet::new()
        .run_until(async {
            let said = [
                "remember that my station is Riverside",
                "when does my train go",
                "and the next one",
                "and the last one",
            ];
            let call = talk(&said, &[REMEMBER, "DONE At nine.", "DONE At ten.", "DONE At one."]).await;
            assert_eq!(call.world.desk.remembered.list().unwrap(), ["My station is Riverside"]);
            assert_eq!(call.news().last(), Some(&says("Noted: your station is Riverside.")));
            assert!(!call.model.prompt(0).contains(HOLDS), "nothing was kept yet");
            call.say().await;
            let told = call.model.prompt(1);
            assert!(told.starts_with(HOLDS), "{told}");
            assert!(told.contains("\n- My station is Riverside\n\n"), "{told}");
            call.say().await;
            assert!(!call.model.prompt(2).contains("Riverside"), "it has read that");
            // A new process of it has not.
            call.model.forgot.set(true);
            call.say().await;
            let told = call.model.prompt(3);
            assert!(
                told.starts_with(HOLDS) && told.contains("- My station is Riverside"),
                "{told}"
            );
        })
        .await;
}

/// They mute it, and the past of it is long forgotten.
#[tokio::test(start_paused = true)]
async fn the_next_conversation_knows_it_from_the_start() {
    LocalSet::new()
        .run_until(async {
            let call = talk(&["remember that my station is Riverside"], &[REMEMBER]).await;
            let kept = call.world.desk.remembered.list();
            let speech = ScriptedRecognizer::new(ok(&["when does my train go"]));
            let next = Call::with(speech, ["DONE At nine."]).await;
            next.world.desk.remembered.set(kept);
            next.say().await;
            let told = next.model.prompt(0);
            assert!(
                told.starts_with(HOLDS) && told.contains("- My station is Riverside"),
                "{told}"
            );
            assert!(told.contains("[the user said] when does my train go"), "{told}");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_have_it_forget_counts_no_more() {
    LocalSet::new()
        .run_until(async {
            let said = [
                "remember that my station is Riverside",
                "forget that",
                "when does my train go",
            ];
            let forget = "forget \"My station is Riverside\"\nDONE Gone.";
            let call = talk(&said, &[REMEMBER, forget, "DONE From where?"]).await;
            call.say().await;
            assert_eq!(call.world.desk.remembered.list(), Some(vec![]));
            call.say().await;
            let told = call.model.prompt(2);
            assert!(told.starts_with("[Dardo note] Nothing is left of what "), "{told}");
        })
        .await;
}

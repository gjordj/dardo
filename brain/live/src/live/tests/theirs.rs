//! What they say while something waits that only they can do.

use super::*;

const TICK_IT: &str = "theirs \"Tick the box\"\npress tab\nDONE Sent.";

/// They have heard what is theirs to do, and say this, one after another.
async fn waits_for_them(said: &[&str]) -> Call {
    let words = ok(&["fill it in and send it"]).into_iter().chain(ok(said));
    let call = Call::start(words, [TICK_IT, "DONE All right."]).await;
    call.say().await;
    let desk = &call.world.desk;
    assert!(desk.question().is_some() && call.lines().is_empty() && call.model.turns() == 1);
    call.news();
    call
}

#[tokio::test(start_paused = true)]
async fn a_word_of_theirs_says_that_it_is_done() {
    LocalSet::new()
        .run_until(async {
            for done in ["Ya está.", "Done.", "Sí.", "Fertig."] {
                let call = waits_for_them(&[done]).await;
                call.say().await;
                assert_eq!(call.world.desk.answers.take(), [Says::Yes], "{done}");
                assert_eq!(call.lines(), ["press tab"], "{done}");
                assert_eq!(call.model.turns(), 1, "the model has nothing to answer");
                assert_eq!(call.news().last(), Some(&says("Sent.")));
            }
        })
        .await;
}

/// The model says what is left, and nothing of a line that they refused.
#[tokio::test(start_paused = true)]
async fn they_leave_it_and_the_rest_is_told() {
    LocalSet::new()
        .run_until(async {
            for leave in ["Déjalo.", "Leave it.", "No."] {
                let call = waits_for_them(&[leave]).await;
                call.say().await;
                assert_eq!(call.world.desk.answers.take(), [Says::No], "{leave}");
                let told = call.model.prompt(1);
                assert!(
                    told.contains("theirs \"Tick the box\" (not done: they want to leave it)\n"),
                    "{told}"
                );
                assert!(!told.contains(HELD_BACK), "{told}");
                assert!(call.lines().is_empty(), "nothing is sent");
                assert_eq!(call.news().last(), Some(&says("All right.")));
            }
        })
        .await;
}

/// They are at it. That it heard them is no reason to go on.
#[tokio::test(start_paused = true)]
async fn whoever_is_still_at_it_is_waited_for() {
    LocalSet::new()
        .run_until(async {
            for at_it in ["Vale, voy.", "Un momento.", "OK.", "Not yet.", "Gracias."] {
                let call = waits_for_them(&[at_it, "Ya está."]).await;
                call.say().await;
                let desk = &call.world.desk;
                assert_eq!((desk.answers.take(), desk.is_acting()), (vec![], true), "{at_it}");
                assert_eq!(call.model.turns(), 1, "{at_it}");
                call.say().await;
                assert_eq!(desk.answers.take(), [Says::Yes], "{at_it}");
                assert_eq!(call.lines(), ["press tab"]);
            }
            let call = waits_for_them(&["Step."]).await;
            call.say().await;
            let told = News::NotThat("I heard “Step”. Done or leave it?".into());
            assert_eq!(call.news().last(), Some(&told));
            assert!(call.world.desk.is_acting(), "it goes on waiting");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn another_request_takes_it_back_and_a_stop_ends_it() {
    LocalSet::new()
        .run_until(async {
            let call = waits_for_them(&["what does it cost?"]).await;
            call.say().await;
            let desk = &call.world.desk;
            assert!(desk.answers.take().is_empty() && desk.question().is_none());
            assert!(call.model.prompt(1).contains("[the user said] what does it cost?"));
            assert!(call.lines().is_empty(), "nothing is sent");
            for stop in ["Para.", "Cancela."] {
                let call = waits_for_them(&[stop]).await;
                call.say().await;
                assert!(call.world.desk.question().is_none(), "{stop}");
                assert_eq!((call.model.turns(), call.lines().len()), (1, 0), "{stop}");
            }
        })
        .await;
}

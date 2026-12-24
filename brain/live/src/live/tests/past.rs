//! They mute it, and later they talk to it again.

use super::*;
use crate::history::PAST_LASTS;

/// They mute it now, and after so long they say this to it.
async fn later(call: Call, after: Duration, words: &str) -> Call {
    let Call { past, live, .. } = call;
    drop(live);
    sleep(after).await;
    let speech = ScriptedRecognizer::new(ok(&[words]));
    let next = Call::after(past, Tongue::default(), speech, ["DONE All right."]).await;
    next.say().await;
    next
}

const A_MINUTE: Duration = Duration::from_mins(1);

#[tokio::test(start_paused = true)]
async fn it_goes_on_from_what_was_said_and_done() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["write to Ana"]), [PRESS]).await;
            call.say().await;
            let next = later(call, A_MINUTE, "and now to Ben").await;
            let told = next.model.prompt(0);
            let before = "Earlier in this conversation:\n\n[user]\n[the user said] write to Ana";
            assert!(told.starts_with(before), "{told}");
            let order = [
                "[assistant]\npress tab\nDONE All set.",
                "Then the conversation was off",
                "and now to Ben",
            ];
            let places = order.map(|part| told.find(part).unwrap_or_else(|| panic!("{part} is not in {told}")));
            assert!(places.is_sorted(), "{told}");
            // Once is enough: that model remembers it.
            let next = later(next, A_MINUTE, "and to Cleo").await;
            assert_eq!(next.model.prompt(0).matches("write to Ana").count(), 1);
        })
        .await;
}

/// A process of the model lasts for some requests, and the next one has to know what
/// "it" is. So has the one after a pause.
#[tokio::test(start_paused = true)]
async fn what_was_said_forty_requests_ago_is_still_known() {
    LocalSet::new()
        .run_until(async {
            let umbrella = "write to the station about my umbrella";
            let said = [&[umbrella][..], &["next page"; 40], &["now send it"]].concat();
            let page = format!("type \"{}\"\nDONE Here it is.", "x".repeat(400));
            let first = "press cmd+n\nDONE It is in your drafts.";
            let replies = [&[first][..], &[page.as_str(); 40], &["DONE Sent."]].concat();
            let call = Call::start(ok(&said), replies).await;
            for _ in 0..41 {
                call.say().await;
            }
            call.model.forgot.set(true);
            call.say().await;
            let knows_it = |told: String| {
                let start = format!("They said: {umbrella}\nYou said: It is in your drafts.\nThey said: next page\n");
                assert!(told.contains(&start) && !told.contains("press cmd+n"), "{told}");
            };
            knows_it(call.model.prompt(41));
            let next = later(call, A_MINUTE, "did they answer?").await;
            knows_it(next.model.prompt(0));
        })
        .await;
}

/// Whoever comes back to a question answers it, and goes to no tab with "two".
#[tokio::test(start_paused = true)]
async fn what_it_asked_still_waits_for_their_answer() {
    for (reply, goes_on) in [("DONE The first or the second?", true), (PRESS, false)] {
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&["write to Ana"]), [reply]).await;
                call.say().await;
                let next = later(call, A_MINUTE, "the second").await;
                let news = next.news();
                let heard = |news: &&News| matches!(news, News::Heard { complete: true, .. });
                assert!(
                    matches!(news.iter().find(heard), Some(News::Heard { goes_on: on, .. }) if *on == goes_on),
                    "{news:?}"
                );
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn after_half_an_hour_or_when_they_delete_it_they_talk_of_something_else() {
    LocalSet::new()
        .run_until(async {
            for (after, forgets) in [(PAST_LASTS + A_MINUTE, false), (A_MINUTE, true)] {
                let call = Call::start(ok(&["write to Ana"]), [PRESS]).await;
                call.say().await;
                let Call { past, live, .. } = call;
                drop(live);
                sleep(after).await;
                if forgets {
                    past.forget();
                }
                let speech = ScriptedRecognizer::new(ok(&["open the mail"]));
                let next = Call::after(past, Tongue::default(), speech, ["DONE"]).await;
                next.say().await;
                assert!(next.model.prompt(0).starts_with("[the user said] open the mail"));
            }
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn it_knows_what_was_broken_off() {
    LocalSet::new()
        .run_until(async {
            let reply = "type hello\npress enter\nDONE It is sent.";
            let call = Call::start(ok(&["write to Ana"]), [reply]).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            assert!(call.world.desk.is_acting());
            let next = later(call, A_MINUTE, "go on").await;
            let told = next.model.prompt(0);
            assert!(told.contains("write to Ana") && told.contains("type hello"), "{told}");
            assert!(
                told.contains("press enter") && told.contains("not run: the conversation ended"),
                "{told}"
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn what_they_had_not_finished_saying_is_for_nobody() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["hello", "delete the"]), ["Hi!", "DONE"]).await;
            call.say().await;
            call.hear(speech(600)).await;
            // Long enough for the words, and not for the end of them.
            call.hear(quiet(300)).await;
            let next = later(call, A_MINUTE, "open the mail").await;
            let told = next.model.prompt(0);
            assert!(told.contains("Hi!") && !told.contains("delete the"), "{told}");
        })
        .await;
}

/// They begin to talk over it, and nobody hears what they say.
#[tokio::test(start_paused = true)]
async fn what_they_would_have_added_takes_back_nothing() {
    LocalSet::new()
        .run_until(async {
            let tour = "press control+tab\nshow 3000\npress control+tab\nDONE";
            let call = Call::start(ok(&["go through my tabs"]), [tour]).await;
            call.say().await;
            call.hear(speech(600)).await;
            let next = later(call, A_MINUTE, "go on").await;
            let told = next.model.prompt(0);
            assert!(
                told.contains("go through my tabs") && told.contains("press control+tab (ok)"),
                "{told}"
            );
        })
        .await;
}

/// Also when it ends as they begin to say something, and the model has not heard
/// of it.
#[tokio::test(start_paused = true)]
async fn it_knows_how_a_job_ended() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["tidy up"]), ["delegate \"tidy up\"\nDONE"]).await;
            call.world.desk.jobs_take.set(Duration::from_secs(5));
            call.say().await;
            call.hear(speech(6000)).await;
            assert_eq!(call.model.turns(), 1);
            let next = later(call, A_MINUTE, "is it done?").await;
            let told = next.model.prompt(0);
            assert!(told.contains("Delegated task #1 ended: done: tidy up"), "{told}");
        })
        .await;
}

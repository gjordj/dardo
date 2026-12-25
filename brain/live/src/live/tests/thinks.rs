use std::iter::repeat_n;

use super::*;

/// The first letter of this reply comes after so long.
fn after(ms: u64, reply: &str) -> Reply {
    Reply {
        before_first: Duration::from_millis(ms),
        ..Reply::from(reply)
    }
}

impl Call {
    /// What they were shown since the last time: that it thinks, and that this is over.
    fn thinks(&self) -> Vec<bool> {
        self.world.desk.thinks.take()
    }
}

/// They have asked for something, and the model has not written a letter yet.
async fn asked(more: &[&str], replies: impl IntoIterator<Item = Reply>) -> Call {
    let words = ok(&["open the mail"]).into_iter().chain(ok(more));
    let call = Call::start(words, replies).await;
    call.say().await;
    assert_eq!((call.thinks(), call.model.turns()), (vec![true], 1));
    call
}

#[tokio::test(start_paused = true)]
async fn it_thinks_from_the_moment_that_they_have_finished_until_it_is_done() {
    LocalSet::new()
        .run_until(async {
            let replies = [after(2000, "press tab"), after(2000, "DONE All set.")];
            let call = Call::start(ok(&["open the mail"]), replies).await;
            call.hear(speech(600)).await;
            call.hear(quiet(480)).await;
            assert_eq!((call.model.turns(), call.thinks()), (1, vec![]), "they may go on");
            call.hear(quiet(200)).await;
            assert_eq!(call.thinks(), [true]);
            // While its line runs the label says more, and it still thinks after that.
            call.hear(quiet(3000)).await;
            assert_eq!((call.lines().len(), call.thinks()), (1, vec![]));
            call.hear(quiet(3000)).await;
            assert_eq!(
                (call.news().pop(), call.thinks()),
                (Some(says("All set.")), vec![false])
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn that_what_they_said_was_not_for_it_ends_it_too() {
    LocalSet::new()
        .run_until(async {
            let call = asked(&[], [after(2000, "SILENT")]).await;
            call.hear(quiet(2000)).await;
            assert_eq!((call.world.desk.through.get(), call.thinks()), (1, vec![false]));
        })
        .await;
}

/// The model has written it by then, or none is needed.
#[tokio::test(start_paused = true)]
async fn what_is_over_within_a_blink_shows_nothing() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail", "next song"]), [PRESS]).await;
            call.say().await;
            assert_eq!(call.lines(), ["press tab"]);
            let went = Ordered::Done("press nexttrack (ok)".into());
            call.world.desk.orders.borrow_mut().push_back(went);
            call.say().await;
            assert_eq!(call.world.desk.ordered.take(), ["next song"]);
            assert_eq!(call.thinks(), [false; 0]);
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn when_they_go_on_it_is_over_until_they_have_finished_again() {
    LocalSet::new()
        .run_until(async {
            let call = asked(&["and answer Ana"], [after(9000, PRESS), after(9000, PRESS)]).await;
            call.hear(speech(300)).await;
            assert_eq!(call.thinks(), [false], "it listens");
            call.hear(speech(300)).await;
            call.hear(quiet(480)).await;
            assert_eq!(call.thinks(), [false; 0]);
            call.hear(quiet(200)).await;
            assert_eq!((call.thinks(), call.model.turns()), (vec![true], 2));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_stop_and_the_end_of_the_conversation_end_it_at_once() {
    for is_muted in [true, false] {
        LocalSet::new()
            .run_until(async {
                let call = asked(&[], [after(9000, PRESS)]).await;
                let desk = call.world.desk.clone();
                match is_muted {
                    true => drop(call.live),
                    false => call.live.stop(),
                }
                sleep(Duration::from_millis(1)).await;
                assert_eq!(desk.thinks.take(), [false], "{is_muted}");
                sleep(Duration::from_secs(20)).await;
                assert_eq!(desk.thinks.take(), [false; 0], "{is_muted}");
            })
            .await;
    }
}

/// They have finished a moment ago, and nothing is told of it yet.
#[tokio::test(start_paused = true)]
async fn a_stop_comes_before_a_blink_is_over() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["open the mail"]), [after(9000, PRESS)]).await;
            call.hear(speech(600)).await;
            call.hear(quiet(540)).await;
            call.live.stop();
            call.hear(quiet(2000)).await;
            assert_eq!((call.model.turns(), call.thinks()), (1, vec![]));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn without_internet_there_is_nothing_to_think_about() {
    LocalSet::new()
        .run_until(async {
            let call = asked(&["(cough)"], [after(9000, PRESS), after(1000, PRESS)]).await;
            call.loses_internet().await;
            call.hear(quiet(100)).await;
            assert_eq!(call.thinks(), [false]);
            // A noise breaks nothing off, and does not bring it back either.
            call.say().await;
            assert_eq!(call.thinks(), [false; 0]);
            call.world.online.set(true);
            call.hear(quiet(500)).await;
            assert_eq!(call.thinks(), [true]);
            call.hear(quiet(1000)).await;
            assert_eq!((call.lines().len(), call.thinks()), (1, vec![false]));
        })
        .await;
}

/// What opens is there after the first look. For what takes longer they see when it looks
/// again, and not that it thinks all the while.
#[tokio::test(start_paused = true)]
async fn while_it_waits_for_the_screen_it_does_not_think() {
    LocalSet::new()
        .run_until(async {
            let call = asked(&[], repeat_n(after(1000, "LOOK"), 9)).await;
            call.hear(quiet(20_000)).await;
            assert_eq!(call.model.turns(), 4);
            assert_eq!(call.thinks(), [false, true, false, true, false], "not the first time");
        })
        .await;
}

/// Nobody talks then, so that needs no moment to be sure.
#[tokio::test(start_paused = true)]
async fn it_thinks_about_how_a_job_ended_too() {
    LocalSet::new()
        .run_until(async {
            let replies = ["delegate \"tidy up\"\nDONE".into(), after(2000, "It is tidy now.")];
            let call = Call::start(ok(&["tidy the desktop"]), replies).await;
            call.world.desk.jobs_take.set(Duration::from_secs(5));
            call.say().await;
            assert_eq!(call.thinks(), [false; 0], "the job has a label of its own");
            call.hear(quiet(5000)).await;
            assert_eq!(call.thinks(), [true]);
            call.hear(quiet(2000)).await;
            assert_eq!(
                (call.news().pop(), call.thinks()),
                (Some(says("It is tidy now.")), vec![false])
            );
        })
        .await;
}

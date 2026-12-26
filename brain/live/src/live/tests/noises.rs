use dardo_speech::in_doubt;

use super::*;

#[tokio::test(start_paused = true)]
async fn a_noise_matters_only_when_it_stopped_something() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["(cough)", "type hello", "[noise]"]), [PRESS, PRESS]).await;
            call.say().await;
            assert_eq!(call.model.turns(), 0);
            assert_eq!(call.news(), [News::Talking(true), News::Talking(false)]);
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            call.say().await;
            assert_eq!(call.model.turns(), 2);
            assert!(call.model.prompt(1).contains("[Dardo note] A noise interrupted you"));
        })
        .await;
}

/// A cough comes out as "Mm-hmm.", too. To a question it may be the answer.
#[tokio::test(start_paused = true)]
async fn a_murmur_counts_only_when_something_was_asked() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["Mm-hmm.", "type hello", "Ajá.", "Uh-huh."]);
            let call = Call::start(said, [PRESS, "DONE Shall I go on?", "DONE"]).await;
            call.say().await;
            assert_eq!(call.model.turns(), 0);
            assert_eq!(call.news(), [News::Talking(true), News::Talking(false)]);
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            call.say().await;
            let told = call.model.prompt(1);
            assert!(
                told.contains("[Dardo note] A noise interrupted you") && !told.contains("Ajá"),
                "{told}"
            );
            call.say().await;
            assert!(call.model.prompt(2).contains("[the user said] Uh-huh."));
        })
        .await;
}

/// With an open microphone and nobody talking, the speech model writes "Yeah" again and
/// again, and is not sure of it. To a question it may be the answer.
#[tokio::test(start_paused = true)]
async fn a_word_in_doubt_counts_only_when_something_was_asked() {
    LocalSet::new()
        .run_until(async {
            let (yeah, thanks) = (in_doubt("Yeah."), in_doubt("Thank you."));
            let said = ok(&[&yeah, &thanks, "type hello", &thanks, &yeah, "Yeah."]);
            let replies = [PRESS, "DONE Shall I go on?", "DONE", "DONE"];
            let call = Call::start(said, replies).await;
            for _ in [&yeah, &thanks] {
                call.say().await;
                assert_eq!(call.model.turns(), 0);
                assert_eq!(call.news(), [News::Talking(true), News::Talking(false)]);
            }
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            call.say().await;
            let told = call.model.prompt(1);
            assert!(
                told.contains("[Dardo note] A noise interrupted you") && !told.contains("Thank"),
                "{told}"
            );
            call.say().await;
            assert!(call.model.prompt(2).contains("[the user said] Yeah."));
            call.say().await;
            assert_eq!(call.model.turns(), 4, "one that it is sure of always counts");
        })
        .await;
}

/// The ears did not know yet that a line waits.
#[tokio::test(start_paused = true)]
async fn a_yes_in_doubt_answers_a_line_as_any_other() {
    LocalSet::new()
        .run_until(async {
            let yes = in_doubt("Yes.");
            let call = Call::start(ok(&["write to Ana", &yes]), ["press tab\nDONE"]).await;
            let desk = &call.world.desk;
            desk.ask("may I press tab?");
            call.say().await;
            assert_eq!(desk.answers.take(), []);
            call.say().await;
            assert_eq!(desk.answers.take(), [Says::Yes]);
            assert_eq!(call.model.turns(), 1);
        })
        .await;
}

const TOUR: &str = "show 3000\npress control+tab\nshow 3000\npress control+tab\nDONE";

#[tokio::test(start_paused = true)]
async fn a_cough_takes_no_time_from_them_to_look() {
    for cough in ["(cough)", "Mm-hmm."] {
        LocalSet::new()
            .run_until(async {
                let call = Call::start(ok(&["go through my tabs", cough]), [TOUR]).await;
                call.say().await;
                call.news();
                call.hear(quiet(1000)).await;
                call.say().await;
                assert_eq!(call.news(), [News::Talking(true), News::Talking(false)], "{cough}");
                assert_eq!(call.lines(), [""; 0]);
                call.hear(quiet(600)).await;
                assert_eq!(call.lines(), ["press control+tab"], "after three seconds");
                call.hear(quiet(2800)).await;
                assert_eq!(call.lines().len(), 1);
                call.hear(quiet(200)).await;
                assert_eq!((call.lines().len(), call.model.turns()), (2, 1));
            })
            .await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_cough_that_begins_like_a_word_is_still_one() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&[
                "go through my tabs",
                "What?",
                "(cough)",
                "Back.",
                "open",
                "open the mail",
            ]);
            let call = Call::start(said, [TOUR, "SILENT", PRESS, PRESS]).await;
            let two_bursts = [speech(300), quiet(300), speech(300), quiet(700)].concat();
            call.say().await;
            call.hear(two_bursts.clone()).await;
            assert_eq!(call.model.turns(), 1);
            call.hear(quiet(1300)).await;
            assert_eq!(call.lines(), ["press control+tab"], "in its time");
            call.say().await;
            assert!(
                call.model
                    .prompt(1)
                    .contains("[the user said] Back.\n\n[Dardo note] Those words")
            );
            // Nobody looks at anything now, and the model begins at the
            // first word again.
            call.hear(two_bursts).await;
            let told = call.model.prompt(2);
            assert!(
                told.contains("[the user said] open") && !told.contains("mail"),
                "{told}"
            );
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_cough_ends_what_comes_after_their_time_to_look() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["go through my tabs", "(cough)"]), [TOUR, "SILENT"]).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.say().await;
            call.hear(quiet(3000)).await;
            assert_eq!(call.lines(), ["press control+tab"], "it is under way");
            call.say().await;
            let told = call.model.prompt(1);
            assert!(told.contains("press control+tab (broken off: "), "{told}");
            assert!(told.contains("[Dardo note] A noise interrupted you"), "{told}");
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn nothing_goes_on_from_the_moment_they_talk() {
    LocalSet::new()
        .run_until(async {
            let said = ok(&["go through my tabs", "no, only the first one", "(cough)"]);
            let call = Call::start(said, [TOUR, PRESS, "SILENT"]).await;
            call.say().await;
            call.hear(quiet(2400)).await;
            call.world.desk.takes.set(Duration::from_secs(9));
            call.hear(speech(900)).await;
            assert_eq!(call.lines(), [""; 0], "their time was over by then");
            call.hear(quiet(700)).await;
            let told = call.model.prompt(1);
            assert!(told.contains("show 3000 (broken off: "), "{told}");
            assert!(told.contains("press control+tab (not run: the user started talking over you)"));
            assert!(told.contains("[the user said] no, only the first one\n\n[Dardo note] Those words"));
            assert_eq!(call.lines(), ["press tab"]);
            // What it does now is no time to look, and a noise ends it.
            call.say().await;
            assert!(call.model.prompt(2).contains("[Dardo note] A noise interrupted you"));
        })
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_stop_while_they_look_is_the_end_of_it() {
    LocalSet::new()
        .run_until(async {
            let call = Call::start(ok(&["go through my tabs", "stop"]), [TOUR]).await;
            call.say().await;
            call.hear(quiet(2400)).await;
            call.say().await;
            sleep(Duration::from_secs(9)).await;
            assert_eq!((call.lines(), call.model.turns()), (vec![], 1));
            assert_eq!(call.world.desk.stops.get(), 1);
        })
        .await;
}

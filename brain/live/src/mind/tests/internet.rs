use super::*;

/// Longer than any reply takes.
const AWAY: Duration = Duration::from_secs(600);

#[tokio::test(start_paused = true)]
async fn without_internet_a_request_waits_and_then_sees_the_screen_as_it_is() {
    let world = World::new();
    let model = ScriptedModel::new(["press tab\nDONE Done."]);
    world.online.set(false);
    let comes_back = async {
        sleep(AWAY).await;
        assert_eq!(
            (model.turns(), world.desk.news.take()),
            (0, vec![says(ENGLISH.meanwhile.offline)])
        );
        world.ring.push(view(world.clock.now(), 400, 300, 90));
        world.online.set(true);
    };
    let (ended, ()) = join(answer(&world, &model, "press accept", true), comes_back).await;
    assert!(matches!(ended, Answer::Given(words) if words == "Done."));
    assert_eq!(
        (&*world.desk.lines.borrow(), model.turns()),
        (&vec!["press tab".into()], 1)
    );
    let look = LOOK.replace("320x240", "400x300");
    assert_eq!(model.prompt(0), format!("press accept\n\n{WAITED}\n\n{look}"));
}

/// A reply that is written in these pieces, one a second.
fn written(pieces: &[&str]) -> Script {
    Script {
        deltas: pieces.iter().map(|&piece| piece.into()).collect(),
        between: Duration::from_secs(1),
        ..Script::default()
    }
}

/// It gets this reply, and after half a second the internet goes.
async fn loses_the_internet(reply: Script, away: Duration) -> (World, Rc<ScriptedModel>) {
    let world = World::new();
    // Longer than the reply has left.
    world.desk.takes.set(Duration::from_secs(4));
    let model = ScriptedModel::new([reply, "press enter\nDONE Done.".into()]);
    let goes = async {
        sleep(Duration::from_millis(500)).await;
        world.online.set(false);
        sleep(away).await;
        world.online.set(true);
    };
    join(answer(&world, &model, "fill it in", true), goes).await;
    (world, model)
}

#[tokio::test(start_paused = true)]
async fn a_reply_that_loses_the_internet_goes_on_from_what_it_did() {
    let long = written(&["press tab\n", "I am at it.\n", "press sp", "ace\nDONE"]);
    let (world, model) = loses_the_internet(long, AWAY).await;
    assert_eq!(*world.desk.lines.borrow(), ["press tab", "press enter"]);
    assert_eq!(*world.desk.news.borrow(), [says("Done.")]);
    assert_eq!(
        model.prompt(1),
        format!("[what came of your commands]\npress tab (ok)\n\n{CUT_OFF}\n\n{WAITED}\n\n{LOOK}")
    );
    assert_eq!(model.readied.get(), 3, "nor does it write for nobody meanwhile");
}

#[tokio::test(start_paused = true)]
async fn an_error_without_internet_is_no_failure() {
    let failed = Script {
        error: Some(ModelError::other("no way to it")),
        ..written(&["press tab\n"])
    };
    let (world, model) = loses_the_internet(failed, AWAY).await;
    assert_eq!(*world.desk.lines.borrow(), ["press tab", "press enter"]);
    assert!(model.prompt(1).contains(CUT_OFF));
}

#[tokio::test(start_paused = true)]
async fn another_network_is_not_worth_a_word() {
    const CHANGES: Duration = Duration::from_millis(1900);
    let long = written(&["press tab\n", "", "", "press space\nDONE"]);
    let (world, model) = loses_the_internet(long, CHANGES).await;
    assert_eq!(*world.desk.lines.borrow(), ["press tab", "press space"]);
    assert_eq!(model.turns(), 1, "it breaks no reply off");

    let world = World::new();
    let model = ScriptedModel::new(["DONE Done."]);
    world.online.set(false);
    let comes_back = async {
        sleep(CHANGES).await;
        assert_eq!(model.turns(), 0);
        world.online.set(true);
    };
    join(answer(&world, &model, "press accept", true), comes_back).await;
    assert_eq!(*world.desk.news.borrow(), [says("Done.")]);
    assert_eq!(model.prompt(0), format!("press accept\n\n{LOOK}"));
}

/// It is there again by then, or it was only that connection.
#[tokio::test(start_paused = true)]
async fn a_reply_that_loses_its_connection_goes_on_at_once() {
    let world = World::new();
    let lost = |reply: Script| Script {
        error: Some(ModelError::network("the connection was lost")),
        ..reply
    };
    let model = ScriptedModel::new([lost(written(&["press tab\n", "press sp"])), "press enter\nDONE".into()]);
    let ended = answer(&world, &model, "fill it in", true).await;
    assert!(ended.problem(ENGLISH).is_none());
    assert_eq!(*world.desk.lines.borrow(), ["press tab", "press enter"]);
    assert_eq!(
        model.prompt(1),
        format!("[what came of your commands]\npress tab (ok)\n\n{CUT_OFF}\n\n{LOOK}")
    );
    // Where nothing came of it, the next one would fail as well.
    let model = ScriptedModel::new([lost(Script::default())]);
    let ended = answer(&world, &model, "fill it in", true).await;
    assert!(ended.problem(ENGLISH).is_some());
    assert_eq!(model.turns(), 1);
}

#[tokio::test(start_paused = true)]
async fn whoever_gets_no_answer_hears_of_it_and_can_go_on() {
    let world = World::new();
    let refused = ModelError::refused(Some("a filter")).into();
    let model = ScriptedModel::new(["DONE Hi.".into(), refused, Script::from("DONE Yes.")]);
    let mut mind = mind(&world, &model);
    let mut ends = vec![];
    for words in ["hello", "what nobody should ask", "open the mail"] {
        mind.history.tell(words);
        let answer = mind.answer(words, None, false, &SetOnce::new_with(Some(()))).await;
        ends.push(answer.problem(Tongue::SPANISH.texts()).map(|problem| problem.what));
    }
    let says = "El modelo no ha contestado a eso. Prueba a decirlo de otra manera.";
    assert_eq!(ends, [None, Some(says.into()), None]);
    assert_eq!(model.prompt(2), format!("open the mail\n\n{NO_LOOK}"));
    let all = mind.history.next_message(true);
    assert!(all.contains("hello") && !all.contains("nobody"), "{all}");
}

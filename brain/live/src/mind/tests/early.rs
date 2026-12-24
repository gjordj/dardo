use super::*;

#[tokio::test(start_paused = true)]
async fn a_command_runs_while_the_rest_is_still_written() {
    let world = World::new();
    let model = ScriptedModel::new([Script {
        deltas: vec!["press tab\n".into(), "DONE Done.".into()],
        between: Duration::from_secs(5),
        ..Script::default()
    }]);
    let early = timeout(
        Duration::from_secs(1),
        answer(&world, &model, "go to the next one", false),
    )
    .await;
    assert!(early.is_err());
    assert_eq!(*world.desk.lines.borrow(), ["press tab"]);
}

#[tokio::test(start_paused = true)]
async fn nothing_runs_or_shows_until_the_user_has_finished() {
    let world = World::new();
    for reply in ["press tab\nDONE", "It is three.", "", OPEN] {
        let model = match reply {
            "" => ScriptedModel::new([Script::from(ModelError::other("no network"))]),
            OPEN => ScriptedModel::new(["DONE"]),
            reply => ScriptedModel::new([Script::from(reply)]),
        };
        world.desk.first.replace(Some(OPEN.into()).filter(|_| reply == OPEN));
        let mut mind = mind(&world, &model);
        mind.history.tell("hello");
        let first = mind.tools.first_step("hello").await;
        let sure = SetOnce::new();
        let mut work = std::pin::pin!(mind.answer("hello", first, false, &sure));
        assert!(timeout(Duration::from_secs(9), work.as_mut()).await.is_err());
        assert!(world.desk.lines.borrow().is_empty() && world.desk.news.borrow().is_empty());
        sure.set(()).unwrap();
        let problems = usize::from(work.await.problem(Tongue::English).is_some());
        let (lines, news) = (world.desk.lines.take(), world.desk.news.take());
        assert_eq!(lines.len() + news.len() + problems, 1, "{lines:?} {news:?}");
    }
}

/// The model that answers so after two seconds.
fn slow(reply: &str) -> Script {
    Script {
        before_first: Duration::from_secs(2),
        ..Script::from(reply)
    }
}

#[tokio::test(start_paused = true)]
async fn what_a_request_begins_with_does_not_wait_for_the_model() {
    let world = World::new();
    world.desk.first.replace(Some(OPEN.into()));
    let model = ScriptedModel::new([slow("press cmd+l\nDONE Here.")]);
    let meanwhile = async {
        sleep(Duration::from_secs(1)).await;
        world.desk.lines.borrow().clone()
    };
    let words = "open Safari and go to the address";
    let (_, lines) = futures_util::future::join(answer(&world, &model, words, false), meanwhile).await;
    assert_eq!(lines, [OPEN]);
    assert_eq!(*world.desk.lines.borrow(), [OPEN, "press cmd+l"]);
    assert_eq!(
        (world.desk.turns.get(), model.turns()),
        (1, 1),
        "nothing acts between them"
    );
    assert_eq!(*world.desk.news.borrow(), [says("Here.")]);
    let told = model.prompt(0);
    assert!(
        told.starts_with(&format!(
            "{words}\n\n{LOOK}\n\n[Dardo note] The first line of your reply is"
        )),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn the_model_hears_what_came_of_what_the_request_began_with() {
    for (reply, came) in [
        ("press tab", format!("{OPEN} (ok)\npress tab (ok)")),
        (
            "press tab\nDONE Here.",
            format!("{OPEN} (error: gone)\npress tab (not run: the one before it did not finish)"),
        ),
        ("Here.", format!("{OPEN} (error: gone)\n\n{NOT_SHOWN}")),
    ] {
        let world = World::new();
        world.desk.first.replace(Some(OPEN.into()));
        if came.contains("gone") {
            world.desk.ends.borrow_mut().push_back(Ok(How::Failed("gone".into())));
        }
        let model = ScriptedModel::new([reply, "That is all."]);
        answer(&world, &model, "open Safari and look", true).await;
        assert_eq!(*world.desk.news.borrow(), [says("That is all.")], "{reply}");
        let told = model.prompt(1);
        assert!(
            told.starts_with(&format!("[what came of your commands]\n{came}\n\n[A ")),
            "{told}"
        );
    }
    // All that it wants is to see that.
    let world = World::new();
    world.desk.first.replace(Some(OPEN.into()));
    let model = ScriptedModel::new(["LOOK", "At **seven**."]);
    answer(&world, &model, "open Mail and tell me when it leaves", false).await;
    assert_eq!(
        model.prompt(1),
        format!("[what came of your commands]\n{OPEN} (ok)\n\n{LOOK}")
    );
    assert_eq!(*world.desk.news.borrow(), [says("At **seven**.")]);
}

#[tokio::test(start_paused = true)]
async fn remembers_what_ran_before_it_had_written_anything() {
    let world = World::new();
    world.desk.first.replace(Some(OPEN.into()));
    let model = ScriptedModel::new([slow("press cmd+l\nDONE"), "SILENT".into()]);
    let mut mind = mind(&world, &model);
    let words = "open Safari and find a flight";
    mind.history.tell(words);
    let first = mind.tools.first_step(words).await;
    let sure = SetOnce::new_with(Some(()));
    let work = mind.answer(words, first, true, &sure);
    assert!(timeout(Duration::from_secs(1), work).await.is_err());
    mind.break_off("not run: the user started talking over you", false);
    mind.history.tell("in Chrome");
    mind.answer("", None, false, &sure).await;
    assert_eq!(
        model.prompt(1),
        format!("[what came of your commands]\n{OPEN} (ok)\n\nin Chrome\n\n{KNOWN}")
    );
}

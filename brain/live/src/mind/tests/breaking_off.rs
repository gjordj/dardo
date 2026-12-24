use super::*;

#[tokio::test(start_paused = true)]
async fn remembers_what_was_broken_off() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(5));
    let model = ScriptedModel::new(["task \"buy milk\"\npress tab\npress enter\nDONE", "SILENT"]);
    let mut mind = mind(&world, &model);
    mind.history.tell("fill in the form");
    let sure = SetOnce::new_with(Some(()));
    assert!(
        timeout(Duration::from_secs(1), mind.answer("", None, false, &sure))
            .await
            .is_err()
    );
    assert!(!world.desk.is_acting(), "the turn was given back");
    mind.break_off("not run: the user stopped it", false);
    mind.answer("", None, false, &sure).await;
    assert_eq!(
        model.prompt(1),
        format!(
            "[what came of your commands]\ntask \"buy milk\" (ok)\npress tab (broken off: it may be \
             done, or a part of it)\npress enter (not run: the user stopped it)\n\n{NO_LOOK}"
        )
    );
    assert_eq!(*world.desk.lines.borrow(), ["press tab"]);
}

#[tokio::test(start_paused = true)]
async fn what_waited_for_a_yes_was_not_run() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(5));
    let model = ScriptedModel::new(["press tab\npress enter\nDONE", "SILENT"]);
    let mut mind = mind(&world, &model);
    let sure = SetOnce::new_with(Some(()));
    let _ = timeout(Duration::from_secs(7), mind.answer("", None, false, &sure)).await;
    mind.break_off("not run: no", true);
    let order = Order {
        is_harmless: false,
        acts: true,
        run: Box::pin(pending()),
    };
    let _ = timeout(Duration::from_secs(1), mind.carry_out(Some(order), None, false, &sure)).await;
    mind.break_off("not run: no", true);
    mind.answer("", None, false, &sure).await;
    assert_eq!(
        model.prompt(1),
        format!(
            "[what came of your commands]\npress tab (ok)\npress enter (not run: no)\n\n[Dardo note] That \
             was not run: no.\n\n{NO_LOOK}"
        )
    );
}

/// The model would do it again.
#[tokio::test(start_paused = true)]
async fn an_order_that_was_broken_off_may_be_done() {
    let world = World::new();
    let model = ScriptedModel::new(["SILENT"]);
    let mut mind = mind(&world, &model);
    let sure = SetOnce::new_with(Some(()));
    for seconds in [0, 5] {
        let next_song = Order {
            is_harmless: true,
            acts: true,
            run: Box::pin(async move {
                sleep(Duration::from_secs(seconds)).await;
                Ordered::Done("press nexttrack (ok)".into())
            }),
        };
        let _ = timeout(
            Duration::from_secs(1),
            mind.carry_out(Some(next_song), None, false, &sure),
        )
        .await;
        mind.break_off("not run", false);
    }
    mind.break_off("not run", false);
    mind.answer("", None, false, &sure).await;
    assert_eq!(
        model.prompt(0),
        format!(
            "Earlier in this conversation:\n\n[user]\n[Dardo note] That is done: press nexttrack \
             (ok).\n\n[user]\n[Dardo note] That was broken off: it may be done, or a part of it.\n\n{NO_LOOK}"
        )
    );
}

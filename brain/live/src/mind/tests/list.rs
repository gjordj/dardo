use super::*;

#[tokio::test(start_paused = true)]
async fn crosses_off_what_is_done_as_it_is_done() {
    let world = World::new();
    world.desk.takes.set(Duration::from_secs(1));
    let model = ScriptedModel::new([
        "open \"Mail\"\nplan \"Find it\" \"Copy it\" \"Send it\"\nclick 1 1\ntick",
        "press COMMAND+c\ntick\nclick 2 2\ntick\nDONE Sent.",
    ]);
    let mut mind = mind(&world, &model);
    mind.history.tell("send it to Ana");
    let sure = SetOnce::new_with(Some(()));
    // What came, and how many lines had begun: the next one does as soon as a part is crossed off.
    let seen = RefCell::new(vec![]);
    let look = || {
        let ran = world.desk.lines.borrow().len();
        let news = world.desk.news.take().into_iter();
        seen.borrow_mut().extend(news.map(|news| (ran, news)));
    };
    let watch = async {
        loop {
            look();
            sleep(Duration::from_millis(100)).await;
        }
    };
    tokio::select! {
        _ = mind.answer("", None, true, &sure) => {}
        () = watch => {}
    }
    look();
    let plan = |done| list(&["Find it", "Copy it", "Send it"], done);
    assert_eq!(
        *seen.borrow(),
        [
            (2, plan(0)),
            (2, plan(1)),
            (4, plan(2)),
            (4, plan(3)),
            (4, says("Sent."))
        ],
        "each part when it is done"
    );
    let told = model.prompt(1);
    assert!(
        told.contains("[what came of your commands]\nopen \"Mail\" (ok)\nclick 1 1 (ok)\n\n"),
        "{told}"
    );
}

#[tokio::test(start_paused = true)]
async fn is_not_done_before_all_of_the_list_is() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"Pay it\" \"Raise the limit\"\nclick 1 1\nDONE Raised.",
        "tick\nclick 2 2\ntick\nDONE Both.",
    ]);
    answer(&world, &model, "pay it and raise the limit", true).await;
    let parts = ["Pay it", "Raise the limit"];
    let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("Both.")];
    assert_eq!(world.desk.news.take(), seen, "the first words were not true");
    let told = model.prompt(1);
    let still = "[Dardo note] Still on the list: \"Pay it\", \"Raise the limit\". ";
    assert!(told.contains(still) && told.contains(NOT_TOLD), "{told}");
}

/// It cannot be done, or they do not want it any more.
#[tokio::test(start_paused = true)]
async fn is_asked_once_for_what_it_leaves_on_the_list() {
    for says_so in ["DONE Only that.", "Only that."] {
        let world = World::new();
        let begins = "plan \"Pay it\" \"Raise the limit\"\nclick 1 1\ntick";
        let model = ScriptedModel::new([begins, says_so, says_so, "click 2 2\nDONE Open."]);
        let mut mind = mind(&world, &model);
        mind.history.tell("pay it and raise the limit");
        let sure = SetOnce::new_with(Some(()));
        mind.carry_out(None, None, true, &sure).await;
        assert_eq!(model.turns(), 3, "{says_so}");
        let news = world.desk.news.take();
        assert_eq!(news[news.len() - 2..], [list(&[], 0), says("Only that.")], "{says_so}");
        mind.history.tell("open Notes");
        mind.carry_out(None, None, true, &sure).await;
        assert_eq!(model.turns(), 4, "nothing is left of it");
    }
}

#[tokio::test(start_paused = true)]
async fn is_asked_again_when_it_went_on_and_left_more() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"One\" \"Two\" \"Three\"\nclick 1 1\ntick\nDONE",
        "click 2 2\ntick\nDONE",
        "click 3 3\ntick\nDONE All.",
    ]);
    answer(&world, &model, "all three", true).await;
    assert_eq!(world.desk.lines.borrow().len(), 3);
    assert!(model.prompt(1).contains("Still on the list: \"Two\", \"Three\"."));
    assert!(model.prompt(2).contains("Still on the list: \"Three\"."));
    assert_eq!(world.desk.news.borrow().last(), Some(&says("All.")));
}

#[tokio::test(start_paused = true)]
async fn the_list_waits_for_what_they_have_to_say() {
    let world = World::new();
    let model = ScriptedModel::new([
        "plan \"Open the cards\" \"Pay it\"\nclick 1 1\ntick",
        "With which one?",
        "DONE It is five.",
        "click 2 2\ntick\nDONE Paid.",
    ]);
    let mut mind = mind(&world, &model);
    let sure = SetOnce::new_with(Some(()));
    let parts = ["Open the cards", "Pay it"];
    for (said, seen) in [
        (
            "pay it, and show me the cards first",
            vec![list(&parts, 0), list(&parts, 1), says("With which one?")],
        ),
        ("what time is it?", vec![says("It is five.")]),
        ("the blue one", vec![list(&parts, 2), says("Paid.")]),
    ] {
        mind.history.tell(said);
        mind.carry_out(None, None, true, &sure).await;
        assert_eq!(world.desk.news.take(), seen, "{said}");
    }
    assert_eq!(model.turns(), 4, "nobody asks it for what waits for them");
}

/// The parts that it wrote down for one thing they asked for before are
/// also in the way of being done with another.
#[tokio::test(start_paused = true)]
async fn what_they_ask_for_in_between_is_not_all() {
    for asks in [
        "Raised. With which one do I pay?",
        "DONE Raised. With which one do I pay? I see two.",
    ] {
        let world = World::new();
        let model = ScriptedModel::new([
            "plan \"Open the cards\" \"Pay it\"\nclick 1 1\ntick",
            "With which one?",
            "click 3 3\nDONE Raised.",
            asks,
        ]);
        let mut mind = mind(&world, &model);
        let sure = SetOnce::new_with(Some(()));
        for said in ["pay it, and show me the cards first", "raise the limit of that one"] {
            mind.history.tell(said);
            mind.carry_out(None, None, true, &sure).await;
        }
        assert!(model.prompt(3).contains("Still on the list: \"Pay it\". "));
        assert_eq!(
            world.desk.news.borrow().last(),
            Some(&says(asks.trim_start_matches("DONE ")))
        );
        assert_eq!(mind.tools.left(), ["Pay it"], "it waits for their word");
    }
}

/// Nobody can tell from the reply alone: it is written before that.
#[tokio::test(start_paused = true)]
async fn a_part_whose_last_command_did_nothing_is_not_crossed_off() {
    let parts = ["Pay it", "Close it"];
    for line in ["click 10 20", "press enter", "press cmd+c"] {
        let reply = format!("plan \"Pay it\" \"Close it\"\n{line}\ntick\npress cmd+x\ntick\nDONE Both.");
        let (news, told, took) = done(&reply, true).await;
        let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("Both.")];
        assert_eq!((news, told.len()), (seen.into(), 0), "{line}");
        let shows = if line == "press cmd+c" { 0 } else { 100 };
        assert_eq!(took, Duration::from_millis(shows), "{line}");
    }
    let world = World::new();
    world.desk.posted.set(Some(Posted {
        at: 0.0,
        client_at: None,
    }));
    let model = ScriptedModel::new([
        "plan \"Pay it\" \"Close it\"\nclick 10 20\ntick\npress cmd+x\ntick\nDONE Both.",
        "tick\npress cmd+x\ntick\nDONE It was paid.",
    ]);
    answer(&world, &model, "pay it and close it", true).await;
    let seen = [list(&parts, 0), list(&parts, 1), list(&parts, 2), says("It was paid.")];
    assert_eq!(*world.desk.news.borrow(), seen, "it has looked, and says that it was");
    assert_eq!(*world.desk.lines.borrow(), ["click 10 20", "press cmd+x"]);
    let told = model.prompt(1);
    assert!(
        told.contains(&format!("\ntick ({DID_NOTHING})\npress cmd+x (not run: ")),
        "{told}"
    );
}

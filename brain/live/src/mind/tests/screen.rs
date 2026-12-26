use super::*;
use std::iter::repeat_n;
use tokio::time::sleep_until;

#[tokio::test(start_paused = true)]
async fn gets_the_screen_when_it_asks_or_points_without_one() {
    for first in ["LOOK", "click 5 5\nDONE"] {
        let world = World::new();
        let model = ScriptedModel::new([first, "click 100 50\nDONE"]);
        answer(&world, &model, "go ahead", false).await;
        assert_eq!(model.prompt(0), format!("go ahead\n\n{NO_LOOK}"));
        assert!(model.prompt(1).ends_with(LOOK));
        assert_eq!(*world.desk.lines.borrow(), ["click 100 50"], "{first}");
    }
    // It may name what it wants without having seen it.
    let world = World::new();
    world.desk.shows([button("Send", 100, 40)]);
    let model = ScriptedModel::new(["click @'Send'\nDONE"]);
    answer(&world, &model, "press send", false).await;
    assert_eq!(
        (&*world.desk.lines.borrow(), model.turns()),
        (&vec!["click 120 50".into()], 1)
    );
}

/// Asks it on a screen that shows something new after so many milliseconds,
/// where it begins to answer after so many. When it was asked again, and how
/// many pictures it has got by then.
async fn asked_again(changes: Option<u64>, thinks: u64, reply: &str) -> (u128, usize) {
    let world = World::new();
    let first = Script {
        before_first: Duration::from_millis(thinks),
        ..Script::from(reply)
    };
    let model = ScriptedModel::new([first, "click 100 50\nDONE".into()]);
    let start = Instant::now();
    let opens = async {
        if let Some(ms) = changes {
            sleep(Duration::from_millis(ms)).await;
            world.push_screen(world.clock.now(), Some((90, 90)));
        }
        let is_asked = async {
            while model.turns() < 2 {
                sleep(Duration::from_millis(10)).await;
            }
        };
        let _ = timeout(Duration::from_secs(9), is_asked).await;
        start.elapsed().as_millis()
    };
    let (_, at) = join(answer(&world, &model, "go ahead", true), opens).await;
    assert_eq!(model.turns(), 2, "its work was over: {reply}");
    assert!(model.prompt(1).ends_with(LOOK), "{}", model.prompt(1));
    assert_eq!(*world.desk.lines.borrow(), ["click 100 50"], "{reply}");
    let images = model.sent.borrow().iter().map(|sent| sent.images).sum();
    (at, images)
}

/// What it opened is on its way. That it sees nothing of it yet is no end.
#[tokio::test(start_paused = true)]
async fn waits_for_the_screen_when_it_asks_for_the_one_that_it_has() {
    assert_eq!(asked_again(Some(400), 0, "LOOK").await, (550, 2));
    assert_eq!(asked_again(Some(400), 0, "It is not there yet.\nLOOK").await, (550, 2));
    assert_eq!(asked_again(None, 0, "LOOK").await, (1000, 2), "nothing comes");
    // It came meanwhile. The two pictures are compared on another thread, and by then
    // this has looked once.
    assert_eq!(asked_again(Some(400), 2000, "LOOK").await, (2010, 2));
}

/// Asks a model that writes LOOK so many times, on a screen that shows something new at
/// these seconds. How it ended, and at which seconds the model was asked.
async fn waited(looks: usize, shows_new: impl IntoIterator<Item = u64>) -> (Answer, Vec<u64>) {
    let world = World::new();
    let model = ScriptedModel::new(repeat_n("LOOK", looks).chain(["click 100 50\nDONE"]));
    let mut mind = mind(&world, &model);
    mind.most_steps = usize::MAX;
    mind.history.tell("send it once it is made");
    let (start, is_over) = (Instant::now(), Cell::new(false));
    let work = async {
        let ended = mind.answer("", None, true, &SetOnce::new_with(Some(()))).await;
        is_over.set(true);
        ended
    };
    let watches = async {
        let mut asked = vec![];
        loop {
            // The last reply can end the work in the same moment.
            if model.turns() > asked.len() {
                asked.push(start.elapsed().as_secs());
            }
            if is_over.get() {
                return asked;
            }
            sleep(Duration::from_millis(100)).await;
        }
    };
    let shows = async {
        for at in shows_new {
            sleep_until(start + Duration::from_secs(at)).await;
            world.show_another();
        }
    };
    join(join(work, watches), shows).await.0
}

/// A film that is being made takes a while. That is no circle, and it costs few replies.
#[tokio::test(start_paused = true)]
async fn waits_longer_each_time_for_what_takes_long() {
    let (ended, asked) = waited(8, [100]).await;
    assert!(matches!(ended, Answer::Given(_)), "{ended:?}");
    assert_eq!(asked, [0, 1, 2, 4, 8, 16, 32, 64, 100], "as soon as it is there");
    let (_, asked) = waited(12, 1..=60).await;
    assert!(*asked.last().unwrap() >= 20, "a film plays there: {asked:?}");
    let (ended, asked) = waited(99, []).await;
    let told = ended.problem(Tongue::SPANISH.texts()).unwrap().what;
    assert_eq!(told, "Lo que esperaba no ha llegado, así que lo dejo.");
    assert_eq!((asked.len(), asked[8..11].to_vec()), (37, vec![124, 184, 244]));
    assert!((1800..1860).contains(asked.last().unwrap()));
}

#[tokio::test(start_paused = true)]
async fn says_so_when_there_is_nothing_to_see() {
    let world = World::new();
    world.hold.report(Some("a password field".into()));
    let model = ScriptedModel::new(["LOOK", "click 5 5\nDONE", "I cannot see the screen."]);
    answer(&world, &model, "go ahead", false).await;
    assert_eq!(model.prompt(1), "[The screen cannot be shown now: a password field.]");
    assert!(model.prompt(2).contains("you have no screenshot to point in"));
    assert!(model.sent.borrow().iter().all(|sent| sent.images == 0));
    assert!(world.desk.lines.borrow().is_empty());
    assert_eq!(*world.desk.news.borrow(), [says("I cannot see the screen.")]);
    world.desk.first.replace(Some(OPEN.into()));
    let model = ScriptedModel::new(["DONE"]);
    answer(&world, &model, "open Safari and go on", false).await;
    assert!(!model.prompt(0).contains("LOOK"), "it would see nothing");
}

#[tokio::test(start_paused = true)]
async fn points_again_when_the_screen_changed_there() {
    let world = World::new();
    let slow = Script {
        before_first: Duration::from_millis(30),
        ..Script::from("click 100 100\nDONE")
    };
    let model = ScriptedModel::new([slow.clone(), "click 9 9\nDONE".into()]);
    let changes = async {
        sleep(Duration::from_millis(10)).await;
        world.push_screen(1.0, Some((90, 90)));
    };
    futures_util::future::join(answer(&world, &model, "press accept", true), changes).await;
    assert_eq!(*world.desk.lines.borrow(), ["click 9 9"]);
    assert!(model.prompt(1).contains("the screen changed after that screenshot"));
}

/// Asks it something on a screen with this mark, and answers with how many
/// pictures went along and what was said of the screen.
async fn shown(
    world: &World,
    mind: &mut Mind,
    model: &ScriptedModel,
    mark: Option<Area>,
    look: bool,
) -> (usize, String) {
    world.ring.push(marked(world.clock.now(), mark.as_slice()));
    mind.history.tell("go on");
    mind.answer("", None, look, &SetOnce::new_with(Some(()))).await;
    let images = model.sent.borrow().last().unwrap().images;
    let said = model.prompt(model.turns() - 1);
    (images, said.lines().last().unwrap().to_owned())
}

#[tokio::test(start_paused = true)]
async fn a_screenshot_that_it_has_is_not_sent_again() {
    let world = World::new();
    let model = ScriptedModel::new(["DONE"; 10]);
    let mut mind = mind(&world, &model);
    let area = |x, y, w, h| Some(Area { x, y, w, h });
    let (sent, kept, none) = ((1, LOOK.to_owned()), (0, KNOWN.to_owned()), (0, NO_LOOK.to_owned()));
    for (mark, look, expected) in [
        (None, true, &sent),
        (None, true, &kept),
        // It has it, whether the words need it or not.
        (None, false, &kept),
        // A cursor blinks.
        (area(200, 100, 2, 16), true, &kept),
        // An icon in the menu bar shows that they talk.
        (area(200, 0, 60, 8), true, &kept),
        // A switch as small as a word flips.
        (area(200, 100, 13, 13), false, &none),
        (area(200, 100, 13, 13), true, &sent),
        (area(200, 100, 13, 13), true, &kept),
    ] {
        assert_eq!(
            shown(&world, &mut mind, &model, mark, look).await,
            *expected,
            "{mark:?} {look}"
        );
    }
    // One that remembers nothing has no screenshot either.
    model.forgot.set(true);
    let (images, _) = shown(&world, &mut mind, &model, area(200, 100, 13, 13), true).await;
    assert_eq!(images, 1);
}

/// They talk for a while, something happens `meanwhile`, and then their words
/// are there.
async fn talks(mind: &mut Mind, words: &str, look: bool, meanwhile: impl FnOnce()) {
    let _ = timeout(Duration::from_millis(1), mind.rest(true)).await;
    meanwhile();
    mind.history.tell(format!("[the user said] {words}"));
    mind.carry_out(None, None, look, &SetOnce::new_with(Some(()))).await;
}

#[tokio::test(start_paused = true)]
async fn it_sees_the_screen_while_they_talk() {
    let world = World::new();
    world.push_screen(0.0, None);
    let model = ScriptedModel::new(["DONE", "DONE", ".", "DONE", ".", "DONE", "DONE", "DONE"]);
    let mut mind = mind(&world, &model);
    let pictures = || model.sent.borrow().iter().map(|sent| sent.images).collect::<Vec<_>>();
    let moves = |x| world.push_screen(world.clock.now(), Some((x, 90)));
    // The first time nobody knows whether the screen holds still.
    talks(&mut mind, "what is this?", true, || {}).await;
    assert_eq!(pictures(), [1]);
    // It has this one.
    talks(&mut mind, "and that?", true, || {}).await;
    assert_eq!(pictures(), [1, 0]);

    world.push_screen(1.0, Some((30, 90)));
    let _ = timeout(Duration::from_millis(1), mind.rest(false)).await;
    assert_eq!(pictures(), [1, 0], "nobody talks");
    mind.history.tell("[Dardo note] It is done.");
    talks(&mut mind, "click it", true, || {}).await;
    assert_eq!(pictures(), [1, 0, 1, 0]);
    assert_eq!(
        model.prompt(2),
        "[Dardo note] It is done.\n\n[Dardo note] The user begins to talk. A screenshot of the screen as it \
         is now is attached; it is 320x240 pixels. What they say comes next. Reply with exactly: ."
    );
    assert_eq!(model.prompt(3), format!("[the user said] click it\n\n{KNOWN}"));
    assert!(world.desk.news.borrow().is_empty(), "its answer is for nobody");

    // It moves while they talk: that one was for nothing, and the next one would be.
    world.push_screen(2.0, Some((60, 90)));
    talks(&mut mind, "and this?", true, || moves(90)).await;
    assert_eq!(pictures(), [1, 0, 1, 0, 1, 1]);
    world.push_screen(3.0, Some((120, 90)));
    talks(&mut mind, "and now?", true, || moves(150)).await;
    assert_eq!(pictures(), [1, 0, 1, 0, 1, 1, 1]);
}

/// The connection broke off while the model got it.
#[tokio::test(start_paused = true)]
async fn a_screenshot_that_got_lost_is_sent_again() {
    let world = World::new();
    world.push_screen(0.0, None);
    let lost = ModelError::network("the connection was lost");
    let model = ScriptedModel::new([Script::from("DONE"), lost.into(), "DONE".into()]);
    let mut mind = mind(&world, &model);
    talks(&mut mind, "what is this?", true, || {}).await;
    world.push_screen(1.0, Some((30, 90)));
    talks(&mut mind, "and that?", true, || {}).await;
    let pictures: Vec<_> = model.sent.borrow().iter().map(|sent| sent.images).collect();
    assert_eq!(pictures, [1, 1, 1]);
}

/// A program shows that it works, all the time and in one place.
#[tokio::test(start_paused = true)]
async fn it_has_the_screen_also_where_something_never_rests() {
    let world = World::new();
    let area = |x, y, size| Area { x, y, w: size, h: size };
    let shows = |n: i64, more: &[Area]| {
        let sign = [area(100 + 5 * (n % 3), 200, 10)];
        world.ring.push(marked(world.clock.now(), &[&sign[..], more].concat()));
    };
    let works = async |from: i64| {
        for n in from..from + 8 {
            sleep(Duration::from_millis(250)).await;
            shows(n, &[]);
        }
    };
    let model = ScriptedModel::new(["DONE"; 5]);
    let mut mind = mind(&world, &model);
    let pictures = || model.sent.borrow().iter().map(|sent| sent.images).collect::<Vec<_>>();
    works(0).await;
    talks(&mut mind, "what is this?", true, || {}).await;
    works(8).await;
    talks(&mut mind, "and that?", true, || shows(16, &[])).await;
    assert_eq!(pictures(), [1, 0]);
    assert_eq!(model.prompt(1), format!("[the user said] and that?\n\n{KNOWN}"));

    // A switch flips beside it.
    talks(&mut mind, "and here?", true, || shows(17, &[area(200, 100, 13)])).await;
    assert_eq!(pictures(), [1, 0, 1]);

    works(18).await;
    talks(&mut mind, "and now?", true, || {}).await;
    assert_eq!(pictures(), [1, 0, 1, 1], "the switch is back");
    // Its counter has other numbers after a while.
    sleep(Duration::from_secs(10)).await;
    talks(&mut mind, "what is this?", true, || shows(27, &[])).await;
    assert_eq!(pictures(), [1, 0, 1, 1, 1]);
}

/// Words that need no screen say nothing about the next ones.
#[tokio::test(start_paused = true)]
async fn it_sees_nothing_ahead_of_words_that_need_no_screen() {
    let world = World::new();
    let model = ScriptedModel::new(["DONE"; 9]);
    let mut mind = mind(&world, &model);
    for (i, (look, turns)) in [(true, 1), (false, 3), (true, 4), (true, 6)].into_iter().enumerate() {
        world.push_screen(i as f64, Some((20 * i, 90)));
        talks(&mut mind, "go on", look, || {}).await;
        assert_eq!(model.turns(), turns, "{i}");
    }
    // Nor while the app hides something.
    world.hold.report(Some("a password field".into()));
    world.push_screen(9.0, Some((200, 90)));
    let _ = timeout(Duration::from_millis(1), mind.rest(true)).await;
    assert_eq!(model.turns(), 6);
}

#[tokio::test(start_paused = true)]
async fn it_shows_nothing_ahead_without_internet() {
    let world = World::new();
    let model = ScriptedModel::new(["DONE"; 9]);
    let mut mind = mind(&world, &model);
    talks(&mut mind, "what is this?", true, || {}).await;
    for (is_there, turns) in [(false, 1), (true, 2)] {
        world.online.set(is_there);
        world.push_screen(1.0, Some((30, 90)));
        let _ = timeout(Duration::from_millis(1), mind.rest(true)).await;
        assert_eq!(model.turns(), turns);
    }
}

/// It would have pointed at the other one: that has its sign in there.
#[tokio::test(start_paused = true)]
async fn a_name_is_for_what_is_not_in_its_screenshot() {
    let world = World::new();
    let sign = Area {
        x: 210,
        y: 45,
        w: 10,
        h: 10,
    };
    world.ring.push(marked(0.0, &[sign]));
    world
        .desk
        .shows([button("New Message", 200, 40), button("Message body", 60, 100)]);
    let model = ScriptedModel::new(["click 20 20\nclick @\"Message\"\nDONE"]);
    answer(&world, &model, "reply that I agree", true).await;
    assert_eq!(*world.desk.lines.borrow(), ["click 20 20", "click 80 110"]);
}

/// The menu of their last message did not open, and the list of chats beside it
/// has the word: what they wrote would go to somebody else.
#[tokio::test(start_paused = true)]
async fn nothing_is_written_when_what_it_hoped_for_did_not_come() {
    let world = World::new();
    let area = |x, y, w, h| Area { x, y, w, h };
    world.ring.push(marked(0.0, &[area(14, 104, 60, 8)]));
    world.desk.shows([Element {
        role: "AXStaticText".into(),
        value: "Can you edit the video by Friday?".into(),
        area: area(10, 100, 90, 20),
        ..Element::default()
    }]);
    let edits = "click 200 90\nclick @\"Edit|Editar\"\npress cmd+a\ntype \"See you at six.\"\npress return\nDONE";
    let model = ScriptedModel::new([edits, "The menu did not open."]);
    answer(&world, &model, "change my last message, it is at six", true).await;
    assert_eq!(*world.desk.lines.borrow(), ["click 200 90"]);
    let told = model.prompt(1);
    assert!(told.contains("could not find \"Edit|Editar\" on screen"), "{told}");
}

/// Not a picture of a window that is still on its way.
#[tokio::test(start_paused = true)]
async fn looks_again_when_what_it_did_has_settled() {
    let world = World::new();
    world.desk.takes.set(Duration::from_millis(40));
    let model = ScriptedModel::new(["press cmd+n\nclick 100 100\nDONE", "click 9 9\nDONE"]);
    let slides_in = async {
        for step in 0..5 {
            sleep(Duration::from_millis(30)).await;
            world.push_screen(world.clock.now(), Some((90 + 10 * step, 90)));
        }
        model.turns()
    };
    let (_, turns) = futures_util::future::join(answer(&world, &model, "a new note", true), slides_in).await;
    assert!(model.prompt(1).contains("the screen changed after that screenshot"));
    assert_eq!(turns, 1);
}

/// The screenshot shows what was there before. A click where something was
/// in it does not land in the window that has just come.
#[tokio::test(start_paused = true)]
async fn no_click_from_before_it_lands_in_what_opened() {
    let click = "click 100 100\nDONE";
    for (first, replies) in [
        (Some(OPEN), [Script::from(click), "click 9 9\nDONE".into()]),
        // The same when it is the model that opens it.
        (
            None,
            [Script::from(&*format!("{OPEN}\n{click}")), "click 9 9\nDONE".into()],
        ),
    ] {
        let world = World::new();
        world.desk.first.replace(first.map(String::from));
        world.desk.posted.set(Some(Posted {
            at: 0.0,
            client_at: None,
        }));
        let model = ScriptedModel::new(replies);
        let opens = async {
            sleep(Duration::from_millis(100)).await;
            world.push_screen(world.clock.now(), Some((90, 90)));
        };
        futures_util::future::join(answer(&world, &model, "open Safari and accept", true), opens).await;
        assert_eq!(*world.desk.lines.borrow(), [OPEN, "click 9 9"], "{first:?}");
        assert!(
            model
                .prompt(1)
                .contains("click 100 100 (not run: the screen changed after that screenshot.")
        );
        let looks = world.desk.notes.take();
        let looks = looks
            .iter()
            .filter(|note| note.starts_with("Looked(Look { first: Some(100)"));
        assert_eq!(looks.count(), 2, "before that click, and for the next one");
    }
    // It was there already, and nothing changes.
    let world = World::new();
    world.desk.first.replace(Some(OPEN.into()));
    let model = ScriptedModel::new([click]);
    answer(&world, &model, "open Safari and accept", true).await;
    assert_eq!(*world.desk.lines.borrow(), [OPEN, "click 100 100"]);
}

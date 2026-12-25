//! A list of messages and the one yes to it: what goes out by that, and what asks by itself.

use std::cell::RefCell;
use std::rc::Rc;

use dardo_gate::AskedFor;
use dardo_kernel::Frame;
use dardo_live::{Before, Desk, End};
use futures_util::future::join;

use super::*;
use crate::session::agreed::{NO_ANSWER, NOT_AGREED};
use crate::session::desk::{EACH_ASKS, NOBODY, THEY_ASK};

const ASKS: &str = "3 messages. Shall I send them?";

/// A chat app, and a model that has a list for it.
struct Chats {
    world: World,
    desk: Rc<dyn Desk>,
    list: RefCell<Plan>,
}

impl Chats {
    /// `terms`: what they want to be asked about.
    async fn with(terms: &Value, words: &str, to: &[&str]) -> Chats {
        let mut asked = json!({"mode": "drive", "capabilities": ["ax.focus", "countdown"]});
        asked
            .as_object_mut()
            .unwrap()
            .extend(terms.as_object().unwrap().clone());
        let (world, live) = world(asked, judged_by_words());
        let desk = desk(&world, &live).await;
        desk.tell(heard(words, false));
        let to: Vec<String> = to.iter().map(|who| format!("{who}: the new house")).collect();
        let list = Plan::of_messages(&to).unwrap().into();
        Chats { world, desk, list }
    }

    /// For three, of whoever wants no questions.
    async fn quiet() -> Chats {
        let terms = json!({"confirmations": false});
        Chats::with(&terms, "tell each of them that I moved", &["Nora", "Theo", "Ada"]).await
    }

    /// The same, and they have said yes to it.
    async fn agreed() -> Chats {
        let chats = Chats::quiet().await;
        assert_eq!(chats.asks("yes").await, Ok(()));
        chats
    }

    /// They see it, and say this to the question.
    async fn asks(&self, answer: &str) -> Result<(), String> {
        self.asks_while(async { self.says(answer) }).await
    }

    /// They see it, and all of this comes before the answer.
    async fn asks_while(&self, comes: impl Future<Output = ()>) -> Result<(), String> {
        let later = async {
            sleep(Duration::from_secs(1)).await;
            comes.await;
        };
        join(self.wants(Before::Unasked), later).await.0
    }

    /// Whether those of whom the list says that they have none may get theirs.
    async fn wants(&self, before: Before) -> Result<(), String> {
        let unsent = self.list.borrow().unsent();
        let agreed = self.desk.agrees(unsent, before).await;
        self.list.borrow_mut().is_agreed = agreed.is_ok();
        self.shows();
        agreed
    }

    /// They said yes to all three and Nora has hers, when they say something. Then everything
    /// stops, and they say what they want `then`.
    async fn stopped_after_one(meanwhile: &[&str], then: &str) -> Chats {
        let chats = Chats::agreed().await;
        assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
        chats.ticks();
        meanwhile.iter().for_each(|words| chats.desk.tell(heard(words, true)));
        chats.desk.tell(News::Plan(Plan::default()));
        chats.desk.tell(heard(then, false));
        chats
    }

    /// The model wants the rest of that list to go out, and they say this when they are asked.
    async fn asks_again(&self, answer: &str) -> Result<(), String> {
        let answers = async {
            sleep(Duration::from_secs(1)).await;
            self.says(answer);
        };
        join(self.wants(Before::Agreed), answers).await.0
    }

    /// To the question that waits.
    fn says(&self, words: &str) {
        self.desk.answer(words, self.desk.question().as_ref());
    }

    fn shows(&self) {
        self.desk.tell(News::Plan(self.list.borrow().clone()));
    }

    /// The model sees what its lines did.
    fn looks(&self) {
        let shown = Rc::new(Frame::new(*b"a frame", 100, 80, 0.0));
        self.desk.note(Note::Asks(Some(&shown)));
    }

    /// The screen shows that the next one has theirs.
    fn ticks(&self) {
        self.looks();
        assert_eq!(self.list.borrow_mut().end(None, End::Done), Ok(true));
        self.shows();
    }

    /// How many were on each list that waited for them on the screen.
    fn waited(&self) -> Vec<usize> {
        let lists = self.world.app.heard("plan.updated");
        let waited = lists.iter().filter(|list| list["waits"] == true);
        waited.map(|list| list["steps"].as_array().unwrap().len()).collect()
    }

    /// What the model hears of one line.
    async fn act(&self, line: &str) -> String {
        self.desk.take_turn().unwrap().act(line).await.unwrap().to_string()
    }

    /// A click brings their chat, and the text goes in there.
    async fn writes_to(&self, who: &str) -> String {
        let chat = named("AXTextArea", &format!("Type a message to {who}"));
        self.world.app.clicked.replace(Some(chat));
        let opened = self.act("click 10 10").await;
        assert!(opened.contains("(ok"), "{who}: {opened}");
        self.act("type \"I live by the station now.\"").await
    }

    /// The same, and it goes out if nobody is against it.
    async fn sends_to(&self, who: &str) -> String {
        let wrote = self.writes_to(who).await;
        assert!(wrote.ends_with("(ok)"), "{who}: {wrote}");
        self.act("press return").await
    }

    /// What they were asked, one after another. None of it goes by itself.
    fn questions(&self) -> Vec<String> {
        let asked = self.world.app.heard("confirm.request");
        assert!(asked.iter().all(|asked| asked.get("by_itself").is_none()), "{asked:?}");
        self.world.app.values("confirm.request", "summary")
    }
}

/// Whatever they chose for the rest: who is on the list can be new to them, and nobody can
/// take a message back.
#[tokio::test(flavor = "local", start_paused = true)]
async fn one_yes_lets_a_message_go_out_to_each_of_them() {
    for terms in [
        json!({}),
        json!({"sends": false}),
        json!({"confirmations": false}),
        json!({"confirmations": false, "ultra_fast": true}),
    ] {
        let to = ["Nora", "Theo", "Ada", "Zoe"];
        let chats = Chats::with(&terms, "tell each of them that I moved", &to).await;
        assert_eq!(chats.asks("yes").await, Ok(()), "{terms}");
        for who in ["Nora Blum", "Theo", "Ada", "Zoe"] {
            let sent = chats.sends_to(who).await;
            assert!(sent.ends_with("(ok)"), "{who}: {sent}, {terms}");
            chats.ticks();
        }
        assert_eq!(chats.questions(), ["4 messages. Shall I send them?"], "{terms}");
        assert_eq!(chats.waited(), [4], "{terms}");
        assert_eq!(chats.world.app.lines().len(), 12, "{terms}");
    }
}

/// Like one message that they ask for, unless they want to be asked before anything goes out.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whom_they_have_named_themselves_they_are_not_asked_about() {
    let to = ["Nora", "Theo", "Ada"];
    for terms in [
        json!({}),
        json!({"confirmations": false}),
        json!({"confirmations": false, "ultra_fast": true}),
    ] {
        let chats = Chats::with(&terms, "tell Nora, Theo and Ada that I moved", &to).await;
        assert_eq!(chats.wants(Before::Unasked).await, Ok(()), "{terms}");
        for who in to {
            let sent = chats.sends_to(who).await;
            assert!(sent.ends_with("(ok)"), "{who}: {sent}, {terms}");
            chats.ticks();
        }
        assert!(chats.questions().is_empty() && chats.waited().is_empty(), "{terms}");
    }
    let terms = json!({"sends": false});
    let chats = Chats::with(&terms, "tell Nora, Theo and Ada that I moved", &to).await;
    assert_eq!(chats.asks("yes").await, Ok(()));
    assert_eq!(chats.questions(), [ASKS]);
}

/// One yes to who they are would let words go out that they wanted to see.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_wants_to_see_each_of_them_first_is_asked_about_each() {
    let words = "tell Nora, Theo and Ada that I moved, and show me each message before you send it";
    let to = ["Nora", "Theo", "Ada"];
    let each = to.map(|who| format!("Send the message to “{who}”?"));
    let chats = Chats::with(&json!({"confirmations": false}), words, &to).await;
    chats.world.app.says_yes.set(true);
    assert_eq!(chats.wants(Before::Unasked).await, Err(THEY_ASK.into()));
    for who in to {
        assert!(chats.sends_to(who).await.contains("(ok"), "{who}");
    }
    assert_eq!(chats.questions(), each);
    // They think of it later, and it is still so after a stop.
    let chats = Chats::stopped_after_one(&["ask me before each one"], "go on").await;
    assert_eq!(chats.wants(Before::GoesOn).await, Ok(()));
    chats.world.app.says_yes.set(true);
    chats.writes_to("Theo").await; // It has to look whether he has his.
    for who in ["Theo", "Ada"] {
        assert!(chats.sends_to(who).await.contains("(ok"), "{who}");
        chats.ticks();
    }
    assert_eq!(chats.questions(), [&[ASKS.to_owned()], &each[1..]].concat());
}

/// They were told the time while it waited, and say "OK" to that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_yes_after_something_else_sends_none_of_them_before_they_are_asked_again() {
    const THREE: &str = "It is three.";
    for (meanwhile, asks_again) in [
        (heard("what time is it?", true), true),
        (News::Says(THREE.into()), true),
        (
            News::Answers {
                words: THREE.into(),
                complete: true,
            },
            true,
        ),
        (News::Failed(Failure::because(THREE)), true),
        // It is about the question itself.
        (heard("thanks", true), false),
        (News::Answered("thanks".into()), false),
        (News::NotThat("I heard “Step”. Yes or no?".into()), false),
    ] {
        let chats = Chats::quiet().await;
        let what = format!("{meanwhile:?}");
        let comes = async {
            chats.desk.tell(meanwhile);
            chats.says("ok");
            sleep(Duration::from_millis(1)).await;
            assert_eq!(chats.desk.question().is_some(), asks_again, "{what}");
            chats.says("ok");
        };
        assert_eq!(chats.asks_while(comes).await, Ok(()), "{what}");
        let asked = [ASKS, "The messages still wait. Shall I send them?"];
        assert_eq!(chats.questions(), asked[..1 + usize::from(asks_again)], "{what}");
    }
}

/// They hear of Bob, whoever put him there.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_is_not_on_the_list_gets_nothing_by_that_yes() {
    let chats = Chats::agreed().await;
    let refused = chats.writes_to("Bob").await;
    assert!(
        refused.contains("\"Bob\", and nobody said that this is for them"),
        "{refused}"
    );
    assert_eq!(chats.world.app.lines(), ["click 10 10"], "nothing was typed");
    // It has looked, and goes on with him. They say no.
    assert!(chats.act("type \"I live by the station now.\"").await.ends_with("(ok)"));
    let says_no = async {
        sleep(Duration::from_secs(1)).await;
        chats.desk.answer("no", chats.desk.question().as_ref());
    };
    let (sends, ()) = join(chats.act("press return"), says_no).await;
    assert!(sends.contains("not confirmed"), "{sends}");
    assert_eq!(chats.questions(), [ASKS, "Send the message to “Bob”?"]);
    // What is written for him is still there. The next click can send it, for all that
    // anybody knows, so that asks. The message to her has their yes.
    chats.world.app.says_yes.set(true);
    assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
    assert_eq!(chats.questions()[2..], ["Press something that may send?"]);
}

/// The click for Theo came to nothing, and the chat of Ada is still open.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_for_one_of_them_does_not_go_to_another() {
    let chats = Chats::agreed().await;
    assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
    chats.ticks();
    let lines = chats.world.app.lines().len();
    let refused = chats.writes_to("Ada").await;
    assert!(
        refused.contains("(refused: ") && refused.contains("\"Ada\""),
        "{refused}"
    );
    assert_eq!(chats.world.app.lines().len(), lines + 1, "only the click");
    for who in ["Theo", "Ada"] {
        assert!(chats.sends_to(who).await.ends_with("(ok)"), "{who}");
        chats.ticks();
    }
    assert_eq!(chats.questions(), [ASKS]);
}

/// In WhatsApp every chat has the same field, and a click for the next one can come to
/// nothing.
#[tokio::test(flavor = "local", start_paused = true)]
async fn where_nothing_says_whose_chat_it_is_the_model_looks_before_it_writes() {
    const TEXT: &str = "type \"I live by the station now.\"";
    let chats = Chats::agreed().await;
    for who in ["Nora", "Theo", "Ada"] {
        chats
            .world
            .app
            .clicked
            .replace(Some(named("AXTextArea", "Write a message")));
        assert!(chats.act("click 10 10").await.contains("(ok"), "{who}");
        for _ in 0..2 {
            let refused = chats.act(TEXT).await;
            assert!(refused.contains(&format!("this is for \"{who}\"")), "{refused}");
        }
        chats.looks();
        for line in [TEXT, "press return"] {
            let done = chats.act(line).await;
            assert!(done.ends_with("(ok)"), "{who}: {done}");
        }
        chats.ticks();
    }
    assert_eq!(chats.questions(), [ASKS]);
    assert_eq!(chats.world.app.lines().len(), 9);
}

/// The model did not cross her off. It looks first, and if it writes to her all the same
/// they are asked.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_gets_two_by_one_yes() {
    let chats = Chats::agreed().await;
    assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
    let lines = chats.world.app.lines().len();
    let refused = chats.writes_to("Nora").await;
    assert!(
        refused.contains("the message to \"Nora\" may be there already"),
        "{refused}"
    );
    assert_eq!(chats.world.app.lines().len(), lines + 1, "only the click");
    chats.world.app.says_yes.set(true);
    assert!(chats.sends_to("Nora").await.contains("(ok"));
    assert_eq!(chats.questions(), [ASKS, "Send the message to “Nora”?"]);
    // The list goes on behind that.
    chats.ticks();
    assert!(chats.sends_to("Theo").await.ends_with("(ok)"));
    assert_eq!(chats.questions().len(), 2);
}

/// There is nothing to write, as with a photo that goes on to each of them.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_has_no_words_is_a_message_too() {
    let terms = json!({"confirmations": false, "capabilities": ["ax.focus", "ax.at", "countdown"]});
    let chats = Chats::with(&terms, "send that photo to each of them", &["Nora", "Theo", "Ada"]).await;
    assert_eq!(chats.asks("yes").await, Ok(()));
    chats.world.app.there.replace(Some(named("AXButton", "Send")));
    for who in ["Nora", "Theo"] {
        assert!(chats.act("click 10 10").await.ends_with("(ok)"), "{who}");
        let twice = chats.act("click 12 12").await;
        assert!(
            twice.contains(&format!("the message to \"{who}\" may be there already")),
            "{twice}"
        );
        chats.ticks();
    }
    assert_eq!(chats.questions(), [ASKS]);
}

/// It is still in its field, so nobody has it.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_message_that_did_not_go_out_is_sent_again_without_a_question() {
    let chats = Chats::agreed().await;
    chats.world.app.stays_unsent.set(true);
    let stays = chats.sends_to("Nora").await;
    assert!(!stays.contains("(ok"), "{stays}");
    chats.world.app.stays_unsent.set(false);
    assert!(chats.act("press return").await.ends_with("(ok)"));
    assert_eq!(chats.questions(), [ASKS]);
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn without_a_yes_each_message_asks_by_itself() {
    for terms in [
        json!({"confirmations": false}),
        json!({"confirmations": false, "ultra_fast": true}),
    ] {
        let to = ["Nora", "Theo", "Ada"];
        let chats = Chats::with(&terms, "tell each of them that I moved", &to).await;
        assert_eq!(chats.asks("no").await, Err(NOT_AGREED.into()));
        // The model goes on all the same, once it has seen whose chat that is.
        chats.world.app.says_yes.set(true);
        assert!(!chats.writes_to("Nora").await.contains("(ok"));
        assert!(chats.sends_to("Nora").await.contains("(ok"));
        assert_eq!(chats.questions(), [ASKS, "Send the message to “Nora”?"], "{terms}");
    }
}

/// They typed something else meanwhile. That is no "no" to the messages.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_model_hears_when_they_said_nothing_to_it() {
    let chats = Chats::quiet().await;
    let stops = chats.world.place.halt("they typed something else");
    assert_eq!(chats.asks_while(stops).await, Err(NO_ANSWER.into()));
}

/// The internet was gone, or they stopped it. The list says that Theo has none, and nobody
/// knows.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_broken_off_goes_on_by_the_same_yes_after_a_look() {
    let chats = Chats::stopped_after_one(&[], "go on").await;
    assert_eq!(chats.wants(Before::GoesOn).await, Ok(()));
    let looks_first = chats.writes_to("Theo").await;
    assert!(
        looks_first.contains("the message to \"Theo\" may be there already"),
        "{looks_first}"
    );
    // It is there.
    chats.ticks();
    assert!(chats.sends_to("Ada").await.ends_with("(ok)"));
    assert_eq!(chats.questions(), [ASKS]);
}

/// Their yes does not come back with the list, whatever they want now.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_is_left_of_a_list_is_asked_about_once_more() {
    let chats = Chats::stopped_after_one(&[], "go on with the messages").await;
    assert_eq!(chats.asks_again("yes").await, Ok(()));
    chats.writes_to("Theo").await; // It has to look whether he has his.
    for who in ["Theo", "Ada"] {
        assert!(chats.sends_to(who).await.ends_with("(ok)"), "{who}");
        chats.ticks();
    }
    assert_eq!(chats.questions(), [ASKS, "2 messages are left. Shall I send them?"]);
    assert_eq!(chats.waited(), [3, 2]);
    // They want something else, and the model takes that for the messages.
    let chats = Chats::stopped_after_one(&[], "go on with the report").await;
    assert_eq!(chats.asks_again("no").await, Err(NOT_AGREED.into()));
    // Or it sends them without a word about the list.
    let chats = Chats::stopped_after_one(&[], "go on with the report").await;
    chats.shows();
    chats.world.app.says_yes.set(true);
    chats.writes_to("Theo").await;
    assert!(chats.sends_to("Theo").await.contains("(ok"));
    assert_eq!(chats.questions(), [ASKS, "Send the message to “Theo”?"]);
}

/// He is on the list only because he was. If the model writes to him all the same, that asks
/// by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whom_they_leave_out_when_it_goes_on_gets_nothing_by_that_yes() {
    for (meanwhile, then, asks) in [
        (&[][..], "go on, but not to Theo", true),
        (&["not to Theo"], "go on", false),
    ] {
        let chats = Chats::stopped_after_one(meanwhile, then).await;
        let agreed = match asks {
            true => chats.asks_again("yes").await,
            false => chats.wants(Before::GoesOn).await,
        };
        assert_eq!(agreed, Ok(()), "{then}");
        let question = "1 message is left. Shall I send it?";
        let asked = [&[ASKS][..], &[question][..usize::from(asks)]].concat();
        assert_eq!(chats.questions(), asked, "{then}");
        chats.world.app.says_yes.set(true);
        chats.writes_to("Theo").await; // It has to look whether they have theirs.
        assert!(chats.sends_to("Theo").await.contains("(ok"), "{then}");
        chats.ticks();
        assert!(chats.sends_to("Ada").await.ends_with("(ok)"), "{then}");
        assert_eq!(
            chats.questions()[asked.len()..],
            ["Send the message to “Theo”?"],
            "{then}"
        );
    }
    let chats = Chats::stopped_after_one(&["not to Theo"], "go on, but not to Ada").await;
    assert_eq!(chats.wants(Before::Agreed).await, Err(NOBODY.into()));
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_meanwhile_counts_for_the_rest_of_the_list() {
    for (says, asks) in [
        (&["how is it going?"][..], 0),
        (&["not to Theo"], 1),
        // The model does not wait. Nobody can name what it clicks, so that asks, too.
        (&["wait"], 2),
        (&["wait", "go on"], 0),
        // They want something else now, and that goes as it always does.
        (&["tell Theo that I am late"], 0),
    ] {
        let chats = Chats::agreed().await;
        assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
        chats.ticks();
        for words in says {
            chats.desk.tell(heard(words, *words != "tell Theo that I am late"));
        }
        chats.world.app.says_yes.set(true);
        assert!(chats.sends_to("Theo").await.contains("(ok"), "{says:?}");
        assert_eq!(chats.questions().len(), 1 + asks, "{says:?}: {:?}", chats.questions());
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn they_are_asked_in_their_language() {
    let to = ["Nora", "Theo", "Ada"];
    let chats = Chats::with(&json!({}), "diles a los tres que me he mudado", &to).await;
    assert_eq!(chats.asks("sí").await, Ok(()));
    assert_eq!(chats.questions(), ["Son 3 mensajes. ¿Los envío?"]);
}

/// It is typed, and the whole of it is one task.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_typed_request_sends_them_all_after_one_question() {
    let next = |n: usize| format!("tick {n}\nclick 10 10\ntype \"I live by the station now.\"\npress return");
    let list = "messages \"Nora: the new house\" \"Theo: the new house\" \"Ada: the new house\"";
    let replies = [
        list.to_owned(),
        next(0).lines().skip(1).collect::<Vec<_>>().join("\n"),
        next(1),
        next(2),
        "tick 3\nDONE Now they know.".to_owned(),
    ];
    let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["ax.focus", "countdown"]});
    let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
    let model = ScriptedModel::new(replies.iter().map(|reply| &**reply));
    world.services.kept.replace(Some(model.clone()));
    world.app.says_yes.set(true);
    let wanted = Wanted::new("tell each of them that I moved", Origin::User);
    let started = world.session.planning.start(wanted).unwrap();
    let chats_open = async {
        for who in ["Nora", "Theo", "Ada"] {
            let chat = named("AXTextArea", &format!("Type a message to {who}"));
            while world.app.clicked.borrow().is_some() {
                sleep(Duration::from_millis(1)).await;
            }
            world.app.clicked.replace(Some(chat));
        }
    };
    let (ended, ()) = join(started.work, chats_open).await;
    ended.unwrap();
    sleep(Duration::from_millis(1)).await;
    assert_eq!(world.app.values("confirm.request", "summary"), [ASKS]);
    let sent = |line: &String| line == "press return";
    assert_eq!(world.app.lines().iter().filter(|line| sent(line)).count(), 3);
    assert_eq!(
        world.app.values("say", "text"),
        ["3 of 3 messages sent. Now they know."]
    );
}

/// It asks for three messages in its own words, and they have said nothing.
#[tokio::test(flavor = "local", start_paused = true)]
async fn another_program_gets_no_yes_to_a_list() {
    let list = "messages \"Nora: the new house\" \"Theo: the new house\" \"Ada: the new house\"";
    let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), judged_by_words());
    let model = ScriptedModel::new([list, "DONE I could not."]);
    world.services.kept.replace(Some(model.clone()));
    let wanted = Wanted {
        asked: Some(AskedFor::by_a_program("Notes")),
        ..Wanted::new("tell each of them that I moved", Origin::User)
    };
    let started = world.session.planning.start(wanted).unwrap();
    started.work.await.unwrap();
    assert!(
        model.prompt(1).contains(&format!("({EACH_ASKS})")),
        "{}",
        model.prompt(1)
    );
    assert!(world.app.heard("confirm.request").is_empty());
}

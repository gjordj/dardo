//! A list of messages and the one yes to it: what goes out by that, and what asks by itself.

use std::cell::RefCell;
use std::rc::Rc;

use dardo_gate::AskedFor;
use dardo_kernel::Frame;
use dardo_live::{Before, Desk, End};
use futures_util::future::join;

use super::*;
use crate::session::agreed::{NO_ANSWER, NOT_AGREED};
use crate::session::desk::{EACH_ASKS, THEY_ASK};

const ASKS: &str = "3 messages. Shall I send them?";

/// A chat app, and a model that has a list for it.
struct Chats {
    world: World,
    desk: Rc<dyn Desk>,
    list: RefCell<Plan>,
    /// What they had said when that was broken off.
    since: RefCell<String>,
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
        Chats {
            world,
            desk,
            list: Plan::of_messages(&to).unwrap().into(),
            since: RefCell::default(),
        }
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
        let mut since = chats.desk.since_their_yes();
        chats.desk.tell(News::Plan(Plan::default()));
        chats.desk.tell(heard(then, false));
        since.said += &format!("\n{then}");
        chats.list.borrow_mut().hears(&since);
        chats.since.replace(since.said);
        chats
    }

    /// The rest of it, by the yes that they had said.
    async fn goes_on(&self) -> Result<(), String> {
        let since = self.since.borrow().clone();
        self.wants(Before::GoesOn(since)).await
    }

    /// The model wants the rest of that list to go out, and they say this when they are asked.
    async fn asks_again(&self, answer: &str) -> Result<(), String> {
        let answers = async {
            sleep(Duration::from_secs(1)).await;
            self.says(answer);
        };
        let since = self.since.borrow().clone();
        join(self.wants(Before::Agreed(since)), answers).await.0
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

/// Whatever they chose for the rest, unless that is to have no questions: who is on the list
/// can be new to them, and nobody can take a message back.
#[tokio::test(flavor = "local", start_paused = true)]
async fn one_yes_lets_a_message_go_out_to_each_of_them() {
    for terms in [
        json!({}),
        json!({"sends": false}),
        json!({"confirmations": false}),
        json!({"confirmations": false, "ultra_fast": true, "sends": false}),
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

/// Also when the model has found out who they are. Bob it looks at once more, and nobody else.
#[tokio::test(flavor = "local", start_paused = true)]
async fn at_once_a_list_goes_out_without_a_question() {
    let at_once = json!({"confirmations": false, "ultra_fast": true});
    let to = ["Nora", "Theo", "Ada"];
    let words = "tell each of them that I moved";
    let chats = Chats::with(&at_once, words, &to).await;
    assert_eq!(chats.wants(Before::Unasked).await, Ok(()));
    for who in to {
        let sent = chats.sends_to(who).await;
        assert!(sent.ends_with("(ok)"), "{who}: {sent}");
        chats.ticks();
    }
    assert!(!chats.writes_to("Bob").await.contains("(ok"));
    assert!(chats.sends_to("Bob").await.ends_with("(ok)"));
    assert!(chats.questions().is_empty() && chats.waited().is_empty());
    // They want to hear of these.
    let words = format!("{words}, and ask me before you send each one");
    let chats = Chats::with(&at_once, &words, &to).await;
    assert_eq!(chats.wants(Before::Unasked).await, Err(THEY_ASK.into()));
    chats.world.app.says_yes.set(true);
    chats.writes_to("Nora").await; // It has to look whose chat that is.
    assert!(chats.sends_to("Nora").await.contains("(ok"));
    assert_eq!(chats.questions(), ["Send the message to “Nora”?"]);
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
    assert_eq!(chats.goes_on().await, Ok(()));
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
    let chats = Chats::quiet().await;
    assert_eq!(chats.asks("no").await, Err(NOT_AGREED.into()));
    // The model goes on all the same, once it has seen whose chat that is.
    chats.world.app.says_yes.set(true);
    assert!(!chats.writes_to("Nora").await.contains("(ok"));
    assert!(chats.sends_to("Nora").await.contains("(ok"));
    assert_eq!(chats.questions(), [ASKS, "Send the message to “Nora”?"]);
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
    assert_eq!(chats.goes_on().await, Ok(()));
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
    assert_eq!(
        chats.questions(),
        [ASKS, "2 messages are left, to Theo and Ada. Shall I send them?"]
    );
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

/// If the model writes to him all the same, that asks by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whom_they_leave_out_when_it_goes_on_gets_nothing_by_that_yes() {
    for (meanwhile, then, asks) in [
        (&[][..], "go on, but not to Theo", true),
        (&["not to Theo"], "go on", false),
    ] {
        let chats = Chats::stopped_after_one(meanwhile, then).await;
        let agreed = match asks {
            true => chats.asks_again("yes").await,
            false => chats.goes_on().await,
        };
        assert_eq!(agreed, Ok(()), "{then}");
        let question = "1 message is left, to Ada. Shall I send it?";
        let asked = [&[ASKS][..], &[question][..usize::from(asks)]].concat();
        assert_eq!(chats.questions(), asked, "{then}");
        chats.world.app.says_yes.set(true);
        chats.writes_to("Ada").await; // It has to look whether she has hers.
        chats.writes_to("Theo").await; // And hears that nobody said that this is for him.
        assert!(chats.sends_to("Theo").await.contains("(ok"), "{then}");
        assert!(chats.sends_to("Ada").await.ends_with("(ok)"), "{then}");
        assert_eq!(
            chats.questions()[asked.len()..],
            ["Send the message to “Theo”?"],
            "{then}"
        );
    }
    let chats = Chats::stopped_after_one(&["not to Theo"], "go on, but not to Ada").await;
    assert!(chats.list.borrow().is_over(), "nobody is left");
}

/// They named each of them, and change something when Nora has hers. The model writes its list
/// again.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_gets_two_because_they_changed_something() {
    let who = ["Nora", "Theo", "Ada"];
    for (request, words) in [
        (
            "tell Nora, Theo and Ada that I moved",
            "and say that it is by the station",
        ),
        (
            "diles a Nora, a Theo y a Ada que me he mudado",
            "y pon que está junto a la estación",
        ),
    ] {
        for (to, asked) in [(&who[..], 1), (&who[1..], 0)] {
            let chats = Chats::with(&json!({"confirmations": false}), request, &who).await;
            assert_eq!(chats.wants(Before::Unasked).await, Ok(()));
            assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
            chats.ticks();
            chats.desk.tell(heard(words, true));
            let again: Vec<String> = to.iter().map(|who| format!("{who}: by the station")).collect();
            chats.list.replace(Plan::of_messages(&again).unwrap());
            let agreed = chats.asks("no").await;
            assert_eq!(agreed.is_err(), asked == 1, "{words}: {to:?}");
            assert_eq!(chats.questions().len(), asked, "{words}: {to:?}");
        }
        // They want that, and name her for it.
        let chats = Chats::with(&json!({"confirmations": false}), request, &who).await;
        assert_eq!(chats.wants(Before::Unasked).await, Ok(()));
        assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
        chats.ticks();
        chats.desk.tell(heard(request, true));
        let again: Vec<String> = who.iter().map(|who| format!("{who}: by the station")).collect();
        chats.list.replace(Plan::of_messages(&again).unwrap());
        assert_eq!(chats.wants(Before::Unasked).await, Ok(()), "{words}");
        assert!(chats.questions().is_empty(), "{words}");
    }
}

const TO_THREE: &str = "messages \"Nora: the new house\" \"Theo: the new house\" \"Ada: the new house\"";
const SENDS: &str = "click 10 10\ntype \"I live by the station now.\"\npress return";

/// Typed, so each is a job of its own, and what they type `then` comes when Nora has hers.
/// `next`: whose chat opens after that.
async fn typed(then: &[&str], next: &str, replies: &[&str]) -> (World, Rc<ScriptedModel>) {
    typed_after(&[TO_THREE, SENDS, "tick 1\nshow 3000\nshow 3000"], then, next, replies).await
}

/// The same. `first`: what the model writes until she has it.
async fn typed_after(first: &[&str], then: &[&str], next: &str, replies: &[&str]) -> (World, Rc<ScriptedModel>) {
    typed_in(&json!({"confirmations": false}), first, then, next, replies).await
}

/// The same. `way`: how they hear of things.
async fn typed_in(
    way: &Value,
    first: &[&str],
    then: &[&str],
    next: &str,
    replies: &[&str],
) -> (World, Rc<ScriptedModel>) {
    let mut terms = json!({"mode": "drive", "capabilities": ["ax.focus", "countdown"]});
    terms.as_object_mut().unwrap().extend(way.as_object().unwrap().clone());
    let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
    let model = ScriptedModel::new(first.iter().chain(replies).copied());
    world.services.kept.replace(Some(model.clone()));
    world.app.says_yes.set(true);
    let opens = |who: &str| {
        let chat = named("AXTextArea", &format!("Type a message to {who}"));
        world.app.clicked.replace(Some(chat));
    };
    opens("Nora");
    let types = |words: &str| world.say("input.text.append", json!({"text": words}));
    types("tell each of them that I moved").await;
    let ticks = async {
        while model.turns() < first.len() {
            sleep(Duration::from_millis(50)).await;
        }
        sleep(Duration::from_millis(500)).await;
    };
    timeout(Duration::from_secs(60), ticks).await.unwrap();
    opens(next);
    for words in then {
        types(words).await;
        world.app.show_screen();
        sleep(Duration::from_secs(1)).await;
    }
    sleep(Duration::from_secs(20)).await;
    (world, model)
}

/// How many messages went out.
fn went_out(world: &World) -> usize {
    world.app.lines().iter().filter(|line| *line == "press return").count()
}

/// A conversation has handed that over, and the model that does it writes these. The app says what
/// is where it clicks, so a text that is left in a chat sends nothing by that.
async fn handed_over(replies: &[&str]) -> (World, Rc<dyn Desk>, Rc<ScriptedModel>, Delegated) {
    let can = ["ax.focus", "ax.at", "countdown"];
    let terms = json!({"mode": "drive", "confirmations": false, "capabilities": can});
    let (world, live) = world(terms, judged_by_words());
    let desk = desk(&world, &live).await;
    let model = ScriptedModel::new(replies.iter().copied());
    world.services.kept.replace(Some(model.clone()));
    world.app.says_yes.set(true);
    world.app.there.replace(Some(named("AXRow", "Ada")));
    desk.tell(heard("tell each of them that I moved", false));
    let job = desk.delegate("tell each of them that I moved").unwrap();
    (world, desk, model, job)
}

/// Each click brings the chat of the next one.
async fn chats_open(world: &World, who: &[&str]) {
    for who in who {
        while world.app.clicked.borrow().is_some() {
            sleep(Duration::from_millis(1)).await;
        }
        let chat = named("AXTextArea", &format!("Type a message to {who}"));
        world.app.clicked.replace(Some(chat));
    }
}

/// The real model wrote a list of its own next to theirs, and all of it in one reply.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_list_of_its_own_next_to_theirs_changes_nothing() {
    let its_own = "plan \"Write to Nora\" \"Write to Theo\" \"Write to Ada\"";
    let all_at_once = format!("{TO_THREE}\n{its_own}\n{SENDS}\ntick\nshow 3000");
    let first = [&all_at_once[..], "tick\nshow 3000\nshow 3000"];
    let replies = [SENDS, "tick\nskip \"Ada\" \"no chat\"\nDONE"];
    let (world, model) = typed_after(&first, &["thanks"], "Theo", &replies).await;
    let told = model.prompt(1);
    assert!(told.contains("\nplan (not kept: "), "{told}");
    assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{told}");
    assert_eq!(went_out(&world), 2, "{told}");
    let told = world.app.values("say", "text").pop().unwrap();
    assert!(
        told.starts_with("2 of 3 messages sent, 1 skipped: Ada (no chat)."),
        "{told}"
    );
}

/// A conversation has handed that over, and hears this itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_hears_whom_they_take_off_in_the_conversation() {
    for words in ["don't send it to Theo", "no se lo mandes a Theo"] {
        let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["ax.focus", "countdown"]});
        let (world, live) = world(terms, judged_by_words());
        let desk = desk(&world, &live).await;
        let model = ScriptedModel::new([TO_THREE, SENDS, "tick 1\nshow 3000\nshow 3000", SENDS, "tick 3\nDONE"]);
        world.services.kept.replace(Some(model.clone()));
        world.app.says_yes.set(true);
        let opens = |who: &str| {
            let chat = named("AXTextArea", &format!("Type a message to {who}"));
            world.app.clicked.replace(Some(chat));
        };
        opens("Nora");
        desk.tell(heard("tell each of them that I moved", false));
        let _job = desk.delegate("tell each of them that I moved").unwrap();
        while model.turns() < 3 {
            sleep(Duration::from_millis(50)).await;
        }
        sleep(Duration::from_millis(500)).await;
        opens("Ada");
        desk.tell(heard(words, true));
        world.app.show_screen();
        sleep(Duration::from_secs(20)).await;
        let heard = model.prompt(3);
        assert!(
            heard.contains(words) && heard.contains("\"3. Ada: the new house\""),
            "{heard}"
        );
        assert_eq!(went_out(&world), 2, "{words}");
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{words}");
    }
}

/// These take nobody off by a name, and it would write to the next one without them.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_job_hears_what_they_say_of_those_who_have_none() {
    for (words, hears_it) in [
        ("solo a Nora", true),
        ("I told Theo myself", true),
        ("did Theo call?", false),
        ("gracias", false),
    ] {
        let replies = [TO_THREE, SENDS, "tick 1\nshow 3000\nshow 3000", "DONE"];
        let (world, desk, model, _job) = handed_over(&replies).await;
        chats_open(&world, &["Nora"]).await;
        while model.turns() < 3 {
            sleep(Duration::from_millis(50)).await;
        }
        sleep(Duration::from_millis(500)).await;
        desk.tell(heard(words, true));
        sleep(Duration::from_secs(20)).await;
        let read = model.prompt(3);
        assert_eq!(read.contains(words), hears_it, "{read}");
        assert_eq!(went_out(&world), 1, "{words}");
    }
}

/// The text for Theo stands in his chat when they begin to say something, and it can be that he
/// gets none. Then it is only his that does not go out.
#[tokio::test(flavor = "local", start_paused = true)]
async fn no_message_of_a_list_goes_out_while_they_talk() {
    let second = Duration::from_secs(1);
    for (says, with_the_keys, to_theo) in [
        // They say nothing, and it goes as it always does.
        (None, false, true),
        (Some("gracias"), false, true),
        (Some("gracias"), true, true),
        (Some("a Theo no"), false, false),
        (Some("don't send it to Theo"), true, false),
        // Nobody ever hears what it was.
        (Some(""), false, true),
    ] {
        let next = |n: usize| format!("tick {n}\n{SENDS}");
        let to_ada = if to_theo { next(2) } else { SENDS.to_owned() };
        let replies = [TO_THREE, SENDS, &next(1), &to_ada, "tick 3\nDONE"];
        let (world, desk, _model, _job) = handed_over(&replies).await;
        let client = &world.place.client;
        let they = async {
            while world.app.lines().len() < 5 {
                sleep(Duration::from_millis(1)).await;
            }
            match with_the_keys {
                true => drop(client.begins()),
                false if says.is_some() => desk.tell(News::Talking(true)),
                false => {}
            }
            sleep(second * 2).await;
            let is_out = went_out(&world) > 1;
            assert_eq!(is_out, says.is_none(), "{says:?}: they are talking");
            match says {
                Some("") => {
                    sleep(second * 19 / 10).await;
                    assert_eq!(went_out(&world), 1, "four seconds are not over");
                }
                Some(words) if with_the_keys => {
                    client.falls_silent();
                    let said = json!({"text": words, "spoken": true});
                    world.say("input.text.append", said).await;
                }
                Some(words) => {
                    desk.tell(News::Talking(false));
                    desk.tell(heard(words, true));
                }
                None => {}
            }
            sleep(second).await;
        };
        let all = join(they, chats_open(&world, &["Nora", "Theo", "Ada"]));
        timeout(second * 60, all).await.unwrap();
        sleep(second * 20).await;
        let to_one: Vec<&str> = SENDS.lines().collect();
        let to_him = if to_theo { &to_one[..] } else { &to_one[..2] };
        assert_eq!(
            world.app.lines(),
            [&to_one[..], to_him, &to_one].concat(),
            "{says:?}, {with_the_keys}"
        );
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{says:?}");
    }
}

/// Everything stops, and it goes on. That is another job, and it knows of him all the same.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_is_to_get_none_gets_none_after_a_stop() {
    let again = SENDS.split_once('\n').unwrap().1; // It had to look whether she has hers.
    let goes_on = [SENDS, again, "tick 3\nDONE"];
    let waits = "show 3000\nshow 3000";
    let hears_that = [&[waits][..], &goes_on].concat();
    let asks_about_her = [&["plan", waits][..], &goes_on].concat();
    let asked = Some("1 message is left, to Ada. Shall I send it?");
    for (then, replies, asked) in [
        (["don't send it to Theo", "stop", "go on"], &hears_that, None),
        (["no se lo mandes a Theo", "para", "sigue"], &hears_that, None),
        (["not to Theo", "stop", "go on"], &asks_about_her, asked),
        (["a Theo no", "para", "sigue"], &asks_about_her, asked),
    ] {
        let (world, model) = typed(&then, "Ada", replies).await;
        let told = model.prompt(model.turns() - 3);
        assert!(told.contains("Next: \"3. Ada: the new house\""), "{then:?}: {told}");
        assert_eq!(went_out(&world), 2, "{then:?}");
        let questions = world.app.values("confirm.request", "summary");
        assert_eq!(questions, [&[ASKS][..], asked.as_slice()].concat(), "{then:?}");
        let told = world.app.values("say", "text").pop().unwrap();
        assert!(
            told.starts_with("2 of 3 messages sent, 1 skipped: Theo.")
                || told.starts_with("2 de 3 mensajes enviados, 1 saltado: Theo."),
            "{then:?}: {told}"
        );
    }
}

/// The messages are the second step of three, and nobody is left of them.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_procedure_goes_on_without_its_messages() {
    let steps = "plan \"1. Count the till\" \"2. Write to the three\" \"3. Lock the door\"\npress tab";
    let messages = format!("tick 1\n{TO_THREE}");
    let first = [steps, &messages, SENDS, "tick 1\nshow 3000\nshow 3000"];
    for then in [
        "go on, but not to Theo and not to Ada",
        "sigue, pero ni a Theo ni a Ada",
    ] {
        let replies = ["plan", "tick 2\npress tab", "tick 3\nDONE"];
        let (world, model) = typed_after(&first, &["stop", then], "Theo", &replies).await;
        let all = model.prompt(model.turns() - 2);
        assert!(
            all.contains("Next: \"2. Write to the three\"") && all.contains("2. Theo: the new house (skipped"),
            "{then}: {all}"
        );
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{then}");
        assert_eq!(went_out(&world), 1, "{then}");
        let told = world.app.values("say", "text").pop().unwrap();
        assert!(
            told.starts_with("3 of 3 steps done. 1 of 3 messages sent, 2 skipped: Theo and Ada.")
                || told.starts_with("3 de 3 pasos hechos. 1 de 3 mensajes enviados, 2 saltados: Theo y Ada."),
            "{then}: {told}"
        );
    }
}

/// They want to be asked about each, and that outlives a stop, too.
#[tokio::test(flavor = "local", start_paused = true)]
async fn who_wants_to_be_asked_about_each_is_asked_after_a_stop() {
    let again = SENDS.split_once('\n').unwrap().1;
    let replies = ["plan", "show 3000\nshow 3000", SENDS, again, "tick 2\nDONE"];
    let (world, _) = typed(&["ask me before each one", "stop", "go on"], "Theo", &replies).await;
    let questions = world.app.values("confirm.request", "summary");
    assert_eq!(questions, [ASKS, "Send the message to “Theo”?"]);
}

/// They type a change when Nora has hers. That is a request of its own, and its model writes all of
/// the list again.
#[tokio::test(flavor = "local", start_paused = true)]
async fn nobody_gets_two_because_they_typed_a_change() {
    let first = [TO_THREE, SENDS, "tick 1\nshow 3000\nshow 3000"];
    let to_two = "messages \"Theo: in English\" \"Ada: in English\"";
    for (way, asks) in [
        (json!({"confirmations": false}), true),
        (json!({"confirmations": false, "ultra_fast": true}), false),
    ] {
        for words in ["better in English", "And say that it is by the station"] {
            for (replies, is_told, asked, sent) in [
                (&[TO_THREE, to_two, SENDS, "DONE"][..], true, 2, 2),
                (&[to_two, SENDS, "DONE"], false, 2, 2),
                // It has looked, and she is to get another one.
                (&[TO_THREE, TO_THREE, "DONE"], true, 3, 1),
            ] {
                let (world, model) = typed_in(&way, &first, &[words], "Theo", replies).await;
                let told = model.prompt(first.len() + 1);
                let hers = "these had theirs already for what they asked: Nora. ";
                assert_eq!(told.contains(hers), is_told, "{words}: {told}");
                let again = format!("{asked} messages. Shall I send them?");
                let questions = if asks { vec![ASKS.to_owned(), again] } else { vec![] };
                let was_asked = world.app.values("confirm.request", "summary");
                assert_eq!(was_asked, questions, "{words}, {way}");
                assert_eq!(went_out(&world), sent, "{words}, {way}");
            }
        }
    }
}

/// In some apps every chat has the same field. The model leaves Theo out in its head and writes to
/// Ada, and as far as anybody knows that is his.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_tick_says_whose_message_it_was_where_the_chat_did_not() {
    const OPENS: &str = "click 10 10";
    const WRITES: &str = "type \"I live by the station now.\"\npress return";
    let next = format!("tick 1\n{OPENS}");
    // The model says of Theo that it leaves him out, or that his chat was not to be found.
    for (his, count) in [
        ("skip", "2 of 3 messages sent, 1 skipped: Theo (no chat)."),
        ("failed", "2 of 3 messages sent, 1 did not work: Theo (no chat)."),
    ] {
        let ends = format!("{his} 2 \"no chat\"\ntick 3\nDONE");
        let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["ax.focus", "countdown"]});
        let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
        let model = ScriptedModel::new([TO_THREE, OPENS, WRITES, &next, WRITES, "tick", &ends]);
        world.services.kept.replace(Some(model.clone()));
        world.app.says_yes.set(true);
        world.app.clicked.replace(Some(named("AXTextArea", "Write a message")));
        let words = json!({"text": "tell each of them that I moved"});
        world.say("input.text.append", words).await;
        sleep(Duration::from_secs(30)).await;
        let told = model.prompt(6);
        let whose = "nothing there said who got that one: write tick and its number";
        assert!(told.contains(whose), "{told}");
        assert_eq!(went_out(&world), 2, "{told}");
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{told}");
        let told = world.app.values("say", "text").pop().unwrap();
        assert!(told.starts_with(count), "{told}");
    }
}

/// That asks for nothing, so it is no request of its own. The model has to hear it all the same.
#[tokio::test(flavor = "local", start_paused = true)]
async fn they_type_that_the_others_get_none() {
    let skips = "skip 2 \"you said no\"\nskip 3 \"you said no\"\nDONE";
    for words in [
        "don't send any more",
        "no mandes más",
        "don't send it to anybody else",
        "a los demás no se lo mandes",
    ] {
        let (world, model) = typed(&[words], "Theo", &[skips]).await;
        let heard = model.prompt(model.turns() - 1);
        assert!(heard.contains(words), "{heard}");
        assert_eq!(went_out(&world), 1, "{words}");
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{words}");
        let told = world.app.values("say", "text").pop().unwrap();
        assert!(
            told.starts_with("1 of 3 messages sent, 2 skipped")
                || told.starts_with("1 de 3 mensajes enviados, 2 saltados"),
            "{words}: {told}"
        );
    }
}

/// It was about to write to him. It stops, and nobody is asked about somebody whom they have just
/// taken off.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_model_hears_at_once_whom_they_type_off_the_list() {
    for words in ["don't send it to Theo", "no se lo mandes a Theo"] {
        let first = [TO_THREE, SENDS, &format!("tick 1\nshow 3000\n{SENDS}")];
        let (world, model) = typed_after(&first, &[words], "Ada", &[SENDS, "tick 3\nDONE"]).await;
        let heard = model.prompt(first.len());
        let left = heard.rsplit(words).next().unwrap();
        assert!(
            left.contains("\"3. Ada: the new house\"") && !left.contains("Theo"),
            "{heard}"
        );
        assert_eq!(went_out(&world), 2, "{words}");
        assert_eq!(world.app.values("confirm.request", "summary"), [ASKS], "{words}");
    }
}

/// The model writes its list, and has not heard that.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whom_they_take_off_before_the_list_is_written_they_are_not_asked_about() {
    for (words, asked) in [
        ("don't send it to Theo", 2),
        ("no se lo mandes a Theo", 2),
        ("thanks", 3),
    ] {
        let slow = Reply {
            before_first: Duration::from_secs(3),
            ..Reply::from(TO_THREE)
        };
        let terms = json!({"mode": "drive", "confirmations": false, "capabilities": ["ax.focus", "countdown"]});
        let world = World::with(terms, ScriptedModel::new([""; 0]), judged_by_words());
        let model = ScriptedModel::new([slow, Reply::from("DONE")]);
        world.services.kept.replace(Some(model.clone()));
        world.app.says_yes.set(true);
        for words in ["tell each of them that I moved", words] {
            world.say("input.text.append", json!({"text": words})).await;
        }
        sleep(Duration::from_secs(20)).await;
        let questions = world.app.values("confirm.request", "summary");
        assert_eq!(questions, [format!("{asked} messages. Shall I send them?")], "{words}");
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_meanwhile_counts_for_the_rest_of_the_list() {
    for (says, asks) in [
        (&["how is it going?"][..], 0),
        (&["not to Theo"], 1),
        // The model does not wait. It looks twice at the click, and they are asked about the message.
        (&["wait"], 1),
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
        if says == ["wait"] {
            assert!(chats.act("click 10 10").await.contains("second look"));
        }
        assert!(chats.sends_to("Theo").await.contains("(ok"), "{says:?}");
        assert_eq!(chats.questions().len(), 1 + asks, "{says:?}: {:?}", chats.questions());
    }
}

/// Nora has hers, and nobody has ticked that yet when they take somebody off.
#[tokio::test(flavor = "local", start_paused = true)]
async fn the_way_to_the_next_chat_is_no_question() {
    for (words, asks) in [
        ("don't send it to Ada", 0),
        ("a Ada no le mandes nada", 0),
        ("don't send it", 1),
    ] {
        let chats = Chats::agreed().await;
        assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
        chats.desk.tell(heard(words, true));
        chats.world.app.says_yes.set(true);
        let opened = chats.act("click 10 10").await;
        assert!(opened.contains("(ok"), "{words}: {opened}");
        assert_eq!(chats.questions().len(), 1 + asks, "{words}: {:?}", chats.questions());
    }
}

/// The model has heard it, too, and leaves Theo out. Then Ada is next.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_no_to_one_of_them_is_none_to_the_others() {
    for (words, asks) in [
        ("not to Theo", 0),
        ("don't send it to Theo", 0),
        ("no se lo mandes a Theo", 0),
        ("a Theo no", 0),
        ("only to Nora", 1),
        ("solo a Nora", 1),
        ("a los demás no", 1),
        ("a nadie más", 1),
        ("nobody else", 1),
        ("not to the others", 1),
    ] {
        let chats = Chats::agreed().await;
        assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
        chats.ticks();
        chats.desk.tell(heard(words, true));
        chats.looks();
        let is_out = End::Skipped("you said no".into());
        assert_eq!(chats.list.borrow_mut().end(None, is_out), Ok(true));
        chats.shows();
        chats.world.app.says_yes.set(true);
        assert!(chats.sends_to("Ada").await.contains("(ok"), "{words}");
        assert_eq!(chats.questions().len(), 1 + asks, "{words}: {:?}", chats.questions());
    }
}

/// Nobody asks them about it "At once", so the model has to look whether that one is still to get
/// it. In the other ways it asks by itself.
#[tokio::test(flavor = "local", start_paused = true)]
async fn whoever_they_speak_of_is_looked_at_twice_where_nothing_asks() {
    let to = ["Nora", "Theo", "Ada"];
    let is_asked_about =
        |chats: &Chats, who: &str| -> bool { chats.questions().iter().any(|question| question.contains(who)) };
    for (terms, is_at_once) in [
        (json!({"confirmations": false, "ultra_fast": true}), true),
        (
            json!({"confirmations": false, "ultra_fast": true, "sends": false}),
            false,
        ),
        (json!({"confirmations": false}), false),
        (json!({"sends": false}), false),
        (json!({}), false),
    ] {
        for (words, spoken_of) in [
            ("Solo a Nora", &to[1..]),
            ("I told Theo myself", &to[1..2]),
            ("Wait with Theo's", &to[1..2]),
            ("Gracias", &[]),
        ] {
            let chats = Chats::with(&terms, "tell each of them that I moved", &to).await;
            chats.world.app.says_yes.set(true);
            assert_eq!(chats.wants(Before::Unasked).await, Ok(()), "{terms}");
            assert!(chats.sends_to("Nora").await.ends_with("(ok)"), "{terms}");
            chats.ticks();
            chats.desk.tell(heard(words, true));
            for who in &to[1..] {
                let is_held_back = spoken_of.contains(who);
                let sent = chats.sends_to(who).await;
                let looks = sent.contains("second look");
                assert_eq!(looks, is_held_back && is_at_once, "{words}, {terms}: {sent}");
                if looks {
                    let sent = chats.act("press return").await;
                    assert!(sent.ends_with("(ok)"), "{words}: {sent}");
                }
                let asks = is_asked_about(&chats, who);
                assert_eq!(asks, is_held_back && !is_at_once, "{words}, {terms}: {who}");
                chats.ticks();
            }
            assert_eq!(went_out(&chats.world), 3, "{words}, {terms}");
        }
    }
    // "Yes to all" makes that of the default way, for the rest of it.
    let chats = Chats::agreed().await;
    assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
    chats.ticks();
    chats.desk.tell(heard("Solo a Nora", true));
    let answers = async {
        sleep(Duration::from_secs(1)).await;
        chats.says("Sí a todo.");
    };
    let (sent, ()) = join(chats.sends_to("Theo"), answers).await;
    assert!(sent.contains("(ok"), "{sent}");
    chats.ticks();
    let sent = chats.sends_to("Ada").await;
    assert!(sent.contains("second look"), "{sent}");
    assert!(chats.act("press return").await.ends_with("(ok)"));
    assert!(is_asked_about(&chats, "Theo") && !is_asked_about(&chats, "Ada"));
}

/// His text stands in a chat that does not say whose it is, and he is off the list by now.
#[tokio::test(flavor = "local", start_paused = true)]
async fn what_was_written_for_one_who_is_off_goes_to_nobody_without_a_look() {
    let at_once = json!({"confirmations": false, "ultra_fast": true});
    let words = "tell each of them that I moved";
    let chats = Chats::with(&at_once, words, &["Theo", "Nora", "Ada"]).await;
    assert_eq!(chats.wants(Before::Unasked).await, Ok(()));
    let chat = named("AXTextArea", "Write a message");
    chats.world.app.clicked.replace(Some(chat));
    assert!(chats.act("click 10 10").await.contains("(ok"));
    chats.looks();
    let wrote = chats.act("type \"I live by the station now.\"").await;
    assert!(wrote.ends_with("(ok)"), "{wrote}");
    chats.desk.tell(heard("a Theo no", true));
    let since = chats.desk.since_their_yes();
    assert!(chats.list.borrow_mut().hears(&since));
    chats.shows();
    let sent = chats.act("press return").await;
    assert!(sent.contains("second look"), "{sent}");
    assert_eq!(went_out(&chats.world), 0);
}

/// Nora has hers, they have spoken of Theo, and his text stands in his chat. The app says what is
/// where the model clicks, so that is no reason to ask when it goes on from there.
async fn at_theos_chat() -> Chats {
    let terms = json!({"confirmations": false, "capabilities": ["ax.focus", "ax.at", "countdown"]});
    let to = ["Nora", "Theo", "Ada"];
    let chats = Chats::with(&terms, "tell each of them that I moved", &to).await;
    chats.world.app.there.replace(Some(named("AXRow", "Ada")));
    assert_eq!(chats.asks("yes").await, Ok(()));
    assert!(chats.sends_to("Nora").await.ends_with("(ok)"));
    chats.ticks();
    chats.desk.tell(heard("I told Theo myself", true));
    assert!(chats.writes_to("Theo").await.ends_with("(ok)"));
    chats
}

/// "Send the message to “Theo”?" They say no to a job, click on it, or say it to the conversation
/// that asked, which drops its line as soon as they talk. That is "not to him".
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_no_to_the_message_for_one_of_them_takes_that_one_off() {
    let second = Duration::from_secs(1);
    for how in ["to a job", "a click", "to whoever talks with them"] {
        let chats = at_theos_chat().await;
        let sends = chats.act("press return");
        if how == "to whoever talks with them" {
            assert!(timeout(second, sends).await.is_err(), "it asks");
            chats.desk.tell(News::HeldBack);
            chats.desk.tell(heard("No.", true));
            // Nobody waits for that line any more, and it ends by itself.
            sleep(second).await;
        } else {
            let says_no = async {
                sleep(second).await;
                if how == "to a job" {
                    return chats.says("No.");
                }
                let asked = chats.world.app.heard("confirm.request").pop().unwrap();
                let no = json!({"confirm_id": asked["confirm_id"], "approved": false});
                chats.world.say("confirm.reply", no).await;
            };
            let (sends, ()) = join(sends, says_no).await;
            assert!(sends.contains("not confirmed"), "{how}: {sends}");
        }
        let hears = || chats.list.borrow_mut().hears(&chats.desk.since_their_yes());
        assert!(hears(), "{how}");
        assert_eq!(chats.list.borrow().got_none(), ["Theo"], "{how}");
        chats.shows();
        let again = chats.act("press return").await;
        assert!(
            again.contains("(refused: ") && again.contains("\"Theo\""),
            "{how}: {again}"
        );
        assert!(chats.sends_to("Ada").await.ends_with("(ok)"), "{how}");
        assert_eq!(chats.questions(), [ASKS, "Send the message to “Theo”?"], "{how}");
        // They think again, and nobody has ticked hers yet.
        chats.desk.tell(heard("a Theo sí", true));
        assert!(hears(), "{how}");
        assert_eq!(chats.list.borrow().agreed(), ["Theo", "Ada"], "{how}");
    }
}

/// That is about all that goes on, as far as anybody knows.
#[tokio::test(flavor = "local", start_paused = true)]
async fn a_no_that_says_more_holds_all_of_them_back() {
    for words in ["No, espera.", "not yet", "todavía no"] {
        let chats = at_theos_chat().await;
        let says_no = async {
            sleep(Duration::from_secs(1)).await;
            chats.says(words);
        };
        let (sends, ()) = join(chats.act("press return"), says_no).await;
        assert!(sends.contains("not confirmed"), "{words}: {sends}");
        let since = chats.desk.since_their_yes();
        assert!(!chats.list.borrow_mut().hears(&since), "{words}: nobody is off");
        assert_eq!(chats.list.borrow().agreed(), ["Theo", "Ada"], "{words}");
        chats.world.app.says_yes.set(true);
        for who in ["Theo", "Ada"] {
            let asked = chats.questions().len();
            assert!(chats.sends_to(who).await.contains("(ok"), "{words}: {who}");
            assert!(chats.questions().len() > asked, "{words}: {who}");
            chats.ticks();
        }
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

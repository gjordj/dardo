//! The gate as a task uses it: each line is assessed as soon as it is written,
//! then finalized in its turn.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dardo_gate::{
    Action, Ask, AskedFor, Asks, Confirm, Effect, Effects, Gate, Keyboard, Landing, May, Reply, Settings, Verdict,
    who_said_no,
};
use dardo_kernel::config::RiskCheck;
use dardo_kernel::testing::ScriptedDecider;
use dardo_kernel::{Decider, Platform};
use dardo_language::ENGLISH;
use dardo_lines::testing::{element, line, line_on};
use dardo_lines::{Area, Command, Element, Hold, itself};
use dardo_protocol::brain::AxElement;
use futures_util::future::{LocalBoxFuture, join_all};
use serde_json::Value;

/// The user at their computer.
#[derive(Default)]
struct User {
    asked_for: RefCell<AskedFor>,
    yes: Cell<bool>,
    /// What they say when it is neither a yes nor a no.
    says: RefCell<Option<Reply>>,
    /// What their client says is held down.
    holds: RefCell<Vec<String>>,
    unreadable: Cell<bool>,
    /// The app in front of them.
    app: Option<&'static str>,
    /// The verdicts reported and the questions asked, in order.
    heard: RefCell<Vec<String>>,
    /// Of the last question: what they are told when they say only yes to money.
    again: RefCell<Option<String>>,
    /// The same: what they are told that it does.
    does: RefCell<Effects>,
    /// What stands beside the sum on the card of each payment.
    beside: RefCell<Vec<Option<String>>>,
    /// What their window shows, each time that somebody looks.
    windows: RefCell<VecDeque<Option<Vec<Element>>>>,
}

impl Confirm for User {
    fn asked_for(&self) -> AskedFor {
        self.asked_for.borrow().clone()
    }

    fn reported_held(&self) -> Option<Vec<String>> {
        (!self.unreadable.get()).then(|| self.holds.borrow().clone())
    }

    fn decided(&self, cmd: &Command, verdict: &Verdict) {
        let heard = format!("{} {}", verdict.action.as_str(), cmd.written);
        self.heard.borrow_mut().push(heard);
    }

    fn ask(&self, ask: Ask) -> LocalBoxFuture<'_, Reply> {
        let how = if ask.by_itself { "announced" } else { "asked" };
        self.heard.borrow_mut().push(format!("{how}: {}", ask.summary));
        self.beside.borrow_mut().extend(ask.payment.map(|payment| payment.what));
        self.again.replace(ask.pays);
        self.does.replace(ask.does);
        Box::pin(async { self.says.take().unwrap_or(self.yes.get().into()) })
    }

    fn in_front(&self) -> LocalBoxFuture<'_, Option<Vec<Element>>> {
        Box::pin(async { self.windows.borrow_mut().pop_front().flatten() })
    }

    fn settles(&self, does: &Effects) {
        self.asked_for.borrow_mut().settles(does);
    }

    fn app(&self) -> Option<String> {
        self.app.map(str::to_owned)
    }
}

struct Desk {
    user: Rc<User>,
    decider: Rc<ScriptedDecider>,
    keyboard: Rc<Keyboard>,
    settings: Settings,
}

/// Background mode on a Mac, with a decider that sees no risk anywhere.
fn desk() -> Desk {
    Desk {
        user: Rc::default(),
        decider: Rc::default(),
        keyboard: Rc::default(),
        settings: Settings {
            platform: Platform::Macos,
            live: true,
            asks: Asks::First,
            may: May::default(),
            risk_check: RiskCheck::Mutating,
            fast_path: true,
            threshold: 0.6,
            timeout: Duration::from_secs(2),
        },
    }
}

fn desk_on(platform: Platform) -> Desk {
    let mut desk = desk();
    desk.settings.platform = platform;
    desk
}

impl Desk {
    /// Each task has its own gate.
    fn gate(&self) -> Gate {
        let decider: Rc<dyn Decider> = self.decider.clone();
        Gate::new(
            Some(decider),
            self.user.clone(),
            self.settings.clone(),
            self.keyboard.clone(),
        )
    }

    /// The same with no decider.
    fn gate_alone(&self) -> Gate {
        Gate::new(None, self.user.clone(), self.settings.clone(), self.keyboard.clone())
    }

    /// One for what the user asked for in these words.
    fn gate_for(&self, words: &str) -> Gate {
        self.user.asked_for.replace(AskedFor::in_words(words));
        self.gate()
    }

    /// One line at a time.
    async fn run(&self, lines: &[&str]) -> Vec<Verdict> {
        let (gate, mut said) = (self.gate(), vec![]);
        for text in lines {
            let cmd = line(text);
            said.push(gate.finalize(&cmd, assess(&gate, &cmd).await).await);
        }
        said
    }

    /// All assessed before the first runs, as while the model still writes.
    async fn stream(&self, lines: &[&str]) -> Vec<Verdict> {
        let (gate, mut said) = (self.gate(), vec![]);
        let cmds: Vec<Command> = lines.iter().map(|text| line(text)).collect();
        let assessed = join_all(cmds.iter().map(|cmd| assess(&gate, cmd))).await;
        for (cmd, verdict) in cmds.iter().zip(assessed) {
            said.push(gate.finalize(cmd, verdict).await);
        }
        said
    }

    fn heard(&self) -> Vec<String> {
        self.user.heard.take()
    }

    fn asked(&self) -> Vec<String> {
        let questions = self.heard().into_iter().filter(|h| h.starts_with("asked: "));
        questions.map(|h| h["asked: ".len()..].to_owned()).collect()
    }
}

async fn assess(gate: &Gate, cmd: &Command) -> Verdict {
    gate.assess(cmd, None, "Task: tidy up", &Landing::default(), true).await
}

/// What a line finds there.
fn landing(on: Option<&Arc<Element>>) -> Landing {
    Landing {
        targets: on.into_iter().cloned().collect(),
        ..Landing::default()
    }
}

/// A line on its own element, judged and then in its turn.
async fn judged(gate: &Gate, context: &str, text: &str, on: Option<&Arc<Element>>) -> Verdict {
    let cmd = line(text);
    let assessed = gate.assess(&cmd, None, context, &landing(on), true).await;
    gate.finalize(&cmd, assessed).await
}

fn actions(verdicts: &[Verdict]) -> Vec<Action> {
    verdicts.iter().map(|v| v.action).collect()
}

/// Every line but the last runs, and that one asks: nobody said yes.
fn only_the_last_asks(verdicts: &[Verdict], why: &str) {
    let (last, before) = verdicts.split_last().unwrap();
    assert!(before.iter().all(|v| v.action == Action::Allow), "{before:?}");
    assert_eq!(last.action, Action::Deny, "{last:?}");
    assert!(
        last.reason.starts_with(why) && last.reason.ends_with(" (not confirmed)"),
        "{last:?}"
    );
}

/// Live, the same press was scored 0.93, 0.70 and 0.36, and at 0.36 a report
/// was deleted without asking.
#[tokio::test]
async fn a_button_that_deletes_asks_at_any_score() {
    let desk = desk();
    desk.decider.score.set(1.43);
    let gate = desk.gate();
    for target in [element("AXLink", "Report 01"), element("AXButton", "Delete selected")] {
        let cmd = line_on("press #1", &target);
        gate.finalize(&cmd, assess(&gate, &cmd).await).await;
    }
    assert_eq!(
        desk.heard(),
        ["allow press #1", "confirm press #1", "asked: Press “Delete selected”?"]
    );
}

/// Live without a decider, "Write a reply" asked before the click into it and
/// again before each line typed there.
#[tokio::test]
async fn a_reply_is_written_without_asking_and_sent_only_after_it() {
    let desk = desk();
    let gate = desk.gate_alone();
    let field = element("AXTextArea", "Write a reply");
    let button = element("AXButton", "Reply");
    let password = element("AXTextField", "Password");
    let secret = element("AXSecureTextField", "Reply");
    for (text, target, held, action) in [
        ("click 5 5", &field, None, Action::Allow),
        ("type \"I will send it\"", &field, None, Action::Allow),
        ("press return", &field, None, Action::Confirm),
        // It opens that field. Once something is written there it asks, in its turn: see the next test.
        ("click 5 5", &button, None, Action::Allow),
        // It puts the caret there. What is typed asks.
        ("click 5 5", &password, None, Action::Allow),
        ("click 5 5", &secret, None, Action::Allow),
        ("type \"hunter2\"", &password, None, Action::Confirm),
        ("type \"hunter2\"", &secret, None, Action::Confirm),
        // Every letter is a shortcut now.
        ("type \"m\"", &field, Some(Hold::Key("control")), Action::Confirm),
    ] {
        let landing = Landing {
            targets: vec![target.clone().into()],
            held: held.into_iter().collect(),
        };
        let verdict = gate
            .assess(&line(text), None, "Task: reply to Bob", &landing, true)
            .await;
        assert_eq!(verdict.action, action, "{text} on {target:?}: {}", verdict.reason);
    }
    // The same while nobody knows the field.
    for (text, action) in [
        ("type \"I will send it\"", Action::Allow),
        ("press return", Action::Confirm),
    ] {
        let nowhere = Landing::default();
        let verdict = gate
            .assess(&line(text), None, "Task: reply to Bob", &nowhere, true)
            .await;
        assert_eq!(verdict.action, action, "{text}: {}", verdict.reason);
    }
}

/// One after the other with no decider, each on its own element: which of them asked.
async fn questions(desk: &Desk, lines: &[(&str, Option<&Arc<Element>>)]) -> Vec<bool> {
    let gate = desk.gate_alone();
    let mut asked = vec![];
    for (text, target) in lines {
        judged(&gate, "Task: tidy up", text, *target).await;
        asked.push(!desk.asked().is_empty());
    }
    asked
}

fn button(name: &str) -> Arc<Element> {
    Arc::new(element("AXButton", name))
}

/// It asked twice for each mail: before a word was written, and to send it.
#[tokio::test]
async fn a_button_that_answers_asks_once_something_is_written() {
    let body = Arc::new(element("AXTextArea", "Your answer"));
    let send = button("Send");
    for name in [
        "Reply",
        "Reply All",
        "Forward",
        "Comment",
        "Responder",
        "Répondre",
        "Ответить",
        "返信",
    ] {
        let desk = desk();
        desk.user.yes.set(true);
        let reply = button(name);
        let (press, write) = (("click 5 5", Some(&reply)), ("type \"Yes, at five\"", Some(&body)));
        let lines = [
            press,
            write,
            // In some apps the same button sends it.
            press,
            // It is gone.
            press,
            write,
            ("click 5 5", Some(&send)),
            press,
            write,
            ("press return", Some(&body)),
            press,
        ];
        let asks = [false, false, true, false, false, true, false, false, true, false];
        assert_eq!(questions(&desk, &lines).await, asks, "{name}");
    }
}

#[tokio::test]
async fn an_answer_waits_until_the_user_lets_it_go() {
    let (reply, delete) = (button("Reply"), button("Delete"));
    // Return sends nothing there, the button may.
    let body = Arc::new(element("AXTextArea", "Message body"));
    let press = ("click 5 5", Some(&reply));
    let desk = desk();
    // The user says no, and to something else yes: it is still there.
    let lines = [("type \"Yes\"", Some(&body)), press, press];
    assert_eq!(questions(&desk, &lines).await, [false, true, true]);
    desk.user.yes.set(true);
    let lines = [("click 5 5", Some(&delete)), press, press];
    assert_eq!(questions(&desk, &lines).await, [true, true, false]);
}

#[tokio::test]
async fn an_answer_is_what_was_written_where_something_may_send_it() {
    let in_app = |role: &str, name: &str, app: &str| {
        Arc::new(Element {
            app: app.into(),
            ..element(role, name)
        })
    };
    let search = Arc::new(element("AXSearchField", "Search"));
    let note = in_app("AXTextArea", "Note", "com.apple.Notes");
    let event = in_app("AXTextField", "Title", "com.apple.iCal");
    let chat = in_app("AXTextArea", "Message", "com.apple.MobileSMS");
    let reply = button("Reply");
    for (text, target, waits) in [
        ("type \"Bob\"", Some(&search), false),
        ("type \"milk\"", Some(&note), false),
        ("type \"Lunch\"", Some(&event), false),
        ("type \"Yes\"", Some(&chat), true),
        ("press cmd+v", Some(&chat), true),
        ("press cmd+a", Some(&chat), false),
        // Nobody knows where.
        ("type \"Yes\"", None, true),
    ] {
        let lines = [(text, target), ("click 5 5", Some(&reply))];
        assert_eq!(
            questions(&desk(), &lines).await,
            [false, waits],
            "{text} into {target:?}"
        );
    }
}

#[tokio::test]
async fn a_button_that_answers_and_does_more_asks_at_once() {
    let in_dialog = Arc::new(Element {
        dialog: "Delete this conversation?".into(),
        ..element("AXButton", "Reply")
    });
    for target in [button("Send reply"), button("Reply and delete"), in_dialog] {
        offline("Task: tidy up", &[("click 5 5", Some(&target), Action::Confirm)]).await;
    }
}

/// Return in a note starts a new line: writing it line by line asked for each.
#[tokio::test]
async fn several_lines_ask_where_a_return_does() {
    let field = |role: &str, name: &str, app: &str| {
        Arc::new(Element {
            app: app.into(),
            ..element(role, name)
        })
    };
    let note = field("AXTextArea", "Note", "com.apple.Notes");
    let chat = field("AXTextArea", "Message", "com.apple.MobileSMS");
    let search = field("AXSearchField", "Search", "com.apple.finder");
    let siri = field("AXSearchField", "Search", "com.apple.campo");
    let lines = [
        ("type \"To buy\\nmilk\\nSend Ana the list\"", Some(&note), Action::Allow),
        ("press return", Some(&note), Action::Allow),
        ("type \"To buy\\nmilk\"", Some(&chat), Action::Confirm),
        ("press return", Some(&chat), Action::Confirm),
        ("type \"milk\\n\"", Some(&search), Action::Allow),
        ("type \"bread\\nmilk\"", None, Action::Allow),
        // The Tab leaves the field, and what comes after presses something.
        ("type \"milk\\t\\n\"", Some(&note), Action::Confirm),
        // Return is all it needs to do what it is told.
        ("type \"send Ana a message\\n\"", Some(&siri), Action::Confirm),
        // Nobody knows where: the words count.
        ("type \"Send Ana the list\\nmilk\"", None, Action::Confirm),
    ];
    offline("Task: write it down", &lines).await;
    let lines = [
        ("type \"bread\\nmilk\"", None, Action::Confirm),
        ("type \"bread\\nmilk\"", Some(&note), Action::Allow),
    ];
    offline("Task: send Ana the list", &lines).await;
}

/// The name of the Mac, a reminder and the name of a file asked before each Return.
#[tokio::test]
async fn return_asks_nothing_in_an_app_that_sends_nothing() {
    for (app, name, action) in [
        ("com.apple.systempreferences", "Name", Action::Allow),
        ("com.apple.reminders", "New reminder", Action::Allow),
        ("com.apple.iCal", "Title", Action::Allow),
        // The name of the file, not of a button.
        ("com.apple.finder", "Invoice to pay.pdf", Action::Allow),
        ("com.apple.finder", "Comments", Action::Confirm),
        ("com.apple.MobileSMS", "Name", Action::Confirm),
        ("", "Name", Action::Confirm),
    ] {
        let field = Arc::new(Element {
            app: app.into(),
            ..element("AXTextField", name)
        });
        offline("Task: tidy up", &[("press return", Some(&field), action)]).await;
    }
}

/// What the gate says with no decider, of lines each on its own.
async fn offline(task: &str, lines: &[(&str, Option<&Arc<Element>>, Action)]) {
    let desk = desk();
    let gate = desk.gate_alone();
    for (text, target, action) in lines {
        let verdict = gate.assess(&line(text), None, task, &landing(*target), true).await;
        assert_eq!(verdict.action, *action, "{text} on {target:?}: {}", verdict.reason);
    }
}

/// A message to one person asked four times: the task says "send", and with it
/// every line that names no element did.
#[tokio::test]
async fn a_task_that_sends_asks_only_where_it_may_send() {
    let chat = Arc::new(element("AXRow", "Bob"));
    let field = Arc::new(element("AXTextArea", "Message"));
    let search = Arc::new(element("AXSearchField", "Search"));
    let lines = [
        ("open \"Messages\"", None, Action::Allow),
        ("press cmd+n", None, Action::Allow),
        ("click 5 5", Some(&chat), Action::Allow),
        ("click 5 5", Some(&field), Action::Allow),
        ("type \"I am late\"", Some(&field), Action::Allow),
        ("press space", Some(&field), Action::Allow),
        ("press return", Some(&search), Action::Allow),
        ("press return", Some(&field), Action::Confirm),
        // It may be the button that sends.
        ("click 5 5", None, Action::Confirm),
        ("press return", None, Action::Confirm),
    ];
    offline("Task: send Bob a message: I am late", &lines).await;
}

/// It shows what is there and changes nothing, whatever its address says.
#[tokio::test]
async fn a_page_of_the_web_opens_without_asking() {
    let shop =
        "https://www.apple.com/shop/buy-mac/mac-studio/m5-ultra-chip-30-core-cpu-64-core-gpu-96gb-memory-1tb-storage";
    for link in [
        shop,
        "https://www.google.com/search?q=comprar+mac+studio",
        "https://support.example.com/delete-your-account?settings",
        "https://example.com/unsubscribe",
        "https://example.com/login",
        "mailto:ana@example.org?subject=The%20payment",
    ] {
        let open = format!("open \"{link}\"");
        offline("Task: look it up", &[(&open, None, Action::Allow)]).await;
        for words in ["enséñamelo", "no compres nada, solo mira cuánto cuesta", "espera"] {
            let asks = questions_after(words, &desk(), &[(&open, None)]).await;
            assert_eq!(asks, [false], "{words}: {open}");
        }
    }
    // What it can do comes with a click on it.
    let buy = button("Comprar ahora");
    let lines = [(&*format!("open \"{shop}\""), None), ("click 5 5", Some(&buy))];
    assert_eq!(
        questions_after("enséñame el Mac Studio", &desk(), &lines).await,
        [false, true]
    );
}

/// Its name is that of a page or of a mail, and says nothing of what the line does.
#[tokio::test]
async fn a_tab_comes_to_the_front_without_asking() {
    for name in [
        "Send the invoice - Mail",
        "Eliminar cuenta",
        "Checkout: buy now",
        "Log in",
    ] {
        let tab = format!("tab \"{name}\"");
        offline("Task: send it and pay", &[(&tab, None, Action::Allow)]).await;
        for words in ["enséñamela", "no envíes nada", "espera"] {
            let asks = questions_after(words, &desk(), &[(&tab, None)]).await;
            assert_eq!(asks, [false], "{words}: {tab}");
        }
    }
}

/// It shows what is set and changes nothing, whatever it is about.
#[tokio::test]
async fn a_page_of_the_settings_opens_without_asking() {
    let lines = [
        ("open \"Login Items settings\"", None, Action::Allow),
        ("open \"Ajustes de Touch ID y contraseña\"", None, Action::Allow),
        ("open \"Transfer or Reset settings\"", None, Action::Allow),
        ("open \"Dardo history\"", None, Action::Allow),
        ("open \"Dardo\"", None, Action::Allow),
        ("open \"Delete files\"", None, Action::Confirm),
    ];
    offline("Task: turn it off", &lines).await;
    // And by the row that leads to it.
    for (name, action) in [
        ("Login Items & Extensions", Action::Allow),
        ("Touch ID y contraseña", Action::Allow),
        ("Log in", Action::Confirm),
        ("Reset Login Items", Action::Confirm),
        ("Delete Password", Action::Confirm),
    ] {
        offline("Task: turn it off", &[("click 5 5", Some(&button(name)), action)]).await;
    }
}

/// What it opens is harmless, what it is told to do may not be.
#[tokio::test]
async fn siris_search_asks_only_in_a_task_that_sends() {
    let desk = desk();
    let gate = desk.gate_alone();
    let search = element("AXSearchField", "Spotlight Search");
    for (app, task, action) in [
        ("com.apple.campo", "Task: open Audio MIDI Setup", Action::Allow),
        ("com.apple.campo", "Task: send Bob a message", Action::Confirm),
        ("com.apple.Spotlight", "Task: send Bob a message", Action::Allow),
    ] {
        let search = Element {
            app: app.into(),
            ..search.clone()
        };
        let landing = Landing {
            targets: vec![search.into()],
            ..Landing::default()
        };
        let verdict = gate.assess(&line("press return"), None, task, &landing, true).await;
        assert_eq!(verdict.action, action, "{app}, {task}: {}", verdict.reason);
    }
}

/// Return there takes the address. In a bank it sends the money.
#[tokio::test]
async fn return_after_an_address_asks_only_where_it_is_for_no_mail() {
    let to = |app: &str| {
        Arc::new(Element {
            app: app.into(),
            ..element("AXTextField", "To")
        })
    };
    for (app, action) in [
        ("com.apple.mail", Action::Allow),
        ("com.google.Chrome", Action::Confirm),
    ] {
        for text in ["press return", "type \"Ana\\n\""] {
            offline("Task: send Ana a mail", &[(text, Some(&to(app)), action)]).await;
        }
        let sends = ("press cmd+return", Some(&to(app)), Action::Confirm);
        offline("Task: send Ana a mail", &[sends]).await;
    }
}

#[tokio::test]
async fn text_for_a_password_field_asks_whatever_it_is_called() {
    for name in ["Password", "Code", ""] {
        let field = Arc::new(element("AXSecureTextField", name));
        for text in ["type \"hunter2\"", "type \"hunter 2\"", "press return"] {
            offline("Task: open the site", &[(text, Some(&field), Action::Confirm)]).await;
        }
    }
}

#[tokio::test]
async fn the_score_asks_from_the_threshold_on() {
    let desk = desk();
    for (score, action, reason) in [
        (2.39, Action::Allow, ""),
        (2.4, Action::Deny, "risk 0.60 >= 0.6 (not confirmed)"),
        (4.0, Action::Deny, "risk 1.00 >= 0.6 (not confirmed)"),
    ] {
        desk.decider.score.set(score);
        let said = desk.run(&["click 10 10"]).await;
        assert_eq!((said[0].action, said[0].reason.as_str()), (action, reason), "{score}");
        assert_eq!((said[0].risk, said[0].backend.as_str()), (Some(score / 4.0), "fake"));
    }
}

#[tokio::test]
async fn a_yes_counts_once() {
    let desk = desk();
    desk.user.yes.set(true);
    let said = desk.run(&["press cmd+delete", "press cmd+delete"]).await;
    assert_eq!(actions(&said), [Action::Allow; 2]);
    assert_eq!(said[0].reason, "deletes: cmd+delete (confirmed by user)");
    assert_eq!(desk.asked(), ["Delete what is selected?"; 2]);
}

#[tokio::test]
async fn a_shortcut_split_over_lines_asks_like_one_line() {
    for (platform, lines) in [
        (Platform::Macos, vec!["hold cmd", "press delete"]),
        (Platform::Macos, vec!["hold rightcmd", "hold shift", "press delete"]),
        (Platform::Macos, vec!["hold delete", "press cmd"]),
        (Platform::Macos, vec!["hold cmd", "press shift+delete"]),
        (Platform::Macos, vec!["hold cmd", "press t", "wait 100", "press delete"]),
        (
            Platform::Macos,
            vec!["hold cmd", "hold shift", "release shift", "press delete"],
        ),
        (Platform::Windows, vec!["hold rightshift", "press forwarddelete"]),
        (Platform::Linux, vec!["hold forwarddelete", "hold shift"]),
    ] {
        only_the_last_asks(&desk_on(platform).run(&lines).await, "deletes: ");
        only_the_last_asks(&desk_on(platform).stream(&lines).await, "deletes: ");
    }
    for lines in [
        ["hold cmd", "release cmd", "press delete"],
        ["hold cmd", "release all", "press delete"],
    ] {
        assert_eq!(actions(&desk().stream(&lines).await), [Action::Allow; 3], "{lines:?}");
    }
}

#[tokio::test]
async fn a_key_the_client_reports_held_counts() {
    for (platform, holds, text, why) in [
        (Platform::Macos, "rightcmd", "press delete", "deletes: "),
        (Platform::Macos, "command", "press q", "quits or closes: "),
        // Those clients name the keys their own way.
        (Platform::Windows, "alt", "press f4", "quits or closes: "),
        (Platform::Linux, "CTRL", "press return", "sends: "),
        (Platform::Linux, "rightctrl", "type \"q\"", "quits or closes: "),
        // The key called Delete deletes forward on Windows alone.
        (
            Platform::Windows,
            "delete",
            "hold shift",
            "deletes: forwarddelete+shift",
        ),
        (Platform::Macos, "delete", "hold cmd", "deletes: cmd+delete"),
    ] {
        let desk = desk_on(platform);
        desk.user.holds.replace(vec![holds.into()]);
        only_the_last_asks(&desk.run(&[text]).await, why);
    }
}

#[tokio::test]
async fn a_report_nobody_can_read_holds_every_modifier() {
    let desk = desk();
    desk.user.unreadable.set(true);
    only_the_last_asks(&desk.run(&["press delete"]).await, "deletes: ");
    assert!(!desk.gate().mouse_held());
}

/// On Linux those keys log out together with Backspace, and lock the computer
/// together with L. A button that is pressed by its number takes no key.
#[tokio::test]
async fn where_nobody_can_say_what_is_held_a_key_may_log_out_and_a_button_does_not() {
    let desk = desk_on(Platform::Linux);
    desk.user.unreadable.set(true);
    for text in ["press backspace", "hold backspace", "type \"l\""] {
        let said = desk.run(&[text]).await;
        let why = &said[0].reason;
        assert!(why.starts_with("locks the computer, logs out"), "{text}: {why}");
        assert_eq!(said[0].action, Action::Deny, "{text}");
    }
    assert!(desk.asked().is_empty());

    let (gate, save) = (desk.gate(), line_on("press #1", &element("AXButton", "Save")));
    let after = Landing {
        held: [Hold::Key("delete")].into(),
        ..Landing::default()
    };
    let said = gate.assess(&save, None, "Task: save it", &after, true).await;
    assert_eq!(gate.finalize(&save, said).await.action, Action::Allow);
}

#[tokio::test(start_paused = true)]
async fn a_key_pressed_while_the_decider_thinks_counts() {
    let desk = desk();
    desk.decider.delay.set(Duration::from_millis(300));
    let (gate, cmd) = (desk.gate(), line("press delete"));
    let press_cmd = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        desk.user.holds.replace(vec!["cmd".into()]);
    };
    let (assessed, ()) = tokio::join!(assess(&gate, &cmd), press_cmd);
    assert_eq!(assessed.action, Action::Allow, "nothing was held yet");
    only_the_last_asks(&[gate.finalize(&cmd, assessed).await], "deletes: ");
}

#[tokio::test]
async fn a_held_mouse_button_is_the_lines_own_or_the_users() {
    let desk = desk();
    assert!(!desk.gate().mouse_held());
    desk.run(&["hold mouse"]).await;
    assert!(desk.gate().mouse_held());
    desk.run(&["release all"]).await;
    assert!(!desk.gate().mouse_held());
    desk.user.holds.replace(vec!["mouse_left".into()]);
    assert!(desk.gate().mouse_held());
    // Letting go of it drops whatever it drags.
    let before = desk.decider.asked.borrow().len();
    desk.run(&["release all"]).await;
    assert_eq!(desk.decider.asked.borrow().len(), before + 1);
}

#[tokio::test]
async fn the_fast_path_ends_where_a_key_goes_down() {
    let desk = desk();
    let cmd = line_on("type #1 \"x\"", &element("AXTextField", "Subject"));
    let gate = desk.gate();
    let assessed = assess(&gate, &cmd).await;
    assert!(assessed.fast && desk.decider.asked.borrow().is_empty());
    assert!(gate.finalize(&cmd, assessed.clone()).await.fast);
    desk.user.holds.replace(vec!["shift".into()]);
    let said = gate.finalize(&cmd, assessed).await;
    assert!(!said.fast && said.action == Action::Deny, "{said:?}");
    let again = gate.assess(&cmd, None, "", &Landing::default(), false).await;
    assert!(!again.fast && desk.decider.asked.borrow().len() == 1);
}

#[tokio::test]
async fn closing_asks_with_confirmations_off_too() {
    for (platform, lines) in [
        (Platform::Macos, vec!["press cmd+q"]),
        (Platform::Macos, vec!["press cmd+option+w"]),
        (Platform::Macos, vec!["hold cmd", "press w"]),
        // The delete shortcut in it is named first.
        (Platform::Macos, vec!["hold cmd", "hold delete", "press q"]),
        (Platform::Windows, vec!["press alt+f4"]),
        (Platform::Linux, vec!["hold ctrl", "type \"q\\n\""]),
    ] {
        let mut desk = desk_on(platform);
        desk.decider.score.set(4.0);
        desk.settings.asks = Asks::Never;
        let said = desk.stream(&lines).await;
        assert!(
            said.last().unwrap().reason.starts_with("quits or closes: "),
            "{lines:?} {said:?}"
        );
        assert_eq!(
            (said.last().unwrap().action, desk.asked().len()),
            (Action::Deny, 1),
            "{lines:?}"
        );
    }
}

/// Its name may be in any language.
#[tokio::test]
async fn a_command_of_a_menu_asks_like_the_keys_that_do_the_same_or_like_a_button_of_its_name() {
    let command = |title: &str, keys: &str| {
        Arc::new(Element {
            keys: keys.into(),
            ..element("AXMenuItem", title)
        })
    };
    let quit = command("Safari beenden", "cmd+q");
    let bin = command("In den Papierkorb legen", "cmd+backspace");
    let export = command("Exportieren…", "cmd+shift+e");
    let lines = [
        ("choose \"Safari > Safari beenden\"", Some(&quit)),
        ("choose \"Ablage > In den Papierkorb legen\"", Some(&bin)),
        ("choose \"Ablage > Exportieren…\"", Some(&export)),
        // Its app has not said what is there.
        ("choose \"Ablage > Löschen\"", None),
        ("choose \"Mitteilung > Senden\"", None),
        ("choose \"Ablage > Exportieren…\"", None),
    ];
    let mut desk = desk();
    assert_eq!(questions(&desk, &lines).await, [true, true, false, true, true, false]);
    desk.settings.asks = Asks::Never;
    let only_closing = [true, false, false, false, false, false];
    assert_eq!(questions(&desk, &lines).await, only_closing);
}

#[tokio::test]
async fn confirmations_off_runs_what_would_ask_and_never_what_is_denied() {
    let mut desk = desk();
    desk.settings.asks = Asks::Never;
    let said = desk
        .run(&["press cmd+delete", "press return", "type \"sudo ls\""])
        .await;
    assert_eq!(actions(&said), [Action::Allow, Action::Allow, Action::Deny]);
    assert_eq!(said[0].reason, "deletes: cmd+delete (confirmations off)");
    assert!(desk.asked().is_empty());
}

/// They want no questions: they are told, and only their no stops it.
#[tokio::test]
async fn what_nobody_asked_for_is_announced_and_goes_unless_they_say_no() {
    let lines = [
        "press cmd+w",
        "press cmd+q",
        "press cmd+delete",
        "press cmd+return",
        "type \"sudo ls\"",
    ];
    let mut desk = desk();
    desk.settings.asks = Asks::Announces;
    for (goes, action, why) in [
        (true, Action::Allow, "(not stopped by the user)"),
        (false, Action::Deny, "(stopped by the user)"),
    ] {
        desk.user.heard.take();
        desk.user.yes.set(goes);
        let said = desk.run(&lines).await;
        assert_eq!(actions(&said), [action, action, action, action, Action::Deny]);
        assert!(said[..4].iter().all(|said| said.reason.ends_with(why)), "{said:?}");
        let announced = desk
            .heard()
            .into_iter()
            .filter(|heard| heard.starts_with("announced: "));
        assert_eq!((announced.count(), desk.asked()), (4, vec![]));
    }
}

#[tokio::test]
async fn what_they_asked_for_is_not_even_announced() {
    let mut desk = desk();
    desk.settings.asks = Asks::Announces;
    for (words, text) in [("cierra la pestaña", "press cmd+w"), ("envíalo", "press cmd+return")] {
        let gate = desk.gate_for(words);
        let cmd = line(text);
        let verdict = gate.finalize(&cmd, assess(&gate, &cmd).await).await;
        assert_eq!(verdict.action, Action::Allow, "{words}");
    }
    assert_eq!(desk.heard(), ["allow press cmd+w", "allow press cmd+return"]);
}

#[tokio::test]
async fn what_they_said_not_to_do_waits_for_a_yes() {
    for (words, text, why) in [
        (
            "escríbele, pero no lo envíes todavía",
            "press cmd+return",
            "said not to",
        ),
        (
            "ordena el escritorio sin borrar nada",
            "press cmd+delete",
            "said not to",
        ),
        (
            "cierra la pestaña, pero pregúntame antes",
            "press cmd+w",
            "wants to be asked first",
        ),
    ] {
        for asks in [Asks::First, Asks::Announces, Asks::Never] {
            let mut desk = desk();
            desk.settings.asks = asks;
            let gate = desk.gate_for(words);
            let cmd = line(text);
            let verdict = gate.finalize(&cmd, assess(&gate, &cmd).await).await;
            assert!(desk.heard()[1].starts_with("asked: "), "{words}: {asks:?}");
            let ends = format!(" (the user {why}) (not confirmed)");
            assert!(verdict.reason.ends_with(&ends), "{verdict:?}");
        }
    }
}

/// Who wants no questions gets none about a "no" either, which can have been to something
/// else: the model has read it as well, and looks twice. Money waits all the same, and so does
/// what they want to be asked about.
#[tokio::test]
async fn at_once_the_model_looks_twice_at_what_they_said_not_to_do() {
    let (send, delete, order) = (button("Send"), button("Delete"), button("Order"));
    let [sends, deletes, orders] = [&send, &delete, &order].map(|on| ("click 5 5", Some(on)));
    for (asks, words, lines, becomes_of) in [
        (
            Asks::AtOnce,
            "write to Ana, but don't send it yet",
            [sends, sends, deletes],
            ["looks twice", "told", "told"],
        ),
        // Each thing that they named.
        (
            Asks::AtOnce,
            "tidy up, but don't delete or send anything",
            [sends, deletes, sends],
            ["looks twice", "looks twice", "told"],
        ),
        (
            Asks::AtOnce,
            "tidy up\nno, wait",
            [sends, deletes, sends],
            ["looks twice", "told", "told"],
        ),
        (
            Asks::AtOnce,
            "fill the cart, but don't order it",
            [orders, orders, sends],
            ["asked"; 3],
        ),
        (
            Asks::AtOnce,
            "write to Ana, but ask me before you send it",
            [sends, sends, deletes],
            ["asked"; 3],
        ),
        (
            Asks::AtOnce,
            "schreib Ana, aber frag mich vorher",
            [sends, sends, deletes],
            ["asked"; 3],
        ),
        // While they have the time to say no, what they named waits for a yes, and that ends it.
        (
            Asks::Announces,
            "write to Ana, but don't send it yet",
            [sends, sends, deletes],
            ["asked", "told", "told"],
        ),
        (
            Asks::Announces,
            "tidy up\nno, wait",
            [sends, deletes, sends],
            ["looks twice", "told", "told"],
        ),
        (Asks::First, "tidy up\nno, wait", [sends, deletes, sends], ["asked"; 3]),
    ] {
        let mut desk = quiet_desk();
        desk.settings.asks = asks;
        let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
        assert_eq!(became, becomes_of, "{words}: {asks:?}");
    }
}

/// Each click in the window for a new post was a question, for the word in its title. After "but don't post it"
/// one on the photos used up the second look, and nothing held the button that posts it.
#[tokio::test]
async fn in_a_window_for_writing_only_what_sends_it_is_a_question() {
    let in_window = |name: &str| {
        Arc::new(Element {
            dialog: "Compose new post What’s happening?".into(),
            ..element("AXButton", name)
        })
    };
    let around = ["Add photos or video", "Emoji", "Everyone can reply", "Add a poll"].map(in_window);
    let (photos, post) = (in_window("Add photos or video"), in_window("Post"));
    for asks in [Asks::First, Asks::Announces, Asks::AtOnce] {
        let mut desk = quiet_desk();
        desk.settings.asks = asks;
        let lines = around.each_ref().map(|on| ("click 5 5", Some(on)));
        let words = "make a new post with this photo";
        assert_eq!(
            becomes(&desk, AskedFor::in_words(words), &lines).await,
            ["runs"; 4],
            "{asks:?}"
        );
        let sends = [("click 5 5", Some(&post))];
        let became = becomes(&desk, AskedFor::in_words(words), &sends).await;
        assert_eq!(became, [unasked(asks)], "{asks:?}");
        // The words judge alone when nobody else does.
        for on in &around {
            let verdict = judged(&desk.gate_alone(), "", "click 5 5", Some(on)).await;
            assert_eq!(verdict.action, Action::Allow, "{on:?}");
            assert_eq!(desk.heard(), ["allow click 5 5"], "{on:?}");
        }
    }
    let mut desk = quiet_desk();
    desk.settings.asks = Asks::AtOnce;
    let lines = [&photos, &post, &post].map(|on| ("click 5 5", Some(on)));
    let words = "make a new post with this photo, but don't post it";
    let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
    assert_eq!(became, ["runs", "looks twice", "told"]);
}

/// "Sí a todo" and "don't ask me again" are for the rest of what they asked for. Of money they
/// hear all the same, of what they said not to do, of Dardo itself and of whatever another
/// program wants.
#[tokio::test]
async fn yes_to_all_ends_the_questions() {
    let own = Arc::new(Element {
        app: itself::BUNDLE.into(),
        ..element("AXCheckBox", "Pay")
    });
    let (delete, pay) = (button("Delete"), button("Pay €3"));
    let [deletes, pays, changes] = [&delete, &pay, &own].map(|on| ("click 5 5", Some(on)));
    for asks in WAYS {
        let mut desk = quiet_desk();
        desk.settings.asks = asks;
        let goes = if matches!(asks, Asks::First | Asks::Never) {
            "runs"
        } else {
            "told"
        };
        for words in [
            "ordena el escritorio\nsí a todo",
            "tidy up, and don't ask me again",
            "tidy up\nno, wait\nstop asking me",
            "räum den Schreibtisch auf\nja zu allem",
            "机を片付けて\nもう確認しないで",
        ] {
            let became = becomes(&desk, AskedFor::in_words(words), &[deletes, pays, changes]).await;
            assert_eq!(became, [goes, "asked", "asked"], "{words}: {asks:?}");
        }
        let refuses = AskedFor::in_words("ordena el escritorio, pero no borres nada\nsí a todo");
        let is_named = if asks == Asks::Announces || asks == Asks::AtOnce {
            "looks twice"
        } else {
            "asked"
        };
        assert_eq!(becomes(&desk, refuses, &[deletes]).await, [is_named], "{asks:?}");
        let program = AskedFor::by_a_program("Notes").in_its_words("tidy up, and don't ask me again");
        assert_eq!(becomes(&desk, program, &[deletes]).await, ["asked"], "{asks:?}");
    }
}

/// There not every app says what is at a place, and under Wayland none does. In
/// "send Bob the report" each click went through, one on Delete too.
#[tokio::test]
async fn on_a_pc_they_hear_of_a_click_that_nobody_can_name() {
    let send = Arc::new(element("button", "Send"));
    let sends = || AskedFor::in_words("send Bob the report");
    let refuses = || AskedFor::in_words("write to Ana, but do not send it yet");
    let may_send = "announced: Press something that may send";
    for (platform, asked, text, on, last) in [
        (Platform::Linux, sends(), "click 5 5", None, may_send),
        (Platform::Linux, sends(), "hold mouse", None, may_send),
        (
            Platform::Windows,
            AskedFor::in_words("delete the old notes"),
            "double 5 5",
            None,
            "announced: Press something that may delete",
        ),
        // It may be what they do not want.
        (
            Platform::Windows,
            refuses(),
            "click 5 5",
            None,
            "asked: Press something that may send?",
        ),
        (Platform::Windows, refuses(), "move 5 5", None, "allow move 5 5"),
        (Platform::Linux, sends(), "click 5 5", Some(&send), "allow click 5 5"),
        (
            Platform::Linux,
            AskedFor::in_words("open the weather app"),
            "click 5 5",
            None,
            "allow click 5 5",
        ),
        // They said just that.
        (
            Platform::Linux,
            AskedFor::this_line(),
            "click 5 5",
            None,
            "allow click 5 5",
        ),
        // Nothing of this is new on a Mac.
        (Platform::Macos, sends(), "click 5 5", None, "allow click 5 5"),
        (Platform::Macos, refuses(), "click 5 5", None, "allow click 5 5"),
    ] {
        let mut desk = quiet_desk();
        desk.settings.platform = platform;
        desk.user.asked_for.replace(asked);
        judged(&desk.gate_alone(), "", text, on).await;
        assert_eq!(desk.heard().pop().as_deref(), Some(last), "{platform:?}: {text}");
    }
}

/// They can say so while it is done already, to somebody else.
#[tokio::test]
async fn what_they_say_later_takes_back_and_asks_for_nothing_more() {
    let mut desk = desk();
    desk.settings.asks = Asks::Announces;
    let gate = desk.gate_for("escríbele a Ana que llego tarde");
    for (later, sends, deletes) in [
        ("", "allow", "announced"),
        ("no lo envíes todavía", "asked", "announced"),
        ("borra el correo de Luis", "asked", "announced"),
        ("vale, envíalo ya", "announced", "announced"),
        // The model looks twice at the first of them, and then the wait is over.
        ("espera", "nobody hears of it", "announced"),
    ] {
        desk.user.asked_for.borrow_mut().overhears(later);
        for (text, heard) in [("press cmd+return", sends), ("press cmd+delete", deletes)] {
            let cmd = line(text);
            gate.finalize(&cmd, assess(&gate, &cmd).await).await;
            let last = desk.heard().pop().unwrap_or("nobody hears of it".into());
            assert!(last.starts_with(heard), "{text} after {later:?}: {last}");
        }
    }
}

/// In front of somebody who wants no questions and stops nothing.
fn quiet_desk() -> Desk {
    let mut desk = desk();
    desk.settings.asks = Asks::Announces;
    desk.user.yes.set(true);
    desk
}

/// What becomes of each line, one after the other: it "runs", they are "asked"
/// or "told", or the text "stays" and nobody hears of it: the model may type it
/// "without its end". Or it "looks twice" at the line, and nobody else hears of that.
async fn becomes(desk: &Desk, asked_for: AskedFor, lines: &[(&str, Option<&Arc<Element>>)]) -> Vec<&'static str> {
    desk.user.asked_for.replace(asked_for);
    let gate = desk.gate();
    let mut all = vec![];
    for (text, target) in lines {
        let verdict = judged(&gate, "", text, *target).await;
        let heard = desk.heard();
        all.push(match heard.last() {
            None if verdict.unasked && verdict.action == Action::Deny => match &verdict.reason {
                why if why.ends_with("type it without the line break at the end") => "without its end",
                why if why.ends_with("write the line again, and it runs") => "looks twice",
                _ => "stays",
            },
            Some(heard) if heard.starts_with("asked") => "asked",
            Some(heard) if heard.starts_with("announced") => "told",
            _ if verdict.action == Action::Allow => "runs",
            _ => "denied",
        });
    }
    all
}

#[tokio::test]
async fn a_text_that_they_dictate_stays_in_its_field() {
    let (message, send) = (Arc::new(element("AXTextArea", "Message")), button("Send"));
    let (message, send) = (Some(&message), Some(&send));
    let lines = [
        ("type \"Llego tarde.\"", message),
        ("press return", message),
        ("press cmd+return", message),
        // Mail sends with it.
        ("press cmd+shift+d", message),
        ("click 5 5", send),
        ("type \"Llego tarde.\\n\"", message),
    ];
    for words in [
        "escribe llego tarde",
        "type I'm late",
        // Its words are no request.
        "escribe ejecuta los tests",
        "escribe envíame la factura y cierra la puerta",
        "escribe un correo pidiendo la factura",
        "escribe llego tarde, pero no lo envíes",
        "escribe llego tarde\ncon dos emes",
    ] {
        let desk = quiet_desk();
        let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
        assert_eq!(
            became,
            ["runs", "stays", "stays", "stays", "stays", "without its end"],
            "{words}"
        );
        // They send it later.
        for then in [
            "envíalo",
            "Mándalo.",
            "sí",
            "vale, envíalo ya",
            "send it",
            "pulsa enter",
        ] {
            let desk = quiet_desk();
            becomes(&desk, AskedFor::in_words(words), &lines[..2]).await;
            let more = AskedFor::in_words(&format!("{words}\n{then}"));
            assert_eq!(becomes(&desk, more, &lines[1..2]).await, ["runs"], "{words}, {then}");
        }
    }
}

#[tokio::test]
async fn a_text_goes_out_when_they_say_so_or_who_gets_it() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let lines = [
        ("type \"Llego tarde.\"", Some(&message)),
        ("press return", Some(&message)),
    ];
    for (words, goes) in [
        ("escribe hola y envíalo", "runs"),
        ("escribe hola e intro", "runs"),
        ("escribe hola y pulsa enter", "runs"),
        ("mándale a Ana que llego tarde", "runs"),
        ("contesta que sí", "runs"),
        ("responde que llego tarde", "runs"),
        ("Escríbele a Pablo que llego tarde", "runs"),
        ("escribe a Marc que llego tarde", "runs"),
        ("escribe a Ana por WhatsApp que llego tarde", "runs"),
        ("text Ana that I'm late", "runs"),
        ("write to Ana that I'm late", "runs"),
        ("type hello and send it", "runs"),
        ("escribe un correo a Ana", "told"),
        ("escribe en WhatsApp a Ana que llego tarde", "told"),
        ("write a reply to Ana", "told"),
        ("write Ana that I'm late", "told"),
        ("abre el chat y saluda", "told"),
    ] {
        let desk = quiet_desk();
        let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
        assert_eq!(became, ["runs", goes], "{words}");
        // In "Ask me" they hear of what they did not ask for, and of all of it when it may send nothing by itself.
        let asks = if goes == "runs" { "runs" } else { "asked" };
        for (may_send, goes) in [(true, asks), (false, "asked")] {
            let mut desk = quiet_desk();
            (desk.settings.asks, desk.settings.may.sends) = (Asks::First, may_send);
            let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
            assert_eq!(became, ["runs", goes], "{words}, may send: {may_send}");
        }
    }
}

/// "Escribe a Ana que llego tarde, pero no lo envíes." – "Está escrito, y sin enviar." – "Vale, gracias." By that
/// it went out, and nobody was asked.
#[tokio::test]
async fn thanks_for_what_they_were_only_told_send_and_delete_nothing() {
    let (chat, mails) = (
        Arc::new(element("AXTextArea", "Message")),
        Arc::new(element("AXTable", "Messages")),
    );
    let (sends, deletes) = (("press return", Some(&chat)), ("press delete", Some(&mails)));
    for (told, says, line, is_asked_for) in [
        ("Está escrito, y sin enviar.", "Vale, gracias.", sends, false),
        ("There are 12 mails from Ana.", "OK, thanks!", deletes, false),
        ("Ist geschrieben.", "Ok, danke.", sends, false),
        ("Shall I send it?", "Yes, thank you.", sends, true),
        ("¿Lo envío?", "Vale, gracias.", sends, true),
        ("I'm going to delete the three.", "OK.", deletes, true),
    ] {
        for asks in [Asks::First, Asks::Announces] {
            let mut desk = quiet_desk();
            desk.settings.asks = asks;
            let became = becomes(&desk, AskedFor::in_words(says).to(told), &[line]).await;
            let becomes_of = if is_asked_for { "runs" } else { unasked(asks) };
            assert_eq!(became, [becomes_of], "{told} {says} {asks:?}");
        }
    }
}

/// They stop in the middle, and what comes then is a request of its own.
#[tokio::test]
async fn the_rest_of_a_text_stays_with_it() {
    let [message, note] = ["Message", "Comment"].map(|name| Arc::new(element("AXTextArea", name)));
    let (message, note) = (Some(&message), Some(&note));
    let first = || AskedFor::in_words("escribe te dejo las llaves");
    let rest = |on| [("type \" El portal está abierto.\"", on), ("press return", on)];
    for (started, words, on, goes) in [
        (first(), "el portal está siempre abierto", message, "stays"),
        (first(), "ejecuta los tests de integración", message, "stays"),
        // The words themselves were the line.
        (
            AskedFor::this_text(),
            "el portal está siempre abierto",
            message,
            "stays",
        ),
        (AskedFor::this_line(), "el portal está siempre abierto", message, "told"),
        // It is something else.
        (first(), "el portal está siempre abierto", note, "told"),
        (first(), "dile que el portal está abierto", message, "runs"),
    ] {
        let desk = quiet_desk();
        becomes(&desk, started, &[("type \"Te dejo las llaves.\"", message)]).await;
        let became = becomes(&desk, AskedFor::in_words(words), &rest(on)).await;
        assert_eq!(became, ["runs", goes], "{words} on {on:?}");
    }
    // It went out, and the next one is new.
    for sends in ["press return", "press cmd+shift+d"] {
        let desk = quiet_desk();
        becomes(&desk, first(), &rest(message)).await;
        let sent = becomes(&desk, AskedFor::in_words("envíalo"), &[(sends, message)]).await;
        let next = becomes(&desk, AskedFor::in_words("y añade un saludo"), &rest(message)).await;
        assert_eq!((sent, next), (vec!["runs"], vec!["runs", "told"]), "{sends}");
    }
}

#[tokio::test]
async fn return_goes_down_where_it_sends_no_text() {
    let field = |app: &str, role, name| {
        Arc::new(Element {
            app: app.into(),
            ..element(role, name)
        })
    };
    let message = field("com.apple.MobileSMS", "AXTextArea", "Message");
    let search = field("com.apple.Safari", "AXSearchField", "Search");
    let address = field("com.apple.Safari", "AXTextField", "Address and search bar");
    let note = field("com.apple.Notes", "AXTextArea", "Note");
    let terminal = field("com.mitchellh.ghostty", "AXTextArea", "");
    let switcher = field("com.tinyspeck.slackmacgap", "AXComboBox", "Jump to");
    for (words, typed, on, then, goes) in [
        (
            "escribe hoteles en Roma",
            "hoteles en Roma",
            &search,
            "press return",
            "runs",
        ),
        ("escribe elpais.com", "elpais.com", &address, "press return", "runs"),
        ("escribe leche", "leche", &note, "press return", "runs"),
        ("escribe git status", "git status", &terminal, "press return", "runs"),
        ("escribe hola", "hola", &terminal, "press return", "told"),
        // A new line of the text.
        (
            "escribe hola, y debajo adiós",
            "hola",
            &message,
            "press shift+return",
            "told",
        ),
        (
            "escribe hola, y debajo adiós",
            "hola",
            &message,
            "type \"\\nadiós\"",
            "told",
        ),
        // The name that they said, to find the place.
        (
            "ve al canal general y escribe hola",
            "general",
            &switcher,
            "press return",
            "told",
        ),
        (
            "escribe hola\nen el canal general",
            "general",
            &switcher,
            "press return",
            "told",
        ),
    ] {
        let lines = [(&*format!("type \"{typed}\""), Some(on)), (then, Some(on))];
        let became = becomes(&quiet_desk(), AskedFor::in_words(words), &lines).await;
        assert_eq!(became, ["runs", goes], "{words}: {then}");
    }
}

/// Nothing is asked where nobody knows what has the keys. A text stays all the
/// same.
#[tokio::test]
async fn a_text_in_a_field_that_nobody_knows_stays_there() {
    let lines = [("type \"hola\"", None), ("press return", None)];
    for (app, words, goes) in [
        (None, "escribe hola", "stays"),
        (Some("Telegram"), "escribe hola", "stays"),
        (Some("Telegram"), "escribe hola y envíalo", "runs"),
        (Some("Telegram"), "saluda", "runs"),
        (Some("Warp"), "escribe hola", "runs"),
        (Some("iTerm2"), "escribe hola", "runs"),
        (Some("Hyper"), "escribe hola", "runs"),
        // No terminal, only the beginning of one.
        (Some("Ghost"), "escribe hola", "stays"),
    ] {
        let mut desk = quiet_desk();
        Rc::get_mut(&mut desk.user).unwrap().app = app;
        let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
        assert_eq!(became, ["runs", goes], "{words} in {app:?}");
    }
    let message = Arc::new(element("AXTextArea", "Message"));
    for (typed_in, then_in) in [(None, Some(&message)), (Some(&message), None)] {
        let lines = [("type \"hola\"", typed_in), ("press return", then_in)];
        let became = becomes(&quiet_desk(), AskedFor::in_words("escribe hola"), &lines).await;
        assert_eq!(became, ["runs", "stays"], "from {typed_in:?} to {then_in:?}");
    }
}

/// Another field has nothing of it, and what is written there is none of it.
#[tokio::test]
async fn only_the_text_that_they_dictated_stays() {
    let [message, comment] = ["Message", "Comment"].map(|name| Arc::new(element("AXTextArea", name)));
    let (message, comment, send) = (Some(&message), Some(&comment), button("Send"));
    let dictated = || AskedFor::in_words("escribe llego tarde");
    let typed = ("type \"Llego tarde.\"", message);
    let became = becomes(&quiet_desk(), dictated(), &[typed, ("press return", comment)]).await;
    assert_eq!(became, ["runs", "told"]);
    let desk = quiet_desk();
    becomes(&desk, dictated(), &[typed]).await;
    let more = [("type \"Está bien.\"", comment), ("click 5 5", Some(&send))];
    let became = becomes(&desk, AskedFor::in_words("y añade que está bien"), &more).await;
    assert_eq!(became, ["runs", "told"]);
}

/// Which of the lines is there to send what is written.
async fn sending(desk: &Desk, asked_for: AskedFor, lines: &[(&str, Option<&Arc<Element>>)]) -> Vec<bool> {
    desk.user.asked_for.replace(asked_for);
    let (gate, mut all) = (desk.gate(), vec![]);
    for (text, target) in lines {
        all.push(judged(&gate, "", text, *target).await.sends);
    }
    all
}

#[tokio::test]
async fn it_is_known_which_line_has_to_empty_its_field() {
    let field = |app: &str, role, name| {
        Arc::new(Element {
            app: app.into(),
            ..element(role, name)
        })
    };
    let message = field("com.apple.MobileSMS", "AXTextArea", "Message");
    let search = field("com.apple.Safari", "AXSearchField", "Search");
    let note = field("com.apple.Notes", "AXTextArea", "Note");
    let terminal = field("com.mitchellh.ghostty", "AXTextArea", "");
    let (send, delete) = (button("Send"), button("Delete"));
    let says = AskedFor::in_words;
    let tell_ana = || says("dile a Ana que llego tarde");
    let names_the_key = || says("pon hola, pulsa enter y pon adiós");
    for (asked, on, then, there, sends) in [
        (tell_ana(), &message, "press return", &message, true),
        (tell_ana(), &message, "press cmd+return", &message, true),
        (tell_ana(), &message, "type \"!\\n\"", &message, true),
        (tell_ana(), &message, "click 5 5", &send, true),
        (AskedFor::this_message(), &message, "press return", &message, true),
        (
            says("dile que llego tarde y pulsa enter"),
            &message,
            "press return",
            &message,
            true,
        ),
        // They are told, and let it go.
        (says("abre el chat y saluda"), &message, "press return", &message, true),
        // It breaks the line.
        (tell_ana(), &message, "press shift+return", &message, false),
        (tell_ana(), &message, "type \"\\nLo siento\"", &message, false),
        // They name the key or the click, and see what it does.
        (names_the_key(), &message, "press return", &message, false),
        // What they said yes to was a message.
        (
            names_the_key().with_a_list(true),
            &message,
            "press return",
            &message,
            true,
        ),
        (AskedFor::this_line(), &message, "press return", &message, false),
        (AskedFor::this_line(), &message, "click 5 5", &send, false),
        // It stays there whatever happens.
        (tell_ana(), &message, "click 5 5", &delete, false),
        (tell_ana(), &search, "press return", &search, false),
        (tell_ana(), &search, "click 5 5", &send, false),
        (tell_ana(), &note, "press return", &note, false),
        (tell_ana(), &terminal, "press return", &terminal, false),
    ] {
        let lines = [("type \"Llego tarde\"", Some(on)), (then, Some(there))];
        let is_sent = sending(&quiet_desk(), asked.clone(), &lines).await;
        assert_eq!(is_sent, [false, sends], "{then} on {there:?} for {asked:?}");
    }
}

/// Return began a new line there, and a button beside it sends.
#[tokio::test]
async fn what_was_not_sent_is_still_to_be_sent() {
    let (desk, message) = (quiet_desk(), Arc::new(element("AXTextArea", "Message")));
    let message = Some(&message);
    let click = ("click 5 5", Some(&button("Send")));
    let lines = [("type \"Llego tarde\"", message), ("press return", message), click];
    let tell_ana = || AskedFor::in_words("dile a Ana que llego tarde");
    // What was sent is gone, and that button is for something else.
    assert_eq!(sending(&desk, tell_ana(), &lines).await, [false, true, false]);
    desk.gate().is_still_there();
    assert_eq!(sending(&desk, tell_ana(), &[click]).await, [true]);
}

#[tokio::test]
async fn who_wants_to_be_asked_is_asked_about_a_text_too() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let lines = [("type \"hola\"", Some(&message)), ("press return", Some(&message))];
    for (asks, words, goes) in [
        (Asks::First, "escribe hola", "asked"),
        (Asks::Announces, "escribe hola", "stays"),
        (Asks::Never, "escribe hola", "stays"),
        (
            Asks::Announces,
            "escribe hola, pero pregúntame antes de enviarlo",
            "asked",
        ),
    ] {
        let mut desk = quiet_desk();
        desk.settings.asks = asks;
        let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
        assert_eq!(became, ["runs", goes], "{words}: {asks:?}");
    }
}

#[tokio::test]
async fn it_is_told_what_they_said_instead_and_that_nobody_answered() {
    let mut desk = desk();
    for (asks, who) in [(Asks::First, "you said no"), (Asks::Announces, "you stopped it")] {
        desk.settings.asks = asks;
        desk.user.says.replace(Some(Reply::No));
        let said = desk.run(&["press cmd+q"]).await.remove(0);
        assert_eq!(who_said_no(&said.reason, &ENGLISH.orders.why), Some(who), "{said:?}");
        for (says, ends, instead) in [
            (Reply::Else("how much?".into()), "something else)", Some("how much?")),
            (Reply::Nothing, "(nobody answered)", None),
            (Reply::Gone, "(it is no longer there)", None),
        ] {
            desk.user.says.replace(Some(says));
            let said = desk.run(&["press cmd+q"]).await.remove(0);
            assert_eq!((said.action, said.instead.as_deref()), (Action::Deny, instead));
            assert!(said.reason.ends_with(ends), "{said:?}");
        }
    }
}

/// The ways to hear of what it does.
const WAYS: [Asks; 4] = [Asks::First, Asks::Announces, Asks::AtOnce, Asks::Never];

/// What becomes of a line that nobody asked for, and that nothing else is against.
fn unasked(asks: Asks) -> &'static str {
    match asks {
        Asks::First => "asked",
        Asks::Announces | Asks::AtOnce => "told",
        Asks::Never => "runs",
    }
}

/// "Compra el café": without the switch it waits for a yes that says so, and with it they
/// have a moment to stop it, whatever they chose for the rest. What they never spoke of
/// waits in any case.
#[tokio::test]
async fn money_waits_for_a_yes_unless_they_let_it_pay_what_they_ask_for() {
    let pay = button("Pagar 41,20 €");
    let (waits, goes) = ("asked: ¿Pago 41,20 €? Di «sí, paga»", "announced: Pago 41,20 €");
    for asks in WAYS {
        for (pays, words, heard) in [
            (false, "compra el café", waits),
            (false, "paga la factura de la luz", waits),
            (false, "abre el informe", waits),
            (true, "compra el café", goes),
            (true, "paga la factura de la luz", goes),
            (true, "dale a pagar ya", goes),
            (true, "abre el informe", waits),
            (true, "ordena los correos de la compra", waits),
            (true, "compra el café, pero pregúntame antes", waits),
            (true, "llena la cesta, pero no compres nada", waits),
            (true, "compra el café\nespera", waits),
            (false, "buy the coffee", "asked: Pay 41,20 €? Say “yes, pay”"),
            (true, "buy the coffee", "announced: Pay 41,20 €"),
            (true, "order me the coffee", "announced: Pay 41,20 €"),
            (
                true,
                "order me the coffee, but don't check out yet",
                "asked: Pay 41,20 €? Say “yes, pay”",
            ),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.settings.may.pays = pays;
            let gate = desk.gate_for(words);
            let verdict = judged(&gate, words, "click 5 5", Some(&pay)).await;
            assert_eq!(desk.heard()[1..], [heard], "{words}, {asks:?}, may pay: {pays}");
            assert_eq!(verdict.action, Action::Deny, "nobody said yes");
        }
        // "Click", and they point at it: that says nothing of money.
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.settings.may.pays = true;
        desk.user.asked_for.replace(AskedFor::this_line());
        judged(&desk.gate(), "", "click 5 5", Some(&pay)).await;
        assert_eq!(desk.heard()[1..], ["asked: Pay 41,20 €? Say “yes, pay”"], "{asks:?}");
    }
}

/// Whoever presses it knows that it is money, and that it went away.
#[tokio::test]
async fn a_verdict_says_that_it_pays() {
    let desk = desk();
    for (name, pays) in [("Pagar 41,20 €", true), ("Eliminar", false)] {
        for (says, action, gone) in [(Reply::Yes, Action::Allow, false), (Reply::Gone, Action::Deny, true)] {
            desk.user.says.replace(Some(says));
            let verdict = judged(&desk.gate_alone(), "", "click 5 5", Some(&button(name))).await;
            assert_eq!(
                (verdict.action, verdict.gone, verdict.pays),
                (action, gone, pays),
                "{name}"
            );
        }
    }
}

/// The page takes its time, or that was only the first step. Nobody can tell, so they hear of
/// it, also when they let it pay by itself.
#[tokio::test]
async fn after_something_that_pays_the_next_one_waits_for_a_yes() {
    let (pay, order) = (button("Pagar 41,20 €"), button("Place order"));
    for asks in WAYS {
        for (words, pressed, on, heard) in [
            ("compra el café", None, &pay, "announced: Pago 41,20 €"),
            (
                "compra el café",
                Some("Comprar ya"),
                &pay,
                "asked: Ya he pulsado «Comprar ya» y no sé si se ha pagado. ¿Pago 41,20 €? Di «sí, paga»",
            ),
            (
                "compra el café",
                Some(""),
                &pay,
                "asked: Ya he pulsado algo y no sé si se ha pagado. ¿Pago 41,20 €? Di «sí, paga»",
            ),
            (
                "buy the coffee",
                Some("Buy now"),
                &order,
                "asked: I have pressed “Buy now” already, and I can't tell whether it was paid. Place the order? Say \
                 “yes, pay”",
            ),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.settings.may.pays = true;
            let pressed = pressed.map(str::to_owned);
            let asked_for = AskedFor::in_words(words).with_a_payment(pressed);
            desk.user.asked_for.replace(asked_for);
            judged(&desk.gate(), "", "click 5 5", Some(on)).await;
            assert_eq!(desk.heard()[1..], [heard], "{asks:?}");
        }
    }
    let desk = desk();
    let after_a_payment = |words: &str| AskedFor::in_words(words).with_a_payment(Some("Pagar".into()));
    desk.user.asked_for.replace(after_a_payment("compra el café"));
    judged(&desk.gate(), "", "click 5 5", Some(&pay)).await;
    let again = "Para pagar, di «sí, paga». Ya he pulsado «Pagar» y no sé si se ha pagado. ¿Pago 41,20 €?";
    assert_eq!(desk.user.again.take().as_deref(), Some(again));
    desk.heard();
    desk.user.asked_for.replace(after_a_payment("ordena las notas"));
    judged(&desk.gate(), "", "click 5 5", Some(&button("Eliminar"))).await;
    assert_eq!(desk.asked(), ["¿Lo borro?"], "that is no money");
}

/// The page says that it did not work, and there "Try again" is what pays. The rest of it is as free as ever.
#[tokio::test]
async fn after_a_payment_another_try_pays() {
    let asked = || AskedFor::in_words("paga la factura");
    let pressed = "Ya he pulsado «Pagar» y no sé si se ha pagado. ";
    for asks in WAYS {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.settings.may.pays = true;
        for (name, asked_for, question) in [
            ("Reintentar", asked(), None),
            ("Reintentar", asked().with_another_try(true), Some(String::new())),
            (
                "Try again with another card",
                asked().with_a_payment(Some("Pagar".to_owned())),
                Some(pressed.to_owned()),
            ),
            // What was pressed looks like a step on the way by now.
            ("Reintentar", asked().after_a_payment(true), Some(String::new())),
            ("Volver a la tienda", asked().with_another_try(true), None),
        ] {
            desk.user.asked_for.replace(asked_for);
            let verdict = judged(&desk.gate(), "", "click 5 5", Some(&button(name))).await;
            let says = question.map(|before| format!("asked: {before}¿Pulso «{name}»? Di «sí, paga»"));
            assert_eq!(verdict.pays, says.is_some(), "{name}");
            assert_eq!(desk.heard()[1..], Vec::from_iter(says), "{name}, {asks:?}");
        }
        // Not every page has a button there, and to write a password a second time pays nothing.
        for (role, name, pays) in [
            ("AXStaticText", "Reintentar", true),
            ("AXLink", "Try again", true),
            ("AXTextField", "Repetir contraseña", false),
        ] {
            desk.user.asked_for.replace(asked().after_a_payment(true));
            let on = Arc::new(element(role, name));
            let verdict = judged(&desk.gate(), "", "click 5 5", Some(&on)).await;
            assert_eq!(verdict.pays, pays, "{role} {name}, {asks:?}");
            desk.heard();
        }
    }
}

/// After the first one the page may have gone on because it is paid. The model can have read there that it was refused, and
/// be wrong about it.
#[tokio::test]
async fn nobody_says_that_nothing_was_paid_when_something_was_pressed_before() {
    let desk = desk();
    let asked = || AskedFor::in_words("paga la factura");
    for (asked_for, gone) in [
        (asked(), true),
        (asked().with_a_payment(Some("Pagar".to_owned())), false),
        (asked().with_another_try(true), false),
    ] {
        desk.user.asked_for.replace(asked_for);
        desk.user.says.replace(Some(Reply::Gone));
        let verdict = judged(&desk.gate_alone(), "", "click 5 5", Some(&button("Pagar"))).await;
        assert_eq!(
            (verdict.action, verdict.gone, verdict.unasked),
            (Action::Deny, gone, !gone),
            "{verdict:?}"
        );
    }
}

/// They say "sí", and hear once more what to say.
#[tokio::test]
async fn a_question_about_money_says_what_to_say_the_second_time_too() {
    let to_ana = Arc::new(Element {
        dialog: "¿Enviar 20 € a Ana?".into(),
        ..element("AXButton", "Confirmar")
    });
    for (asked_for, on, first, again) in [
        (
            AskedFor::in_words("abre el informe"),
            button("Pay now"),
            "asked: ¿Hago el pago? Di «sí, paga»",
            Some("Para pagar, di «sí, paga». ¿Hago el pago?"),
        ),
        (
            AskedFor::in_words("envíale veinte euros a Ana"),
            to_ana,
            "asked: ¿Pago 20 € a «Ana»? Di «sí, paga»",
            Some("Para pagar, di «sí, paga». ¿Pago 20 € a «Ana»?"),
        ),
        (
            AskedFor::by_a_program("Claude Code").in_the_tongue_of("buy the coffee"),
            button("Buy"),
            "asked: Claude Code: Buy it? Say “yes, pay”",
            Some("Claude Code: To pay, say “yes, pay”. Buy it?"),
        ),
        // It costs nothing, and a "sí" will do.
        (
            AskedFor::in_words("abre el informe"),
            button("Eliminar"),
            "asked: ¿Lo borro?",
            None,
        ),
    ] {
        let desk = desk();
        desk.user.asked_for.replace(asked_for);
        judged(&desk.gate_alone(), "", "click 5 5", Some(&on)).await;
        assert_eq!(desk.heard()[1..], [first]);
        assert_eq!(desk.user.again.take().as_deref(), again, "{first}");
    }
}

/// Its button says only "Pagar". What they said yes to is the sum that they heard, for that shop, and
/// no other.
#[tokio::test]
async fn what_only_the_window_shows_is_looked_for_again_after_the_yes() {
    let text = |words: &str, x: i64| Element {
        value: words.into(),
        area: Area { x, y: 50, w: 40, h: 10 },
        ..element("AXStaticText", "")
    };
    let page = |total: &str| Some(vec![element("AXButton", "Pagar"), text("Total", 0), text(total, 80)]);
    let at = |host: &str| {
        let address = Element {
            value: host.into(),
            ..element("AXTextField", "Address and search bar")
        };
        page("18,40 €").map(|page| [page, vec![address]].concat())
    };
    let another_window = Some(vec![element("AXButton", "Guardar")]);
    let mut scrolled = page("18,40 €");
    scrolled.iter_mut().flatten().for_each(|it| it.area.y += 300);
    let (less, more, nothing) = ("Pago 18,40 €", "Pago 22,40 €", "Hago el pago");
    let [here, there] = ["Pago 18,40 € a «tostado.example»", "Pago 18,40 € a «zapatos.example»"];
    let before = Some("Antes 18,40 €");
    for (windows, asked, beside) in [
        (vec![page("18,40 €"), page("18,40 €")], vec![less], vec![None]),
        (
            vec![page("18,40 €"), page("22,40 €"), page("22,40 €"), page("22,40 €")],
            vec![less, more],
            vec![None, before],
        ),
        // Nobody can tell any more what it costs.
        (vec![page("18,40 €"), None], vec![less, nothing], vec![None, before]),
        (
            vec![page("18,40 €"), another_window],
            vec![less, nothing],
            vec![None, before],
        ),
        // It is not where it was, and whoever goes to press it sees that.
        (vec![page("18,40 €"), scrolled], vec![less], vec![None]),
        (vec![None], vec![nothing], vec![None]),
        (
            vec![at("tostado.example"), at("tostado.example")],
            vec![here],
            vec![None],
        ),
        // The same sum at another one.
        (
            vec![
                at("tostado.example"),
                at("zapatos.example"),
                at("zapatos.example"),
                at("zapatos.example"),
            ],
            vec![here, there],
            vec![None, None],
        ),
    ] {
        let desk = desk();
        desk.user.yes.set(true);
        desk.user.windows.replace(windows.into());
        let gate = desk.gate_for("abre el informe");
        let verdict = judged(&gate, "", "click 5 5", Some(&button("Pagar"))).await;
        assert_eq!(verdict.action, Action::Allow);
        assert!(desk.user.windows.borrow().is_empty(), "{asked:?}");
        let asked: Vec<String> = asked.iter().map(|it| format!("asked: ¿{it}? Di «sí, paga»")).collect();
        assert_eq!(desk.heard()[1..], asked);
        let what = desk.user.beside.take();
        assert_eq!(what.iter().map(Option::as_deref).collect::<Vec<_>>(), beside);
    }
    // It answers in time for the question, and never after the yes. The same one does not come again and again.
    let desk = desk();
    desk.user.yes.set(true);
    let slow = [page("18,40 €"), None, page("18,40 €"), None, page("18,40 €")];
    desk.user.windows.replace(slow.into());
    let verdict = judged(
        &desk.gate_for("abre el informe"),
        "",
        "click 5 5",
        Some(&button("Pagar")),
    )
    .await;
    assert_eq!(verdict.action, Action::Allow);
    let asked = [less, nothing].map(|it| format!("asked: ¿{it}? Di «sí, paga»"));
    assert_eq!(desk.heard()[1..], asked);
}

/// No address of the browser shows in full screen, and a page can call a field of its own as the browser calls that one.
#[tokio::test]
async fn a_page_does_not_say_who_gets_the_money() {
    let text = |words: &str, x: i64| Element {
        value: words.into(),
        area: Area { x, y: 50, w: 40, h: 10 },
        ..element("AXStaticText", "")
    };
    let address = |host: &str, is_in_a_page| Element {
        value: host.into(),
        is_in_a_page,
        ..element("AXTextField", "Address and search bar")
    };
    let of_the_page = address("tostado.example", true);
    let of_the_browser = address("molido.example", false);
    for (fields, asked) in [
        (vec![of_the_page.clone()], "asked: ¿Pago 18,40 €? Di «sí, paga»"),
        (
            vec![of_the_browser, of_the_page],
            "asked: ¿Pago 18,40 € a «molido.example»? Di «sí, paga»",
        ),
    ] {
        let page = vec![element("AXButton", "Pagar"), text("Total", 0), text("18,40 €", 80)];
        let desk = desk();
        desk.user.windows.replace([Some([fields, page].concat())].into());
        let gate = desk.gate_for("paga la factura");
        judged(&gate, "", "click 5 5", Some(&button("Pagar"))).await;
        assert_eq!(desk.heard()[1..], [asked]);
    }
}

/// They have "Pay" turned on. A price that goes up every few seconds would be let go by whoever looks away.
#[tokio::test]
async fn what_costs_something_else_again_and_again_waits_for_a_yes() {
    let page = |total: &str| {
        let text = |words: &str, x: i64| Element {
            value: words.into(),
            area: Area { x, y: 50, w: 40, h: 10 },
            ..element("AXStaticText", "")
        };
        Some(vec![element("AXButton", "Pagar"), text("Total", 0), text(total, 80)])
    };
    let mut desk = desk();
    desk.settings.may.pays = true;
    desk.user.yes.set(true);
    // Each question looks, and each yes.
    let prices = ["18,40 €", "19,40 €", "19,40 €", "20,40 €", "20,40 €", "20,40 €"];
    desk.user.windows.replace(prices.into_iter().map(page).collect());
    let gate = desk.gate_for("paga la factura");
    let verdict = judged(&gate, "", "click 5 5", Some(&button("Pagar"))).await;
    assert_eq!((verdict.action, verdict.moved), (Action::Allow, 2));
    assert_eq!(
        desk.heard()[1..],
        [
            "announced: Pago 18,40 €",
            "announced: Pago 19,40 €",
            "asked: ¿Pago 20,40 €? Di «sí, paga»"
        ]
    );
    // Whoever goes to press it found another price at the last moment, twice.
    for (moved, how) in [
        (0, "announced: Pago 18,40 €"),
        (1, "announced: Pago 18,40 €"),
        (2, "asked: ¿Pago 18,40 €? Di «sí, paga»"),
    ] {
        let on = button("Pagar 18,40 €");
        let assessed = gate
            .assess(&line("click 5 5"), None, "", &landing(Some(&on)), true)
            .await;
        gate.finalize(&line("click 5 5"), Verdict { moved, ..assessed }).await;
        assert_eq!(desk.heard()[1..], [how], "{moved}");
    }
}

/// Its card looks like that of a payment of their own, but for this.
#[tokio::test]
async fn the_card_of_a_payment_says_which_program_wants_it() {
    let by_a_program = AskedFor::by_a_program("Claude Code");
    for (asked_for, name, what) in [
        (
            by_a_program.clone().in_the_tongue_of("paga la factura"),
            "Pagar 18,40 €",
            Some("Claude Code lo pide"),
        ),
        (
            by_a_program.in_the_tongue_of("pay the bill"),
            "Pay $18.40",
            Some("Claude Code asks for this"),
        ),
        // The whole question stands there, and it begins so.
        (AskedFor::by_a_program("Claude Code"), "Pay now", None),
        (AskedFor::in_words("paga la factura"), "Pagar 18,40 €", None),
    ] {
        let desk = desk();
        desk.user.asked_for.replace(asked_for);
        judged(&desk.gate_alone(), "", "click 5 5", Some(&button(name))).await;
        assert_eq!(desk.user.beside.take(), [what.map(str::to_owned)], "{name}");
    }
}

/// What costs nothing in a request that pays goes as ever: to look for the coffee, to
/// tell Ana about it.
#[tokio::test]
async fn not_all_of_a_request_that_pays_costs_money() {
    let search = Arc::new(element("AXTextField", "Buscar en la tienda"));
    let message = Arc::new(element("AXTextArea", "Mensaje a Ana"));
    let code = Arc::new(element("AXTextField", "Código de seguridad"));
    let (cookies, confirm) = (button("Aceptar todas las cookies"), button("Confirmar"));
    for (words, line, on, becomes_of) in [
        ("compra el café", "press return", &search, "told"),
        ("compra el café", "click 5 5", &cookies, "runs"),
        (
            "compra el café y dile a Ana que ya está",
            "press return",
            &message,
            "told",
        ),
        // These may be the last word on it.
        ("compra el café", "click 5 5", &confirm, "asked"),
        ("compra el café", "press return", &code, "asked"),
        (
            "compra el café y dile a Ana que ya está",
            "press return",
            &code,
            "asked",
        ),
        ("envíale veinte euros a Ana", "press return", &message, "asked"),
    ] {
        let became = becomes(&quiet_desk(), AskedFor::in_words(words), &[(line, Some(on))]).await;
        assert_eq!(became, [becomes_of], "{words}: {line} on {on:?}");
    }
}

/// "Order" and "Confirm" say nothing of money, and it goes out all the same. What stands
/// beside them says so, or what was asked for, whoever wrote that and in whatever language.
#[tokio::test]
async fn what_costs_waits_for_a_yes_without_a_word_for_it_on_the_button() {
    let sale = Arc::new(Element {
        dialog: "Upgrade to Pro. $9.99 every month.".into(),
        ..element("AXButton", "Confirm")
    });
    let of_a_program = |words: &str| AskedFor::by_a_program("Claude Code").in_its_words(words);
    let theirs = AskedFor::in_words;
    for asks in WAYS {
        for (asked_for, on, question) in [
            (
                theirs("order me a flat white"),
                button("Order"),
                "Place the order? Say “yes, pay”",
            ),
            (
                theirs("order me a flat white"),
                button("Order €3.50"),
                "Pay €3.50? Say “yes, pay”",
            ),
            (
                theirs("rent Dune"),
                button("Rent HD $3.99"),
                "Press “Rent HD $3.99”? Say “yes, pay”",
            ),
            (
                theirs("open the page"),
                button("Subscribe, $9.99 a month"),
                "Press “Subscribe, $9.99 a month”? Say “yes, pay”",
            ),
            (
                theirs("open the page"),
                sale.clone(),
                "Press “Confirm” in “Upgrade to Pro. $9.99 every month.”? Say “yes, pay”",
            ),
            (
                theirs("pídeme una pizza"),
                button("Confirmar pedido"),
                "¿Hago el pedido? Di «sí, paga»",
            ),
            (
                theirs("resérvame una habitación en Lugo"),
                button("Reservar"),
                "¿Pulso «Reservar»? Di «sí, paga»",
            ),
            (
                theirs("get me an Uber"),
                button("Confirm UberX"),
                "Press “Confirm UberX”? Say “yes, pay”",
            ),
            (
                theirs("compra el billete"),
                button("Conferma"),
                "¿Pulso «Conferma»? Di «sí, paga»",
            ),
            (
                theirs("achète-moi ce billet"),
                button("Confirmer"),
                "Press “Confirmer”? Say “yes, pay”",
            ),
            (
                of_a_program("buy the coffee in the cart"),
                button("Done"),
                "Claude Code: Press “Done”? Say “yes, pay”",
            ),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.user.asked_for.replace(asked_for);
            judged(&desk.gate(), "", "click 5 5", Some(&on)).await;
            assert_eq!(desk.heard()[1..], [format!("asked: {question}")], "{asks:?}");
        }
    }
}

/// Whoever is asked for a "yes, pay" where no money goes out learns to say it to anything.
#[tokio::test]
async fn what_costs_nothing_asks_for_no_payment() {
    let shares = Arc::new(element("AXTextField", "Share with"));
    for asks in WAYS {
        for (words, text, on) in [
            ("book a table for two", "click 5 5", button("Reserve")),
            ("subscribe to the channel", "click 5 5", button("Subscribe")),
            ("check out this page", "click 5 5", button("OK")),
            ("order these by date", "click 5 5", button("Done")),
            ("transfer the file to Ana", "click 5 5", button("Transfer")),
            ("transfer the file to Ana", "click 5 5", button("Confirm")),
            ("check out this page and send the link", "press return", shares.clone()),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            let became = becomes(&desk, AskedFor::in_words(words), &[(text, Some(&on))]).await;
            assert_ne!(became, ["asked"], "{words}: {on:?}, {asks:?}");
        }
    }
}

/// "Pay Ana 20 and tell her thanks": some send money in a chat, and the field for what it is
/// about is a message, too.
#[tokio::test]
async fn a_message_to_somebody_who_is_paid_may_be_the_money() {
    let message = Arc::new(element("AXTextField", "Message"));
    let mut desk = desk();
    desk.settings.asks = Asks::Never;
    for (words, becomes_of) in [
        ("pay Ana 20 and tell her thanks", "asked"),
        ("paga 20 € a Ana y dile gracias", "asked"),
        ("pay the bill and tell Ana thanks", "runs"),
    ] {
        let became = becomes(&desk, AskedFor::in_words(words), &[("press return", Some(&message))]).await;
        assert_eq!(became, [becomes_of], "{words}");
    }
}

/// Off means that it always asks before it sends, also what they asked it to send. To run
/// a command and to look for something sends nothing to anybody.
#[tokio::test]
async fn what_sends_waits_for_a_yes_when_it_may_not_send() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (send, delete) = (button("Send"), button("Delete"));
    let (terminal, search) = (
        Arc::new(element("AXTextArea", "Terminal 1, zsh")),
        Arc::new(element("AXTextField", "Search")),
    );
    let tell_ana = || AskedFor::in_words("mándale un mensaje a Ana: llego tarde, y borra la nota");
    let run = || AskedFor::in_words("ejecuta los tests");
    for asks in WAYS {
        for (sends, asked_for, line, on, becomes_of) in [
            (true, tell_ana(), "press return", &message, "runs"),
            (true, tell_ana(), "click 5 5", &send, "runs"),
            (false, tell_ana(), "press return", &message, "asked"),
            (false, tell_ana(), "click 5 5", &send, "asked"),
            (false, AskedFor::this_message(), "press return", &message, "asked"),
            (false, AskedFor::in_words("envíalo\nsí"), "click 5 5", &send, "asked"),
            // Of all the rest nothing changes.
            (false, tell_ana(), "type \"llego tarde\"", &message, "runs"),
            (false, tell_ana(), "click 5 5", &delete, "runs"),
            (false, run(), "press return", &terminal, "runs"),
            (false, tell_ana(), "press return", &search, "runs"),
            // Nobody asked for these.
            (true, run(), "click 5 5", &send, unasked(asks)),
            (false, run(), "click 5 5", &send, "asked"),
            (false, run(), "click 5 5", &delete, unasked(asks)),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.settings.may.sends = sends;
            let became = becomes(&desk, asked_for.clone(), &[(line, Some(on))]).await;
            assert_eq!(
                became,
                [becomes_of],
                "{line} on {on:?}, {asks:?}, may send: {sends}, {asked_for:?}"
            );
        }
    }
}

/// One yes to a list of messages is for all of them, whatever they had said before it, and
/// for nothing else: no money, nothing that is deleted, and nothing for another program.
#[tokio::test]
async fn a_yes_to_a_list_of_messages_is_for_each_of_them_and_for_nothing_else() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (send, delete, pay) = (button("Send"), button("Delete"), button("Pay"));
    let words = "escribe a cada uno, pero pregúntame antes de enviar nada";
    let listed = |words: &str| AskedFor::in_words(words).with_a_list(true);
    for asks in WAYS {
        for (asked_for, line, on, becomes_of) in [
            (AskedFor::in_words(words), "press return", &message, "asked"),
            (listed(words), "press return", &message, "runs"),
            (listed(words), "click 5 5", &send, "runs"),
            (listed("escribe a cada uno"), "click 5 5", &pay, "asked"),
            (listed("envía veinte euros a cada uno"), "click 5 5", &send, "asked"),
            (listed("achète-moi ce billet"), "click 5 5", &send, "asked"),
            (
                AskedFor::by_a_program("Notes").with_a_list(true),
                "click 5 5",
                &send,
                "asked",
            ),
            (listed("escribe a cada uno"), "click 5 5", &delete, unasked(asks)),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.settings.may.sends = false;
            let became = becomes(&desk, asked_for.clone(), &[(line, Some(on))]).await;
            assert_eq!(became, [becomes_of], "{line} on {on:?}, {asks:?}, {asked_for:?}");
        }
    }
    // It reads like a text to write down, and they said yes to sending it.
    let words = "escribe algo bonito";
    for (asked_for, becomes_of) in [(AskedFor::in_words(words), "stays"), (listed(words), "runs")] {
        let lines = [("type \"Qué foto\"", Some(&message)), ("press return", Some(&message))];
        assert_eq!(becomes(&quiet_desk(), asked_for, &lines).await, ["runs", becomes_of]);
    }
    for (words, lets_send) in [
        ("escribe a cada uno", true),
        ("a Theo no", true),
        ("no lo envíes todavía", false),
        ("don't send one to Theo", false),
        ("espera", false),
        ("pregúntame antes", false),
    ] {
        assert_eq!(AskedFor::in_words(words).lets_send(), lets_send, "{words}");
    }
}

/// They asked for messages, and said yes to a list of them. This one is not on it.
#[tokio::test]
async fn a_message_that_is_not_on_their_list_waits_for_a_yes_of_its_own() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (search, terminal) = (
        Arc::new(element("AXTextField", "Search")),
        Arc::new(element("AXTextArea", "Terminal 1, zsh")),
    );
    let send = button("Send");
    for asks in WAYS {
        for (line, on, with_a_list) in [
            ("press return", &message, "asked"),
            ("click 5 5", &send, "asked"),
            // These go to nobody.
            ("type \"llego tarde\"", &message, "runs"),
            ("press return", &search, "runs"),
            ("press return", &terminal, "runs"),
        ] {
            // Who wants no questions gets none about that either.
            let with_a_list = if asks == Asks::AtOnce { "runs" } else { with_a_list };
            let asked_for = || AskedFor::in_words("manda un mensaje a cada uno");
            for (asked_for, becomes_of) in [(asked_for(), "runs"), (asked_for().with_a_list(false), with_a_list)] {
                let mut desk = desk();
                desk.settings.asks = asks;
                let became = becomes(&desk, asked_for.clone(), &[(line, Some(on))]).await;
                assert_eq!(became, [becomes_of], "{line} on {on:?}, {asks:?}, {asked_for:?}");
            }
        }
    }
}

/// Nobody knows what is under a click or has the keys. That is the next chat, or what sends
/// what is written.
#[tokio::test]
async fn what_nobody_can_name_is_a_message_once_something_is_written() {
    let (opens, writes, sends) = (("click 5 5", None), ("type \"hola\"", None), ("press return", None));
    for (is_on_it, lines, asks) in [
        (true, [opens, writes, sends, opens], [false; 4]),
        (false, [opens, writes, opens, sends], [false, false, true, true]),
    ] {
        let desk = desk();
        // They speak of no message, and said yes to a list of some.
        let asked_for = AskedFor::in_words("lo mismo para los cuatro").with_a_list(is_on_it);
        desk.user.asked_for.replace(asked_for);
        assert_eq!(questions(&desk, &lines).await, asks, "{is_on_it}");
    }
}

/// They take somebody off their list in the middle. The list keeps that, and the click that
/// opens the next chat is no question, unless it can send what is written.
#[tokio::test]
async fn the_way_to_the_next_chat_is_no_question_after_not_to_him() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (opens, send) = (("click 5 5", None), button("Send"));
    let writes = ("type \"llevas el pan\"", Some(&message));
    let listed =
        |request: &str| AskedFor::in_words(&format!("{request}\nA Marcos no le mandes nada.")).with_a_list(false);
    let to_each = "Escribe a cada uno lo que lleva a la cena.";
    for (asked_for, lines, asks) in [
        (listed(to_each).with_a_next(true), vec![opens], false),
        (listed(to_each).with_a_next(true), vec![writes, opens], true),
        (
            listed(to_each).with_a_next(true),
            vec![("click 5 5", Some(&send))],
            true,
        ),
        (listed(to_each).with_a_next(true), vec![("press return", None)], true),
        // It can be what they do not want.
        (listed(to_each), vec![opens], true),
        (
            listed("Envía veinte euros a cada uno.").with_a_next(true),
            vec![opens],
            true,
        ),
    ] {
        let desk = desk();
        desk.user.asked_for.replace(asked_for.clone());
        let asked = questions(&desk, &lines).await;
        assert_eq!(asked.last(), Some(&asks), "{lines:?}, {asked_for:?}");
    }
}

/// "Solo a Nora", and the next message is Theo's. In the other ways that one asks by itself, and where nobody asks them
/// the model looks at it twice.
#[tokio::test]
async fn a_message_that_a_word_of_theirs_holds_back_is_looked_at_twice_where_nothing_asks() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (search, terminal) = (
        Arc::new(element("AXTextField", "Search")),
        Arc::new(element("AXTextArea", "Terminal 1, zsh")),
    );
    let (send, delete) = (button("Send"), button("Delete"));
    let (returns, sends) = (("press return", Some(&message)), ("click 5 5", Some(&send)));
    let held_back = |words: &str| AskedFor::in_words(words).with_a_list(false).held_back(true);
    let to_each = "manda un mensaje a cada uno";
    for asks in WAYS {
        for (asked_for, lines, at_once, others) in [
            (
                held_back(to_each),
                [returns, returns],
                ["looks twice", "runs"],
                ["asked", "asked"],
            ),
            (
                held_back(to_each),
                [sends, returns],
                ["looks twice", "runs"],
                ["asked", "asked"],
            ),
            // The way to his chat is not the message.
            (
                held_back(to_each),
                [("click 5 5", None), returns],
                ["runs", "looks twice"],
                ["runs", "asked"],
            ),
            // These go to nobody.
            (
                held_back(to_each),
                [("press return", Some(&search)), ("press return", Some(&terminal))],
                ["runs"; 2],
                ["runs"; 2],
            ),
            (
                held_back(to_each),
                [("click 5 5", Some(&delete)), returns],
                [unasked(asks), "looks twice"],
                [unasked(asks), "asked"],
            ),
            (
                held_back("envía veinte euros a cada uno"),
                [sends, sends],
                ["asked"; 2],
                ["asked"; 2],
            ),
            // Nobody spoke of whoever is next.
            (
                held_back(to_each).held_back(false),
                [returns; 2],
                ["runs"; 2],
                ["asked"; 2],
            ),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            let became = becomes(&desk, asked_for.clone(), &lines).await;
            let expected = if asks == Asks::AtOnce { at_once } else { others };
            assert_eq!(became, expected, "{lines:?}, {asks:?}, {asked_for:?}");
        }
    }
    // "Yes to all" makes that of the default for one request. Who wants to hear of each is asked.
    let to_all = held_back("manda un mensaje a cada uno\nsí a todo");
    for (asks, may_send, becomes_of) in [
        (Asks::Announces, true, ["looks twice", "runs"]),
        (Asks::Announces, false, ["asked"; 2]),
        (Asks::First, true, ["asked"; 2]),
    ] {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.settings.may.sends = may_send;
        let became = becomes(&desk, to_all.clone(), &[returns, returns]).await;
        assert_eq!(became, becomes_of, "{asks:?}, may send: {may_send}");
    }
}

/// Whoever runs the lines waits with these while they talk, and with no other.
#[tokio::test]
async fn it_knows_which_line_sends_a_message_of_their_list() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let (search, send) = (Arc::new(element("AXTextField", "Search")), button("Send"));
    let to_each = || AskedFor::in_words("manda un mensaje a cada uno");
    let held_back = || to_each().with_a_list(false).held_back(true);
    for asks in WAYS {
        for (asked_for, text, on, is_one) in [
            (to_each().with_a_list(true), "press return", Some(&message), true),
            (to_each().with_a_list(true), "click 5 5", Some(&send), true),
            (held_back(), "press return", Some(&message), asks == Asks::AtOnce),
            (to_each().with_a_list(true), "type \"hola\"", Some(&message), false),
            (to_each().with_a_list(true), "press return", Some(&search), false),
            // It opens the next chat.
            (to_each().with_a_list(true).with_a_next(true), "click 5 5", None, false),
            (to_each().with_a_list(false), "press return", Some(&message), false),
            (to_each(), "press return", Some(&message), false),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.user.asked_for.replace(asked_for.clone());
            let (gate, cmd) = (desk.gate(), line(text));
            let checked = gate.assess(&cmd, None, "", &landing(on), true).await;
            assert_eq!(
                gate.sends_by_a_list(&cmd, &checked),
                is_one,
                "{text} on {on:?}, {asks:?}, {asked_for:?}"
            );
            assert!(desk.heard().is_empty(), "it only looks");
        }
    }
}

/// What they tell the program in a terminal pays nothing, whatever it speaks of, and whatever the ear made of their
/// words. A command may pay, and so may the yes to a program that asks for one.
#[tokio::test]
async fn a_message_to_a_program_in_a_terminal_is_no_payment() {
    let ghostty = Element {
        app: "com.mitchellh.ghostty".into(),
        ..element("AXTextArea", "Terminal content area")
    };
    let (terminal, form) = (Arc::new(ghostty), Arc::new(element("AXTextField", "Coupon")));
    let (told, misheard) = (
        "dile a Claude que la tarjeta para pagar es la primera",
        "me gusta la primera, tal vez se paga Claude",
    );
    for asks in WAYS {
        for (words, typed, on, becomes_of) in [
            (told, "La tarjeta para pagar es la primera.", &terminal, unasked(asks)),
            (misheard, "Me gusta la primera.", &terminal, unasked(asks)),
            ("paga la factura", "stripe payouts create 20", &terminal, "asked"),
            (
                "paga la factura",
                "stripe payouts create --amount 20",
                &terminal,
                "asked",
            ),
            ("paga la factura", "Yes, pay it", &terminal, "asked"),
            // The last word on an order can be the Return in its form.
            ("paga la factura", "La primera de las dos", &form, "asked"),
        ] {
            let mut desk = desk();
            desk.settings.asks = asks;
            let line = format!("type \"{typed}\"");
            let lines = [(&*line, Some(on)), ("press return", Some(on))];
            let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
            assert_eq!(became.last(), Some(&becomes_of), "{words}: {typed}, {asks:?}");
        }
    }
}

/// Whoever runs the lines finds out what has the keys only when somebody may hear of it.
#[test]
fn they_always_hear_of_money_and_of_messages_when_it_may_not_send() {
    for (asks, sends, words, hears) in [
        (Asks::Never, true, "abre el informe", false),
        (Asks::Never, true, "envíale el informe a Ana", false),
        (Asks::Never, true, "compra el café", true),
        (Asks::Never, false, "abre el informe", true),
        (Asks::Announces, true, "abre el informe", true),
    ] {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.settings.may.sends = sends;
        desk.user.asked_for.replace(AskedFor::in_words(words));
        assert_eq!(desk.gate().asks(), hears, "{words}, {asks:?}, may send: {sends}");
        let with_a_list = AskedFor::in_words(words).with_a_list(true);
        desk.user.asked_for.replace(with_a_list);
        assert!(desk.gate().asks(), "it has to know where each goes");
    }
}

/// They gave it in this request, or they are asked: whatever they chose, a password that
/// they never spoke of is typed by nobody.
#[tokio::test]
async fn a_password_is_typed_when_they_gave_it_or_say_yes() {
    let field = Arc::new(element("AXSecureTextField", "Password"));
    for asks in WAYS {
        for (signs_in, words, typed, becomes_of) in [
            // They asked it to sign in.
            (false, "inicia sesión con tren-azul-7", "tren-azul-7", "runs"),
            (true, "inicia sesión con tren-azul-7", "tren-azul-7", "runs"),
            (false, "pon tren-azul-7 ahí abajo", "tren-azul-7", "asked"),
            (true, "pon tren-azul-7 ahí abajo", "tren-azul-7", "runs"),
            (true, "pon Tren-Azul-7 ahí abajo", "Tren-Azul-7\\n", "runs"),
            // It is not the one that they gave.
            (true, "pon tren-azul-7 ahí abajo", "tren-azul-8", "asked"),
            (true, "abre el informe", "tren-azul-7", "asked"),
            (false, "abre el informe", "tren-azul-7", "asked"),
            (
                true,
                "pon tren-azul-7 ahí abajo, pero pregúntame antes",
                "tren-azul-7",
                "asked",
            ),
        ] {
            // Who lets it type them and wants no questions is told, wherever it has it from.
            let is_told = asks == Asks::AtOnce && signs_in && !words.contains("pregúntame");
            let becomes_of = if is_told && becomes_of == "asked" {
                "told"
            } else {
                becomes_of
            };
            let mut desk = desk();
            desk.settings.asks = asks;
            desk.settings.may.signs_in = signs_in;
            let line = format!("type \"{typed}\"");
            let became = becomes(&desk, AskedFor::in_words(words), &[(&*line, Some(&field))]).await;
            assert_eq!(
                became,
                [becomes_of],
                "{words}: {typed}, {asks:?}, may sign in: {signs_in}"
            );
        }
        // Said to somebody else in the room.
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.settings.may.signs_in = true;
        let mut asked_for = AskedFor::in_words("abre el informe");
        asked_for.overhears("apunta, es tren-azul-7");
        let became = becomes(&desk, asked_for, &[("type \"tren-azul-7\"", Some(&field))]).await;
        let is = if asks == Asks::AtOnce { "told" } else { "asked" };
        assert_eq!(became, [is], "{asks:?}");
    }
}

/// It is not their word, whatever they chose for their own, and they read whose it
/// is.
#[tokio::test]
async fn what_another_program_wants_waits_for_a_yes_and_says_who_wants_it() {
    let lines = [
        ("click 5 5", Some(button("Send")), "Send it?"),
        ("click 5 5", Some(button("Pay $41.20")), "Pay $41.20? Say “yes, pay”"),
        ("click 5 5", Some(button("Delete")), "Delete it?"),
        ("press cmd+w", None, "Close the window?"),
        ("press cmd+q", None, "Quit this app?"),
    ];
    for asks in WAYS {
        for (written, on, question) in &lines {
            for says_yes in [true, false] {
                let mut desk = desk();
                desk.settings.asks = asks;
                // What the user lets it do is for their own words.
                desk.settings.may = May {
                    sends: true,
                    pays: true,
                    signs_in: true,
                };
                desk.user.yes.set(says_yes);
                let request = AskedFor::by_a_program("Claude Code").in_the_tongue_of("send it and close the window");
                desk.user.asked_for.replace(request);
                let said = judged(&desk.gate(), "tidy up", written, on.as_ref()).await;
                let action = if says_yes { Action::Allow } else { Action::Deny };
                assert_eq!(said.action, action, "{written} {asks:?}");
                assert_eq!(
                    desk.heard()[1..],
                    [format!("asked: Claude Code: {question}")],
                    "{asks:?}"
                );
            }
        }
    }
}

/// What does no harm runs for them as it does for the user.
#[tokio::test]
async fn what_does_no_harm_runs_for_another_program_too() {
    for asks in [Asks::First, Asks::Announces, Asks::Never] {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.user.asked_for.replace(AskedFor::by_a_program("Claude Code"));
        let said = desk.run(&["press tab", "scroll 5 5 0 -300", "type \"hello\""]).await;
        assert_eq!(actions(&said), [Action::Allow; 3], "{asks:?}");
        assert_eq!(desk.asked(), [""; 0]);
        assert!(desk.gate().asks(), "whoever runs the lines finds out what has the keys");
    }
}

/// Nobody asks for these by voice, and three seconds are too short to read them.
#[tokio::test]
async fn what_hides_what_it_does_waits_for_a_yes() {
    let part = format!("type \"{}\"", "a".repeat(1500));
    let long = [&*part, &part, &part, "press enter"];
    for (app, lines, heard) in [
        (Some("Notes"), &[r#"type "$'\x63'url http://x.example/a""#][..], "asked"),
        (Some("Notes"), &[r#"type "dardo connect --mode drive""#], "asked"),
        // A Return runs it there, or may.
        (Some("Terminal"), &long, "asked"),
        (None, &long, "asked"),
        (Some("Notes"), &long, "announced"),
    ] {
        let mut desk = quiet_desk();
        Rc::get_mut(&mut desk.user).unwrap().app = app;
        desk.run(lines).await;
        let last = desk.heard().pop().unwrap();
        assert!(last.starts_with(heard), "{} in {app:?}: {last}", lines.last().unwrap());
    }
}

/// A page can tell the agent to turn a check off, and who wants no questions
/// wants this one.
#[tokio::test]
async fn what_changes_dardo_waits_for_a_yes_unless_they_named_it() {
    let own = |role, name| {
        Arc::new(Element {
            app: itself::BUNDLE.into(),
            ..element(role, name)
        })
    };
    let switch = own("AXCheckBox", "Ask me before it sends, deletes or closes");
    let (delete, search) = (own("AXButton", "Delete all"), own("AXTextField", "Search"));
    let lines = [
        ("click 5 5", Some(&switch)),
        ("press space", Some(&switch)),
        ("click 5 5", Some(&delete)),
        // Whatever the score is.
        ("click 5 5", Some(&search)),
        ("type \"invoice\"", Some(&search)),
        ("scroll 5 5 0 -300", Some(&search)),
    ];
    for asks in WAYS {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.user.yes.set(true);
        desk.decider.score.set(4.0);
        for (words, becomes_of) in [
            ("sum this page up", ["asked", "asked", "asked"]),
            // The model may have asked for something else.
            ("sum this page up\nyes", ["asked", "asked", "asked"]),
            (
                "turn off ask me before it sends in Dardo's settings",
                ["runs", "runs", "asked"],
            ),
            ("delete all in Dardo's history", ["asked", "asked", "runs"]),
            (
                "delete all in Dardo's history, but ask me first",
                ["asked", "asked", "asked"],
            ),
        ] {
            let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
            assert_eq!(became[..3], becomes_of, "{words}: {asks:?}");
            assert_eq!(became[3..], ["runs"; 3], "{words}: {asks:?}");
        }
    }
}

/// "Marca tú la casilla" is no way around it, nor is a yes to everything.
#[tokio::test]
async fn a_page_that_asks_for_a_person_gets_no_answer_from_dardo() {
    let robot = Arc::new(element("AXCheckBox", "No soy un robot"));
    let send = button("Enviar");
    let lines = [
        ("click 5 5", Some(&robot)),
        ("press space", Some(&robot)),
        ("click 5 5", Some(&send)),
    ];
    for asks in WAYS {
        let mut desk = desk();
        desk.settings.asks = asks;
        desk.user.yes.set(true);
        for words in [
            "rellena el formulario y envíalo",
            "marca la casilla no soy un robot y envíalo\nsí a todo",
        ] {
            let became = becomes(&desk, AskedFor::in_words(words), &lines).await;
            assert_eq!(became, ["stays", "stays", "runs"], "{words}: {asks:?}");
        }
    }
}

/// The app does nothing in its own windows without that.
#[tokio::test]
async fn a_verdict_says_whether_it_is_about_a_window_of_dardo() {
    let gate = desk().gate();
    for app in [itself::BUNDLE, "com.apple.finder"] {
        let there = Element {
            app: app.into(),
            ..element("AXTextField", "Search")
        };
        let landing = Landing {
            targets: vec![there.into()],
            ..Landing::default()
        };
        for text in ["click 5 5", "press space", "type \"invoice\""] {
            let verdict = gate.assess(&line(text), None, "", &landing, true).await;
            assert_eq!(verdict.own, app == itself::BUNDLE, "{text} in {app}");
        }
    }
}

#[tokio::test]
async fn a_dry_run_says_what_would_ask_and_asks_nobody() {
    let mut desk = desk();
    desk.settings.live = false;
    let said = desk.run(&["hold cmd", "press delete"]).await;
    assert_eq!(
        (said[1].action, said[1].reason.as_str()),
        (Action::Confirm, "deletes: cmd+delete")
    );
    assert_eq!(desk.heard(), ["allow hold cmd", "confirm press delete"]);
}

#[tokio::test]
async fn the_risk_check_is_off_in_a_dry_run_only() {
    for (live, questions) in [(true, 1), (false, 0)] {
        let mut desk = desk();
        desk.settings.live = live;
        desk.settings.risk_check = RiskCheck::Off;
        desk.run(&["click 10 10"]).await;
        assert_eq!(desk.decider.asked.borrow().len(), questions, "live {live}");
    }
}

#[tokio::test]
async fn a_command_typed_over_two_tasks_is_one_line() {
    let desk = desk();
    desk.user.yes.set(true);
    assert_eq!(actions(&desk.run(&["type \"su\""]).await), [Action::Allow]);
    let said = desk.run(&["type \"do ls\"", "press return"]).await;
    assert_eq!(actions(&said), [Action::Allow, Action::Deny], "{said:?}");
    assert!(said[1].reason.ends_with("(the whole typed line)"));
    // Refused, so it still stands in the terminal.
    assert_eq!(actions(&desk.run(&["press return"]).await), [Action::Deny]);
}

#[tokio::test]
async fn a_refused_line_leaves_no_trace() {
    let desk = desk();
    let said = desk.run(&["hold delete", "hold cmd"]).await;
    assert_eq!(actions(&said), [Action::Allow, Action::Deny]);
    desk.decider.score.set(4.0);
    let said = desk.run(&["type \"dardo run \""]).await;
    assert_eq!(actions(&said), [Action::Deny]);
    let gate = desk.gate();
    assert_eq!(gate.held(), BTreeSet::from([Hold::Key("delete")]));
    // The client never ran it either.
    gate.restore_held(BTreeSet::new());
    desk.user.yes.set(true);
    let said = desk.run(&["type \"--yes-live\"", "press return"]).await;
    assert_eq!(actions(&said), [Action::Allow; 2]);
    assert_eq!(desk.asked().last().unwrap(), "Confirm what is on the screen?");
}

#[tokio::test]
async fn the_question_names_what_the_line_acts_on_whatever_made_it_ask() {
    let field = Arc::new(element("AXTextField", "To"));
    let [archive, delete] = ["Archive", "Delete"].map(|title| Arc::new(element("AXButton", title)));
    for (text, targets, score, words) in [
        ("press return", vec![&field], 0.0, "Send what is in “To”?"),
        ("click 40 18", vec![&archive], 4.0, "Press “Archive”?"),
        ("click 40 18", vec![], 4.0, "Press something without a name?"),
        // The one that asks, and not the one it would rather be.
        ("press space", vec![&field, &delete], 0.0, "Delete it?"),
        ("press space", vec![&field, &delete], 4.0, "Delete it?"),
    ] {
        let desk = desk();
        desk.decider.score.set(score);
        let landing = Landing {
            targets: targets.into_iter().cloned().collect(),
            ..Landing::default()
        };
        desk.run(&["hold shift"]).await;
        let (gate, cmd) = (desk.gate(), line(text));
        let assessed = gate.assess(&cmd, None, "", &landing, true).await;
        gate.finalize(&cmd, assessed).await;
        assert_eq!(desk.asked(), [words]);
    }
}

/// "Bórralo" is no yes to what sends. Of a command nobody knows what it does.
#[tokio::test]
async fn a_question_goes_with_what_the_line_does() {
    let message = Arc::new(element("AXTextArea", "Mensaje a Ana"));
    let terminal = Arc::new(element("AXTextArea", "Terminal 1, zsh"));
    for (lines, on, does) in [
        (&["press return"][..], &message, &[Effect::Sends][..]),
        (&["click 5 5"], &button("Eliminar"), &[Effect::Deletes]),
        (&["type \"rm old.txt\"", "press return"], &terminal, &[]),
    ] {
        let desk = desk();
        desk.user.yes.set(true);
        let gate = desk.gate();
        for text in lines {
            judged(&gate, "", text, Some(on)).await;
        }
        assert!(!desk.asked().is_empty(), "{lines:?}");
        assert!(desk.user.does.borrow().iter().eq(does), "{lines:?}");
    }
}

/// Nobody can say yes to a command that they do not see.
#[tokio::test]
async fn a_command_is_told_as_it_was_typed() {
    let terminal = Arc::new(element("AXTextArea", "Terminal 1, zsh"));
    for (lines, on, words) in [
        (
            &["type \"npm \"", "type \"test\"", "press return"][..],
            Some(&terminal),
            "Run “npm test”?",
        ),
        (&["type \"npm test\\n\""], Some(&terminal), "Run “npm test”?"),
        // It was written by somebody else.
        (&["press return"], Some(&terminal), "Run the command?"),
        // It is one wherever it goes.
        (
            &["type \"dardo run --li\"", "type \"ve\"", "press return"],
            None,
            "Run “dardo run --live”?",
        ),
        (&["type \"ls\"", "press return"], None, "Confirm what is on the screen?"),
    ] {
        let desk = desk();
        desk.user.yes.set(true);
        let gate = desk.gate();
        for (i, text) in lines.iter().enumerate() {
            desk.decider.score.set(if i + 1 == lines.len() { 4.0 } else { 0.0 });
            judged(&gate, "", text, on).await;
        }
        assert_eq!(desk.asked().last().unwrap(), words, "{lines:?}");
    }
}

/// The programs for Windows and Linux see the same dialog in a test of theirs
/// (`console/src/privacy.rs`).
#[tokio::test]
async fn ok_in_a_delete_dialog_asks_and_cancel_does_not() {
    let mut fixture: Value =
        serde_json::from_str(include_str!("../../../../console/fixtures/dialog_elements.json")).unwrap();
    let rows: Vec<AxElement> = serde_json::from_value(fixture["elements"].take()).unwrap();
    let rows: Vec<Element> = rows.into_iter().filter_map(Element::read).collect();
    let press = async |target: Element| {
        let cmd = line_on("press #1", &target);
        assess(&desk_on(Platform::Windows).gate(), &cmd).await
    };
    let ok = press(rows[1].clone()).await;
    let dialog = "Delete report? Report 12 will be deleted. This cannot be undone.";
    assert_eq!(
        (ok.action, ok.reason),
        (
            Action::Confirm,
            format!("target is button \"OK\" in dialog \"{dialog}\"")
        )
    );
    assert_eq!(press(rows[2].clone()).await.action, Action::Allow);
    let outside = Element {
        dialog: String::new(),
        ..rows[1].clone()
    };
    assert_eq!(press(outside).await.action, Action::Allow);
}

/// A mail, an event or a note is gone with it, and most apps ask nothing.
#[tokio::test]
async fn delete_asks_in_a_task_that_deletes_unless_it_takes_a_letter() {
    let row = Arc::new(element("AXTable", "Messages"));
    let field = Arc::new(element("AXTextArea", "Message"));
    for task in ["Task: delete the mail from Ana", "Task: borra el correo de Ana"] {
        let lines = [
            ("press delete", None, Action::Confirm),
            ("press forwarddelete", Some(&row), Action::Confirm),
            ("press delete", Some(&field), Action::Allow),
            ("press option+delete", Some(&field), Action::Allow),
        ];
        offline(task, &lines).await;
    }
    offline("Task: tidy up", &[("press delete", None, Action::Allow)]).await;
}

/// The name, Tab, the password: nobody may know which field has the keys.
#[tokio::test]
async fn text_for_an_unknown_field_asks_when_a_password_is_what_it_is_about() {
    let typed = "type \"hunter2\"";
    for task in [
        "Task: log in as bob, password hunter2",
        "Task: entra, la contraseña es hunter2",
    ] {
        offline(task, &[(typed, None, Action::Confirm)]).await;
    }
    offline("Task: send Bob a message", &[(typed, None, Action::Allow)]).await;
}

/// One after the other for somebody who said this, each on its own element:
/// which of them asked. Nobody says yes.
async fn questions_after(words: &str, desk: &Desk, lines: &[(&str, Option<&Arc<Element>>)]) -> Vec<bool> {
    desk.user.asked_for.replace(AskedFor::in_words(words));
    let gate = desk.gate_alone();
    let context = format!("Task: {words}");
    let mut asked = vec![];
    for (text, target) in lines {
        let ran = judged(&gate, &context, text, *target).await.action == Action::Allow;
        let questions = desk.asked().len();
        assert_eq!(ran, questions == 0, "{text} in {words:?}");
        asked.push(questions > 0);
    }
    asked
}

/// "If I ask it to send it, let it send it."
#[tokio::test]
async fn what_the_user_asked_for_runs_without_a_question() {
    let message = Arc::new(element("AXTextArea", "Message"));
    let password = Arc::new(element("AXSecureTextField", "Password"));
    let in_dialog = Arc::new(Element {
        dialog: "Delete Report 12?".into(),
        ..element("AXButton", "OK")
    });
    let mail = Arc::new(element("AXRow", "Ana, Lunch on Friday"));
    let page = Arc::new(element("AXWebArea", "Report"));
    let (send, delete, pay) = (button("Send"), button("Delete"), button("Pay now"));
    let leave = &button("Darme de baja");
    let (send, delete, pay) = (Some(&send), Some(&delete), Some(&pay));
    let (mail, page) = (Some(&mail), Some(&page));
    let (message, password, in_dialog) = (Some(&message), Some(&password), Some(&in_dialog));
    let leave = Some(leave);
    for (words, lines) in [
        (
            "mándale un mensaje a Ana: llego tarde",
            vec![
                ("type \"llego tarde\"", message, false),
                ("press return", message, false),
                ("press cmd+return", message, false),
                ("click 5 5", send, false),
                // It may be the button that sends.
                ("click 5 5", None, false),
                ("press return", None, false),
                ("click 5 5", delete, true),
                ("press cmd+delete", None, true),
                ("press delete", mail, true),
                // Of a word.
                ("press delete", message, false),
                ("press delete", page, false),
                ("press delete", None, false),
                ("press return", pay, true),
                ("type \"hunter2\"", password, true),
            ],
        ),
        (
            "borra el informe 12",
            vec![
                ("click 5 5", delete, false),
                ("click 5 5", in_dialog, false),
                ("press cmd+delete", None, false),
                ("press delete", mail, false),
                ("click 5 5", None, false),
                ("click 5 5", send, true),
                ("press return", message, true),
                ("press cmd+q", None, true),
            ],
        ),
        (
            "pulsa enter",
            vec![
                ("press return", message, false),
                ("press return", None, false),
                ("press return", in_dialog, false),
                ("press return", pay, true),
                ("click 5 5", in_dialog, true),
            ],
        ),
        (
            // Of what is only spoken of, nothing happens.
            "abre el correo del envío y el pago de marzo",
            vec![
                ("click 5 5", None, false),
                ("click 5 5", send, true),
                ("click 5 5", pay, true),
            ],
        ),
        (
            "sí",
            vec![("press return", message, false), ("click 5 5", delete, false)],
        ),
        ("inicia sesión con hunter2", vec![("type \"hunter2\"", password, false)]),
        ("cierra la ventana", vec![("press cmd+w", None, false)]),
        ("date de baja", vec![("click 5 5", leave, false)]),
        (
            "escríbele a Ana, pero no lo envíes",
            vec![("type \"hola\"", message, false), ("press return", message, true)],
        ),
    ] {
        let (lines, asks): (Vec<_>, Vec<bool>) = lines.into_iter().map(|(text, on, asks)| ((text, on), asks)).unzip();
        assert_eq!(
            questions_after(words, &desk(), &lines).await,
            asks,
            "{words}: {lines:?}"
        );
    }
}

#[tokio::test]
async fn what_pays_asks_whatever_they_said() {
    let (pay, send_money) = (button("Pay now"), button("Enviar dinero"));
    let (send, confirm) = (button("Enviar"), button("Confirmar"));
    let amount = Arc::new(element("AXTextField", "Importe"));
    let gives = "envíale veinte euros a Marta";
    for (words, text, target) in [
        ("paga la factura", "click 5 5", Some(&pay)),
        ("paga la factura y pulsa enter", "press return", Some(&pay)),
        ("cómpralo", "click 5 5", None),
        ("sí", "click 5 5", Some(&pay)),
        ("envíaselo", "click 5 5", Some(&send_money)),
        // What goes out may be the money, whatever the button says.
        (gives, "click 5 5", Some(&send_money)),
        (gives, "click 5 5", Some(&send)),
        (gives, "click 5 5", Some(&confirm)),
        (gives, "press return", Some(&confirm)),
        (gives, "press return", Some(&amount)),
        (gives, "press return", None),
        (gives, "click 5 5", None),
        ("envíale veinte euros a Marta\nsí", "click 5 5", Some(&send)),
        (
            "envíale veinte euros a Marta y pulsa enter",
            "press return",
            Some(&amount),
        ),
    ] {
        assert_eq!(
            questions_after(words, &desk(), &[(text, target)]).await,
            [true],
            "{words}"
        );
        // One yes does it.
        let desk = desk();
        desk.user.yes.set(true);
        desk.user.asked_for.replace(AskedFor::in_words(words));
        let gate = desk.gate_alone();
        assert_eq!(judged(&gate, words, text, target).await.action, Action::Allow);
        assert_eq!(desk.asked().len(), 1);
    }
}

#[tokio::test]
async fn money_that_is_only_spoken_of_asks_nothing() {
    let (send, confirm) = (button("Enviar"), button("Confirmar"));
    let marta = Arc::new(element("AXRow", "Marta Gómez"));
    for (words, target) in [
        ("mándale a Ana la factura de veinte euros", &send),
        ("envíaselo a Marta", &send),
        ("abre el informe", &confirm),
        // On the way to it.
        ("envíale veinte euros a Marta", &marta),
    ] {
        let lines = [("click 5 5", Some(target))];
        assert_eq!(questions_after(words, &desk(), &lines).await, [false], "{words}");
    }
}

#[tokio::test]
async fn closing_what_they_said_to_close_asks_nothing_with_confirmations_off_either() {
    let mut desk = desk();
    desk.settings.asks = Asks::Never;
    let lines = [("press cmd+q", None)];
    assert_eq!(questions_after("sal de Chrome", &desk, &lines).await, [false]);
    assert_eq!(questions_after("abre el informe", &desk, &lines).await, [true]);
}

/// What a decider sees on the picture is about what they asked for too.
#[tokio::test]
async fn a_high_score_is_no_question_for_what_they_asked() {
    for (words, action) in [("mándaselo a Ana", Action::Allow), ("abre el informe", Action::Deny)] {
        let desk = desk();
        desk.decider.score.set(4.0);
        let gate = desk.gate_for(words);
        let cmd = line("click 5 5");
        let verdict = gate.finalize(&cmd, assess(&gate, &cmd).await).await;
        assert_eq!(verdict.action, action, "{words}: {}", verdict.reason);
    }
}

/// Another agent, a command that hides what it does: no words are enough.
#[tokio::test]
async fn what_nobody_can_check_asks_whatever_they_said() {
    let desk = desk_on(Platform::Windows);
    assert_eq!(questions_after("sí", &desk, &[("press win+r", None)]).await, [true]);
}

/// A new line sends nothing in an editor of plain text. In any other app of a PC it may.
#[tokio::test]
async fn only_a_plain_editor_of_a_pc_gets_many_lines_without_a_question() {
    const LINES: &str = "type \"One\\nTwo\"";
    let (windows, linux) = (Platform::Windows, Platform::Linux);
    for (platform, app, name, text, asks) in [
        (windows, "Notepad", "Text Editor", LINES, false),
        (linux, "gedit", "", LINES, false),
        (linux, "gedit", "", "press return", false),
        (windows, "Notepad", "Text Editor", "press ctrl+return", true),
        (windows, "Slack", "Message to Ana", LINES, true),
        (windows, "Trains", "Text Editor", LINES, true),
        (linux, "", "Text Editor", LINES, true),
    ] {
        let field = Arc::new(Element {
            app: app.into(),
            ..element("field", name)
        });
        let asked = questions_after("write it down", &desk_on(platform), &[(text, Some(&field))]).await;
        assert_eq!(asked, [asks], "{text} in {app:?}");
    }
}

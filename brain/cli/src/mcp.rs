//! `freefall mcp`: Freefall as tools for other agents (Model Context Protocol:
//! JSON-RPC over stdio, one message per line).

use std::cell::Cell;
use std::collections::HashMap;
use std::io::stdin;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;
use std::thread;

use freefall_kernel::Job;
use freefall_kernel::config::Env;
use freefall_server::{ask, ports};
use futures_util::future::LocalBoxFuture;
use serde_json::{Value, json};
use tokio::sync::mpsc::unbounded_channel;

use crate::{Failure, runtime, tell};

/// The newest first. The tools are the same in all of them.
const PROTOCOLS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const NO_APP: &str = "Freefall is not running. Open the app, then try again.";
/// What the session says of a job that is not over.
const GOES_ON: &str = "goes on";
const HOW_ON: &str = "Call freefall_wait with this job for its end.";
/// What an agent knows of Freefall before it has read the tools.
const ABOUT: &str = "Freefall uses the apps on the user's Mac as they would: it sees the screen, clicks and types. \
                     Ask it with freefall_do when the user says Freefall, and for what has to be done or looked up in \
                     an app or a page that no other tool of yours reaches.";
/// It waits for hours, and shows meanwhile how it goes.
const WAITS: &str = "claude-code";
/// In seconds. Some of the others give a tool up after a minute, and what they gave
/// up would stop.
const WITHIN: u64 = 50;

/// The user reads a `title` each time that Claude Code asks them whether it may.
static TOOLS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("tools.json")).expect("the file is JSON"));

pub fn run(env: Env) -> Result<(), Failure> {
    let port = env.get("FREEFALL_PORT").map(str::parse).transpose();
    let port: Option<u16> = port.map_err(|_| Failure::Usage("FREEFALL_PORT is not a port".into()))?;
    let (hand_over, mut lines) = unbounded_channel();
    // Reading standard input cannot be given up, so it is not the runtime's
    // thread.
    thread::spawn(move || {
        stdin()
            .lines()
            .map_while(Result::ok)
            .try_for_each(|line| hand_over.send(line))
    });
    let brain = Open {
        home: env.home().into(),
        port,
    };
    runtime::run(async {
        let mut server = Server::new(Rc::new(brain), Rc::new(tell));
        while let Some(line) = lines.recv().await {
            server.hears(&line);
        }
    })?;
    Ok(())
}

/// The app that is asked. When the answer is dropped, it stops what it did for it.
trait Brain {
    /// `news`: hears how it goes.
    fn ask<'a>(&'a self, request: Value, news: &'a dyn Fn(&str)) -> LocalBoxFuture<'a, Result<Value, String>>;
}

/// The one that an app is connected to, wherever it listens.
struct Open {
    home: Box<Path>,
    /// `None`: nobody said which one.
    port: Option<u16>,
}

impl Brain for Open {
    fn ask<'a>(&'a self, request: Value, news: &'a dyn Fn(&str)) -> LocalBoxFuture<'a, Result<Value, String>> {
        Box::pin(async move {
            let ports = self.port.map_or_else(|| ports(&self.home), |port| vec![port]);
            for port in ports {
                if let Some(value) = ask(&self.home, port, request.clone(), news).await? {
                    return Ok(value);
                }
            }
            Err(NO_APP.into())
        })
    }
}

/// One agent at the other end.
struct Server {
    brain: Rc<dyn Brain>,
    tells: Rc<dyn Fn(Value)>,
    /// `clientInfo`, as it said it.
    client: Value,
    /// The calls that are not answered yet, by the id that it gave them.
    calls: HashMap<String, Job<()>>,
}

impl Server {
    fn new(brain: Rc<dyn Brain>, tells: Rc<dyn Fn(Value)>) -> Server {
        Server {
            brain,
            tells,
            client: Value::Null,
            calls: HashMap::new(),
        }
    }

    fn hears(&mut self, line: &str) {
        let Ok(message) = serde_json::from_str::<Value>(line) else {
            return self.refuses(&Value::Null, -32700, "not JSON");
        };
        let (method, params) = (message["method"].as_str().unwrap_or_default(), &message["params"]);
        let Some(id) = message.get("id") else {
            // Of what wants no answer, only this one is for the tools.
            if method == "notifications/cancelled" {
                self.calls.remove(&params["requestId"].to_string());
            }
            return;
        };
        match method {
            "initialize" => {
                self.client = params["clientInfo"].clone();
                let wanted = params["protocolVersion"].as_str();
                let known = PROTOCOLS.into_iter().find(|version| wanted == Some(*version));
                let hello = json!({
                    "protocolVersion": known.unwrap_or(PROTOCOLS[0]),
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "freefall", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": ABOUT,
                });
                self.answers(id, hello);
            }
            "ping" => self.answers(id, json!({})),
            "tools/list" => self.answers(id, json!({"tools": *TOOLS})),
            "tools/call" => self.calls(id, params),
            _ => self.refuses(id, -32601, "there is no such method"),
        }
    }

    /// It is answered later, and others can be meanwhile.
    fn calls(&mut self, id: &Value, params: &Value) {
        let name = params["name"].as_str().unwrap_or_default();
        let is_there = |tool: &Value| tool["name"] == name;
        if !TOOLS.as_array().is_some_and(|tools| tools.iter().any(is_there)) {
            return self.refuses(id, -32602, &format!("there is no tool {name:?}"));
        }
        let request = self.request(name, &params["arguments"]);
        let news = News {
            tells: self.tells.clone(),
            token: params["_meta"]["progressToken"].clone(),
            count: Cell::default(),
        };
        let (brain, tells, answered) = (self.brain.clone(), self.tells.clone(), id.clone());
        let work = Job::spawn(async move {
            let done = brain.ask(request, &|text| news.tell(text)).await;
            tells(json!({"jsonrpc": "2.0", "id": answered, "result": told(done)}));
        });
        self.calls.retain(|_, call| !call.is_finished());
        self.calls.insert(id.to_string(), work);
    }

    /// As the session of the app reads it.
    fn request(&self, tool: &str, arguments: &Value) -> Value {
        let mut request = arguments.as_object().cloned().unwrap_or_default();
        let who = self.client["title"].as_str().or(self.client["name"].as_str());
        request.insert("op".into(), tool.trim_start_matches("freefall_").into());
        request.insert("who".into(), who.into());
        if self.client["name"] != WAITS {
            request.insert("within".into(), WITHIN.into());
        }
        request.into()
    }

    fn answers(&self, id: &Value, result: Value) {
        (self.tells)(json!({"jsonrpc": "2.0", "id": id, "result": result}));
    }

    fn refuses(&self, id: &Value, code: i32, why: &str) {
        (self.tells)(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": why}}));
    }
}

/// How a call goes, for an agent that wants to know.
struct News {
    tells: Rc<dyn Fn(Value)>,
    /// Null: it does not.
    token: Value,
    count: Cell<u64>,
}

impl News {
    fn tell(&self, text: &str) {
        if self.token.is_null() {
            return;
        }
        // It has to grow. Nobody knows how much there is to do.
        self.count.update(|count| count + 1);
        let params = json!({"progressToken": self.token, "progress": self.count.get(), "message": text});
        (self.tells)(json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": params}));
    }
}

/// What a tool did, as the other agent reads it.
fn told(done: Result<Value, String>) -> Value {
    let text = |text: String| json!({"type": "text", "text": text});
    match done {
        Ok(mut value) => {
            let picture = value.as_object_mut().and_then(|seen| seen.remove("jpeg"));
            let picture = picture.filter(Value::is_string);
            let goes_on = value["state"] == GOES_ON;
            let mut content = vec![text(value.to_string())];
            content.extend(goes_on.then(|| text(HOW_ON.into())));
            content.extend(picture.map(|jpeg| json!({"type": "image", "data": jpeg, "mimeType": "image/jpeg"})));
            json!({"content": content, "isError": false})
        }
        Err(why) => json!({"content": [text(why)], "isError": true}),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use tokio::time::sleep;

    use super::*;

    /// An app that answers after ten seconds, and one agent.
    struct World {
        app: Rc<App>,
        server: Server,
        told: Rc<RefCell<Vec<Value>>>,
    }

    #[derive(Default)]
    struct App {
        asked: RefCell<Vec<Value>>,
        /// It has done what they wanted.
        done: Cell<usize>,
        answer: RefCell<Option<Result<Value, String>>>,
    }

    impl Brain for App {
        fn ask<'a>(&'a self, request: Value, news: &'a dyn Fn(&str)) -> LocalBoxFuture<'a, Result<Value, String>> {
            self.asked.borrow_mut().push(request);
            Box::pin(async {
                news("click 5 5 (ok)");
                sleep(Duration::from_secs(10)).await;
                news("It is open.");
                self.done.update(|done| done + 1);
                self.answer.take().unwrap_or(Ok(json!({"job": 3, "state": "done"})))
            })
        }
    }

    impl World {
        fn new(client: Value) -> World {
            let (app, told) = (Rc::new(App::default()), Rc::<RefCell<Vec<Value>>>::default());
            let tells = told.clone();
            let server = Server::new(app.clone(), Rc::new(move |message| tells.borrow_mut().push(message)));
            let mut world = World { app, server, told };
            world.says(
                json!({"id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "clientInfo": client}}),
            );
            world
        }

        fn says(&mut self, message: Value) {
            self.server.hears(&message.to_string());
        }

        fn calls(&mut self, id: Value, tool: &str, arguments: Value, meta: Value) {
            let params = json!({"name": tool, "arguments": arguments, "_meta": meta});
            self.says(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params}));
        }

        /// Since it was asked last.
        fn told(&self) -> Vec<Value> {
            self.told.take()
        }
    }

    fn after(seconds: u64) -> impl Future<Output = ()> {
        sleep(Duration::from_secs(seconds))
    }

    #[test]
    fn an_agent_gets_to_know_the_tools() {
        let mut world = World::new(json!({}));
        let hello = world.told().remove(0);
        assert_eq!(
            (&hello["id"], &hello["result"]["protocolVersion"]),
            (&json!(0), &json!("2025-06-18"))
        );
        assert_eq!(hello["result"]["instructions"], ABOUT);
        world.says(json!({"id": 1, "method": "initialize", "params": {"protocolVersion": "3000-01-01"}}));
        world.says(json!({"method": "notifications/initialized"}));
        world.says(json!({"id": 2, "method": "tools/list"}));
        world.says(json!({"id": 3, "method": "ping"}));
        let [newest, listed, pong] = &world.told()[..] else {
            panic!("what wants no answer gets none")
        };
        assert_eq!(newest["result"]["protocolVersion"], PROTOCOLS[0]);
        let tools = listed["result"]["tools"].as_array().unwrap().iter();
        let names: Vec<_> = tools
            .map(|tool| json!([tool["name"], tool["annotations"]["title"]]))
            .collect();
        let expected = [
            json!(["freefall_do", "Ask Freefall"]),
            json!(["freefall_wait", "Wait for Freefall"]),
            json!(["freefall_stop", "Stop Freefall"]),
            json!(["freefall_see", "See your screen"]),
        ];
        assert_eq!(names, expected);
        assert_eq!(pong["result"], json!({}));
    }

    /// Some give up after a minute. Claude Code waits, whatever it takes.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_app_hears_who_wants_what_and_how_long_it_waits() {
        for (client, who, within) in [
            (
                json!({"name": "claude-code", "title": "Claude Code"}),
                json!("Claude Code"),
                None,
            ),
            (json!({"name": "codex"}), json!("codex"), Some(50)),
            (json!({}), Value::Null, Some(50)),
        ] {
            let mut world = World::new(client);
            world.calls(
                json!(1),
                "freefall_do",
                json!({"request": "open the budget"}),
                Value::Null,
            );
            after(1).await;
            let mut wanted = json!({"op": "do", "request": "open the budget", "who": who});
            if let Some(within) = within {
                wanted["within"] = json!(within);
            }
            assert_eq!(world.app.asked.take(), [wanted]);
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_agent_reads_what_came_of_it() {
        for (answer, contents) in [
            (
                Ok(json!({"job": 3, "state": "done", "jpeg": null})),
                vec![json!({"type": "text", "text": r#"{"job":3,"state":"done"}"#})],
            ),
            (
                Ok(json!({"job": 3, "state": "goes on"})),
                vec![
                    json!({"type": "text", "text": r#"{"job":3,"state":"goes on"}"#}),
                    json!({"type": "text", "text": HOW_ON}),
                ],
            ),
            (
                Ok(json!({"app": "Mail", "jpeg": "/9j/"})),
                vec![
                    json!({"type": "text", "text": r#"{"app":"Mail"}"#}),
                    json!({"type": "image", "data": "/9j/", "mimeType": "image/jpeg"}),
                ],
            ),
            (Err("busy".to_owned()), vec![json!({"type": "text", "text": "busy"})]),
        ] {
            let mut world = World::new(json!({}));
            let is_error = answer.is_err();
            world.app.answer.replace(Some(answer));
            world.told();
            world.calls(json!("a"), "freefall_see", Value::Null, Value::Null);
            after(11).await;
            let result = json!({"content": contents, "isError": is_error});
            assert_eq!(world.told(), [json!({"jsonrpc": "2.0", "id": "a", "result": result})]);
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_agent_that_asks_for_it_hears_how_it_goes() {
        let mut world = World::new(json!({}));
        world.told();
        world.calls(json!(1), "freefall_do", json!({}), json!({"progressToken": "t"}));
        after(11).await;
        let told = world.told();
        let news = |told: &Value| (told["params"]["progress"].clone(), told["params"]["message"].clone());
        assert_eq!(told[0]["method"], "notifications/progress");
        assert_eq!(told[0]["params"]["progressToken"], "t");
        assert_eq!(
            [news(&told[0]), news(&told[1])],
            [(json!(1), json!("click 5 5 (ok)")), (json!(2), json!("It is open."))]
        );
        assert_eq!((told.len(), &told[2]["id"]), (3, &json!(1)));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_call_that_is_cancelled_ends_alone_and_without_an_answer() {
        let mut world = World::new(json!({}));
        for id in [json!(1), json!("1"), json!(2)] {
            world.calls(id, "freefall_do", json!({}), Value::Null);
        }
        after(5).await;
        world.told();
        world.says(json!({"method": "notifications/cancelled", "params": {"requestId": 1}}));
        world.says(json!({"method": "notifications/cancelled", "params": {"requestId": 99}}));
        after(6).await;
        let answered: Vec<_> = world.told().into_iter().map(|told| told["id"].clone()).collect();
        assert_eq!((answered, world.app.done.get()), (vec![json!("1"), json!(2)], 2));
        // It has long been answered.
        world.says(json!({"method": "notifications/cancelled", "params": {"requestId": 2}}));
        assert!(world.told().is_empty());
    }

    #[test]
    fn what_nobody_understands_is_an_error_not_an_end() {
        let mut world = World::new(json!({}));
        world.told();
        world.server.hears("{");
        world.says(json!({"id": 1, "method": "resources/list"}));
        world.says(json!({"id": 2, "method": "tools/call", "params": {"name": "freefall_erase"}}));
        let codes: Vec<_> = world.told().iter().map(|told| told["error"]["code"].clone()).collect();
        assert_eq!(codes, [-32700, -32601, -32602]);
    }

    #[tokio::test]
    async fn without_an_app_it_says_what_to_do() {
        let home = tempfile::tempdir().unwrap();
        for port in [None, Some(1)] {
            let app = Open {
                home: home.path().into(),
                port,
            };
            assert_eq!(app.ask(json!({"op": "see"}), &|_| {}).await, Err(NO_APP.into()));
        }
    }
}

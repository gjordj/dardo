//! Asks Claude Code how much of the user's plan is used. It asks no model for that, and
//! nothing of the user goes with it.

use std::time::Duration;

use dardo_kernel::{Config, split_spec};
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::process::Child;
use tokio::time::timeout;

use super::limits::{asked, now};
use super::{ClaudeCode, ClaudeProcess, or_default};

/// It starts, asks its own server once and says it. An old version reads all that the
/// user ever talked about with it, and that takes longer.
const LIMIT: Duration = Duration::from_secs(20);

/// Has their Claude Code say how much of the plan is used, to whoever follows
/// [`Config::limits`]. Where nobody thinks with it, or it does not know that question,
/// nobody hears anything.
pub async fn ask_limits(config: &Config) {
    let specs = [&config.provider, &config.live_provider].map(|spec| split_spec(spec));
    let ours = specs.iter().filter(|(vendor, _)| vendor == "claude-code");
    let models: Vec<&str> = ours.map(|(_, model)| or_default(model)).collect();
    if models.is_empty() {
        return;
    }
    let Some(mut process) = ClaudeCode::of(config).start_for_questions() else {
        return;
    };
    gives_way(&process.child);
    let question = json!({"subtype": "get_usage", "skip_behaviors": true});
    if let Ok(Some(answer)) = timeout(LIMIT, process.answers(&question)).await
        && let Some(limits) = asked(&answer, &models, now())
    {
        config.limits.say(limits);
    }
}

impl ClaudeProcess {
    /// What the program itself says to that. `None`: it has ended.
    async fn answers(&mut self, question: &Value) -> Option<Value> {
        let line = json!({"type": "control_request", "request_id": "1", "request": question});
        self.input.write_all(format!("{line}\n").as_bytes()).await.ok()?;
        loop {
            let line = self.output.recv().await?;
            if line["type"] == "control_response" {
                return Some(line["response"]["response"].clone());
            }
        }
    }
}

/// To all else that runs on this computer.
fn gives_way(child: &Child) {
    #[cfg(unix)]
    if let Some(id) = child
        .id()
        .and_then(|id| rustix::process::Pid::from_raw(id.cast_signed()))
    {
        // It works as well without that.
        let _ = rustix::process::setpriority_process(Some(id), 19);
    }
    #[cfg(windows)]
    let _ = child;
}

#[cfg(all(test, unix))]
mod tests {
    use dardo_kernel::Limits;

    use super::*;
    use crate::testing::Stub;

    /// What somebody hears who follows it. `says`: what the program answers.
    async fn heard(stub: &Stub, provider: &str, says: &Value) -> Option<Limits> {
        stub.answers_for_the_plan(&json!({"type": "control_response", "response": says}));
        let config = Config {
            env: stub.env(),
            provider: provider.into(),
            live_provider: "off".into(),
            ..Config::default()
        };
        let known = config.limits.follow();
        ask_limits(&config).await;
        known.borrow().clone()
    }

    fn with_a_key() -> Value {
        json!({"subtype": "success", "response": {"subscription_type": null, "rate_limits_available": false}})
    }

    #[tokio::test]
    async fn it_asks_the_program_itself_and_gives_way_to_all_else() {
        let stub = Stub::claude("");
        let limits = heard(&stub, "claude-code:claude-sonnet-5-6", &with_a_key()).await;
        assert!(limits.expect("it has said it").all.is_empty());
        let messages = stub.messages();
        assert_eq!(messages.len(), 1, "no model was asked: {messages:?}");
        let question = json!({"subtype": "get_usage", "skip_behaviors": true});
        assert_eq!(messages[0]["request"], question);
        let locked_down = "--strict-mcp-config --setting-sources  --disable-slash-commands --no-session-persistence";
        assert!(stub.seen("args").join(" ").ends_with(locked_down));
        assert_eq!(stub.seen("nice")[0].trim(), "19");
        stub.wait_gone(0).await;
    }

    #[tokio::test]
    async fn one_that_does_not_know_the_question_says_nothing() {
        let stub = Stub::claude("");
        let unknown = json!({"subtype": "error", "error": "Unsupported control request"});
        assert_eq!(heard(&stub, "claude-code", &unknown).await, None);
    }

    #[tokio::test]
    async fn nobody_is_asked_where_another_model_thinks() {
        let stub = Stub::claude("");
        assert_eq!(heard(&stub, "ollama:qwen", &with_a_key()).await, None);
        assert!(stub.seen("pids").is_empty(), "nothing was started");
    }
}

//! Who hears and who thinks is not in this program.

use std::rc::Rc;

use dardo_http::Http;
use dardo_kernel::config::ConfigError;
use dardo_kernel::{Config, Conversation, Model, Recognizer};
use dardo_models::claude_process::{ClaudeCode, KeptClaude, ask_limits};
use dardo_speech::{HOW_TO_GET_ONE, OnDevice, Store};
use futures_util::future::LocalBoxFuture;

/// Turns of one Claude Code process: it keeps every screenshot it was sent.
const TURNS: u32 = 24;
/// It does as many goals as with more thought, and begins sooner
/// (BENCHMARKS.md).
const EFFORT: &str = "low";

/// Whoever begins a brain says who they are. A test plays all of them.
pub trait Outside {
    /// The model of this name, which plans or judges.
    fn model(&self, spec: &str, config: &Config, http: &Http) -> Result<Rc<dyn Model>, ConfigError>;

    /// A conversation with their Claude Code. `system` says what its instructions are when it starts.
    fn claude(&self, config: &Config, model: &str, system: Box<dyn Fn() -> String>) -> Box<dyn Conversation>;

    /// Their Claude Code says how much of their plan is used, to whoever follows
    /// `config.limits`.
    fn ask_limits<'a>(&self, config: &'a Config) -> LocalBoxFuture<'a, ()>;

    /// The voice stays on this computer whatever push to talk uses.
    fn ear(&self, config: &Config) -> Result<Rc<dyn Recognizer>, String>;
}

/// The Claude Code that they installed, a speech model that they downloaded, and the services that they have a key of.
pub struct Installed;

impl Outside for Installed {
    fn model(&self, spec: &str, config: &Config, http: &Http) -> Result<Rc<dyn Model>, ConfigError> {
        dardo_models::make(spec, config, http)
    }

    fn claude(&self, config: &Config, model: &str, system: Box<dyn Fn() -> String>) -> Box<dyn Conversation> {
        let claude = ClaudeCode::of(config);
        Box::new(KeptClaude::new(claude, model, Some(EFFORT), system, TURNS))
    }

    fn ask_limits<'a>(&self, config: &'a Config) -> LocalBoxFuture<'a, ()> {
        Box::pin(ask_limits(config))
    }

    fn ear(&self, config: &Config) -> Result<Rc<dyn Recognizer>, String> {
        let ready = Store::new(&config.env).ready(&[&config.local_stt, &config.stt], "");
        let model = ready.ok_or_else(|| {
            format!("Live with Claude Code needs a speech model on this computer. {HOW_TO_GET_ONE}. Then turn Live on.")
        })?;
        Ok(Rc::new(OnDevice::new(model, config)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_code_hears_on_this_computer_or_not_at_all() {
        let home = tempfile::tempdir().unwrap();
        let env = [("HOME", home.path().to_str().unwrap()), ("OPENAI_API_KEY", "x")];
        let config = Config {
            env: env.map(|(k, v)| (k.to_owned(), v.to_owned())).into_iter().collect(),
            ..Config::default()
        };
        let why = Installed.ear(&config).err().unwrap();
        assert!(why.contains("needs a speech model on this computer"), "{why}");
    }
}

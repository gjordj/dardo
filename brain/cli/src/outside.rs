//! Who hears and who thinks is not in this program.

use std::rc::Rc;

use freefall_http::Http;
use freefall_kernel::config::ConfigError;
use freefall_kernel::{Config, Conversation, Model, Recognizer};
use freefall_models::claude_process::{ClaudeCode, KeptClaude};
use freefall_speech::{HOW_TO_GET_ONE, OnDevice, Store};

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

    /// The voice stays on this computer whatever push to talk uses.
    fn ear(&self, config: &Config) -> Result<Rc<dyn Recognizer>, String>;
}

/// The Claude Code that they installed, a speech model that they downloaded, and the services that they have a key of.
pub struct Installed;

impl Outside for Installed {
    fn model(&self, spec: &str, config: &Config, http: &Http) -> Result<Rc<dyn Model>, ConfigError> {
        freefall_models::make(spec, config, http)
    }

    fn claude(&self, config: &Config, model: &str, system: Box<dyn Fn() -> String>) -> Box<dyn Conversation> {
        let claude = ClaudeCode::new(&config.env);
        Box::new(KeptClaude::new(claude, model, Some(EFFORT), system, TURNS))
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

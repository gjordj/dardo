//! Claude Code for whoever does not have it yet: it comes from Anthropic, as it
//! does for everybody, and they sign in there in their browser. It can also have
//! this program among its tools. Only the user asks for any of that.

use std::io;
use std::path::Path;
use std::process::Output;
use std::time::Duration;

use dardo_language::claude;
use dardo_text::text::prefix;

use super::ClaudeCode;

/// Anthropic's own. It checks what it gets.
const INSTALLER: &str = "https://claude.ai/install.sh";
/// For a slow line, and for whoever has no plan yet.
const LIMIT: Duration = Duration::from_secs(30 * 60);
/// It writes one more tool down.
const ADDS_WITHIN: Duration = Duration::from_secs(60);
const LINE: usize = 200;

/// Why it is not here, nobody is signed in to it, or it has not taken this program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupError {
    NotFound,
    NoBash,
    /// Its installer had nothing to say against it, and it is not here.
    EndedWithoutIt,
    Unreachable,
    TooSlow,
    /// What the system says of that.
    DoesNotStart(String),
    NobodySignedIn,
    /// The last line of its installer, if there was any.
    Installer(Option<String>),
    /// The last line of its own, if there was any.
    Claude(Option<String>),
}

impl SetupError {
    /// In a sentence.
    pub fn told(&self, says: &claude::Texts) -> String {
        match self {
            SetupError::NotFound => says.not_found.into(),
            SetupError::NoBash => says.no_bash.into(),
            SetupError::EndedWithoutIt => says.ended_without_it.into(),
            SetupError::Unreachable => says.unreachable.into(),
            SetupError::TooSlow => says.too_slow.into(),
            SetupError::DoesNotStart(why) => says.does_not_start(why),
            SetupError::NobodySignedIn => says.nobody_signed_in.into(),
            SetupError::Installer(Some(line)) => says.installer_says(prefix(line, LINE)),
            SetupError::Installer(None) => says.installer_does_not_say.into(),
            SetupError::Claude(Some(line)) => says.says(prefix(line, LINE)),
            SetupError::Claude(None) => says.does_not_say.into(),
        }
    }

    /// It did not come to its end. Only one that runs can be slow.
    fn of(why: &io::Error) -> SetupError {
        match why.kind() {
            io::ErrorKind::TimedOut => SetupError::TooSlow,
            _ => SetupError::DoesNotStart(why.to_string()),
        }
    }
}

impl ClaudeCode {
    pub async fn install(&self) -> Result<(), SetupError> {
        self.install_from(INSTALLER).await
    }

    async fn install_from(&self, installer: &str) -> Result<(), SetupError> {
        // Without "pipefail" nobody would hear of a download that failed.
        let get = format!("set -o pipefail; curl -fsSL {installer} | bash");
        let bash = self.shell().ok_or(SetupError::NoBash)?;
        let done = bash.run(&["-c", &get], LIMIT).await;
        let done = done.map_err(|e| SetupError::of(&e))?;
        match last_line(&done) {
            _ if done.status.success() => self.find().map(drop).map_err(|_| SetupError::EndedWithoutIt),
            Some(line) if line.starts_with("curl: ") => Err(SetupError::Unreachable),
            line => Err(SetupError::Installer(line)),
        }
    }

    /// Their browser opens, and this waits until they are done there.
    pub async fn sign_in(&self) -> Result<(), SetupError> {
        let claude = self.find().map_err(|_| SetupError::NotFound)?;
        let is_done = match claude.run(&["auth", "login"], LIMIT).await {
            Ok(done) => done.status.success(),
            // They never came to the end of it.
            Err(e) if e.kind() == io::ErrorKind::TimedOut => false,
            Err(e) => return Err(SetupError::of(&e)),
        };
        // What it says can have their address in it.
        is_done.then_some(()).ok_or(SetupError::NobodySignedIn)
    }

    /// From then on it starts `program` wherever the user works with it, and can ask
    /// for something there.
    pub async fn add(&self, program: &Path) -> Result<(), SetupError> {
        let claude = self.find().map_err(|_| SetupError::NotFound)?;
        let program = program.to_string_lossy();
        let add = ["mcp", "add", "--scope", "user", "dardo", "--", &program, "mcp"];
        let done = claude.run(&add, ADDS_WITHIN).await;
        let done = done.map_err(|e| SetupError::of(&e))?;
        match last_line(&done) {
            _ if done.status.success() => Ok(()),
            Some(line) if line.contains("already exists") => Ok(()),
            line => Err(SetupError::Claude(line)),
        }
    }
}

/// The last thing it says is what it ended with.
fn last_line(done: &Output) -> Option<String> {
    let said = [&done.stdout, &done.stderr].map(|bytes| String::from_utf8_lossy(bytes).into_owned());
    let last = said.iter().rev().flat_map(|said| said.lines().rev());
    last.map(str::trim).find(|line| !line.is_empty()).map(str::to_owned)
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::Path;

    use dardo_language::ENGLISH;
    use tempfile::TempDir;

    use super::*;
    use crate::testing::{env, script, until};

    /// Where it goes. A real one is never found.
    fn nobody() -> (TempDir, ClaudeCode) {
        let home = tempfile::tempdir().unwrap();
        let env = env(&[
            ("HOME", home.path().to_str().unwrap()),
            ("PATH", ""),
            ("DARDO_CLAUDE_BIN", "~/.local/bin/claude"),
        ]);
        (home, ClaudeCode::new(&env))
    }

    /// With this program, which is asked to sign them in.
    fn somebody(body: &str) -> (TempDir, ClaudeCode) {
        let (home, claude) = nobody();
        script(&home.path().join(".local/bin"), "claude", body);
        (home, claude)
    }

    fn installer(home: &Path, body: &str) -> String {
        format!("file://{}", script(home, "install.sh", body).display())
    }

    #[tokio::test]
    async fn it_comes_with_the_installer_of_anthropic() {
        let (home, claude) = nobody();
        let installs = r#"mkdir -p "$HOME/.local/bin" && cp /bin/sh "$HOME/.local/bin/claude""#;
        let done = claude.install_from(&installer(home.path(), installs)).await;
        assert_eq!(done, Ok(()));
        assert!(claude.find().is_ok());
    }

    #[tokio::test]
    async fn why_it_does_not_come_is_known() {
        let (home, claude) = nobody();
        let says = |line: &str| SetupError::Installer(Some(line.into()));
        for (body, why) in [
            (
                "echo 'Setting up'; echo 'Download failed' >&2; echo >&2; exit 1",
                says("Download failed"),
            ),
            ("echo 'No room'; exit 1", says("No room")),
            ("exit 1", SetupError::Installer(None)),
            ("true", SetupError::EndedWithoutIt),
        ] {
            let done = claude.install_from(&installer(home.path(), body)).await;
            assert_eq!(done, Err(why), "{body}");
        }
        let nowhere = format!("file://{}/nowhere", home.path().display());
        assert_eq!(claude.install_from(&nowhere).await, Err(SetupError::Unreachable));
    }

    #[test]
    fn each_reason_is_a_sentence() {
        let line = "x".repeat(300);
        let long = format!("Claude Code says: {}", &line[..LINE]);
        for (why, told) in [
            (SetupError::NobodySignedIn, "Nobody signed in."),
            (
                SetupError::DoesNotStart("no such file".into()),
                "It does not start: no such file.",
            ),
            (
                SetupError::Installer(Some("No room".into())),
                "Its installer says: No room",
            ),
            (SetupError::Claude(Some(line)), &long),
        ] {
            assert_eq!(why.told(&ENGLISH.claude), told);
        }
    }

    #[tokio::test]
    async fn it_waits_while_they_sign_in() {
        // It takes a code too, from whoever types one: nobody does.
        let (home, claude) = somebody(
            r#"[ "$*" = "auth login" ] || exit 9
               exec 3<&0
               (read -r code; touch "$HOME/typed") <&3 &
               touch "$HOME/waits"
               while [ ! -e "$HOME/signed-in" ]; do sleep 0.01; done
               kill $!; [ ! -e "$HOME/typed" ]"#,
        );
        let signs_in = async {
            until("it waits", || home.path().join("waits").exists()).await;
            script(home.path(), "signed-in", "");
        };
        let (done, ()) = futures_util::future::join(claude.sign_in(), signs_in).await;
        assert_eq!(done, Ok(()));
    }

    #[tokio::test]
    async fn it_takes_this_program_among_its_tools() {
        let program = Path::new("/Applications/Free Fall.app/Contents/MacOS/Dardo");
        let (home, claude) = somebody(r#"printf '%s\n' "$@" > "$HOME/args""#);
        assert_eq!(claude.add(program).await, Ok(()));
        let args = std::fs::read_to_string(home.path().join("args")).unwrap();
        let program = program.to_str().unwrap();
        assert_eq!(
            args.lines().collect::<Vec<_>>(),
            ["mcp", "add", "--scope", "user", "dardo", "--", program, "mcp"]
        );
    }

    #[tokio::test]
    async fn one_that_it_has_already_is_as_good() {
        let says = |line: Option<&str>| SetupError::Claude(line.map(str::to_owned));
        for (body, answer) in [
            (
                "echo 'MCP server dardo already exists in user config' >&2; exit 1",
                Ok(()),
            ),
            ("echo 'error: no room' >&2; exit 1", Err(says(Some("error: no room")))),
            ("exit 1", Err(says(None))),
        ] {
            let (_home, claude) = somebody(body);
            let done = claude.add(Path::new("/dardo")).await;
            assert_eq!(done, answer, "{body}");
        }
        let (_home, claude) = nobody();
        assert_eq!(claude.add(Path::new("/dardo")).await, Err(SetupError::NotFound));
    }

    #[tokio::test(start_paused = true)]
    async fn what_does_not_start_is_not_called_slow() {
        let (home, slow) = somebody("sleep 60");
        let installer = installer(home.path(), "sleep 60");
        // It runs in the home folder, and this one has none.
        let bin = home.path().join(".local/bin/claude");
        let env = env(&[("HOME", "/nowhere"), ("DARDO_CLAUDE_BIN", bin.to_str().unwrap())]);
        let homeless = ClaudeCode::new(&env);
        let unable = SetupError::DoesNotStart("No such file or directory (os error 2)".into());
        assert_eq!(slow.sign_in().await, Err(SetupError::NobodySignedIn));
        assert_eq!(homeless.sign_in().await, Err(unable.clone()));
        for (claude, why) in [(slow, SetupError::TooSlow), (homeless, unable)] {
            assert_eq!(claude.install_from(&installer).await, Err(why.clone()));
            assert_eq!(claude.add(Path::new("/dardo")).await, Err(why));
        }
    }

    #[tokio::test]
    async fn what_it_says_of_them_stays_there() {
        let (_home, claude) = somebody("echo 'ana@example.com has no plan'; exit 1");
        assert_eq!(claude.sign_in().await, Err(SetupError::NobodySignedIn));
    }
}

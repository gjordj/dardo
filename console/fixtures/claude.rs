//! A stand-in for the user's Claude Code, for tests: somebody is signed in, and it
//! gives the replies of a script, one for each turn. No model and no account has a
//! part in it. Its files lie beside it: the script, what it was started with, and what
//! it was told.
//! Each of the two programs builds it for its own tests, which `testing::Home` runs.

use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    let me = env::current_exe()?;
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "auth") {
        println!(r#"{{"loggedIn":true}}"#);
        return Ok(());
    }
    // By the first one: the next is started ahead, and may be stopped at once.
    if let Ok(mut started) = File::create_new(me.with_extension("started")) {
        let folder = env::current_dir()?.display().to_string();
        let vars = env::vars().map(|(name, value)| format!("{name}={value}"));
        // What no argument and no variable can hold is between two of them.
        let parts: Vec<String> = [folder].into_iter().chain(args).chain(vars).collect();
        started.write_all(parts.join("\0").as_bytes())?;
    }
    for message in io::stdin().lock().lines() {
        let message = message?;
        // It is also asked to stop, which it has by then.
        if message.contains(r#""type":"user""#) {
            let mut heard = OpenOptions::new()
                .create(true)
                .append(true)
                .open(me.with_extension("heard"))?;
            writeln!(heard, "{message}")?;
            say(&next_reply(&me.with_extension("script"))?);
        }
    }
    Ok(())
}

/// Each step has a process of its own, so what is left is written back.
fn next_reply(script: &Path) -> io::Result<String> {
    let all = fs::read_to_string(script)?;
    let (reply, rest) = all.split_once("\n---\n").unwrap_or((&all, ""));
    fs::write(script, rest)?;
    Ok(reply.into())
}

/// In the words of Claude Code: it has no tools, the model says something, and that
/// was all. JSON writes such a text as Rust does.
fn say(reply: &str) {
    println!(
        r#"{{"type":"system","subtype":"init","tools":[],"mcp_servers":[]}}
{{"type":"stream_event","event":{{"type":"content_block_delta","delta":{{"type":"text_delta","text":{reply:?}}}}}}}
{{"type":"stream_event","event":{{"type":"message_stop"}}}}
{{"type":"result","is_error":false,"result":"all"}}"#
    );
}

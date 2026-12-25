//! What Claude Code writes, line by line. It is read as soon as it is there, also while
//! nobody waits for a line: what it says of the user's plan comes after the answer. That
//! is kept only while somebody wants to know it.

use dardo_kernel::LimitsNow;
use serde_json::{Value, from_slice};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStdout;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use super::limits::{Told, now};

/// Until it writes no more, or nobody has the lines any more.
pub fn lines(output: ChildStdout, limits: LimitsNow) -> UnboundedReceiver<Value> {
    let (lines, read) = unbounded_channel();
    tokio::spawn(async move {
        let (mut output, mut line, mut told) = (BufReader::new(output), vec![], Told::default());
        while output.read_until(b'\n', &mut line).await.is_ok_and(|n| n > 0) {
            if let Ok(said) = from_slice(&line) {
                if !limits.is_followed() {
                    told = Told::default();
                } else if let Some(known) = told.hears(&said, now()) {
                    limits.say(known);
                }
                if lines.send(said).is_err() {
                    return;
                }
            }
            line.clear();
        }
    });
    read
}

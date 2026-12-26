//! Requests of the user's other programs (`dardo mcp`) to the session of
//! the app: one JSON line each. The answer is the last line that comes back, and
//! before it there may be some that say how it goes. Who leaves before the answer
//! wants it no more.

#[cfg(any(windows, test))]
mod loopback;
#[cfg(unix)]
mod unix;

use std::convert::Infallible;
use std::fs;
use std::io;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use dardo_kernel::job::unless;
use futures_util::future::join;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader, copy, sink, split};
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::timeout;

#[cfg(windows)]
use self::loopback as system;
#[cfg(unix)]
use self::unix as system;
use crate::apps::Apps;
use crate::doors::keep_open;
use crate::secret::matches;

/// Of the user, for what programs of theirs share.
const FOLDER: &str = ".dardo";
const REQUEST_WITHIN: Duration = Duration::from_secs(5);
/// Of a request, in bytes.
const MAX_REQUEST: u64 = 256 << 10;
const UNAUTHORIZED: &str = "unauthorized";
/// Without the name of the switch: it is in the language of their windows, and the program would pass on this one.
const NOT_LET: &str = "The user does not let other programs use Dardo. They can turn that on in its Settings.";

pub use self::system::Door;

/// Answer whoever comes to the door.
pub async fn serve(apps: Rc<Apps>, door: Door) -> Infallible {
    let attend = |stream| {
        let (apps, token) = (apps.clone(), door.token().map(str::to_owned));
        async move { attend(&apps, stream, token.as_deref()).await }
    };
    keep_open(async || door.next().await, attend).await
}

/// Where brains of this user answer, or did.
pub fn ports(home: &Path) -> Vec<u16> {
    let names = fs::read_dir(home.join(FOLDER)).into_iter().flatten().flatten();
    let port = |name: &str| name.strip_prefix("control-")?.split_once('.')?.0.parse().ok();
    names.filter_map(|file| port(file.file_name().to_str()?)).collect()
}

/// Where they answer now.
pub async fn answering(home: &Path) -> Vec<u16> {
    let mut found = vec![];
    for port in ports(home) {
        if system::knock(home, port).await.is_some() {
            found.push(port);
        }
    }
    found.sort_unstable();
    found
}

/// Ask the brain on `port`. `None`: there is none, or no app is connected to
/// it. `news`: hears how it goes. It is asked no more when this is dropped.
pub async fn ask(home: &Path, port: u16, request: Value, news: &dyn Fn(&str)) -> Result<Option<Value>, String> {
    let Some((stream, token)) = system::knock(home, port).await else {
        return Ok(None);
    };
    let answer = exchange(stream, request, token, news).await;
    let mut answer = answer.map_err(|e| format!("the brain did not answer: {e}"))?;
    match answer["error"].as_str() {
        // An endpoint that an older brain left behind.
        Some(UNAUTHORIZED) => Ok(None),
        Some(why) => Err(why.into()),
        None => Ok(answer.get_mut("value").map(Value::take)),
    }
}

async fn exchange(
    stream: impl AsyncRead + AsyncWrite + Unpin,
    mut request: Value,
    token: Option<String>,
    news: &dyn Fn(&str),
) -> io::Result<Value> {
    if let Some(token) = token {
        request["token"] = token.into();
    }
    let mut stream = BufReader::new(stream);
    stream.write_all(format!("{request}\n").as_bytes()).await?;
    loop {
        let mut line = String::new();
        stream.read_line(&mut line).await?;
        let answer: Value = serde_json::from_str(&line)?;
        match answer["news"].as_str() {
            Some(text) => news(text),
            None => return Ok(answer),
        }
    }
}

/// `token`: what a request has to show when anybody on this computer can
/// reach the channel.
pub async fn attend(apps: &Apps, stream: impl AsyncRead + AsyncWrite, token: Option<&str>) {
    let (heard, mut told) = split(stream);
    let mut heard = BufReader::new(heard);
    let mut line = String::new();
    let mut request = (&mut heard).take(MAX_REQUEST);
    let request = timeout(REQUEST_WITHIN, request.read_line(&mut line)).await;
    let (tell, mut lines) = unbounded_channel();
    let answers = async {
        let news = |text: &str| drop(tell.send(json!({ "news": text })));
        let answer = match request {
            Ok(Ok(_)) => answer(apps, &line, token, &news).await,
            _ => Err("no request".into()),
        };
        drop(tell.send(match answer {
            Ok(Some(value)) => json!({ "value": value }),
            Ok(None) => json!({"offline": true}),
            Err(why) => json!({ "error": why }),
        }));
        // The last line is on its way.
        drop(tell);
    };
    let tells = async {
        while let Some(line) = lines.recv().await {
            told.write_all(format!("{line}\n").as_bytes()).await?;
        }
        io::Result::Ok(())
    };
    // It has nothing more to say, so this ends when it leaves.
    let leaves = async { copy(&mut heard, &mut sink()).await };
    // Whatever it asked for stops with this.
    let _ = unless(leaves, join(answers, tells)).await;
}

async fn answer(apps: &Apps, line: &str, token: Option<&str>, news: &dyn Fn(&str)) -> Result<Option<Value>, String> {
    let request: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    if let Some(token) = token {
        let shown = request["token"].as_str().unwrap_or_default();
        if !matches(shown, token) {
            return Err(UNAUTHORIZED.into());
        }
    }
    let call = async {
        match &apps.sessions()[..] {
            [] => Ok(None),
            [session] => {
                let request = serde_json::from_value(request).map_err(|e| e.to_string())?;
                session.call(request, news).await.map(Some)
            }
            _ => Err("connect only one app for MCP control".into()),
        }
    };
    // The user can change their mind while it goes on.
    let mut lets = apps.lets_programs_ask.subscribe();
    let answer = unless(lets.wait_for(|on| !on), call).await;
    answer.unwrap_or_else(|_| Err(NOT_LET.into()))
}

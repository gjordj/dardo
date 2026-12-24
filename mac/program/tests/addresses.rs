//! Which addresses the program has in it, also in what others wrote: a library
//! that began to call home would show here.

#[cfg(target_os = "macos")]
use std::collections::BTreeSet;

/// Of a service that somebody can choose, each with a key or a yes of theirs.
#[cfg(target_os = "macos")]
const CHOSEN: [&str; 8] = [
    "ai-gateway.vercel.sh",
    "ap-southeast-1.maas.qwencloudapi.com",
    "api.anthropic.com",
    "api.deepseek.com",
    "api.openai.com",
    "api.typesafe.ai",
    "generativelanguage.googleapis.com",
    "openrouter.ai",
];

/// Newer versions, the speech model, and what sets up Claude Code.
#[cfg(target_os = "macos")]
const ASKED: [&str; 3] = ["claude.ai", "github.com", "huggingface.co"];

/// Named in what a library says of itself, or in a signature. Nothing asks
/// them.
#[cfg(target_os = "macos")]
const NAMED: [&str; 12] = [
    "arxiv.org",
    "crl.apple.com",
    "docs.nvidia.com",
    "docs.rs",
    "en.wikipedia.org",
    "example.com",
    "ieeexplore.ieee.org",
    "ns.adobe.com",
    "numpy.org",
    "ocsp.apple.com",
    "tinyurl.com",
    "www.apple.com",
];

#[cfg(target_os = "macos")]
const THIS_MAC: [&str; 2] = ["127.0.0.1", "localhost"];

/// The host after each `http://` and `https://`. Texts lie one behind the
/// other in a program, without a sign between them.
#[cfg(target_os = "macos")]
fn hosts(program: &[u8]) -> BTreeSet<String> {
    let text = String::from_utf8_lossy(program).to_lowercase();
    let after = |scheme| text.split(scheme).skip(1).map(host).collect::<Vec<_>>();
    let hosts = ["http://", "https://"].into_iter().flat_map(after);
    hosts.filter(|host| host.contains('.') || host == "localhost").collect()
}

#[cfg(target_os = "macos")]
fn host(rest: &str) -> String {
    let is_of_it = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    rest.chars().take_while(|c| is_of_it(*c)).collect()
}

#[cfg(target_os = "macos")]
#[test]
fn it_has_no_address_that_nobody_knows() {
    let program = std::fs::read(env!("CARGO_BIN_EXE_dardo-mac")).unwrap();
    let known: Vec<_> = [&CHOSEN[..], &ASKED, &NAMED, &THIS_MAC].concat();
    let is_known = |host: &String| known.iter().any(|known| host.starts_with(known));
    let found = hosts(&program);
    for asked in ASKED {
        let is_there = found.iter().any(|host| host.starts_with(asked));
        assert!(is_there, "it reads the program: {found:?}");
    }
    let new: Vec<_> = found.iter().filter(|host| !is_known(host)).collect();
    assert_eq!(new, [""; 0], "who asks this, and what does it send?");
}

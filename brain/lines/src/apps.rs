//! Apps by the names they show, and by their ids.

use dardo_text::text::{lower, split, strip};

/// Where a Return runs what is written, by their bundle ids.
pub const TERMINALS: [&str; 7] = [
    "com.apple.terminal",
    "com.github.wez.wezterm",
    "com.googlecode.iterm2",
    "com.mitchellh.ghostty",
    "dev.warp.warp-stable",
    "net.kovidgoyal.kitty",
    "org.alacritty",
];
/// The same, by the names they show, and Hyper.
const TERMINAL_NAMES: [&str; 8] = [
    "alacritty",
    "ghostty",
    "hyper",
    "iterm2",
    "kitty",
    "terminal",
    "warp",
    "wezterm",
];

pub fn is_terminal(bundle: &str) -> bool {
    TERMINALS.contains(&lower(bundle).as_str())
}

/// By the name that the system gives the app.
pub fn is_terminal_by_name(app: &str) -> bool {
    TERMINAL_NAMES.contains(&&*lower(strip(app)))
}

/// By the name that the system gives the app.
pub fn is_browser(app: &str) -> bool {
    let app = lower(strip(app));
    let app = app.strip_suffix(".exe").unwrap_or(&app);
    matches!(
        split(app).as_slice(),
        // With a channel or an edition: "Firefox Developer Edition".
        ["google", "chrome", ..]
            | ["microsoft", "edge", ..]
            | ["mozilla", "firefox", ..]
            | ["brave" | "chromium" | "firefox" | "opera" | "safari", ..]
            | ["arc" | "chrome" | "comet" | "dia" | "duckduckgo" | "edge" | "epiphany" | "floorp" | "konqueror"]
            | ["librewolf" | "msedge" | "orion" | "sigmaos" | "thorium" | "vivaldi" | "waterfox" | "whale"]
            | ["yandex" | "zen"]
            | ["mullvad" | "tor" | "zen", "browser"]
            | ["gnome", "web"]
            | ["naver", "whale"]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_with_an_id_is_one_by_its_name_too() {
        for id in TERMINALS {
            let program = id.rsplit('.').next().unwrap();
            let name = program.strip_suffix("-stable").unwrap_or(program);
            assert!(is_terminal(id) && is_terminal_by_name(name), "{id}");
        }
    }
}

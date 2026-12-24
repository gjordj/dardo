//! Apps by the names they show, and by their ids.

use dardo_text::text::{lower, split, strip};

/// Where a Return runs what is written: the bundle id of each, and the names it goes by.
const TERMINALS: [(&str, &[&str]); 8] = [
    ("co.zeit.hyper", &["hyper"]),
    ("com.apple.terminal", &["terminal"]),
    ("com.github.wez.wezterm", &["wezterm"]),
    ("com.googlecode.iterm2", &["iterm2", "iterm"]),
    ("com.mitchellh.ghostty", &["ghostty"]),
    ("dev.warp.warp-stable", &["warp"]),
    ("net.kovidgoyal.kitty", &["kitty"]),
    ("org.alacritty", &["alacritty"]),
];

pub fn is_terminal(bundle: &str) -> bool {
    let bundle = lower(bundle);
    TERMINALS.iter().any(|(id, _)| *id == bundle)
}

/// By the name that the system gives the app.
pub fn is_terminal_by_name(app: &str) -> bool {
    let app = lower(strip(app));
    TERMINALS.iter().any(|(_, names)| names.contains(&&*app))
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
    fn a_terminal_is_one_by_its_id_and_by_its_name() {
        for (id, name) in [
            ("com.apple.Terminal", "Terminal"),
            ("com.googlecode.iterm2", "iTerm2"),
            ("com.googlecode.iterm2", " iTerm "),
            ("com.mitchellh.ghostty", "Ghostty"),
            ("co.zeit.hyper", "Hyper"),
            ("dev.warp.Warp-Stable", "Warp"),
        ] {
            assert!(is_terminal(id) && is_terminal_by_name(name), "{name}");
        }
        for (id, names) in TERMINALS {
            assert!(
                is_terminal(id) && names.iter().all(|name| is_terminal_by_name(name)),
                "{id}"
            );
        }
        // The beginning of a name is another app.
        for name in ["", "T", "Ghost", "Terminal Pro"] {
            assert!(!is_terminal(name) && !is_terminal_by_name(name), "{name}");
        }
    }
}

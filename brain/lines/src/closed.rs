//! What Dardo does not look into: the apps that keep passwords, and the pages where a browser keeps them, and cards.
//! It opens them for the user, and what is in there it neither sees nor reads nor copies.

use dardo_text::text::lower;

/// How the ids of such apps begin on a Mac: an app has one for each of its versions and helpers.
const APPS: [&str; 22] = [
    "com.1password.",
    "com.agilebits.onepassword",
    "com.apple.keychainaccess",
    "com.apple.passwords",
    "com.bitwarden.",
    "com.callpod.keeper",
    "com.dashlane.",
    "com.hicknhacksoftware.macpass",
    "com.keepersecurity.",
    "com.lastpass.",
    "com.markmcguill.strongbox",
    "com.nordpass.",
    "com.nordsec.nordpass",
    "com.outercorner.secrets",
    "com.siber.roboform",
    "com.sinew.enpass",
    "in.sinew.enpass",
    "me.proton.pass",
    "net.antelle.keeweb",
    "org.keepassxc.",
    "org.keeweb.",
    "pw.buttercup.",
];
/// What their programs are called on Windows and Linux.
const PROGRAMS: [&str; 17] = [
    "1password",
    "bitwarden",
    "buttercup",
    "dashlane",
    "enpass",
    "gnome-secrets",
    "keepass",
    "keepass2",
    "keepassxc",
    "keeperpasswordmanager",
    "keeweb",
    "kwalletmanager5",
    "lastpass",
    "nordpass",
    "proton pass",
    "roboform",
    "seahorse",
];
/// Pages of a browser itself. Each has its own word before them: `chrome://settings/payments`, `edge://settings/payments`.
const PAGES: [&str; 6] = [
    "logins",
    "password-manager",
    "settings/autofill",
    "settings/passwords",
    "settings/payments",
    "wallet",
];
/// Where the same is kept in the web.
const SITES: [&str; 10] = [
    "app.dashlane.com",
    "lastpass.com/vault",
    "my.1password.ca",
    "my.1password.com",
    "my.1password.eu",
    "pass.proton.me",
    "passwords.google.com",
    "vault.bitwarden.com",
    "vault.bitwarden.eu",
    "vault.nordpass.com",
];

/// By its bundle id.
pub fn is_closed_app(bundle: &str) -> bool {
    let bundle = lower(bundle);
    APPS.iter().any(|begins| bundle.starts_with(begins))
}

/// By the file name of its program, without ".exe".
pub fn is_closed_program(program: &str) -> bool {
    PROGRAMS.contains(&&*lower(program))
}

pub fn is_closed_page(address: &str) -> bool {
    let address = lower(address.trim());
    let Some((kind, rest)) = address.split_once(':') else {
        return false;
    };
    let pages: &[&str] = match kind {
        "http" | "https" => &SITES,
        // These have a page of anybody behind them.
        "blob" | "data" | "file" | "javascript" | "view-source" => &[],
        _ => &PAGES,
    };
    let rest = rest.trim_start_matches('/');
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let path = rest.split(['?', '#']).next().unwrap_or_default();
    let is_in = |page: &&str| {
        path.strip_prefix(*page)
            .is_some_and(|more| more.is_empty() || more.starts_with('/'))
    };
    pages.iter().any(|page| is_in(&page))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_for_passwords_is_known_in_each_of_its_versions() {
        for app in [
            "com.apple.Passwords",
            "com.apple.Passwords.MenuBarExtra",
            "com.apple.keychainaccess",
            "com.1password.1password",
            "com.agilebits.onepassword7",
            "com.bitwarden.desktop",
            "org.keepassxc.keepassxc",
            "com.dashlane.Dashlane",
            "com.lastpass.LastPass",
            "in.sinew.Enpass-Desktop",
            "me.proton.pass.electron",
        ] {
            assert!(is_closed_app(app), "{app}");
        }
        for app in [
            "com.apple.Safari",
            "com.google.Chrome",
            "com.apple.Notes",
            "com.apple.systempreferences",
            "com.apple.Passbook",
            "com.example.passwords",
            "org.example.com.1password.reader",
            "",
        ] {
            assert!(!is_closed_app(app), "{app}");
        }
        for (program, is_one) in [
            ("1Password", true),
            ("KeePassXC", true),
            ("seahorse", true),
            ("firefox", false),
            ("notepad", false),
            ("", false),
        ] {
            assert_eq!(is_closed_program(program), is_one, "{program}");
        }
    }

    #[test]
    fn a_page_for_passwords_or_cards_is_known_in_every_browser() {
        for page in [
            "chrome://password-manager/passwords",
            "chrome://password-manager",
            "chrome://settings/payments",
            "chrome://settings/autofill",
            "edge://settings/passwords",
            "edge://wallet/cards?source=settings",
            "brave://settings/payments#cards",
            "vivaldi://settings/passwords/",
            "about:logins",
            "https://passwords.google.com/",
            "https://www.lastpass.com/vault/",
            "HTTPS://my.1password.com/vaults/all",
        ] {
            assert!(is_closed_page(page), "{page}");
        }
        for page in [
            "chrome://settings/",
            "chrome://settings/privacy",
            "chrome://history",
            "about:blank",
            "https://example.com/password-manager",
            "https://example.com/settings/payments",
            "https://example.com/wallet",
            "https://lastpass.com/pricing",
            "https://1password.com/",
            "https://passwords.google.com.example.com/",
            "file:///wallet/index.html",
            "view-source:https://example.com",
            "wallet",
            "",
        ] {
            assert!(!is_closed_page(page), "{page}");
        }
    }
}

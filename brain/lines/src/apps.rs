//! Apps by the names they show, and by their ids.

use dardo_protocol::NotDone;
use dardo_text::text::{lower, split, strip};

use crate::called::plain;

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

/// The programs in whose windows macOS asks: whether an app may see the screen, use a microphone or read what is on it,
/// for a password or a finger, and whether to open what was downloaded. Their names are the same in every language.
const ASKS: [&str; 5] = [
    "UserNotificationCenter",
    "universalAccessAuthWarn",
    "SecurityAgent",
    "coreautha",
    "CoreServicesUIAgent",
];

/// How names in Latin letters are written in Japanese, Korean, Greek and Arabic, `|` between the ways.
const IN_OTHER_LETTERS: [(&str, &str); 20] = [
    ("Chrome", "クローム|크롬|κρομ|كروم"),
    ("Discord", "ディスコード|디스코드|ντίσκορντ|ديسكورد"),
    ("Excel", "エクセル|엑셀|έξελ|إكسل|إكسيل"),
    ("Figma", "フィグマ|피그마|فيجما|فيغما"),
    ("Finder", "ファインダー|파인더|فايندر"),
    ("Firefox", "ファイアフォックス|파이어폭스|φάιρφοξ|فايرفوكس"),
    ("Google Chrome", "グーグルクローム|구글 크롬|جوجل كروم|غوغل كروم"),
    ("Notion", "ノーション|노션|نوشن"),
    ("Outlook", "アウトルック|아웃룩|άουτλουκ|أوتلوك"),
    ("Photoshop", "フォトショップ|フォトショ|포토샵|φότοσοπ|فوتوشوب"),
    (
        "PowerPoint",
        "パワーポイント|パワポ|파워포인트|πάουερ πόιντ|باوربوينت|بوربوينت",
    ),
    ("Safari", "サファリ|사파리|σαφάρι|سافاري|سفاري"),
    ("Slack", "スラック|슬랙|σλακ|سلاك|سلك"),
    ("Spotify", "スポティファイ|스포티파이|σπότιφαϊ|سبوتيفاي"),
    ("Teams", "チームズ|팀즈|τιμς|تيمز"),
    (
        "Telegram",
        "テレグラム|텔레그램|τέλεγκραμ|تيليجرام|تيليغرام|تليجرام|تليغرام|تلجرام|تلغرام",
    ),
    ("WhatsApp", "ワッツアップ|왓츠앱|γουάτσαπ|ουάτσαπ|βάτσαπ|واتساب"),
    ("Word", "ワード|워드|γουόρντ|وورد"),
    ("YouTube", "ユーチューブ|유튜브|γιουτιούμπ|يوتيوب"),
    ("Zoom", "ズーム|줌|ζουμ|زووم|زوم"),
];

/// The name as the computer shows it: "サファリ" is Safari. `None`: it is not one of those above.
pub fn in_latin_letters(name: &str) -> Option<&'static str> {
    let name = plain(name);
    let is_it = |ways: &str| ways.split('|').any(|way| plain(way) == name);
    IN_OTHER_LETTERS
        .iter()
        .find_map(|(app, ways)| is_it(ways).then_some(*app))
}

pub fn is_terminal(bundle: &str) -> bool {
    let bundle = lower(bundle);
    TERMINALS.iter().any(|(id, _)| *id == bundle)
}

/// By the name that the system gives the app.
pub fn is_terminal_by_name(app: &str) -> bool {
    let app = lower(strip(app));
    TERMINALS.iter().any(|(_, names)| names.contains(&&*app))
}

/// It is there for a question of macOS, and gone once that is answered.
pub fn asks_for_macos(app: &str) -> bool {
    ASKS.contains(&app)
}

/// What the app answers behind [`NotDone::NoTab`], when a terminal has no tab with the
/// number that they said.
pub fn has_tabs(terminal: &str, all: usize) -> String {
    format!("{terminal} has {all} tabs")
}

/// The number in that. `why`: all of the answer.
pub fn how_many_tabs(why: &str) -> Option<usize> {
    let has = why.strip_prefix(NotDone::NoTab.as_str())?.strip_suffix(" tabs")?;
    has.rsplit(' ').next()?.parse().ok()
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

    #[test]
    fn a_name_is_the_same_in_the_letters_of_others() {
        for (app, ways) in IN_OTHER_LETTERS {
            for way in ways.split('|') {
                assert_eq!(in_latin_letters(way), Some(app), "{way}");
            }
        }
        for (said, app) in [
            ("Σαφαρι", "Safari"),
            ("اكسل", "Excel"),
            ("واتس آب", "WhatsApp"),
            ("パワー・ポイント", "PowerPoint"),
            ("구글크롬", "Google Chrome"),
        ] {
            assert_eq!(in_latin_letters(said), Some(app), "{said}");
        }
        for name in ["", "Safari", "メモ", "サファリパーク", "메모", "الملاحظات", "Σημειώσεις"]
        {
            assert_eq!(in_latin_letters(name), None, "{name}");
        }
    }

    #[test]
    fn the_brain_reads_how_many_tabs_the_app_has_counted() {
        for (terminal, all) in [("Terminal", 3), ("iTerm2", 1), ("My 2 tabs", 12)] {
            let why = NotDone::NoTab.saying(has_tabs(terminal, all));
            assert_eq!(how_many_tabs(&why), Some(all), "{why}");
        }
        for why in [
            "no_tab",
            "no_tab: no terminal has a window",
            "open_failed: Terminal has 3 tabs",
        ] {
            assert_eq!(how_many_tabs(why), None, "{why}");
        }
    }
}

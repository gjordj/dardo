//! Scrub credentials from text before it is shown or logged.
//!
//! A gateway sometimes echoes the request back in an error: the key in a
//! `?key=` query, an `Authorization` header, or the raw key in a message.
//! [`redact`] replaces every key the brain knows and the common token shapes
//! with `[redacted]`, and keeps the rest so the error stays useful.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{LazyLock, RwLock};

use dardo_text::card::{has_a_card, without_cards, without_numbers};
use dardo_text::pattern::{IGNORE_CASE, Pattern, group};
use dardo_text::text;
use url::Url;

use crate::config::Config;

/// Parts of the words for a password, anywhere.
pub const PASSWORDS: &str = "pass|pwd|kennw|wachtw|hasł|hasl|contrase|senha|mot de passe|mdp|parola";
/// The same for the other languages that Dardo hears, and for a code that somebody is
/// sent. The gate asks by [`PASSWORDS`] as well, and there each word more is a question
/// more: it has a table of its own for these.
const PASSWORDS_ELSEWHERE: &[&str] = &[
    // Greek, Vietnamese
    "κωδικ|συνθηματικ",
    "mật khẩu|mat khau|mã xác|mã bảo mật|mã đăng nhập",
    // Arabic
    "كلمة المرور|كلمه المرور|كلمات المرور|كلمة مرور|كلمة السر|كلمه السر|كلمات السر|كلمة سر|باسورد|باسوورد",
    "الرقم السري|رقمي السري|الرمز السري|رمزي السري|رمز المرور|رمز الدخول|رمز التحقق",
    // Japanese
    "パスワード|パスコード|暗証|認証コード|確認コード|合言葉",
    // Korean: 암호 is a password, 암호화 encryption.
    "비밀번호|비번|암호(?!화)|패스워드|인증 ?번호|인증 ?코드|핀 ?번호",
    // Chinese (simplified, traditional)
    "密码|密碼|验证码|驗證碼|动态码|動態碼",
];
/// And of the other words for what lets somebody in.
const KEYS: &str = r"api.?key|secret(?!ar)|token|clave|schlüssel|chiave|c[oóò]d(?:igo|ice)|\b(?:pin|otp)\b";
/// The code on the back of a card, where no word for a code is in its name.
const CARD_CODES: &str = r"\b(?:cv[vc]2?|csc|kod)\b|prüf(?:nummer|ziffer)|sicherheitscode|beveiligingscode|cryptogramme|[安校][全验驗][码碼]";
/// A code, when there is a number beside it.
const CODES: &str = r"\b(?:codes?|mã)\b|رمز|كود|コード|코드|代码|代碼";
/// What is called one and lets nobody in: a program, and what it says when it fails. Who works on programs says them all
/// day.
const OPEN_CODES: &[&str] = &[
    // Not only in English. "Quellcode" and "foutcode" are words of their own, and a code for iCloud is a code.
    r"\b(?:claude|vs|visual studio|source|error|status|exit|http|qr|bar|zip|postal)[ -]?codes?",
    "codes? (?:source|d['’](?:erreur|état)|de (?:statut|sortie)|(?:à )?barres|postal|http|qr)",
    // Spanish and Portuguese, Italian
    r"c[oó]digos?[ -](?:de )?(?:fuente|fonte|error|erro|estado|status|salida|saída|barras|postal|http|qr)\b",
    "codic[ei] (?:sorgente|(?:di |d['’])?errore|di (?:stato|uscita)|a barre|postale|http|qr)",
    // Polish, Greek
    "kod(?:y|u|em|ów)? (?:źródłow|błęd|status|wyjści|kreskow|pocztow|http|qr)",
    "κωδικ(?:ός|ό|ού|οί|ούς) (?:σφάλματος|κατάστασης|εξόδου|http|qr)",
    // Arabic, Vietnamese
    "(?:رمز|كود) (?:ال)?(?:خطأ|حالة|خروج|مصدر|qr)|الكود المصدري|الرمز البريدي",
    "mã (?:nguồn|lỗi|trạng thái|thoát|vạch|bưu chính|bưu điện|http|qr)",
    // Japanese, Korean, Chinese
    "(?:ソース|エラー|ステータス|終了|バー|qr ?)コード",
    "(?:소스|오류|에러|상태|종료|바|qr) ?코드",
    "(?:源|错误|錯誤|状态|狀態|退出)(?:代码|代碼)",
];
/// Which line, which request, which version: with one of these before it a number is no code.
const PLACES: &str = "lines?|l[ií]neas?|lignes?|zeilen?|rig(?:a|he)|linhas?|regels?|lini[aięe]|wiersz[aeu]?|γραμμ(?:ή|ής|ές)|dòng\
                      |(?:ال)?سطر|prs?|pull requests?|merge requests?|issues?|versi[oó]n(?:e|en)?|versão|errors?|erreurs?|fehler\
                      |errore|erros?|http|status|port|puerto";
/// The same after it.
const PLACES_AFTER: &str = "行|번째 ?줄|번 ?줄|줄";

const MARK: &str = "[redacted]";
/// In what somebody said, which they read again.
const HIDDEN: &str = "•••";
/// A shorter value is not a key and would scrub ordinary words.
const MIN_SECRET: usize = 8;
/// The fewest digits that a card has. With the code of its country a telephone has
/// fewer.
const LONG_NUMBER: usize = 13;
/// Every caller cuts errors to a few hundred characters; a provider's whole
/// error body is not worth reading.
const MAX_SCAN: usize = 64 * 1024;
const SECRET_SUFFIXES: [&str; 4] = ["_API_KEY", "_KEY", "_TOKEN", "_SECRET"];
/// Schemes whose token is the word after them. Any other scheme cannot be
/// told apart from its token, so nothing of its value survives.
const SCHEMES: &str = "(?:Token|ApiKey|API-Key|OAuth|Digest|Negotiate|Hawk|Mutual|HOBA|MAC|HMAC|AWS4-HMAC-SHA256\
                       |SCRAM-SHA-[0-9]+)";

/// The values to scrub, longest first: replacing a short one that starts a
/// longer one would leave the tail of the longer one visible.
static SECRETS: RwLock<Vec<String>> = RwLock::new(vec![]);

/// Scrub these values from now on.
pub fn remember(values: impl IntoIterator<Item = String>) {
    let mut known = SECRETS.write().unwrap_or_else(|e| e.into_inner());
    known.extend(values.into_iter().filter(|v| v.len() >= MIN_SECRET));
    // Then by the text, so that equal ones stand side by side.
    known.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    known.dedup();
}

/// Whether somebody who says this speaks of a password, a key or a code. It
/// says so too often rather than too rarely.
pub fn names_a_secret(text: &str) -> bool {
    static NAMES: LazyLock<Pattern> = LazyLock::new(|| {
        let elsewhere = PASSWORDS_ELSEWHERE.join("|");
        Pattern::new(&format!("{PASSWORDS}|{elsewhere}|{KEYS}"), IGNORE_CASE)
    });
    speaks_of(&NAMES, text)
}

/// Whether one of these words is in it, and not only in the name of something else. That is asked only then: nearly
/// nobody says one.
fn speaks_of(words: &Pattern, text: &str) -> bool {
    words.is_in(text) && words.is_in(&without_open_codes(text))
}

/// The text without what is only called a code, and without the numbers that say where something is.
fn without_open_codes(text: &str) -> String {
    static OPEN: LazyLock<Pattern> = LazyLock::new(|| Pattern::new(&OPEN_CODES.join("|"), IGNORE_CASE));
    static PLACE: LazyLock<Pattern> = LazyLock::new(|| {
        let before = format!(r"\b(?:{PLACES})[ #]*(?:n[º°.]? ?|number |número )?\d+(?:\.\d+)*");
        Pattern::new(&format!(r"{before}|#\d+|\d+ ?(?:{PLACES_AFTER})"), IGNORE_CASE)
    });
    static CODE: LazyLock<Pattern> = LazyLock::new(|| Pattern::new("c[oó]digos?|codic[ei]", IGNORE_CASE));
    let named = OPEN.replace(text, |_| " ".into());
    let rest = PLACE.replace(&named, |_| " ".into());
    // "El código de la línea 120" is that of a program, unless another number is left: that one may be a code.
    match rest == named || rest.contains(char::is_numeric) {
        true => rest,
        false => CODE.replace(&rest, |_| " ".into()),
    }
}

/// Whether this names or holds what nobody may keep for the user: a password, a code, a
/// key, or the number of a card or an account.
pub fn holds_a_secret(text: &str) -> bool {
    // Not everybody writes the same digits.
    let is_long = |number: &str| number.chars().filter(|c| c.is_numeric()).count() >= LONG_NUMBER;
    let mut numbers = text.split(|c: char| !(c.is_numeric() || " -.".contains(c)));
    let is_of_a_card = || without_codes(text) != text;
    names_a_secret(text)
        || has_a_code(text)
        || is_of_a_card()
        || numbers.any(is_long)
        || redact_provider_text(text) != text
}

/// Whether there is a number beside a word for a code.
fn has_a_code(text: &str) -> bool {
    static A_CODE: LazyLock<Pattern> =
        LazyLock::new(|| Pattern::new(&format!(r"(?:{CODES}).*\d|\d.*(?:{CODES})"), IGNORE_CASE));
    speaks_of(&A_CODE, text)
}

/// What somebody said, for whoever keeps or shows it: without the number of a card and what goes with it, and without a
/// code.
pub fn without_codes(said: &str) -> String {
    static OF_A_CARD: LazyLock<Pattern> = LazyLock::new(|| Pattern::new(CARD_CODES, IGNORE_CASE));
    if has_a_card(said) {
        return without_all_numbers(said);
    }
    let least = match () {
        // Its date has two of them.
        () if speaks_of(&OF_A_CARD, said) => 2,
        () if names_a_secret(said) || has_a_code(said) => 3,
        () => return said.to_owned(),
    };
    match without_numbers(&without_open_codes(said), least, HIDDEN) {
        // The only number is that of a line.
        Cow::Borrowed(_) => said.to_owned(),
        Cow::Owned(_) => without_numbers(said, least, HIDDEN).into_owned(),
    }
}

/// The same where a card is in it, or something that they said went into a field for a card or for a code.
pub fn without_all_numbers(said: &str) -> String {
    without_numbers(said, 2, HIDDEN).into_owned()
}

/// Every value in the environment that may be a secret: the keys the settings
/// name, variables named like one, and proxy passwords.
pub fn secrets_in(config: &Config) -> BTreeSet<String> {
    let named: BTreeSet<&str> = config.key_names().collect();
    let mut found = BTreeSet::new();
    for (name, value) in config.env.iter() {
        let upper = name.to_uppercase();
        if named.contains(name) || SECRET_SUFFIXES.iter().any(|s| upper.ends_with(s)) {
            found.insert(value.to_owned());
        } else if upper.ends_with("_PROXY") {
            let url = if value.contains("://") {
                value.to_owned()
            } else {
                format!("http://{value}")
            };
            if let Some(password) = Url::parse(&url).ok().as_ref().and_then(Url::password) {
                found.insert(password.to_owned());
                found.insert(percent_decoded(password));
            }
        }
    }
    found
}

fn percent_decoded(s: &str) -> String {
    url::form_urlencoded::parse(format!("v={}", s.replace('+', "%2B")).as_bytes())
        .next()
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default()
}

struct Shape {
    pattern: Pattern,
    /// Keep group 1 before the mark.
    keep: bool,
    space: bool,
}

static SHAPES: LazyLock<Vec<Shape>> = LazyLock::new(|| {
    let labelled = |p: String| Shape {
        pattern: Pattern::new(&p, IGNORE_CASE),
        keep: true,
        space: false,
    };
    let bare = |p: &str| Shape {
        pattern: Pattern::plain(p),
        keep: false,
        space: false,
    };
    vec![
        // Authorization: Bearer <token>, Basic <token>
        Shape {
            space: true,
            ..labelled(r"\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=\-]{6,}".into())
        },
        labelled(format!(
            r#"(authorization"?\s*[:=]\s*"?{SCHEMES}\s+)[^\s"',;&}}]{{6,}}"#
        )),
        labelled(format!(
            r#"(authorization"?\s*[:=]\s*"?)(?!\s*(?:(?:Bearer|Basic)|{SCHEMES})\b)[^\r\n"']+"#
        )),
        // A key or a signature in a query: a signed URL works until it expires.
        labelled(
            "([?&;](?:key|api[_-]?key|apikey|access[_-]?token|token|secret|sig|signature|x-amz-signature\
             |x-amz-security-token|x-amz-credential|x-goog-signature|x-goog-credential)=)[^&\\s\"'<>]+"
                .into(),
        ),
        labelled(format!(
            r#"((?:x-goog-api-key|x-api-key|api[_-]?key|access[_-]?token|authorization)"?\s*[:=]\s*"?)(?!Bearer\b|Basic\b|{SCHEMES}\b)[^\s"',;&}}]{{6,}}"#
        )),
        // The signature of a signed header, and cloud connection strings.
        labelled(
            r#"(\b(?:signature|accountkey|sharedaccesskey|sharedaccesssignature)"?\s*=\s*"?)[^\s"',;&}]{6,}"#.into(),
        ),
        bare(r"\bsk-[A-Za-z0-9_\-]{8,}"),
        bare(r"\bxox[abposr]-[A-Za-z0-9\-]{8,}"),
        bare(r"\bvck_[A-Za-z0-9_\-]{16,}"),
        bare(r"\bAIza[0-9A-Za-z_\-]{30,}"),
        // A JSON web token: three parts, the first one an encoded `{"alg"`.
        bare(r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{4,}\.[A-Za-z0-9_-]{4,}"),
    ]
});

/// `text` with known keys, credentials in URLs, token shapes and the numbers of cards scrubbed.
pub fn redact(text: &str) -> String {
    let mut out = text::prefix(text, MAX_SCAN).to_owned();
    for value in SECRETS.read().unwrap_or_else(|e| e.into_inner()).iter() {
        if out.contains(value.as_str()) {
            out = out.replace(value.as_str(), MARK);
        }
    }
    if out.contains("://") {
        out = scrub_url_credentials(&out);
    }
    for shape in SHAPES.iter() {
        out = shape.pattern.replace(&out, |c| match (shape.keep, shape.space) {
            (true, true) => format!("{} {MARK}", group(c, 1)),
            (true, false) => format!("{}{MARK}", group(c, 1)),
            _ => MARK.into(),
        });
    }
    match without_cards(&out, MARK) {
        Cow::Owned(clean) => clean,
        Cow::Borrowed(_) => out,
    }
}

/// `user:password@` in a URL. The password may hold "/" or "@", so it runs
/// from the first `://` to the last "@" of the word; the host stays readable.
fn scrub_url_credentials(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_inclusive(text::is_space) {
        match (word.find("://"), word.rfind('@')) {
            (Some(scheme), Some(at)) if at >= scheme + 3 => {
                out.push_str(&word[..scheme + 3]);
                out.push_str(MARK);
                out.push_str(&word[at..]);
            }
            _ => out.push_str(word),
        }
    }
    out
}

/// A run of characters a key is made of, or one with a `****` mask in it.
/// "+", "/" and "=" belong to it, so a base64 secret is scrubbed whole.
static KEYISH: LazyLock<Pattern> =
    LazyLock::new(|| Pattern::plain(r"(?<![A-Za-z0-9_\-*+/=])[A-Za-z0-9_\-*+/=]{12,}(?![A-Za-z0-9_\-*+/=])"));
/// Request ids a user quotes to a provider's support.
static SUPPORT_ID: LazyLock<Pattern> = LazyLock::new(|| Pattern::new(r"(?:req_|gen-)[A-Za-z0-9]", IGNORE_CASE));
static ID_LABEL: LazyLock<Pattern> = LazyLock::new(|| {
    Pattern::new(
        r#"\b(?:request[\s_-]?id|cf[\s_-]?ray|trace[\s_-]?id|trace|correlation[\s_-]?id)["']?\s*(?:[:=]|is)?\s*["'`(]?\s*$"#,
        IGNORE_CASE,
    )
});

/// [`redact`] for text a provider wrote about a failed call: also scrubs
/// tokens of no known shape that look random. Words, paths, hosts, model ids
/// and request ids stay.
pub fn redact_provider_text(text: &str) -> String {
    let text = redact(text);
    KEYISH.replace(&text, |c| {
        let run = c.get(0).expect("group 0 always matches");
        let before = &text[..run.start()];
        let near = before.char_indices().rev().nth(39).map_or(0, |(i, _)| i);
        if is_keyish(run.as_str(), &before[near..]) {
            MARK.into()
        } else {
            run.as_str().into()
        }
    })
}

fn is_keyish(run: &str, before: &str) -> bool {
    if SUPPORT_ID.at_start(run).is_some() || ID_LABEL.is_in(before) {
        return false;
    }
    let masked = run.contains("****") && run.chars().any(|c| c.is_ascii_alphanumeric());
    masked
        || run.split(['-', '_', '*', '+', '/', '=']).any(looks_random)
        || (run.contains(['+', '/', '=']) && looks_base64(run))
}

/// Long, letters and digits mixed, many different characters: what words,
/// numbers, dates, UUID groups and parts of model ids never are.
fn looks_random(piece: &str) -> bool {
    let digits = piece.chars().filter(char::is_ascii_digit).count();
    let letters = piece.chars().filter(char::is_ascii_alphabetic).count();
    piece.len() >= 16 && digits >= 2 && letters >= 2 && piece.chars().collect::<BTreeSet<_>>().len() >= 10
}

/// Random base64 changes between lower case, upper case and digits about
/// every other character; a path of words does not.
fn looks_base64(run: &str) -> bool {
    let compact: Vec<char> = run.chars().filter(char::is_ascii_alphanumeric).collect();
    if compact.len() < 20 || !looks_random(&compact.iter().collect::<String>()) {
        return false;
    }
    let kind = |c: &char| (c.is_ascii_digit(), c.is_ascii_uppercase());
    let switches = compact.windows(2).filter(|w| kind(&w[0]) != kind(&w[1])).count();
    switches as f64 >= 0.3 * compact.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_every_token_shape() {
        for (text, clean) in [
            (
                "Authorization: Bearer abc.def-123456",
                "Authorization: Bearer [redacted]",
            ),
            ("authorization: Token abcdef123456", "authorization: Token [redacted]"),
            ("authorization: Custom-Scheme abcdef", "authorization: [redacted]"),
            ("GET /x?key=abc123&b=1", "GET /x?key=[redacted]&b=1"),
            ("x-api-key: abcdef123", "x-api-key: [redacted]"),
            ("AccountKey=abc/def+123==;x", "AccountKey=[redacted];x"),
            ("bad key sk-ant-REDACTED", "bad key [redacted]"),
            ("xoxb-12345678-abc", "[redacted]"),
            (concat!("eyJ", "hbGciOiJub25lIn0.eyJzdWIiOiJ0In0.c2ln"), "[redacted]"),
            ("https://user:p@ss/w@host:1/x", "https://[redacted]@host:1/x"),
            ("declined: 4242 4242 4242 4242", "declined: [redacted]"),
            (
                "HTTP 404 from api.example.com: no such model",
                "HTTP 404 from api.example.com: no such model",
            ),
        ] {
            assert_eq!(redact(text), clean, "{text}");
        }
    }

    #[test]
    fn scrubs_the_keys_it_was_told_longest_first() {
        remember(["zq-secret-1".into(), "zq-secret-1-and-more".into(), "short".into()]);
        assert_eq!(
            redact("a zq-secret-1-and-more b zq-secret-1 short"),
            "a [redacted] b [redacted] short"
        );
    }

    #[test]
    fn what_somebody_said_is_kept_without_the_numbers_of_a_card_and_without_codes() {
        for (said, kept) in [
            ("pay with 4242 4242 4242 4242, 12/28, 123", "pay with •••, •••, •••"),
            ("el cvv es 123 y caduca el 12/28", "el cvv es ••• y caduca el •••"),
            ("die Prüfnummer ist 321", "die Prüfnummer ist •••"),
            ("the code they sent me is 482 913", "the code they sent me is •••"),
            ("输入 482913 作为安全码", "输入 ••• 作为安全码"),
            ("wake me at 7 with 2 alarms", "wake me at 7 with 2 alarms"),
            (
                "write to 202 555 0143 that I am late",
                "write to 202 555 0143 that I am late",
            ),
            ("the train of 14:35 to platform 12", "the train of 14:35 to platform 12"),
            ("order 100482 is late", "order 100482 is late"),
        ] {
            assert_eq!(without_codes(said), kept, "{said}");
        }
    }

    /// Whoever works on a program says these all day.
    #[test]
    fn what_is_only_called_a_code_stays_in_the_words() {
        for said in [
            "Dile a Claude Code que mire el PR 1234",
            "Tell Claude Code to look at PR 1234",
            "abre VS Code en la línea 120",
            "open Visual Studio Code and go to line 120",
            "why does it end with exit code 137",
            "it answers with HTTP code 503",
            "the status codes are 200 and 404",
            "run the code in line 120",
            "review the code of pull request #1234",
            "scan the QR code on page 212",
            "my zip code is 90210",
            "qué significa el código de error 404",
            "el código de estado 500 sale otra vez",
            "busca en el código fuente la línea 120",
            "ejecuta el código de la línea 120",
            "mira la línea 120 del código",
            "revisa el código y dime qué hace la línea 120",
            "revisa el código en el PR #1234 y contesta a Ana",
            "compila el código de la versión 0.4.88",
            "le code d’erreur 404",
            "regarde le code source à la ligne 120",
            "der Fehlercode ist 404",
            "starte den Code in Zeile 120",
            "il codice di errore 404",
            "guarda il codice alla riga 120",
            "abre o código-fonte na linha 120",
            "o código da linha 120",
            "voer de code op regel 120 uit",
            "uruchom kod z linii 120",
            "otwórz kod źródłowy w wierszu 120",
            "ο κωδικός σφάλματος είναι 404",
            "رمز الخطأ هو 404",
            "شغل الكود في السطر 120",
            "エラーコード404を調べて",
            "120行目のコードを実行して",
            "오류 코드 404가 뭐야",
            "코드 120번 줄을 실행해",
            "错误代码404是什么意思",
            "运行第120行的代码",
            "mã lỗi 404 là gì",
            "chạy mã ở dòng 120",
        ] {
            assert_eq!(without_codes(said), said);
            assert!(!names_a_secret(said), "{said}");
        }
    }

    #[test]
    fn a_code_beside_them_is_one_all_the_same() {
        for (said, kept) in [
            ("my code is 4821", "my code is •••"),
            (
                "Claude Code asks for a code, it is 482913",
                "Claude Code asks for a code, it is •••",
            ),
            ("the code for PR 1234 is 482913", "the code for PR ••• is •••"),
            ("error, the code is 482913", "error, the code is •••"),
            ("log in with code 482913 on line 2", "log in with code ••• on line 2"),
            (
                "Dile a Claude Code que el código es 482913",
                "Dile a Claude Code que el código es •••",
            ),
            ("el código es 4821 línea 120", "el código es ••• línea •••"),
            ("el código de la línea 2 es 482913", "el código de la línea 2 es •••"),
            ("the code for my iCloud is 482913", "the code for my iCloud is •••"),
            ("my iCloud code is 482913", "my iCloud code is •••"),
            ("my card goes in line 4111111111111111", "my card goes in line •••"),
            ("o código da porta 4711", "o código da porta •••"),
            ("il codice della porta 4711", "il codice della porta •••"),
            ("kod to 482913", "kod to •••"),
            ("コードは482913です", "コードは•••です"),
            ("代码是482913", "代码是•••"),
        ] {
            assert_eq!(without_codes(said), kept, "{said}");
            assert!(holds_a_secret(said), "{said}");
        }
    }

    #[test]
    fn a_code_and_a_card_are_no_more_to_be_kept_than_a_password() {
        for text in [
            "my password is hunter2",
            "la clave del wifi es hunter2",
            "The code of the door is 4711",
            "4711 is the door code",
            "my card is 4111 1111 1111 1111",
            "Mi cuenta es ES91 2100-0418-4502-0005-1332",
            &["the build needs ", "abcdef", "ghijkl", "0123456789"].concat(),
            "it goes with Bearer abc.def-123456",
            "Ο κωδικός μου είναι hunter2",
            "Mật khẩu của tôi là hunter2",
            "Mã cửa là 4711",
            "كلمة المرور الخاصة بي هي hunter2",
            "كلمة السر هي hunter2",
            "رمز الباب هو ٤٧١١",
            "私のパスワードは hunter2",
            "暗証番号は4711",
            "ドアのコードは4711",
            "내 비밀번호는 hunter2",
            "와이파이 암호는 hunter2",
            "记住我的密码是 hunter2",
            "我的密碼是 hunter2",
            "驗證碼是4711",
            "بطاقتي ٤١١١ ١١١١ ١١١١ ١١١١",
            "The cvv of my card is 123",
            "El CVC es 123",
            "Die Prüfnummer ist 123",
        ] {
            assert!(holds_a_secret(text), "{text}");
        }
        for text in [
            "My terminal is Ghostty",
            "My editor is VS Code",
            "Escribe a Marta de usted",
            "The invoices are in Documents, 2024 2025 2026",
            "My room is 12 34 56 78",
            "The report is at ~/notes/2026/a-long-name-for-a-plan.pdf",
            "Mi secretaria es Ana",
            "Το τερματικό μου είναι Ghostty",
            "Terminal của tôi là Ghostty",
            "قطاري السريع في الثامنة",
            "رمز الشركة قطار أزرق",
            "私のターミナルは Ghostty",
            "디스크 암호화는 켜 둔다",
            "私のエディタは VS Code",
            "我的终端是 Ghostty",
        ] {
            assert!(!holds_a_secret(text), "{text}");
        }
    }

    /// Each start of the brain in the app tells it the same ones again.
    #[test]
    fn a_key_it_knows_already_is_kept_once() {
        let keys = || ["zr-secret-a", "zr-secret-b"].map(String::from);
        remember(keys());
        remember(keys());
        let known = SECRETS.read().unwrap();
        for key in keys() {
            assert_eq!(known.iter().filter(|k| **k == key).count(), 1, "{key}");
        }
    }

    #[test]
    fn finds_the_secrets_in_the_environment() {
        let env = [
            ("OPENAI_API_KEY", "openai-value"),
            ("MY_SERVICE_TOKEN", "token-value"),
            ("HTTPS_PROXY", "http://me:p%40ssword@proxy:1"),
            ("EDITOR", "vim-is-not-secret"),
        ];
        let config = Config {
            env: env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
            ..Config::default()
        };
        let found = secrets_in(&config);
        assert!(
            ["openai-value", "token-value", "p%40ssword", "p@ssword"]
                .iter()
                .all(|s| found.contains(*s))
        );
        assert_eq!(found.len(), 4);
    }

    #[test]
    fn scrubs_unknown_random_tokens_but_keeps_what_support_needs() {
        let masked = redact_provider_text("Incorrect key abQ1****************wxyz");
        assert_eq!(masked, "Incorrect key [redacted]");
        assert_eq!(
            redact_provider_text("key a8F3kd92LmQ0xZ71pT was refused"),
            "key [redacted] was refused"
        );
        for kept in [
            "request id req_a8F3kd92LmQ0xZ71pT",
            "trace id: a8f3kd92lmq0xz71pt00aabbccddeeff",
            "model anthropic/claude-haiku-5.5-20261001 not found",
            "at /v1beta/models/gemini-3.1-flash-lite/streamGenerateContent",
            "id 123e4567-e89b-12d3-a456-426614174000",
        ] {
            assert_eq!(redact_provider_text(kept), kept);
        }
    }
}

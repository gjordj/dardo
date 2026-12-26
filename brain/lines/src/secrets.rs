//! What a field hides, by what it is called.
//!
//! An app says that nobody may read a password only while there are dots in its field. Once a page shows it, its name
//! is all that is left to know it by, in the languages that Dardo hears and in the others of its windows.
//!
//! In doubt it is hidden. But whoever fills in a form has to see the rest of it: "Password hint" is no password.

use std::sync::LazyLock;

use dardo_text::pattern::Pattern;
use dardo_text::text::digit_value;
use dardo_text::unicode::{casefold, nfkc, without_marks};

use crate::field_names::{self as table, Row};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Secret {
    /// Not even whether something is in it is told.
    Password,
    /// The number, the date or the code of a card for paying.
    Card,
    /// A code that was sent to them.
    Code,
}

/// What a field is called. Empty is what its app does not say.
#[derive(Debug, Clone, Copy, Default)]
pub struct Names<'a> {
    /// What somebody reads there.
    read: [&'a str; 3],
    /// What its app or its page calls it inside.
    inside: [&'a str; 2],
}

impl<'a> Names<'a> {
    /// `read`: its title, its label and what stands in it while it is empty. A help text says more than what a field
    /// is for ("We never ask for your password"), so it counts only where nothing else is said.
    pub fn new(read: [&'a str; 3], help: &'a str, inside: [&'a str; 2]) -> Names<'a> {
        let is_said = read.iter().any(|name| !name.trim().is_empty());
        Names {
            read: if is_said { read } else { [help, "", ""] },
            inside,
        }
    }

    /// `None`: nothing in its names says that it hides something.
    pub fn hides(self) -> Option<Secret> {
        let is = self.asks();
        match () {
            () if is(&PASSWORD) => Some(Secret::Password),
            () if is(&CARD) || self.read.into_iter().any(is_like_a_card) => Some(Secret::Card),
            () if is(&CODE) || is(&CODE_ALONE) => Some(Secret::Code),
            () => None,
        }
    }

    /// Whether it is of a card where another field says that there is one: "Month" and "Number" say that of anything.
    /// `is_list`: one chooses there, as a month, and nobody a number.
    pub fn may_be_of_a_card(self, is_list: bool) -> bool {
        let is = self.asks();
        is(&CARD_DATE) || !is_list && is(&CARD_PART)
    }

    fn asks(self) -> impl Fn(&Kind) -> bool {
        let (read, inside) = (self.read.map(plain), self.inside.map(plain));
        move |kind| kind.is_named(&read, &inside)
    }
}

/// Whether something is in a field, by what its app says is in it. Before somebody writes there it can say "MM/YY" or
/// "__/__", and a list "Month".
pub fn is_filled(value: &str) -> bool {
    let has = |is_such: fn(char) -> bool| value.chars().any(is_such);
    let is_a_name = || CARD_DATE.is.are_in(&plain(value));
    has(char::is_numeric) || has(char::is_alphabetic) && !is_a_name() || has(is_a_dot)
}

/// What stands for a letter that nobody may read.
fn is_a_dot(sign: char) -> bool {
    matches!(sign, '•' | '●' | '*' | '∗')
}

/// "1234 1234 1234 1234", as a field shows what to write there.
fn is_like_a_card(name: &str) -> bool {
    let stands_for_a_digit = |sign: &char| sign.is_numeric() || is_a_dot(*sign) || matches!(sign, 'x' | 'X' | '_');
    let signs: Vec<char> = name
        .chars()
        .filter(|sign| !matches!(sign, ' ' | '-' | '\u{a0}'))
        .collect();
    matches!(signs.len(), 15 | 16) && signs.iter().all(stands_for_a_digit)
}

static PASSWORD: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[
        &table::PASSWORDS,
        table::PASSWORDS_ELSEWHERE,
        table::PASSWORDS_OF_A_MAIL,
    ]),
    is_not: Words::of(&[&table::NO_PASSWORDS, &table::SEARCHES]),
    asks_who: Some(Who::new()),
    inside: Inside::NothingBut(nothing_but_a_password()),
});
static CARD: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::CARDS, table::CARDS_ELSEWHERE]),
    is_not: Words::of(&[&table::NO_CARDS, table::NO_CARDS_ELSEWHERE, &table::SEARCHES]),
    asks_who: None,
    inside: Inside::Always,
});
static CARD_DATE: LazyLock<Kind> = LazyLock::new(|| Kind::beside_a_card(&table::CARD_DATES));
static CARD_PART: LazyLock<Kind> = LazyLock::new(|| Kind::beside_a_card(&table::CARD_PARTS));
/// Whoever reads such a name knows which code it is, whatever else stands there: "Scan the QR code and enter the code".
static CODE: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::CODES, table::CODES_ELSEWHERE]),
    is_not: Words::of(&[&table::SEARCHES]),
    asks_who: None,
    inside: Inside::Unless(Words::of(&[&table::NO_CODES]).but(&table::GIFTS)),
});
static CODE_ALONE: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::CODES_ALONE]),
    is_not: Words::of(&[&table::NO_CODES, &table::SEARCHES]).but(&table::GIFTS),
    asks_who: None,
    inside: Inside::Always,
});

/// What one kind of secret is called, and what has such a word in it and is none.
struct Kind {
    is: Words,
    is_not: Words,
    /// Another thing that is asked for with such a word.
    asks_who: Option<Who>,
    inside: Inside,
}

/// Where it counts what a page calls its field inside.
enum Inside {
    Always,
    /// Where nobody reads anything, or when it is nothing but this: a page calls its field for an e-mail
    /// "forgotPasswordEmail". A password that shows dots needs no name.
    NothingBut(Pattern),
    /// Where nobody reads one of these: "Country code" is what it says, also when it is `otp_country_code` inside.
    Unless(Words),
}

impl Kind {
    fn beside_a_card(is: &Row) -> Kind {
        Kind {
            is: Words::of(&[is]),
            is_not: Words::of(&[
                &table::NO_CARDS,
                table::NO_CARDS_ELSEWHERE,
                &table::NO_CARD_DATES,
                &table::SEARCHES,
            ]),
            asks_who: None,
            inside: Inside::Always,
        }
    }

    /// The names as [`plain`] writes them. What somebody reads there says more than what it is called inside.
    fn is_named(&self, read: &[String], inside: &[String]) -> bool {
        let asks_who = |name: &str| self.asks_who.as_ref().is_some_and(|who| who.is_asked_in(name));
        let is_none = |name: &String| self.is_not.are_in(name) || asks_who(name);
        let is_one = |name: &String| self.is.are_in(name) && !is_none(name);
        let says_something = |name: &String| !name.trim().is_empty();
        let counts = |name: &String| match &self.inside {
            Inside::Always => true,
            Inside::NothingBut(it) => !read.iter().any(says_something) || it.is_whole(name),
            Inside::Unless(others) => !read.iter().any(|name| others.are_in(name)),
        };
        let is_named = read.iter().any(is_one) || inside.iter().any(|name| is_one(name) && counts(name));
        is_named && !read.iter().any(is_none)
    }
}

/// " new password " and " id password 0 ", and not " reset password ".
fn nothing_but_a_password() -> Pattern {
    let around = format!("(?:(?:{}) )*", table::AROUND_PASSWORD_INSIDE);
    Pattern::plain(&format!(" {around}(?:{}) {around}", table::PASSWORD_INSIDE))
}

/// "Enter your email to reset your password" asks who they are. "Email password" and "Contraseña del correo" say what a
/// password opens.
struct Who {
    is: Words,
    opens: Pattern,
}

impl Who {
    fn new() -> Who {
        let any_of = |rows: &[&'static str]| {
            let names = rows.iter().flat_map(|names| names.split('|')).map(str::trim);
            let parts = names.filter(|name| !name.is_empty() && !name.starts_with(['=', '^']));
            let parts: Vec<String> = parts.map(|name| plain(name).trim().to_owned()).collect();
            parts.join("|")
        };
        let who = any_of(&table::WHO);
        let opens = any_of(&[&table::OPENS[..], table::OPENS_ELSEWHERE].concat());
        let [opened, of_a_mail] = [table::OPENED, table::PASSWORDS_OF_A_MAIL].map(any_of);
        // Up to the end of its word, which has endings there: "Пароль от e-mail".
        let elsewhere = format!("(?:{})[^ ]*", any_of(table::PASSWORDS_ELSEWHERE));
        // In English what stands after it has to do with one: "Password recovery email", "forgotPasswordEmail".
        let [password, not_english] =
            [&table::PASSWORDS[..], &table::PASSWORDS[1..]].map(|rows| format!("{}|{elsewhere}", any_of(rows)));
        // In the languages of India what a password opens stands before it, whatever comes between: "Email का पासवर्ड".
        let india = format!("(?:{who})(?: [a-z]+)?(?: [\u{900}-\u{d7f}]+){{1,6}} (?:{password})");
        Who {
            is: Words::of(&[&table::WHO]),
            opens: Pattern::plain(&format!(
                "(?:{who})(?: (?:{opened})){{0,3}}[ の的]?(?:{password})|(?:{not_english}) ?(?:{who})\
                 |(?:{password})(?: (?:{opens})){{1,4}} (?:{who})|{india}|{of_a_mail}"
            )),
        }
    }

    /// `name`: as [`plain`] writes it.
    fn is_asked_in(&self, name: &str) -> bool {
        self.is.are_in(name) && !self.opens.is_in(name)
    }
}

/// Of the table.
struct Words {
    whole: Vec<String>,
    begin: Vec<String>,
    /// Any of them. Those with a space at both ends are words of their own. `None`: there is none, for a pattern of
    /// nothing is in every name.
    parts: Option<Pattern>,
    /// Beside one of these none of them counts.
    but: Option<Box<Words>>,
}

impl Words {
    fn of(rows: &[&[&str]]) -> Words {
        let (mut whole, mut begin, mut parts) = (vec![], vec![], vec![]);
        let written = rows
            .iter()
            .flat_map(|row| row.iter())
            .flat_map(|names| names.split('|'));
        for name in written.map(str::trim).filter(|name| !name.is_empty()) {
            match name.split_at_checked(1) {
                Some(("=", name)) => whole.push(plain(name)),
                Some(("^", name)) => begin.push(plain(name)),
                Some(("*", name)) => parts.push(plain(name).trim().to_owned()),
                _ => parts.push(plain(name)),
            }
        }
        // They hold letters, zeros and spaces only, which mean themselves in a pattern.
        let parts = (!parts.is_empty()).then(|| Pattern::plain(&parts.join("|")));
        Words {
            whole,
            begin,
            parts,
            but: None,
        }
    }

    fn but(self, row: &Row) -> Words {
        Words {
            but: Some(Box::new(Words::of(&[row]))),
            ..self
        }
    }

    /// `name`: as [`plain`] writes it.
    fn are_in(&self, name: &str) -> bool {
        let is_there = self.whole.iter().any(|whole| whole == name)
            || self.begin.iter().any(|begin| name.starts_with(begin.as_str()))
            || self.parts.as_ref().is_some_and(|parts| parts.is_in(name));
        is_there && !self.but.as_ref().is_some_and(|but| but.are_in(name))
    }
}

/// " card number " for "cardNumber", "card-number" and "Card Number:", and a 0 for every number.
fn plain(name: &str) -> String {
    let mut out = String::from(" ");
    let mut last = Sign::Other;
    for c in nfkc(name).chars() {
        let now = Sign::of(c);
        if now.begins_a_word_after(last) && !out.ends_with(' ') {
            out.push(' ');
        }
        match now {
            Sign::Digit if last == Sign::Digit => {}
            Sign::Digit => out.push('0'),
            Sign::Other => {}
            // The Turkish one without a dot is no i with a mark, but its capital is the I of all others.
            _ if c == 'ı' => out.push('i'),
            _ => out.push(c),
        }
        last = now;
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    without_marks(&casefold(&out))
}

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Digit,
    Small,
    Capital,
    /// Of a script without capitals.
    Letter,
    Other,
}

impl Sign {
    fn of(c: char) -> Sign {
        match () {
            () if digit_value(c).is_some() => Sign::Digit,
            () if c.is_lowercase() => Sign::Small,
            () if c.is_uppercase() => Sign::Capital,
            () if c.is_alphabetic() => Sign::Letter,
            () => Sign::Other,
        }
    }

    /// Also what is no part of a word, which ends the one before it.
    fn begins_a_word_after(self, last: Sign) -> bool {
        match (last, self) {
            (Sign::Small | Sign::Capital, Sign::Small) | (Sign::Capital, Sign::Capital) => false,
            (last, now) => last != now || now == Sign::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use dardo_text::Language;

    use super::*;

    fn read(name: &str) -> Option<Secret> {
        Names::new([name, "", ""], "", ["", ""]).hides()
    }

    #[test]
    fn a_name_is_the_same_however_it_is_written() {
        for (name, words) in [
            ("cardNumber", " card number "),
            ("card-number", " card number "),
            ("  Card\u{a0}Number: *", " card number "),
            ("CARD_NUMBER", " card number "),
            ("cvv2", " cvv 0 "),
            ("Dígito 12 de 16", " digito 0 de 0 "),
            ("Ｐａｓｓｗｏｒｄ", " password "),
            ("SMS인증번호", " sms 인증번호 "),
            ("كَلِمَة المرور", " كلمة المرور "),
            ("Kart numarası", " kart numarasi "),
            ("KART NUMARASI", " kart numarasi "),
            ("", " "),
            ("***", " "),
        ] {
            assert_eq!(plain(name), words, "{name:?}");
        }
    }

    /// One without a word would be in every name.
    #[test]
    fn no_name_of_the_table_is_empty() {
        for kind in [&PASSWORD, &CARD, &CARD_DATE, &CARD_PART, &CODE, &CODE_ALONE] {
            for words in [&kind.is, &kind.is_not] {
                assert!(
                    words
                        .whole
                        .iter()
                        .chain(&words.begin)
                        .all(|name| !name.trim().is_empty())
                );
                assert!(!words.are_in("") && !words.are_in(" ") && !words.are_in(" qqq "));
            }
        }
    }

    /// None of them is a name of another table as well, nor one of those that are none.
    #[test]
    fn every_name_of_a_table_is_one_of_its_kind() {
        for (tables, secret) in [
            ([&table::PASSWORDS[..], table::PASSWORDS_ELSEWHERE], Secret::Password),
            ([table::PASSWORDS_OF_A_MAIL, &[]], Secret::Password),
            ([&table::CARDS[..], table::CARDS_ELSEWHERE], Secret::Card),
            ([&table::CODES[..], table::CODES_ELSEWHERE], Secret::Code),
            ([&table::CODES_ALONE[..], &[]], Secret::Code),
        ] {
            let names = tables.concat();
            for name in names
                .iter()
                .flat_map(|names| names.split('|'))
                .filter(|name| !name.is_empty())
            {
                assert_eq!(read(name.trim_start_matches(['=', '^', '*'])), Some(secret), "{name}");
            }
        }
    }

    #[test]
    fn a_password_is_known_by_its_name_in_every_language() {
        let names = [
            "Password",
            "Contraseña",
            "Mot de passe",
            "Passwort",
            "Password",
            "Senha",
            "Wachtwoord",
            "Hasło",
            "Κωδικός πρόσβασης",
            "كلمة المرور",
            "パスワード",
            "비밀번호",
            "密码",
            "Mật khẩu",
        ];
        assert_eq!(names.len(), Language::ALL.len());
        for name in names {
            assert_eq!(read(name), Some(Secret::Password), "{name}");
        }
    }

    #[test]
    fn a_password_that_a_page_shows_is_one_and_an_ordinary_field_is_none() {
        for name in [
            "Your password",
            "New password (at least 8 characters)",
            "confirm_password",
            "newPassword",
            "Wi-Fi password",
            "Password (you find it on your router)",
            "Repite la contraseña",
            "Contrasena",
            "Clave",
            "Clave de acceso",
            "Contraseña de usuario",
            "Votre mot de passe",
            "WLAN-Passwort bestätigen",
            "Chiave di accesso",
            "Palavra-passe",
            "Nieuw wachtwoord",
            "Powtórz hasło",
            "ΚΩΔΙΚΟΣ",
            "新しいパスワード",
            "새 암호",
            "確認密碼",
            // What it opens.
            "Email password",
            "Your e-mail password",
            "Email account password",
            "emailPassword",
            "Password for your email account",
            "Contraseña del correo",
            "Contraseña de tu correo electrónico",
            "Contraseña de la cuenta de correo",
            "Mot de passe de votre adresse mail",
            "Mot de passe e-mail",
            "E-Mail-Passwort",
            "Passwort für Ihre E-Mail",
            "Passwort Ihrer E-Mail-Adresse",
            "Password dell’email",
            "Senha do e-mail",
            "Wachtwoord van je e-mail",
            "Hasło do poczty e-mail",
            "Κωδικός πρόσβασης ηλεκτρονικού ταχυδρομείου",
            "كلمة مرور البريد الإلكتروني",
            "メールアドレスのパスワード",
            "이메일 비밀번호",
            "您的邮箱密码",
            "Mật khẩu email",
        ] {
            assert_eq!(read(name), Some(Secret::Password), "{name}");
        }
        for name in [
            "",
            "Enter your email to reset your password",
            "Username or e-mail, to get a new password",
            "Introduce tu correo para restablecer la contraseña",
            "Usuario o correo para recuperar la contraseña",
            "Votre adresse e-mail, pour un nouveau mot de passe",
            "E-Mail-Adresse, um das Passwort zurückzusetzen",
            "Il tuo nome utente, per una nuova password",
            "Nome de usuário para recuperar a senha",
            "Je gebruikersnaam voor een nieuw wachtwoord",
            "Podaj adres e-mail, aby zmienić hasło",
            "Όνομα χρήστη για νέο κωδικό πρόσβασης",
            "البريد الإلكتروني لاستعادة كلمة المرور",
            "パスワード再設定用のメールアドレス",
            "비밀번호를 찾으려면 이메일을 입력하세요",
            "输入您的邮箱以重置密码",
            "Nhập email để đặt lại mật khẩu",
            "Password recovery email",
            "Email for password reset",
            "forgotPasswordEmail",
            "To reset your password, enter your email",
            "Email or username, not your password",
            "¿Has olvidado la contraseña? Escribe tu correo",
            "Passwort vergessen? Deine E-Mail-Adresse",
            "Envía la contraseña a tu correo",
            "Manda la password alla tua email",
            "Passenger",
            "Passport number",
            "Boarding pass",
            "Compass heading",
            "Password hint",
            "Search passwords",
            "Buscar contraseñas",
            "Palabra clave",
            "Palabras clave del anuncio",
            "Punto clave",
            "Parola chiave",
            "Palavra-chave",
            "Desenhar",
            "Código postal",
            "Κωδικός προϊόντος",
            "암호화폐",
            "Security",
            "Email",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    #[test]
    fn the_number_and_the_code_of_a_card_are_known_in_every_language() {
        let names = [
            ("Card number", "Security code"),
            ("Número de tarjeta", "Código de seguridad"),
            ("Numéro de carte", "Code de sécurité"),
            ("Kartennummer", "Sicherheitscode"),
            ("Numero di carta", "Codice di sicurezza"),
            ("Número do cartão", "Código de segurança"),
            ("Kaartnummer", "Beveiligingscode"),
            ("Numer karty", "Kod bezpieczeństwa"),
            ("Αριθμός κάρτας", "Κωδικός ασφαλείας"),
            ("رقم البطاقة", "رمز الأمان"),
            ("カード番号", "セキュリティコード"),
            ("카드 번호", "보안 코드"),
            ("卡号", "安全码"),
            ("Số thẻ", "Mã bảo mật"),
        ];
        assert_eq!(names.len(), Language::ALL.len());
        for (number, code) in names {
            assert_eq!(read(number), Some(Secret::Card), "{number}");
            assert_eq!(read(code), Some(Secret::Code), "{code}");
        }
    }

    #[test]
    fn a_code_that_was_sent_is_known_in_every_language() {
        let names = [
            "Verification code",
            "Código de verificación",
            "Code de vérification",
            "Bestätigungscode",
            "Codice di verifica",
            "Código de verificação",
            "Verificatiecode",
            "Kod weryfikacyjny",
            "Κωδικός επαλήθευσης",
            "رمز التحقق",
            "認証コード",
            "인증번호",
            "验证码",
            "Mã xác minh",
        ];
        assert_eq!(names.len(), Language::ALL.len());
        for name in names {
            assert_eq!(read(name), Some(Secret::Code), "{name}");
        }
    }

    /// Dardo hears none of these, but its windows speak them, and a page can be in any.
    #[test]
    fn all_of_them_are_known_in_the_other_languages_of_the_windows() {
        let names: [(&str, &str, &str, &str); 29] = [
            (
                "Contrasenya",
                "Número de targeta",
                "Codi de seguretat",
                "Codi de verificació",
            ),
            ("Heslo", "Číslo platební karty", "Bezpečnostní kód", "Ověřovací kód"),
            (
                "Nové heslo",
                "Číslo platobnej karty",
                "Bezpečnostný kód",
                "Overovací kód",
            ),
            ("Adgangskode", "Kortnummer", "Sikkerhedskode", "Bekræftelseskode"),
            ("Passord", "Kortnummer", "Sikkerhetskode", "Bekreftelseskode"),
            ("Lösenord", "Kortnummer", "Säkerhetskod", "Verifieringskod"),
            ("Salasana", "Kortin numero", "Turvakoodi", "Vahvistuskoodi"),
            ("Lozinka", "Broj kartice", "Sigurnosni kod", "Kod za potvrdu"),
            ("Geslo", "Številka kartice", "Varnostna koda", "Potrditvena koda"),
            ("Jelszó", "Kártyaszám", "Biztonsági kód", "Megerősítő kód"),
            (
                "Parola nouă",
                "Numărul cardului",
                "Cod de securitate",
                "Cod de verificare",
            ),
            ("Пароль", "Номер карты", "Код безопасности", "Код подтверждения"),
            ("Новий пароль", "Номер картки", "Код безпеки", "Код підтвердження"),
            ("Şifre", "Kart numarası", "Güvenlik kodu", "Doğrulama kodu"),
            ("Kata sandi", "Nomor kartu", "Kode keamanan", "Kode verifikasi"),
            ("Kata laluan", "Nombor kad", "Kod keselamatan", "Kod pengesahan"),
            ("סיסמה", "מספר כרטיס", "קוד אבטחה", "קוד אימות"),
            ("पासवर्ड", "कार्ड नंबर", "सुरक्षा कोड", "सत्यापन कोड"),
            ("संकेतशब्द", "कार्ड क्रमांक", "सुरक्षा कोड", "पडताळणी कोड"),
            ("পাসওয়ার্ড", "কার্ড নম্বর", "নিরাপত্তা কোড", "যাচাইকরণ কোড"),
            ("પાસવર્ડ", "કાર્ડ નંબર", "સુરક્ષા કોડ", "ચકાસણી કોડ"),
            ("ਪਾਸਵਰਡ", "ਕਾਰਡ ਨੰਬਰ", "ਸੁਰੱਖਿਆ ਕੋਡ", "ਪੁਸ਼ਟੀਕਰਨ ਕੋਡ"),
            ("ପାସୱାର୍ଡ", "କାର୍ଡ ନମ୍ବର", "ସୁରକ୍ଷା କୋଡ", "ଯାଞ୍ଚ କୋଡ"),
            ("கடவுச்சொல்", "அட்டை எண்", "பாதுகாப்புக் குறியீடு", "சரிபார்ப்புக் குறியீடு"),
            ("పాస్‌వర్డ్", "కార్డ్ నంబర్", "భద్రతా కోడ్", "ధృవీకరణ కోడ్"),
            ("ಪಾಸ್‌ವರ್ಡ್", "ಕಾರ್ಡ್ ಸಂಖ್ಯೆ", "ಭದ್ರತಾ ಕೋಡ್", "ಪರಿಶೀಲನಾ ಕೋಡ್"),
            ("പാസ്‌വേഡ്", "കാർഡ് നമ്പർ", "സുരക്ഷാ കോഡ്", "സ്ഥിരീകരണ കോഡ്"),
            ("รหัสผ่าน", "หมายเลขบัตร", "รหัสความปลอดภัย", "รหัสยืนยัน"),
            ("پاس ورڈ", "کارڈ نمبر", "سیکیورٹی کوڈ", "تصدیقی کوڈ"),
        ];
        for (password, card, code, sent) in names {
            assert_eq!(read(password), Some(Secret::Password), "{password}");
            assert_eq!(read(card), Some(Secret::Card), "{card}");
            assert_eq!(read(code), Some(Secret::Code), "{code}");
            assert_eq!(read(sent), Some(Secret::Code), "{sent}");
        }
    }

    #[test]
    fn there_they_are_known_beside_other_words_and_in_capitals() {
        for (name, secret) in [
            ("Potvrďte heslo", Secret::Password),
            ("Nytt lösenord (minst 8 tecken)", Secret::Password),
            ("Salasanan vahvistus", Secret::Password),
            ("Введите пароль", Secret::Password),
            ("ŞİFRE", Secret::Password),
            ("PAROLANIZI GİRİN", Secret::Password),
            ("Şifrenizi girin", Secret::Password),
            ("Yeni şifre (tekrar)", Secret::Password),
            ("E-posta şifresi", Secret::Password),
            ("Passord (minst 8 sifre)", Secret::Password),
            ("Masukkan sandi", Secret::Password),
            // Without the sign that keeps two letters apart.
            ("పాస్వర్డ్", Secret::Password),
            ("ಪಾಸ್ವರ್ಡ್", Secret::Password),
            ("പാസ്വേഡ്", Secret::Password),
            ("Číslo kreditní karty", Secret::Card),
            ("Kreditkortsnummer", Secret::Card),
            ("Luottokortin numero", Secret::Card),
            ("Bankkártya száma", Secret::Card),
            ("Номер кредитной карты", Secret::Card),
            ("KREDİ KARTI NUMARASI", Secret::Card),
            ("Nomor kartu kredit", Secret::Card),
            ("क्रेडिट कार्ड नंबर", Secret::Card),
            ("หมายเลขบัตรเครดิต", Secret::Card),
            ("Введите код из СМС", Secret::Code),
        ] {
            assert_eq!(read(name), Some(secret), "{name}");
        }
        // A word in Italian, somebody's name, and digits in Norwegian.
        for name in [
            "Parola",
            "Write to Sandi",
            "Mobilnummer (8 sifre)",
            "Postnummer (4 sifre)",
            "De siste fire sifrene",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    /// In most of them "e-mail" is a word as in English, and who has lost a password is asked for it.
    #[test]
    fn there_the_password_of_a_mail_is_one_and_the_mail_for_a_password_is_none() {
        for name in [
            "Contrasenya del teu e-mail",
            "Heslo pro e-mail",
            "Heslo pre váš e-mail",
            "E-mail-adgangskode",
            "Adgangskode til e-mail",
            "Passordet til din e-mail",
            "Lösenord till e-mail",
            "Email-tilin salasana",
            "Lozinka za e-mail",
            "Lozinka za vašu e-mail adresu",
            "Geslo vašega e-mail računa",
            "Jelszó az e-mail fiókhoz",
            "E-mail fiók jelszava",
            "Parola contului dvs. de e-mail",
            "Parola pentru e-mail",
            "Parola e-mail",
            "Пароль от e-mail",
            "Пароль для email",
            "Пароль e-mail",
            "Пароль электронной почты (e-mail)",
            "Пароль від e-mail",
            "E-mail hesabı şifresi",
            "E-mail şifre",
            "E-mail parolası",
            "Kata sandi email",
            "Kata sandi untuk email",
            "Sandi email",
            "Kata laluan akaun email",
            "סיסמה ל-email",
            "סיסמת ה-email",
            "Email का पासवर्ड",
            "Email ID का पासवर्ड",
            "Email साठी पासवर्ड",
            "Email এর পাসওয়ার্ড",
            "Email માટે પાસવર્ડ",
            "Email ਦਾ ਪਾਸਵਰਡ",
            "Email ପାଇଁ ପାସୱାର୍ଡ",
            "Email க்கான கடவுச்சொல்",
            "Email కోసం పాస్‌వర్డ్",
            "Email ಗಾಗಿ ಪಾಸ್‌ವರ್ಡ್",
            "Email ന്റെ പാസ്‌വേഡ്",
            "รหัสผ่านของ email",
            "Email کا پاس ورڈ",
            // Some of them take the word of English for a password, too.
            "Password til e-mail",
            "Password untuk email",
        ] {
            assert_eq!(read(name), Some(Secret::Password), "{name}");
        }
        for name in [
            "Email для восстановления пароля",
            "Забыли пароль? Введите email",
            "Забыли пароль? Ваш e-mail",
            "Отправить пароль на e-mail",
            "E-mail til nulstilling af adgangskode",
            "Glemt adgangskode? Din e-mail",
            "Zapomenuté heslo? Zadejte e-mail",
            "E-mail za novu lozinku",
            "E-mail cím a jelszó visszaállításához",
            "Yeni şifre için e-mail",
            "Email untuk mengatur ulang kata sandi",
            "Kirim kata sandi ke email",
            "Lupa kata sandi? Masukkan alamat email",
            "पासवर्ड के लिए email",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    #[test]
    fn there_a_card_that_pays_nothing_is_none_either() {
        for name in [
            "Número de targeta sanitària",
            "Číslo karty pojištěnce",
            "Kørekortnummer",
            "ID-kortnummer",
            "Henkilökortin numero",
            "Broj kartice zdravstvenog osiguranja",
            "Številka kartice zvestobe",
            "Lakcímkártya száma",
            "Numărul cardului de sănătate",
            "Номер карты лояльности",
            "Номер картки лояльності",
            "SIM kart numarası",
            "Nomor Kartu Keluarga",
            "Nombor kad pengenalan",
            "מספר כרטיס עלייה למטוס",
            "आधार कार्ड नंबर",
            "पॅन कार्ड क्रमांक",
            "আইডি কার্ড নম্বর",
            "આધાર કાર્ડ નંબર",
            "ਆਧਾਰ ਕਾਰਡ ਨੰਬਰ",
            "ଆଧାର କାର୍ଡ ନମ୍ବର",
            "அடையாள அட்டை எண்",
            "ఆధార్ కార్డు నంబర్",
            "ಆಧಾರ್ ಕಾರ್ಡ್ ಸಂಖ್ಯೆ",
            "തിരിച്ചറിയൽ കാർഡ് നമ്പർ",
            "หมายเลขบัตรประชาชน",
            "شناختی کارڈ نمبر",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    #[test]
    fn what_is_of_a_card_is_hidden_and_an_ordinary_field_is_not() {
        for (name, secret) in [
            ("Credit card number *", Secret::Card),
            ("cardNumber", Secret::Card),
            ("cc-number", Secret::Card),
            ("Credit or debit card", Secret::Card),
            ("CVV2", Secret::Card),
            ("CVC / CVV", Secret::Card),
            ("MM / YY", Secret::Card),
            ("MM/AA", Secret::Card),
            ("Card expiration date", Secret::Card),
            ("1234 1234 1234 1234", Secret::Card),
            ("Card number to pay with", Secret::Card),
            ("•••• •••• •••• ••••", Secret::Card),
            ("Nº de la tarjeta", Secret::Card),
            ("N° de carte bancaire", Secret::Card),
            ("Kreditkartennummer", Secret::Card),
            ("Cryptogramme visuel", Secret::Card),
            ("银行卡号", Secret::Card),
            ("Code", Secret::Code),
            ("Enter the 6-digit code", Secret::Code),
            ("Digit 1 of 6", Secret::Code),
            ("one-time-code", Secret::Code),
            ("otpInput", Secret::Code),
            ("2FA code", Secret::Code),
            // Of a meeting as well.
            ("PASSCODE", Secret::Code),
            ("Introduce el código que te hemos enviado", Secret::Code),
            ("mTAN", Secret::Code),
            ("ワンタイムパスワード", Secret::Password),
        ] {
            assert_eq!(read(name), Some(secret), "{name}");
        }
        for name in [
            "Card title",
            "Search cards",
            "Business card",
            "Name on card",
            "Name on credit card",
            "Cardholder name",
            "Titular de la tarjeta",
            "クレジットカード名義",
            // Vietnamese without its accents says "card number".
            "Write it so the others know",
            "Library card number",
            "Número de la tarjeta de embarque",
            "Número de pedido",
            "Order number",
            "Account number",
            "Phone number",
            "Passport number",
            "+1 202 555 0143",
            "Código postal",
            "Zip code",
            "Postleitzahl",
            "Promo code",
            "Código promocional",
            "Country code",
            "Code snippet",
            "Codec",
            "Security",
            "Security question",
            "Total",
            "Amount",
            "Importe",
            "Date of birth",
            "DD/MM/YYYY",
            "Month",
            "Number",
            "邮政编码",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }

    #[test]
    fn beside_the_number_of_a_card_a_date_is_that_of_the_card() {
        let is_one = |name, is_list| Names::new([name, "", ""], "", ["", ""]).may_be_of_a_card(is_list);
        for name in [
            "Month",
            "Expiration year",
            "Exp. date",
            "MM/YYYY",
            "Mes",
            "Caducidad",
            "Válida hasta",
            "Date d’expiration",
            "Gültig bis",
            "Scadenza",
            "Validade",
            "Vervaldatum",
            "Data ważności",
            "Ημερομηνία λήξης",
            "تاريخ الانتهاء",
            "有効期限",
            "유효기간",
            "有效期",
            "Ngày hết hạn",
        ] {
            assert!(is_one(name, true) && is_one(name, false), "{name}");
        }
        for name in ["Card", "PIN", "Datos de la tarjeta", "Kartendaten", "カード"] {
            assert!(!is_one(name, true) && is_one(name, false), "{name}");
        }
        for name in [
            // Of the house.
            "Number",
            "Número",
            "Nº",
            "Nummer",
            "Nr.",
            "番号",
            "Month of birth",
            "Mes de nacimiento",
            "Name on card",
            "Country",
            "Email",
            "Phone number",
            "Quantity",
            "Total",
            "Amount to pay this month",
            "Importe de este mes",
            "Betrag im Monat",
            "Monthly newsletter",
            "",
        ] {
            assert!(!is_one(name, true) && !is_one(name, false), "{name}");
        }
    }

    #[test]
    fn what_shows_what_to_write_is_not_there_yet() {
        for value in [
            "",
            " ",
            "MM/YY",
            "MM / AAAA",
            "__/__",
            "____ ____",
            "Month",
            "Mes",
            "--",
            "Año",
        ] {
            assert!(!is_filled(value), "{value}");
        }
        for value in ["4242", "03", "3 / 28", "March", "marzo", "••••", "٣", "A7K2"] {
            assert!(is_filled(value), "{value}");
        }
    }

    #[test]
    fn what_somebody_reads_there_says_more_than_what_a_page_calls_it() {
        let hides = |read, help, inside| Names::new(read, help, inside).hides();
        assert_eq!(hides(["", "", ""], "", ["", "user-password"]), Some(Secret::Password));
        assert_eq!(
            hides(["", "", "Your password"], "", ["f12", ""]),
            Some(Secret::Password)
        );
        assert_eq!(hides(["", "Search", ""], "", ["password-list", ""]), None);
        assert_eq!(
            hides(["Email", "", ""], "", ["reset_password_request_form_email", ""]),
            None
        );
        assert_eq!(
            hides(["", "Name of the network", ""], "", ["wifi-password-name", ""]),
            None
        );
        assert_eq!(
            hides(["", "", "••••••••"], "", ["password", ""]),
            Some(Secret::Password),
            "dots say nothing"
        );
        assert_eq!(hides(["Your card", "", ""], "", ["cc-number", ""]), Some(Secret::Card));
        assert_eq!(
            hides(["", "", ""], "Type your password", ["", ""]),
            Some(Secret::Password)
        );
        assert_eq!(
            hides(["Email", "", ""], "We never ask for your password", ["", ""]),
            None
        );
    }

    #[test]
    fn a_page_that_calls_it_a_password_and_nothing_else_has_one_there() {
        let hides = |read, inside| Names::new([read, "", ""], "", ["f12", inside]).hides();
        for inside in [
            "password",
            "new-password",
            "login_password",
            "userPassword",
            "user[password_confirmation]",
            "id_password2",
            "signInForm:password",
            "Passwd",
            "confirm-pwd",
            "passphrase",
            "pass-word",
        ] {
            // By this name alone nobody knows: in Italian it is a word.
            assert_eq!(hides("Parola", inside), Some(Secret::Password), "{inside}");
        }
        for inside in [
            "",
            "forgotPasswordEmail",
            "reset-password",
            "wifi-password-name",
            "password-list",
            "password-search",
            "passwordless",
        ] {
            assert_eq!(hides("Parola", inside), None, "{inside}");
        }
        for (read, inside, secret) in [
            ("Lösenord", "new-password", Some(Secret::Password)),
            ("Пароль", "login_password", Some(Secret::Password)),
            ("E-post", "forgotPasswordEmail", None),
            ("Search", "password-list", None),
            ("Search", "password", None),
            ("Email", "password", None),
            ("Password hint", "password", None),
        ] {
            assert_eq!(hides(read, inside), secret, "{read} {inside}");
        }
    }

    #[test]
    fn a_code_that_is_no_secret_can_be_read_whatever_its_page_calls_it() {
        let hides = |read, inside| Names::new([read, "", ""], "", ["", inside]).hides();
        for name in [
            "Promo code",
            "Discount code (optional)",
            "Zip code",
            "Country code",
            "Barcode",
            "QR code",
            "Código QR",
            "Código postal",
            "Código de descuento",
            "Code promo",
            "Rabattcode",
            "Aktionscode",
            "Codice sconto",
            "Código do produto",
            "Kortingscode",
            "Actiecode",
            "Kod pocztowy",
            "Κωδικός προσφοράς",
            "رمز الخصم",
            "クーポンコード",
            "우편번호",
            "优惠码",
            "Mã giảm giá",
        ] {
            assert_eq!(hides(name, "code"), None, "{name}");
        }
        for (name, inside, secret) in [
            ("6 digits", "otp", Secret::Code),
            ("Code", "code", Secret::Code),
            ("Enter the code we sent to your e-mail", "code", Secret::Code),
            // Where they switch on the second step.
            (
                "Enter the 6 digits from the app after scanning the QR code",
                "otp",
                Secret::Code,
            ),
            (
                "Escribe las 6 cifras que salen tras escanear el código QR",
                "totp",
                Secret::Code,
            ),
            ("Scannez le code QR puis saisissez les 6 chiffres", "code", Secret::Code),
            (
                "Inserisci le 6 cifre dopo la scansione del codice QR",
                "one-time-code",
                Secret::Code,
            ),
            // With it a bank lets money go.
            ("Transaktionscode", "code", Secret::Code),
            ("Transactiecode", "code", Secret::Code),
            // Whoever reads one can use it.
            ("Booking code", "code", Secret::Code),
            ("Gutscheincode", "code", Secret::Code),
            ("Discount code or gift card", "code", Secret::Code),
            ("Tarjeta regalo o código de descuento", "code", Secret::Code),
            ("Code promo ou carte cadeau", "code", Secret::Code),
            ("Gutschein- oder Rabattcode", "code", Secret::Code),
            ("Gift card code", "code", Secret::Card),
        ] {
            assert_eq!(hides(name, inside), Some(secret), "{name}");
        }
    }

    #[test]
    fn beside_a_code_that_is_no_secret_a_name_that_says_more_is_one_all_the_same() {
        let hides = |read, inside| Names::new(read, "", ["", inside]).hides();
        // What the word alone means, the other name says.
        for (read, inside) in [
            (["Promo code", "", "Enter code"], "code"),
            (["Código postal", "", "Código"], ""),
            (["Promo code", "", "Enter the code"], "code"),
            (["Zip code", "", "Enter the code"], "code"),
            (["Introduce el código postal", "", ""], ""),
            (["Saisissez le code promo", "", ""], ""),
            (["Inserisci il codice sconto", "", ""], ""),
            (["Country code", "", ""], "otp_country_code"),
        ] {
            assert_eq!(hides(read, inside), None, "{read:?}");
        }
        for read in [
            ["Scan the QR code and enter the code", "", ""],
            ["Enter the 6-digit code after you scan the QR code", "", ""],
            ["Introduce el código que ves al escanear el código QR", "", ""],
            ["Verification code", "", "Scan the QR code first"],
            ["PIN", "", "Sent by postal mail"],
        ] {
            assert_eq!(hides(read, "code"), Some(Secret::Code), "{read:?}");
        }
    }
}

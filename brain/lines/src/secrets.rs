//! What a field hides, by what it is called.
//!
//! An app says that nobody may read a password only while there are dots in its field. Once a page shows it, its name
//! is all that is left to know it by, in the languages that Dardo hears.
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
            () if is(&CODE) => Some(Secret::Code),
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
    is: Words::of(&[&table::PASSWORDS]),
    is_not: Words::of(&[&table::NO_PASSWORDS, &table::WHO, &table::SEARCHES]),
    is_read: true,
});
static CARD: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::CARDS]),
    is_not: Words::of(&[&table::NO_CARDS, &table::SEARCHES]),
    is_read: false,
});
static CARD_DATE: LazyLock<Kind> = LazyLock::new(|| Kind::beside_a_card(&table::CARD_DATES));
static CARD_PART: LazyLock<Kind> = LazyLock::new(|| Kind::beside_a_card(&table::CARD_PARTS));
static CODE: LazyLock<Kind> = LazyLock::new(|| Kind {
    is: Words::of(&[&table::CODES]),
    is_not: Words::of(&[&table::SEARCHES]),
    is_read: false,
});

/// What one kind of secret is called, and what has such a word in it and is none.
struct Kind {
    is: Words,
    is_not: Words,
    /// What it is called inside counts only where somebody reads nothing: a page calls its field for an e-mail
    /// "forgotPasswordEmail". A password that shows dots needs no name.
    is_read: bool,
}

impl Kind {
    fn beside_a_card(is: &Row) -> Kind {
        Kind {
            is: Words::of(&[is]),
            is_not: Words::of(&[&table::NO_CARDS, &table::NO_CARD_DATES, &table::SEARCHES]),
            is_read: false,
        }
    }

    /// The names as [`plain`] writes them. What somebody reads there says more than what it is called inside.
    fn is_named(&self, read: &[String], inside: &[String]) -> bool {
        let is_none = |name: &String| self.is_not.are_in(name);
        let is_one = |name: &String| self.is.are_in(name) && !is_none(name);
        let says_something = |name: &String| !name.trim().is_empty();
        let is_enough = self.is_read && read.iter().any(says_something);
        let inside: &[String] = if is_enough { &[] } else { inside };
        !read.iter().any(is_none) && read.iter().chain(inside).any(is_one)
    }
}

/// Of the table.
struct Words {
    whole: Vec<String>,
    begin: Vec<String>,
    /// Any of them. Those with a space at both ends are words of their own.
    parts: Pattern,
}

impl Words {
    fn of(rows: &[&Row]) -> Words {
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
        let parts = Pattern::plain(&parts.join("|"));
        Words { whole, begin, parts }
    }

    /// `name`: as [`plain`] writes it.
    fn are_in(&self, name: &str) -> bool {
        self.whole.iter().any(|whole| whole == name)
            || self.begin.iter().any(|begin| name.starts_with(begin.as_str()))
            || self.parts.is_in(name)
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
            ("", " "),
            ("***", " "),
        ] {
            assert_eq!(plain(name), words, "{name:?}");
        }
    }

    /// One without a word would be in every name.
    #[test]
    fn no_name_of_the_table_is_empty() {
        for kind in [&PASSWORD, &CARD, &CARD_DATE, &CARD_PART, &CODE] {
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
}

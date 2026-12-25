//! What apps and pages call the fields that nobody may look into, in the languages that Dardo hears. Data only:
//! `secrets.rs` says what it is for.
//!
//! One meaning is a row, with the names for each language and `|` between them. A name is there when these words stand
//! in it, side by side. With a `=` it has to be the whole name, with a `^` its beginning, and with a `*` it may be a
//! part of a word, as in German, or in Japanese, which has no spaces. Accents, capitals and signs do not count, and
//! every number is a 0: "cardNumber", "card-number" and "Card Number:" are the same.
//!
//! What a page calls a field inside stands with the English ones.

use dardo_text::Language;

/// In the order of `Language`. Empty: nothing to add.
pub(crate) type Row = [&'static str; Language::ALL.len()];

/// What somebody looks for is no secret: "Search passwords".
pub(crate) const SEARCHES: Row = [
    "^search|^find|^filter",
    "^buscar|^busca|^filtrar",
    "^rechercher|^recherche|^filtrer",
    "suche|suchen|filtern",
    "^cerca|^ricerca|^filtra",
    "^pesquisar|^pesquisa|^procurar|^filtrar",
    "zoek|zoeken|filteren",
    "^szukaj|^wyszukaj|^filtruj",
    "^αναζήτηση|^φίλτρο",
    "*بحث",
    "*検索",
    "*검색",
    "*搜索|*搜尋|*查找",
    "^tìm|^lọc",
];

pub(crate) const PASSWORDS: Row = [
    "*password|*passwd|*passcode|*passphrase|*pwd|pass word|pass phrase|=pass|user pass|login pass|=your pass",
    "*contraseña|clave de acceso|clave personal|clave secreta|clave de firma|clave de seguridad|clave actual|\
     nueva clave|tu clave|su clave|repite la clave|repita la clave|confirma la clave|confirmar clave|clave wifi|\
     clave del wifi|=clave|=la clave|palabra de paso|código secreto",
    "mot de passe|mots de passe|mdp|code secret|phrase secrète|phrase de passe",
    "*passwort|*passwörter|*passwoert|*kennwort|*kennwörter|*geheimzahl|*geheimcode",
    "parola d’ordine|parola di accesso|parola d’accesso|parola segreta|chiave di accesso|chiave di sicurezza|\
     codice segreto",
    "senha|senhas|palavra passe|palavra de passe|palavras passe|código secreto",
    "*wachtwoord|geheime code",
    "hasło|hasła|hasłem|haseł|haslo|hasla",
    "κωδικός πρόσβασης|κωδικού πρόσβασης|κωδικό πρόσβασης|=κωδικός|=ο κωδικός|κωδικός σας|κωδικό σας|νέος κωδικός|\
     τρέχων κωδικός|επιβεβαίωση κωδικού|μυστικός κωδικός|συνθηματικό|συνθηματικού|φράση πρόσβασης",
    "*كلمة المرور|*كلمه المرور|*كلمة مرور|*كلمه مرور|*كلمة السر|*كلمه السر|*كلمة سر|*باسورد|*باسوورد|*الرقم السري|\
     *رقمك السري|*الرمز السري|*رمزك السري|*رمز المرور|*عبارة المرور",
    "*パスワード|*パスコード|*パスフレーズ|*暗証番号|*合言葉",
    "*비밀번호|*비밀 번호|*비번|*패스워드|암호|암호를",
    "*密码|*密碼|*口令|*通行码|*通行碼",
    "mật khẩu|mat khau",
];
/// These have such a word in them and are none.
pub(crate) const NO_PASSWORDS: Row = [
    "password hint|password manager",
    "indicio de contraseña|indicio de la contraseña|pista de la contraseña|gestor de contraseñas",
    "indice de mot de passe|indice du mot de passe|gestionnaire de mots de passe",
    "*passworthinweis|*kennworthinweis|*merkhilfe|*passwortmanager|passwort manager",
    "suggerimento password|suggerimento per la password|gestore password",
    "dica de senha|dica da senha|gerenciador de senhas|gestor de palavras passe",
    "*wachtwoordhint|*wachtwoordbeheer",
    "podpowiedź hasła|podpowiedź do hasła|menedżer haseł",
    "υπόδειξη κωδικού",
    "*تلميح كلمة",
    "*パスワードのヒント|*パスワードヒント|*パスワード管理",
    "*비밀번호 힌트|*암호 힌트|*비밀번호 관리",
    "*密码提示|*密碼提示|*密码管理|*密碼管理",
    "gợi ý mật khẩu|trình quản lý mật khẩu",
];

//! What apps and pages call the fields that nobody may look into, in the languages that Dardo hears. Data only:
//! `secrets.rs` says what it is for.
//!
//! One meaning is a row, with the names for each language and `|` between them. A name is there when these words stand
//! in it, side by side. With a `=` it has to be the whole name, with a `^` its beginning, and with a `*` it may be a
//! part of a word, as in German, or in Japanese, which has no spaces. Accents, capitals and signs do not count, and
//! every number is a 0: "cardNumber", "card-number" and "Card Number:" are the same.
//!
//! What a page calls a field inside stands with the English ones.
//!
//! The windows of Dardo speak more languages than it hears, and a page can be in any of them. What those call a
//! password, a card and a code is in a table beside the row, `_ELSEWHERE`: a line for each, or for those that share it.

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
    "*password|*passwd|*passphrase|*pwd|pass word|pass phrase|=pass|user pass|login pass|=your pass",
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
    "*パスワード|*パスフレーズ|*暗証番号|*合言葉",
    "*비밀번호|*비밀 번호|*비번|*패스워드|암호|암호를",
    "*密码|*密碼|*口令",
    "mật khẩu|mat khau",
];
/// Not "parola" alone, for in Italian it is a word, nor "sandi" beside any word, for somebody can be called so. The
/// Turkish "şifre" without its mark is Norwegian for digits: "Mobilnummer (8 sifre)".
pub(crate) const PASSWORDS_ELSEWHERE: &[&str] = &[
    // Catalan, Czech and Slovak, Danish, Norwegian, Swedish, Finnish
    "contrasenya",
    "*heslo",
    "*adgangskode|*kodeord",
    "*passord",
    "*lösenord",
    "*salasana",
    // Croatian, Slovenian, Hungarian, Romanian
    "lozinka|lozinku|zaporka|zaporku",
    "geslo",
    "*jelszó|*jelszav",
    "parola nouă|parola actuală|parola curentă|parola contului|confirmă parola|confirmați parola|introdu parola|\
     introduceți parola|repetă parola|parola de|parola pentru|parola adresei",
    // Russian and Ukrainian, Turkish, Indonesian, Malay
    "*парол",
    "^şifre|şifreniz|şifrenizi|şifrenizin|şifresi|şifresini|şifreyi|şifreni|şifrem|şifremi|yeni şifre|mevcut şifre|\
     eski şifre|geçerli şifre|güncel şifre|haneli şifre|kullanımlık şifre|ve şifre|veya şifre|adı şifre|şifre girin|\
     şifre giriniz|yeni parola|mevcut parola|parolanız|parolanızı|parolayı|parolası|parolasını",
    "kata sandi|kata sandinya|=sandi|masukkan sandi|sandi anda|sandi baru|konfirmasi sandi|sandi untuk|sandi akun",
    "kata laluan",
    // Hebrew, Hindi and Marathi, Bengali, Gujarati, Punjabi, Odia
    "*סיסמה|*סיסמא|*סיסמת",
    "*पासवर्ड|*संकेतशब्द",
    "*পাসওয়ার্ড",
    "*પાસવર્ડ",
    "*ਪਾਸਵਰਡ",
    "*ପାସୱାର୍ଡ",
    // Tamil, Telugu, Kannada, Malayalam, Thai, Urdu
    "*கடவுச்சொல்",
    "*పాస్‌వర్డ్",
    "*ಪಾಸ್‌ವರ್ಡ್",
    "*പാസ്‌വേഡ്",
    "*รหัสผ่าน",
    "*پاس ورڈ",
];
/// With the mail in the name. "Parola" and "sandi" are a password only there, and the articles of Hungarian and Hebrew
/// stand before any mail.
pub(crate) const PASSWORDS_OF_A_MAIL: &[&str] = &[
    "*parola e mail|*parola email|*mail şifre|*sandi email",
    "*jelszó az e mail fiók|*jelszó az email fiók",
    "*סיסמת ה e mail|*סיסמת ה email",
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
/// What a page calls a field inside that is for a password and for nothing else: "new-password", "login_password".
pub(crate) const PASSWORD_INSIDE: &str = "password|passwd|passphrase|pwd|pass word";
/// The words that can stand around it there. With any other it can be another field: "forgotPasswordEmail".
pub(crate) const AROUND_PASSWORD_INSIDE: &str = "new|old|current|confirm|confirmation|repeat|retype|again|verify|user|\
     login|log|sign|in|up|register|registration|account|my|your|the|field|input|text|form|id|0";

/// Who has lost a password says who they are, and no more: "Enter your email to reset your password". "Contraseña de
/// usuario" is one.
pub(crate) const WHO: Row = [
    "email|e mail|mail address|username|user name",
    "correo|nombre de usuario|tu usuario|su usuario|^usuario",
    "courriel|adresse mail|nom d utilisateur|votre identifiant|^identifiant",
    "*mailadresse|*benutzername|*benutzernamen|*nutzername|*nutzernamen",
    "posta elettronica|indirizzo mail|nome utente",
    "correio eletrônico|correio eletrónico|nome de usuário|nome de utilizador|seu usuário|^usuário",
    "*mailadres|gebruikersnaam",
    "adres mail|nazwa użytkownika|nazwę użytkownika",
    "ηλεκτρονικό ταχυδρομείο|ηλεκτρονικού ταχυδρομείου|όνομα χρήστη",
    "*البريد الإلكتروني|*بريدك الإلكتروني|*اسم المستخدم",
    "*メールアドレス|*ユーザー名|*ユーザ名",
    "*이메일 주소|*이메일을|*사용자 이름|*아이디를",
    "*邮箱地址|*你的邮箱|*您的邮箱|*电子邮件|*電子郵件|*電子信箱|*用户名|*用戶名|*使用者名稱",
    "địa chỉ email|tên đăng nhập|tên người dùng",
];
/// The little words between a password and what it opens: "Contraseña de la cuenta de correo".
pub(crate) const OPENS: Row = [
    "for|of|your|the|account",
    "de|del|para|tu|su|el|la|cuenta",
    "de|du|d|l|la|pour|votre|compte",
    "für|zu|zum|zur|des|der|das|ihr|ihre|ihrer|dein|deine|deiner|konto",
    "di|del|della|dell|per|il|la|tua|conto",
    "de|do|da|seu|sua|conta",
    "van|voor|je|uw",
    "do|dla|poczty|konta",
    "για|το|του|της|σας|λογαριασμού",
    "",
    "",
    "",
    "",
    "của|cho|tài khoản",
];
/// The English word for an e-mail is one in most of the other languages, too: "Пароль от e-mail". Not here is what says
/// where a new password is sent ("на e-mail", "ke email"), nor "your" without the word before it, for "Glemt
/// adgangskode? Din e-mail" asks for the mail.
pub(crate) const OPENS_ELSEWHERE: &[&str] = &[
    // Catalan, Czech and Slovak, Danish with Norwegian and Swedish, Croatian and Slovenian, Romanian
    "per a|del teu|del vostre|adreça",
    "k|od|pro|pre|pro váš|pre váš|vašemu|vášmu|vašeho|vášho|účet|účtu|aplikace|aplikácie",
    "til|till|til din|til dit|til ditt|till din|till ditt|for din|for dit|for ditt",
    "za|za vaš|za vašu|za tvoj|vaše|vašeg|vašega|račun|aplikacije",
    "pentru|contul|adresa|adresei|dvs|tău",
    // Russian, Ukrainian, Indonesian and Malay, Hebrew
    "от|для|к|вашего|вашей|вашему|аккаунта|учетной|записи|электронной|почты|почтового|ящика|адреса|приложения|\
     для входа в",
    "від|до|для|вашого|вашої|акаунта|облікового|запису|електронної|пошти|поштової|скриньки|адреси|застосунку|\
     для входу в",
    "untuk|untuk alamat|untuk masuk ke|anda untuk|bagi|dari|akun|akaun|aplikasi",
    "ל|של|של ה|שלך ל|עבור|לחשבון|לחשבון ה|חשבון|חשבון ה|לכתובת ה",
];
/// The same where what it opens stands first: "Email account password", "E-mail hesabı şifresi".
pub(crate) const OPENED: &[&str] = &[
    // English and German, Finnish, Hungarian, Turkish, Urdu
    "account|konto",
    "tilin|osoitteen",
    "fiók|fiókod|fiókja|fiókjának",
    "için|hesap|hesabı|hesabının|hesabınızın|adresinin|adresinizin|uygulama",
    "کا|کے|کی|لیے|لئے|اکاؤنٹ|پتے|ایپ",
];

/// The number, the date and the code of a card for paying: no other field is called so.
pub(crate) const CARDS: Row = [
    "card number|card no|card num|cardnumber|cardnum|cc number|cc num|cc no|ccnumber|ccnum|creditcardnumber|\
     =credit card|=debit card|=credit or debit card|=your card|=payment card|cvv|cvc|csc|cvn|card code|\
     card security|card verification|card pin|card expiration|card expiry|card expires|cc exp|cc expiry|=mm yy",
    "número de tarjeta|número de la tarjeta|número de tu tarjeta|número tarjeta|nº de tarjeta|n° de tarjeta|\
     nº de la tarjeta|n° de la tarjeta|n tarjeta|núm tarjeta|núm de tarjeta|=tarjeta de crédito|=tarjeta de débito|=tarjeta de crédito o débito|\
     código de la tarjeta|caducidad de la tarjeta|vencimiento de la tarjeta|=mm aa",
    "numéro de carte|numéro de la carte|numéro de votre carte|n° de carte|n° de la carte|n° carte|=carte bancaire|\
     =carte de crédit|cryptogramme|expiration de la carte|validité de la carte",
    "*kartennummer|kartennr|karten nr|nummer der karte|=kreditkarte|*kartenprüfnummer|*kartenprüfziffer|\
     gültigkeit der karte|ablaufdatum der karte|=mm jj",
    "numero carta|numero di carta|numero della carta|n carta|n° della carta|=carta di credito|=carta di debito|\
     scadenza carta|scadenza della carta",
    "número do cartão|número de cartão|número cartão|nº do cartão|n° do cartão|n do cartão|=cartão de crédito|\
     =cartão de débito|validade do cartão|vencimento do cartão",
    "*kaartnummer|kaart nr|nummer van de kaart|=creditcard|vervaldatum van de kaart",
    "numer karty|nr karty|=karta kredytowa|=karta płatnicza|ważności karty|kod karty|=mm rr",
    "αριθμός κάρτας|αριθμό κάρτας|αριθμού κάρτας|αρ κάρτας|αριθμός της κάρτας|=πιστωτική κάρτα|λήξης κάρτας|\
     λήξης της κάρτας|=μμ εε",
    "*رقم البطاقة|*رقم بطاقة الائتمان|*رقم بطاقة الدفع|*رقم بطاقتك|*انتهاء البطاقة|*صلاحية البطاقة",
    "*カード番号|=クレジットカード|*カードの有効期限|*カード有効期限|*カード確認番号",
    "*카드번호|*카드 번호|*카드 유효기간|*카드 유효 기간",
    "*卡号|*卡號|*卡片号码|*卡片號碼|*信用卡有效期",
    "=số thẻ|nhập số thẻ|số thẻ tín dụng|số thẻ ghi nợ|số thẻ ngân hàng|số thẻ của bạn|=thẻ tín dụng|hết hạn thẻ|hiệu lực thẻ",
];
/// Its number only. Where the word for "credit" comes in between, or changes the rest, the name stands with it, too.
pub(crate) const CARDS_ELSEWHERE: &[&str] = &[
    // Catalan, Czech, Slovak, Danish and Norwegian, Swedish, Finnish
    "número de targeta|número de la targeta",
    "číslo karty|číslo platební karty|číslo kreditní karty",
    "číslo platobnej karty|číslo kreditnej karty",
    "*kortnummer",
    "kreditkortsnummer|betalkortsnummer|bankkortsnummer|kontokortsnummer",
    "*kortin numero|*korttinumero",
    // Croatian, Slovenian, Hungarian, Romanian
    "broj kartice|broj kreditne kartice",
    "številka kartice|številka kreditne kartice|številka plačilne kartice",
    "*kártyaszám|*kártya száma",
    "numărul cardului|număr card|număr de card",
    // Russian, Ukrainian, Turkish, Indonesian, Malay
    "номер карты|номер банковской карты|номер кредитной карты",
    "номер картки|номер карти|номер банківської картки|номер кредитної картки",
    "kart numarası|kart no|kredi kartı numarası|kredi kartı no",
    "nomor kartu",
    "nombor kad",
    // Hebrew, Hindi and Marathi, Bengali, Gujarati, Punjabi, Odia
    "מספר כרטיס|מספר הכרטיס",
    "कार्ड नंबर|कार्ड संख्या|कार्ड क्रमांक",
    "কার্ড নম্বর|কার্ড নাম্বার",
    "કાર્ડ નંબર",
    "ਕਾਰਡ ਨੰਬਰ",
    "କାର୍ଡ ନମ୍ବର",
    // Tamil, Telugu, Kannada, Malayalam, Thai, Urdu
    "அட்டை எண்|கார்டு எண்",
    "కార్డ్ నంబర్|కార్డ్ నంబరు|కార్డు నంబర్",
    "ಕಾರ್ಡ್ ಸಂಖ್ಯೆ",
    "കാർഡ് നമ്പർ",
    "*หมายเลขบัตร|*เลขบัตรเครดิต",
    "کارڈ نمبر",
];
/// The date of a card, where its number is asked for, too. Elsewhere it is that of anything.
pub(crate) const CARD_DATES: Row = [
    "*expir|exp|valid thru|valid through|valid until|good thru|month|year|mm|yy|yyyy",
    "*caduc|*vencim|vence|válida hasta|válido hasta|expiración|expira|mes|año|aa|aaaa",
    "*expir|validité|valable|mois|année|valide jusqu",
    "*ablauf|*gültig|*verfall|*monat|*jahr|jj|jjjj",
    "scadenza|scade|valida fino|valido fino|mese|anno",
    "validade|*vencim|válido até|válida até|mês|ano",
    "*verval|geldig|*maand|*jaar",
    "ważności|ważność|ważna|wygasa|wygaśnięcia|miesiąc|rok|rr|rrrr",
    "λήξης|λήξη|λήγει|μήνας|μήνα|έτος|έτους|μμ|εε",
    "*انتهاء|*صلاحية|*شهر|*الشهر|*سنة|*السنة",
    "*有効期|*期限|月|年",
    "*유효|*만료|월|년|연도",
    "*有效|*到期|*过期|*過期|*截止|月|年|月份|年份",
    "hết hạn|hiệu lực|tháng|năm",
];
/// The same of its number and of its code. "Number" alone is that of the house as well.
pub(crate) const CARD_PARTS: Row = [
    "=card|=card details|=card information|=pan|=pin|cid|verification",
    "=tarjeta|=datos de la tarjeta",
    "=carte|=informations de la carte",
    "=karte|=kartendaten|*prüfnummer|*prüfziffer",
    "=carta|=dati della carta",
    "=cartão|=dados do cartão",
    "=kaart|=kaartgegevens|*controlecijfer|*controlecijfers",
    "=karta|=dane karty",
    "=κάρτα|=στοιχεία κάρτας",
    "=بطاقة|=البطاقة",
    "=カード|=カード情報",
    "=카드|=카드 정보",
    "=卡|=卡片",
    "=thẻ|=thông tin thẻ",
];
/// Cards that pay nothing.
pub(crate) const NO_CARDS: Row = [
    "id card|identity card|library card|membership card|loyalty card|sim card|insurance card|health card",
    "tarjeta de identidad|tarjeta sanitaria|tarjeta de embarque|tarjeta de fidelidad|tarjeta sim|tarjeta de socio",
    "carte d identité|carte de fidélité|carte vitale|carte d embarquement|carte sim|carte grise",
    "*kundenkarte|*gesundheitskarte|*versichertenkarte|*bordkarte|*mitgliedskarte|sim karte|sim karten",
    "carta d identità|carta di identità|carta d imbarco|carta di imbarco|carta fedeltà|carta sim",
    "cartão de cidadão|cartão do cidadão|cartão de embarque|cartão de fidelidade|cartão fidelidade|cartão sim|\
     cartão de saúde",
    "*klantenkaart|*identiteitskaart|*instapkaart|*simkaart|*bonuskaart",
    "karty pokładowej|karty lojalnościowej|karty sim|karty pobytu|karty klienta",
    "κάρτας sim|κάρτας επιβίβασης|κάρτας μέλους|κάρτας υγείας",
    "*بطاقة الهوية|*البطاقة الشخصية|*بطاقة الصعود|*بطاقة العضوية|*بطاقة الأحوال",
    "*会員カード|*ポイントカード|*マイナンバーカード|*在留カード|*図書館カード",
    "*회원카드|*회원 카드|*멤버십 카드|*포인트카드|*유심",
    "*会员卡|*會員卡|*电话卡|*電話卡|*社保卡|*登机|*登機|*图书卡",
    "thẻ căn cước|thẻ thành viên|thẻ lên máy bay|thẻ sim|thẻ bảo hiểm|thẻ thư viện",
];
/// Only those whose number goes by a name of [`CARDS_ELSEWHERE`]: a card that says who somebody is, that lets them
/// drive, board or see a doctor, and that of a shop.
pub(crate) const NO_CARDS_ELSEWHERE: &[&str] = &[
    // Catalan, Czech, Danish with Norwegian and Swedish, Finnish
    "targeta sanitària|targeta d embarcament|targeta de client|targeta de fidelització|targeta sim",
    "karty pojištěnce",
    "id kort|id kortnummer|*identitetskort|*kørekort|*førerkort|*körkort|*medlemskort|*kundekort|*kundkort|\
     *lånerkort|*lånekort|*bibliotekskort|*sygesikringskort|*boardingkort|*simkort|sim kort|sim kortnummer",
    "*henkilökort|*ajokort|*jäsenkort|*asiakaskort|*kirjastokort|*opiskelijakort|*tarkastuskort|kela kortin|sim kortin",
    // Croatian, Slovenian, Hungarian, Romanian
    "kartice zdravstvenog osiguranja|kartice vjernosti|kartice lojalnosti",
    "kartice zdravstvenega zavarovanja|kartice zvestobe|kartice sim",
    "*lakcímkártya|*beszállókártya|*ügyfélkártya|*hűségkártya|*klubkártya|törzsvásárlói kártya|tagsági kártya|\
     taj kártya|sim kártya",
    "card de sănătate|cardului de sănătate|card de fidelitate|cardului de fidelitate|card de membru|cardului de membru",
    // Russian, Ukrainian, Turkish, Indonesian, Malay
    "карты лояльности|карты постоянного покупателя|карты постоянного клиента|карты пациента",
    "картки лояльності|карти лояльності|картки постійного покупця|картки постійного клієнта|картки пацієнта",
    "sim kart|sadakat kart",
    "kartu keluarga|kartu tanda|kartu identitas|kartu pelajar|kartu mahasiswa|kartu anggota|kartu member|kartu bpjs|\
     kartu sim",
    "kad pengenalan|kad pelajar|kad matrik|kad ahli|kad keahlian|kad sim",
    // Hebrew, Hindi and Marathi, Bengali, Gujarati, Punjabi, Odia
    "כרטיס עלייה|כרטיס העלייה|כרטיס טיסה|כרטיס הטיסה|כרטיס לקוח|כרטיס סים|כרטיס sim",
    "आधार कार्ड|पैन कार्ड|राशन कार्ड|रेशन कार्ड|वोटर कार्ड|आईडी कार्ड|सिम कार्ड",
    "আধার কার্ড|প্যান কার্ড|রেশন কার্ড|আইডি কার্ড|এনআইডি কার্ড|সিম কার্ড",
    "આધાર કાર્ડ|પાન કાર્ડ|રેશન કાર્ડ|સિમ કાર્ડ",
    "ਆਧਾਰ ਕਾਰਡ|ਪੈਨ ਕਾਰਡ|ਰਾਸ਼ਨ ਕਾਰਡ|ਸਿਮ ਕਾਰਡ",
    "ଆଧାର କାର୍ଡ|ପାନ କାର୍ଡ|ରାସନ କାର୍ଡ|ସିମ କାର୍ଡ",
    // Tamil, Telugu, Kannada, Malayalam, Thai, Urdu
    "அடையாள அட்டை|ஆதார் அட்டை|ஆதார் கார்டு|பான் அட்டை|பான் கார்டு|குடும்ப அட்டை|ரேஷன் கார்டு|\
     உறுப்பினர் அட்டை|சிம் கார்டு",
    "*గుర్తింపు కార్డ్|*ఆధార్ కార్డ్|*పాన్ కార్డ్|*రేషన్ కార్డ్|*సిమ్ కార్డ్",
    "ಆಧಾರ್ ಕಾರ್ಡ್|ಪ್ಯಾನ್ ಕಾರ್ಡ್|ಪಾನ್ ಕಾರ್ಡ್|ರೇಷನ್ ಕಾರ್ಡ್|ಸಿಮ್ ಕಾರ್ಡ್",
    "തിരിച്ചറിയൽ കാർഡ്|ആധാർ കാർഡ്|പാൻ കാർഡ്|റേഷൻ കാർഡ്|സിം കാർഡ്",
    "*บัตรประชาชน|*บัตรประจำตัว|*บัตรนักศึกษา|*บัตรสมาชิก|*บัตรโดยสาร|*บัตรขึ้นเครื่อง",
    "شناختی کارڈ|آئی ڈی کارڈ|آدھار کارڈ|پین کارڈ|راشن کارڈ|بورڈنگ کارڈ|سم کارڈ",
];
/// Beside a card, too, a birth has a month, and what is paid can be that of a month.
pub(crate) const NO_CARD_DATES: Row = [
    "birth|amount|total|sum|price|pay|quantity",
    "nacimiento|importe|cantidad|precio|a pagar|cuota",
    "naissance|montant|somme|prix|à payer|quantité",
    "*geburt|*betrag|*summe|*preis|zu zahlen|*menge",
    "nascita|importo|totale|somma|prezzo|da pagare|quantità",
    "nascimento|valor|montante|preço|quantia|quantidade",
    "*geboorte|*bedrag|*prijs|te betalen|aantal",
    "urodzenia|kwota|suma|cena|do zapłaty|ilość",
    "γέννησης|ποσό|σύνολο|τιμή|πληρωτέο|ποσότητα",
    "*الميلاد|*المبلغ|*الإجمالي|*السعر|*الكمية",
    "*生年|*誕生|*金額|*合計|*価格|*数量",
    "*생년|*생일|*출생|*금액|*합계|*가격|*수량",
    "*出生|*生日|*金额|*金額|*总计|*總計|*价格|*價格|*数量|*數量",
    "ngày sinh|năm sinh|tháng sinh|số tiền|tổng|giá|số lượng",
];

/// A code that was sent to them, or that their telephone shows, and that of a card, which goes by the same words.
pub(crate) const CODES: Row = [
    "security code|verification code|verify code|confirmation code|one time code|login code|log in code|sign in code|\
     access code|authentication code|authenticator code|sms code|text message code|0 digit code|0 digit pin|\
     factor code|0 fa code|mfa code|otp|totp|*passcode|code we sent|code sent|digit 0 of 0|=digit 0|\
     =pin|=pin code|=pin number|=your pin|=enter pin",
    "código de seguridad|cód de seguridad|cod seguridad|código seguridad|código de verificación|\
     código de confirmación|código de acceso|código de un solo uso|código de autenticación|código sms|código otp|\
     código recibido|código de 0 dígitos|código que te|código que le|\
     dígito 0 de 0|=dígito 0|código pin",
    "code de sécurité|code de vérification|code de confirmation|code d accès|code à usage unique|code sms|\
     code à 0 chiffres|code reçu|code d authentification|chiffre 0 sur 0",
    "*sicherheitscode|*bestätigungscode|*verifizierungscode|*zugangscode|*einmalcode|*authentifizierungscode|\
     *anmeldecode|sms code|0 stelliger code|=tan|mTAN|sms tan|ziffer 0 von 0",
    "codice di sicurezza|cod di sicurezza|codice sicurezza|codice di verifica|codice di conferma|codice di accesso|\
     codice d accesso|codice sms|codice otp|codice monouso|codice a 0 cifre|codice ricevuto|\
     cifra 0 di 0",
    "código de segurança|cód de segurança|código segurança|código de verificação|código de confirmação|\
     código de acesso|código sms|código recebido|código de uso único|código de 0 dígitos|código de autenticação|\
     dígito 0 de 0",
    "*beveiligingscode|*veiligheidscode|*verificatiecode|*bevestigingscode|*toegangscode|*inlogcode|\
     *authenticatiecode|eenmalige code|sms code|cijfer 0 van 0",
    "kod bezpieczeństwa|kod zabezpieczający|kod weryfikacyjny|kod potwierdzający|kod potwierdzenia|kod sms|\
     kod dostępu|kod jednorazowy|kod autoryzacyjny|kod logowania|cyfra 0 z 0",
    "κωδικός ασφαλείας|κωδικό ασφαλείας|κωδικός επαλήθευσης|κωδικό επαλήθευσης|κωδικού επαλήθευσης|\
     κωδικός επιβεβαίωσης|κωδικός μιας χρήσης|κωδικός sms|ψηφίο 0 από 0",
    "*رمز الأمان|*رمز الحماية|*رمز التحقق|*كود التحقق|*رمز التأكيد|*كود التأكيد|*رمز الدخول|*رمز لمرة واحدة|\
     *رمز المصادقة",
    "*パスコード|*セキュリティコード|*セキュリティーコード|*セキュリティ番号|*認証コード|*確認コード|*ワンタイム|*認証番号|\
     sms コード",
    "*보안 코드|*보안코드|*인증번호|*인증 번호|*인증코드|*인증 코드|*확인 코드|*확인코드|*일회용",
    "*通行码|*通行碼|*安全码|*安全碼|*验证码|*驗證碼|*动态码|*動態碼|*校验码|*確認碼|*确认码|*认证码|*認證碼|*检查码|*檢查碼|\
     *末三码|*末三碼",
    "mã bảo mật|mã an toàn|mã xác minh|mã xác nhận|mã xác thực|mã otp|mã đăng nhập|mã truy cập|mã sms",
];
pub(crate) const CODES_ELSEWHERE: &[&str] = &[
    // Catalan, Czech, Slovak, Danish, Norwegian, Swedish, Finnish
    "codi de seguretat|codi de verificació",
    "bezpečnostní kód|ověřovací kód|potvrzovací kód",
    "bezpečnostný kód|overovací kód",
    "*sikkerhedskode|*bekræftelseskode|*engangskode",
    "*sikkerhetskode|*bekreftelseskode",
    "*säkerhetskod|*verifieringskod|*engångskod|*bekräftelsekod",
    "*turvakoodi|*vahvistuskoodi|*kertakoodi",
    // Croatian, Slovenian, Hungarian, Romanian
    "sigurnosni kod|kontrolni kod|kod za potvrdu",
    "varnostna koda|potrditvena koda",
    "biztonsági kód|ellenőrző kód|megerősítő kód",
    "cod de securitate|codul de securitate|cod de verificare|codul de verificare",
    // Russian, Ukrainian, Turkish, Indonesian, Malay
    "код безопасности|код подтверждения|проверочный код|код из смс|код из sms",
    "код безпеки|код підтвердження|код перевірки",
    "güvenlik kodu|doğrulama kodu|onay kodu",
    "kode keamanan|kode verifikasi|kode otp",
    "kod keselamatan|kod pengesahan",
    // Hebrew, Hindi and Marathi, Bengali, Gujarati, Punjabi, Odia
    "קוד אבטחה|קוד האבטחה|קוד אימות|קוד האימות",
    "सुरक्षा कोड|सत्यापन कोड|पडताळणी कोड",
    "নিরাপত্তা কোড|যাচাইকরণ কোড",
    "સુરક્ષા કોડ|ચકાસણી કોડ",
    "ਸੁਰੱਖਿਆ ਕੋਡ|ਪੁਸ਼ਟੀਕਰਨ ਕੋਡ",
    "ସୁରକ୍ଷା କୋଡ|ଯାଞ୍ଚ କୋଡ",
    // Tamil, Telugu, Kannada, Malayalam, Thai, Urdu
    "பாதுகாப்புக் குறியீடு|சரிபார்ப்புக் குறியீடு",
    "భద్రతా కోడ్|ధృవీకరణ కోడ్",
    "ಭದ್ರತಾ ಕೋಡ್|ಪರಿಶೀಲನಾ ಕೋಡ್|ಪರಿಶೀಲನೆ ಕೋಡ್",
    "സുരക്ഷാ കോഡ്|സ്ഥിരീകരണ കോഡ്|പരിശോധനാ കോഡ്",
    "*รหัสความปลอดภัย|*รหัสยืนยัน",
    "سیکیورٹی کوڈ|تصدیقی کوڈ",
];
/// The word alone, which is that of anything. It is a secret unless a name says of what: "Promo code", "Introduce el
/// código postal".
pub(crate) const CODES_ALONE: Row = [
    "=code|=enter code|=your code|=the code|enter the code",
    "=código|=el código|introduce el código",
    "=le code|=votre code|saisissez le code",
    "",
    "=codice|=il codice|inserisci il codice",
    "=código|=o código",
    "=de code",
    "=kod",
    "",
    "=الرمز|=رمز|=الكود",
    "=コード",
    "=코드",
    "=代码|=代碼",
    "=mã",
];
/// Codes that anybody may read, also where a page calls its field only "code" inside. That of a booking, a voucher, a
/// gift card or an invitation is not here, for whoever reads it can use it. Nor is the number for somebody's taxes. "QR
/// code" has to be the whole name: where somebody scans one, the digits to write there are a secret.
pub(crate) const NO_CODES: Row = [
    "promo|promotion|promotional|coupon|discount|zip|zipcode|postal|postcode|post code|country code|area code|\
     dial code|dialling code|dialing code|product code|project code|cost code|company code|tracking code|=qr code|\
     bar code|barcode|source code|currency code|language code",
    "código postal|código de descuento|código promocional|cupón|código de país|código del país|código de producto|\
     código del producto|código de proyecto|código de barras|=código qr|código fuente",
    "code promo|code promotionnel|code de réduction|code postal|code pays|code produit|code barres|=code qr|\
     bon de réduction",
    // Not as a part of a word: a bank lets money go with a "Transaktionscode", in Dutch a "transactiecode".
    "*rabattcode|aktionscode|*ländercode|*produktcode|*strichcode|*quellcode|*vorwahl|postleitzahl",
    "codice sconto|codice promozionale|codice postale|codice paese|codice prodotto|codice a barre|=codice qr|\
     buono sconto",
    "código promocional|código de desconto|cupom|cupão|código postal|código do país|código do produto|\
     código de barras|=código qr",
    "*kortingscode|actiecode|*postcode|*landcode|*productcode|*streepjescode",
    "kod rabatowy|kod promocyjny|kod pocztowy|kod kraju|kod produktu|kod kreskowy|=kod qr|kupon",
    "κωδικός προσφοράς|κωδικός έκπτωσης|ταχυδρομικός κωδικός|κωδικός χώρας|κωδικός προϊόντος|κουπόνι",
    "*رمز الخصم|*كود الخصم|*قسيمة|*الرمز البريدي|*رمز البلد|*رمز المنتج",
    "*クーポン|*プロモーションコード|*割引コード|*郵便番号|*国コード|*商品コード",
    "*쿠폰|*할인 코드|*프로모션 코드|*우편번호|*국가 코드|*상품 코드",
    "*优惠码|*優惠碼|*折扣码|*折扣碼|*优惠券|*優惠券|*邮编|*邮政编码|*郵遞區號|*国家代码|*产品代码|*產品代碼",
    "mã giảm giá|mã khuyến mãi|mã bưu chính|mã bưu điện|mã quốc gia|mã sản phẩm",
];
/// With one of these beside it a code can be that of money all the same: "Discount code or gift card".
pub(crate) const GIFTS: Row = [
    "gift",
    "tarjeta regalo|tarjeta de regalo|cheque regalo",
    "carte cadeau|chèque cadeau|bon cadeau",
    "*gutschein|*geschenkkarte",
    "carta regalo|buono regalo",
    "cartão presente|cartão de presente|cartão oferta|vale presente",
    "*cadeaubon|*cadeaukaart",
    "karta podarunkowa|karty podarunkowej|bon podarunkowy",
    "δωροκάρτα|δωροκάρτας|κάρτα δώρου",
    "*بطاقة هدية|*بطاقة الهدية|*بطاقة الهدايا",
    "*ギフトカード|*ギフト券",
    "*기프트카드|*기프트 카드|*상품권",
    "*礼品卡|*禮品卡",
    "thẻ quà tặng",
];

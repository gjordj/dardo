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
     factor code|0 fa code|mfa code|otp|totp|*passcode|=code|=enter code|enter the code|=your code|=the code|code we sent|\
     code sent|digit 0 of 0|=digit 0|=pin|=pin code|=pin number|=your pin|=enter pin",
    "código de seguridad|cód de seguridad|cod seguridad|código seguridad|código de verificación|\
     código de confirmación|código de acceso|código de un solo uso|código de autenticación|código sms|código otp|\
     código recibido|código de 0 dígitos|código que te|código que le|=código|=el código|introduce el código|\
     dígito 0 de 0|=dígito 0|código pin",
    "code de sécurité|code de vérification|code de confirmation|code d accès|code à usage unique|code sms|\
     code à 0 chiffres|code reçu|code d authentification|=le code|=votre code|saisissez le code|chiffre 0 sur 0",
    "*sicherheitscode|*bestätigungscode|*verifizierungscode|*zugangscode|*einmalcode|*authentifizierungscode|\
     *anmeldecode|sms code|0 stelliger code|=tan|mTAN|sms tan|ziffer 0 von 0",
    "codice di sicurezza|cod di sicurezza|codice sicurezza|codice di verifica|codice di conferma|codice di accesso|\
     codice d accesso|codice sms|codice otp|codice monouso|codice a 0 cifre|codice ricevuto|=codice|=il codice|\
     inserisci il codice|cifra 0 di 0",
    "código de segurança|cód de segurança|código segurança|código de verificação|código de confirmação|\
     código de acesso|código sms|código recebido|código de uso único|código de 0 dígitos|código de autenticação|\
     =código|=o código|dígito 0 de 0",
    "*beveiligingscode|*veiligheidscode|*verificatiecode|*bevestigingscode|*toegangscode|*inlogcode|\
     *authenticatiecode|eenmalige code|sms code|=de code|cijfer 0 van 0",
    "kod bezpieczeństwa|kod zabezpieczający|kod weryfikacyjny|kod potwierdzający|kod potwierdzenia|kod sms|\
     kod dostępu|kod jednorazowy|kod autoryzacyjny|kod logowania|=kod|cyfra 0 z 0",
    "κωδικός ασφαλείας|κωδικό ασφαλείας|κωδικός επαλήθευσης|κωδικό επαλήθευσης|κωδικού επαλήθευσης|\
     κωδικός επιβεβαίωσης|κωδικός μιας χρήσης|κωδικός sms|ψηφίο 0 από 0",
    "*رمز الأمان|*رمز الحماية|*رمز التحقق|*كود التحقق|*رمز التأكيد|*كود التأكيد|*رمز الدخول|*رمز لمرة واحدة|\
     *رمز المصادقة|=الرمز|=رمز|=الكود",
    "*パスコード|*セキュリティコード|*セキュリティーコード|*セキュリティ番号|*認証コード|*確認コード|*ワンタイム|*認証番号|\
     sms コード|=コード",
    "*보안 코드|*보안코드|*인증번호|*인증 번호|*인증코드|*인증 코드|*확인 코드|*확인코드|*일회용|=코드",
    "*通行码|*通行碼|*安全码|*安全碼|*验证码|*驗證碼|*动态码|*動態碼|*校验码|*確認碼|*确认码|*认证码|*認證碼|*检查码|*檢查碼|\
     *末三码|*末三碼|=代码|=代碼",
    "mã bảo mật|mã an toàn|mã xác minh|mã xác nhận|mã xác thực|mã otp|mã đăng nhập|mã truy cập|mã sms|=mã",
];

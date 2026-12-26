//! The words behind the offline risk check and the fast path, by language.
//! Data only: `words.rs` says what a match means. More words only ever ask for
//! more confirmations, except in `BACKS_OUT`, `NEW_TEXT` and `CAN_ANSWER`.
//!
//! Each entry is a piece of a pattern: alternatives with `|` between them.

use crate::effect::Effect;

/// Words for one effect.
pub(crate) struct Risky {
    pub effect: Effect,
    /// Whole words, in the languages that separate them with spaces.
    pub whole: &'static [&'static str],
    /// Anywhere in the text, in the languages whose words are not split by
    /// spaces, or change at their start.
    pub anywhere: &'static [&'static str],
}

/// Irreversible, high-risk actions only. Each word with the forms an
/// instruction or a button uses ("deleting", "payments"), spelled out so a
/// longer word that merely starts the same way ("postcard", "payload",
/// "spending") never matches. Past participles stay out: they name folders and
/// states ("Deleted Items", "Paid"), not actions.
pub(crate) const RISKY: &[Risky] = &[
    Risky {
        // A form submit sends what was typed.
        effect: Effect::Sends,
        whole: &[
            // English
            "send(?:s|ing)?|sent|submit(?:s|ting)?|submissions?|repl(?:y|ies|ying)|forward(?:s|ing)?",
            "publish(?:es|ing)?|post(?:s|ing)?|tweet(?:s|ing)?|resend(?:s|ing)?",
            // Spanish
            "envía|enviar|envia|manda|mandar|publica|publicar|enviando|envío|envíos",
            // French
            "envoie|envoyer|publie|publier|soumettre|envoyez|envoyant|envoi|publiez|soumettez",
            // German
            "sende|senden|schick|schicke|schicken|veröffentliche|veröffentlichen|absenden|abschicken|einreichen",
            "sendet|versenden|versende|verschicken",
            // Portuguese
            "envie|publique|enviando|envio",
            // Russian
            "отправь|отправить|опубликуй|опубликовать|отправка|отправки|отправляю|отправлять|отправляет|отправьте",
        ],
        anywhere: &[
            // Arabic, Hindi
            "أرسل|ارسل|انشر|إرسال|ارسال|نشر|يرسل|ترسل|भेज|सबमिट|जमा करें",
            // Chinese (simplified, traditional), Japanese
            "发送|发布|提交|發送|送信|送って|投稿|提出",
            // Korean
            "보내|전송|게시|제출|보냈|보낼|송신",
        ],
    },
    Risky {
        effect: Effect::Deletes,
        whole: &[
            // English
            "delet(?:e|es|ing|ions?)|remov(?:e|es|ing|al)|eras(?:e|es|ing|ure)|trash(?:es|ing)?",
            r"empty(?:ing)?\s+(?:the\s+)?trash|permanently|uninstall(?:s|ing)?|format|rm\s+-rf|drop\s+table",
            // Spanish
            "borra|borrar|elimina|eliminar|suprimir|eliminando|eliminación|borrando|suprime|suprimiendo",
            // French
            "supprime|supprimer|efface|effacer|retirer|supprimez|supprimant|suppression|effacez",
            // German
            "lösche|löschen|entfernen|löscht|löschung|entferne",
            // Portuguese
            "apague|apagar|exclua|excluir|excluindo|exclusão|apagando|remover|removendo",
            // Russian
            "удали|удалить|удаление|стереть|удаления|удаляю|удалять|удаляет|удалите",
        ],
        anywhere: &[
            // Arabic, Hindi
            "احذف|امسح|حذف|إزالة|ازالة|हटा|मिटा|डिलीट",
            // Chinese (simplified, traditional), Japanese
            "删除|移除|清空回收站|清空废纸篓|刪除|削除|消去",
            // Korean
            "삭제|지우기|제거|삭제하",
        ],
    },
    Risky {
        effect: Effect::Pays,
        whole: &[
            // English
            r"buy(?:s|ing)?|purchas(?:e|es|ing)|pay(?:s|ing)?|payments?|checkout|transfer(?:s|ring)?|wires?",
            r"plac(?:e|es|ing)\s+(?:an?\s+|the\s+|your\s+)?orders?|order\s+now",
            // Spanish
            "compra|comprar|paga|pagar|transfiere|transferir|pago|realizar pedido|pagando|pagos|comprando",
            // French
            PAYS_ELSEWHERE[0],
            "transfère|transférer|virement|paiement|paiements|commander|payant|achat",
            // German
            PAYS_ELSEWHERE[1],
            "zahlen|zahlung|zahlungen|bezahlung",
            // Portuguese
            PAYS_ELSEWHERE[2],
            "transfira|pagamento|pagamentos|pagando|comprando",
            // Russian
            PAYS_ELSEWHERE[3],
            "переведи|перевести|оплата|оплаты|оплачиваю|покупка|покупки",
        ],
        anywhere: PAYS_ANYWHERE,
    },
    Risky {
        effect: Effect::SignsIn,
        whole: &[
            // English
            "passwords?|passcodes?|passphrases?|credentials?",
            r"(?:api|secret|private)\s+keys?",
            r"sign(?:s|ing)?[\s-]*in|log(?:s|ging)?[\s-]*in|logins?",
            // Spanish, French
            "contraseña|iniciar sesión|contraseñas|mot de passe|se connecter|connexion|mots de passe|connectez-vous",
            // German, Portuguese
            "passwort|kennwort|anmelden|einloggen|passwörter|kennwörter|anmeldung|senha|senhas",
            // Russian
            "пароль|войти|вход|пароли|пароля|паролем|войдите",
        ],
        anywhere: &[
            // Arabic, Hindi
            "كلمة المرور|كلمات المرور|كلمة السر|تسجيل الدخول|पासवर्ड|लॉग इन|लॉगिन|साइन इन",
            // Chinese (simplified, traditional), Japanese
            "登录|登入|密码|密碼|ログイン|サインイン|パスワード",
            // Korean
            // 암호 is a password, 암호화 encryption.
            r"로그인|비밀번호|암호(?:[^화]|\Z)",
        ],
    },
    Risky {
        effect: Effect::Leaves,
        whole: &[
            // English
            r"unsubscrib(?:e|es|ing)",
            r"cancel(?:s|ing|ling)?\s+(?:my\s+|the\s+|your\s+)?(?:subscriptions?|membership|plan|account|order)",
            // Spanish
            "darse de baja|darme de baja|cancelar (?:la )?suscripción",
            // French
            "se désabonner|désabonner|se désinscrire|désinscrire|désabonnez-vous",
            // German, Portuguese, Russian
            "abbestellen|cancelar inscrição|отписаться|отпишитесь|отписка",
        ],
        anywhere: &[
            // Arabic, Hindi
            "إلغاء الاشتراك|الغاء الاشتراك|सदस्यता रद्द|अनसब्सक्राइब",
            // Chinese (simplified, traditional), Japanese
            "退订|取消订阅|取消訂閱|配信停止|購読解除|登録解除",
            // Korean
            "구독 취소|구독취소|수신 거부|수신거부|탈퇴",
        ],
    },
];

/// What pays in French, German, Portuguese and Russian. In a request it counts as well, so
/// only verbs are here, and none that is something else, too: "transférer" moves files,
/// "zahlen" are numbers, "перевести" translates, and "Commander" is a name in English.
pub(crate) const PAYS_ELSEWHERE: [&str; 4] = [
    "achète|acheter|achetez|paie|paye|payer|payez|valider la commande",
    "kauf|kaufe|kaufen|kauft|bezahle|bezahlen|zahle|überweise|überweisen|bestellen|zahlungspflichtig bestellen",
    "compre|pague|finalizar compra",
    "купи|купить|купите|оплати|оплатить|оплатите|заказать|оформить заказ",
];
/// The same, anywhere in the text.
pub(crate) const PAYS_ANYWHERE: &[&str] = &[
    // Arabic
    "اشتر|ادفع|دفع|شراء|حوالة|تحويل الأموال|تحويل الاموال|تحويل المبلغ|تحويل مالي",
    // Hindi
    "खरीद|भुगतान|ऑर्डर करें",
    // Chinese (simplified, traditional), Japanese
    "购买|付款|支付|转账|下单|購買|轉帳|購入|支払|送金|注文する|注文を確定|注文確定",
    // Korean
    "구매|결제|송금|주문하|주문 확정|구입",
];
/// Only in a request: "commande-moi une pizza", "bestell mir eine".
pub(crate) const ORDERS_ELSEWHERE: &str = "command(?:e|er|ez)(?:[- ](?:moi|nous))? \
     (?:un|une|des|deux|trois|la|le|les|ce|cette|ces)|bestell(?:e|t)?";

/// Money moves by these, too, and not only with an amount. Whole words.
pub(crate) const MOVES_MONEY: &[&str] = &[
    // English, Spanish
    "donat(?:e|es|ing)|withdraw(?:s|ing)?|deposit(?:s|ing)?|invest(?:s|ing)?|top[ -]?up|sell(?:s|ing)?|bid(?:s|ding)?",
    "donar|dona|depositar|invertir|vender|pujar|recargar saldo",
    // French, German, Portuguese, Russian
    "faire un don|vendre|spenden|einzahlen|auszahlen|verkaufen|doar|пожертвовать|продать",
];

/// In the name of a button that pays it goes on with how, and not with what for: "Pay with PayPal".
pub(crate) const HOW_THEY_PAY: &str = "with|by|via|using|con|mediante|avec|par|mit|per|com|met|przez|με|qua|bang";

/// In the name of a button that does something once more: "Pay again", "Volver a pagar". Whole words. "Volver" alone goes
/// back, and so does the Vietnamese "quay lại".
pub(crate) const ONCE_MORE: &str = "again|once more|another (?:try|attempt)|\
     de nuevo|otra vez|una vez más|nuevamente|volver a (?:pagar|comprar|pedir|hacer|realizar|enviar|intentar\\w*)|\
     à nouveau|de nouveau|encore une fois|une nouvelle fois|erneut|nochmals?|noch einmal|\
     di nuovo|nuovamente|ancora una volta|un.altra volta|de novo|novamente|outra vez|mais uma vez|\
     voltar a (?:pagar|comprar|pedir|fazer|enviar|tentar)|opnieuw|nogmaals|nog (?:een keer|eens)|\
     ponownie|jeszcze raz|ξανά|πάλι|εκ νέου|άλλη μια φορά|مرة (?:أخرى|ثانية)|مجددا|من جديد|\
     lần nữa|(?:thanh toán|trả tiền|mua|đặt hàng) lại";

/// The same, anywhere in the name: Japanese, Korean, Chinese.
pub(crate) const ONCE_MORE_ANYWHERE: &str = "もう一[度回]|再度|再び|再(?:支払|決済|注文|購入)|다시|한 ?번 더|\
     재(?:결제|주문|구매)|再次|重新|再(?:付|买|買|支付)";

/// What goes out when a button with an amount or one of these on it sends or
/// agrees. Whole words.
pub(crate) const MONEY: &[&str] = &[
    // English, Spanish
    "money|cash|funds|bitcoins?|crypto|usdt|usdc|paypal|venmo|zelle",
    "dinero|efectivo|fondos|bizums?|transferencias?",
    // French, German, Portuguese, Russian
    "argent|virements?|geld|überweisung|überweisungen|dinheiro|transferências?|pix|деньги|средства|перевод",
];

/// The same, anywhere in the text: Arabic, Hindi, Chinese, Japanese, Korean.
pub(crate) const MONEY_ANYWHERE: &[&str] = &["نقود|أموال|اموال|पैसे|पैसा|रुपये|钱|錢|红包|お金|돈을"];

/// They follow an amount. Whole words.
pub(crate) const CURRENCIES: &str = "euros?|eur|dollars?|usd|bucks|pounds?|gbp|quid|cents?|francs?|chf|btc|eth|\
     d[oó]lar(?:es)?|libras|pesos?|c[eé]ntimos?|centavos?|reais|pavos|рублей|рубля|руб|zł|pln|đ|vnd";

/// They stand before or after one. The inside of a class.
pub(crate) const CURRENCY_SIGNS: &str = "€$£¥₹₽₩₺₿₫元円원";

/// The name of a button that agrees to what is on the page starts like this.
/// Where that is about money, it pays: "Confirm". Whole words.
pub(crate) const AGREES: &[&str] = &[
    // English, Spanish
    "confirm(?:s|ing)?|accept|agree|approve|authori[sz]e|sign|finish|done|ok|okay|yes",
    "confirmar?|confirmo|aceptar?|acepto|aprobar|autorizar|firmar|finalizar|realizar|terminar|hecho|hacer|sí",
    // French, German, Portuguese, Russian
    "confirmer|valider|accepter|signer|autoriser|oui|bestätigen|akzeptieren|freigeben|ja|aprovar|assinar|concluir|sim",
    "подтвердить|принять|подписать|да",
    // Arabic, Hindi, Chinese, Japanese, Korean
    "تأكيد|تاكيد|موافق|पुष्टि करें|确认|確認|確定|同意|確定する|확인|동의",
];

/// Behind the word of a button that orders something, these show an order that is made or
/// lead to where one is: "Order 1234, $24", "Order details", "Rent from $3".
pub(crate) const ORDERS_NOTHING: &str =
    r"\d{3,}|(?:total|history|details?|status|summary|number|date|id|no|from|desde|ab|online)\b";

/// The question of a page about the cookies that it keeps, as a button answers it or a
/// request speaks of it. In small letters.
pub(crate) const COOKIES_OF_A_PAGE: &[&str] = &[
    "(?:accept|allow|agree|reject|decline|refuse|deny|dismiss|close|get rid|acept|permit|rechaz|cierr|cerr|quit)\\w*\
     (?: [^ ]+){0,2} cookies?",
    "cookies? (?:banner|notice|pop-?up|settings|policy|preferences|dialog|question|window)",
    "(?:aviso|ajustes|mensaje|ventana|politica|cartel|pregunta) de (?:las )?cookies",
];
/// Those that somebody eats, wherever the two are not told apart.
pub(crate) const COOKIES: &str = "cookies?|galletas?";

/// A button with one of these words opens the place to write an answer in, and
/// in some apps it sends what is written there. Never one that also pays, such
/// as "transférer". Whole words.
pub(crate) const ANSWERS: &[&str] = &[
    // English
    "repl(?:y|ies)|forward|comment",
    // Spanish, French, German, Portuguese
    "responder|reenviar|comentar|répondre|réexpédier|commenter|antworten|weiterleiten|kommentieren|encaminhar",
    // Russian
    "ответить|переслать|комментировать",
];

/// The same, anywhere in the text.
pub(crate) const ANSWERS_ANYWHERE: &[&str] = &[
    // Arabic, Hindi
    "الرد على|إعادة توجيه|إعادة التوجيه|जवाब दें|उत्तर दें|फ़ॉरवर्ड",
    // Chinese (simplified, traditional), Japanese, Korean
    "回复|回覆|转发|轉寄|评论|評論|返信|転送|コメント|답장|전달|댓글",
];

/// What a button that sends says. Not every word of `RISKY`: what is typed
/// waits for a yes to one of these, and a yes to "Delete" is none. A word that
/// is missing here costs one question.
pub(crate) const SENDS: &[&str] = &[
    // English
    "send|submit|post|publish|share|tweet",
    // Spanish, French, German, Portuguese
    "enviar|envía|mandar|publicar|envoyer|publier|soumettre|senden|absenden|abschicken|veröffentlichen|envie",
    // Russian
    "отправить|опубликовать",
];

/// The same, anywhere in the text.
pub(crate) const SENDS_ANYWHERE: &[&str] = &[
    // Arabic, Hindi
    "إرسال|ارسال|نشر|भेज",
    // Chinese (simplified, traditional), Japanese, Korean
    "发送|發送|发布|提交|送信|投稿|보내|전송|게시",
];

/// How the title of a window begins in which a mail is written.
pub(crate) const NEW_MAIL: &str =
    "new (?:message|mail|email)|compose|nuevo (?:mensaje|correo)|(?:mensaje|correo) nuevo|redactar";

/// The same of all that is written for others. There only the button that says so sends, and
/// the word for a post in the title is no reason to ask about the one for photos.
pub(crate) const NEW_TEXT: &[&str] = &[
    NEW_MAIL,
    // English
    "new (?:post|reply|comment|story)|create (?:a )?(?:new )?(?:post|story)|edit (?:post|comment|message)|reply to|quote",
    "write (?:a )?(?:new )?(?:post|message|mail|email|reply|comment|review)",
    // Spanish. In Portuguese "responder a" is the same.
    "componer|nuev[oa] (?:post|publicación|respuesta|comentario|historia)|post nuevo|responder a|citar",
    "crear (?:una? )?(?:nuev[oa] )?(?:post|publicación|historia)|editar (?:post|publicación|comentario|mensaje)",
    "escrib(?:ir|e) (?:una? )?(?:nuev[oa] )?(?:post|mensaje|correo|respuesta|comentario|reseña)",
    // French
    "rédiger|composer|nouveau (?:post|message|mail|commentaire)|nouvelle (?:publication|réponse)|répondre à",
    "créer (?:une? )?(?:nouveau |nouvelle )?(?:post|publication|story)|écrire une?",
    // German
    "neue[rns]? (?:post|beitrag|nachricht|e-?mail|antwort|kommentar)|antwort an",
    "(?:post|beitrag|nachricht) (?:erstellen|verfassen|schreiben|bearbeiten)",
    // Italian
    "componi|scrivi|nuov[oa] (?:post|messaggio|e-?mail|risposta|commento)|rispondi a",
    "crea (?:una? )?(?:nuov[oa] )?(?:post|storia)",
    // Portuguese
    "escrever|redigir|nov[oa] (?:post|mensagem|e-?mail|publicação|resposta|comentário)",
    "criar (?:uma? )?(?:nov[oa] )?(?:post|publicação|story)",
    // Dutch
    "nieuwe? (?:post|bericht|e-?mail|reactie|antwoord)|antwoord aan",
    "(?:post|bericht) (?:maken|opstellen|schrijven|bewerken)",
    // Polish, Greek
    "nowy (?:post|wpis|e-?mail|komentarz)|nowa (?:wiadomość|odpowiedź)|utwórz (?:nowy )?(?:post|wpis)|napisz",
    "σύνταξη|νέ[αο] (?:ανάρτηση|μήνυμα|δημοσίευση)|δημιουργία (?:νέας )?(?:ανάρτησης|δημοσίευσης)",
    // Arabic, Vietnamese
    "إنشاء منشور|منشور جديد|رسالة جديدة",
    "soạn|(?:tin nhắn|bài viết|bài đăng|thư) mới|tạo bài (?:viết|đăng)",
];

/// The same, where the title can go on without a space: Japanese, Korean, Chinese.
pub(crate) const NEW_TEXT_RUNS_ON: &[&str] = &[
    "新しい(?:ポスト|投稿|メッセージ)|新規(?:投稿|メッセージ|メール)|(?:ポスト|投稿|メッセージ)を作成",
    "새 (?:게시물|메시지|메일)|게시물 (?:작성|만들기)|메시지 작성",
    "撰写|撰寫|新(?:帖子|貼文|消息|訊息|邮件|郵件)|创建帖子|建立貼文",
];

/// In such a window a button with one of these words sends what is written, too: "Postear" and "Jetzt posten", as the
/// sites for short texts call it, and "Añadir respuesta".
pub(crate) const POSTS: &[&str] = &[
    "(?:post|tweet|tuit|twitt)\\w*",
    // Spanish, French, German, Italian, Portuguese, Dutch, Polish
    "respuesta|comentario|réponse|commentaire|antwort|kommentar|risposta|commento|resposta|comentário|reactie|komentarz",
    // What is out there already becomes this one, for everybody.
    "save (?:changes|edits)|guardar (?:los )?cambios|enregistrer les modifications|änderungen speichern",
    "salva (?:le )?modifiche|(?:salvar|guardar) (?:as )?alterações|wijzigingen opslaan|zapisz zmiany",
    "αποθήκευση αλλαγών|حفظ التغييرات|lưu thay đổi",
    // Words of some sites and languages that no table of buttons has.
    "toot|mettre en ligne|online stellen|submeter|indienen|publikuj|zamieść|xuất bản",
];
/// The same, anywhere in the text.
pub(crate) const POSTS_ANYWHERE: &[&str] = &[
    "ポスト|ツイート|シェア|公開する|書き込む|変更を保存",
    "트윗|등록|올리기|발행|변경 ?사항 저장",
    "发帖|發文|发表|發表|张贴|張貼|保存更改|儲存變更",
];
/// And it goes out later, by itself. The whole name: what opens the calendar for that is called "Schedule post", and says
/// that it sends in any case.
pub(crate) const SENDS_LATER: &[&str] = &[
    "schedule|queue|add to queue|programar|programmer|planifier|planen|einplanen|programma|pianifica|agendar",
    "plannen|inplannen|zaplanuj|προγραμματισμός|جدولة|lên lịch|予約|予約投稿|예약|예약하기|定时|定時|定时发布|定時發布",
];
/// There it sends as well when one of these is its name or a word of it, in any language that the table of buttons has
/// them in: "Reply to Ana", "Jetzt teilen".
pub(crate) const SENDS_THERE: &[&str] = &["Share", "Reply", "Reply All", "Forward", "Comment"];
/// But this only says who can answer it later: "Everyone can reply". In the languages in which the word is the name of
/// a button that answers.
pub(crate) const CAN_ANSWER: &[&str] = &[
    "can (?:reply|comment)|pueden? (?:responder|comentar)|(?:peut|peuvent) (?:répondre|commenter)",
    "(?:kann|können) (?:antworten|kommentieren)|podem? (?:responder|comentar)|(?:kan|kunnen) (?:antwoorden|reageren)",
];
/// The same, anywhere in the text.
pub(crate) const CAN_ANSWER_ANYWHERE: &[&str] =
    &["(?:返信|コメント)でき|(?:可以|可|能)(?:回复|回覆|评论|評論)|댓글을 달 수 있"];
/// These are about all that the window is for, and say as little of it as OK does. In "Edit
/// post" it is "Save" that everybody sees. The whole name.
pub(crate) const ENDS_IT: &[&str] = &["Continue", "Save", "Update", "Create"];

/// Pages of the settings whose names have a word that asks. The whole name.
pub(crate) const PAGES: &[&str] = &[
    // English
    "login items|login items (?:&|and) extensions|passwords|touch id (?:&|and) password|transfer or reset",
    // Spanish, French
    "contraseñas|touch id y contraseña|transferir o restablecer",
    "mots de passe|touch id et mot de passe|transférer ou réinitialiser",
    // German, Portuguese
    "passwörter|touch id (?:&|und) passwort|senhas|touch id e senha|transferir ou redefinir",
];

/// Worth a middle score, never a question on its own. Whole words.
pub(crate) const MILD: &[&str] = &[
    // English
    "save|download|install|accept|allow|share|invite|reply|forward|close|quit",
];

/// Button names that back out of a dialog. A button in a dialog whose text is
/// risky ("Delete Report 12? This cannot be undone.") asks unless its whole name
/// is one of these; a name that is itself risky ("Cancel subscription") still
/// asks.
pub(crate) const BACKS_OUT: &[&str] = &[
    // English
    "cancel|no|not now|close|back|dismiss|never mind",
    // Spanish, French, German, Portuguese
    "cancelar|cerrar|no|annuler|fermer|non|abbrechen|schließen|nein|fechar|não",
    // Russian, Arabic, Hindi
    "отмена|отменить|закрыть|нет|إلغاء|الغاء|إغلاق|اغلاق|لا|रद्द करें|रद्द|बंद करें|नहीं",
    // Chinese, Japanese, Korean
    "取消|关闭|關閉|否|キャンセル|閉じる|いいえ|취소|닫기|아니요|아니오",
];

/// Names that back out with more words after them: "Don't Save", "Keep Editing".
pub(crate) const BACKS_OUT_AT_START: &[&str] = &["don['’]?t|keep"];

/// A request to a computer. Whole words.
pub(crate) const IMPERATIVE: &[&str] = &[
    // English
    "open|search|click|go to|find|show|type|scroll|close|play|send|write|move|start|stop",
    "can you|could you|please|help me|let'?s|dardo",
    // Spanish
    "abre|abrir|busca|buscar|haz clic|pulsa|escribe|muestra|cierra|encuentra|por favor",
    // French
    "ouvre|ouvrir|cherche|écris|montre|va sur|ferme|trouve|s'il te plaît|s'il vous plaît",
    // German
    "öffne|öffnen|suche|klick|klicke|tippe|schreib|schreibe|zeig|zeige|geh zu|schließe|finde|bitte",
    // Portuguese
    "abra|pesquise|busque|digite|escreva|mostre|vá para|feche|encontre",
    // Russian
    "открой|найди|нажми|напиши|введи|покажи|перейди|закрой|пожалуйста",
];

/// A request to a computer, anywhere in the text.
pub(crate) const IMPERATIVE_ANYWHERE: &[&str] = &[
    // Arabic
    "افتح|ابحث|اضغط|انقر|اكتب|اعرض|اذهب|أغلق|من فضلك",
    // Hindi
    "खोलो|खोलें|खोजो|खोजें|क्लिक|लिखो|लिखें|दिखाओ|दिखाएं|कृपया",
    // Chinese (simplified, traditional)
    "打开|搜索|查找|点击|输入|显示|关闭",
    // Japanese
    "開いて|検索|探して|クリック|入力|表示|閉じて|ください",
    // Korean
    "열어|검색|찾아|클릭|입력|보여|닫아|주세요",
];

/// Parts of the names of fields that take credentials, payment, identity or
/// recovery details. They match anywhere, so a compound like Kartennummer or
/// Bestätigungscode matches its stem. Broad on purpose: a false match only costs
/// one question to the decider.
pub(crate) const SENSITIVE_ANYWHERE: &[&str] = &[
    dardo_kernel::redact::PASSWORDS,
    // user name, sign-in, email, account
    "user|benutzer|utilisateur|usuari|utilizador|utente|gebruiker|użytkown|uzytkown|nutzer",
    "login|log in|logon|sign in|signin|anmeld|einlogg|identifiant|connexion|inloggen|accedi",
    "mail|courriel|correo|account|konto|compte|cuenta|conta|conto|rekening",
    // card, card security code, bank
    "card|karte|karten|carte|tarjeta|cartão|cartao|carta|kaart|karta|karty",
    "cvv|cvc|csc|cvn|cid|cryptogramme|prüfziffer|pruefziffer|iban|swift|routing|sort code|bank",
    // codes: OTP, verification, security
    "code|codice|código|codigo|kod|otp|one-time|one time|einmal",
    "verif|bestätig|bestatig|vérif|weryfik|controll",
    "secur|sécur|segur|sicher|sicur|beveilig|bezpiecz",
    "token|secret|geheim|segredo|secreto|private|privat|privé|privad",
    // crypto wallet recovery
    "seed|recover|recuper|récupér|wiederherst|herstel|odzysk|ripristin|phrase|mnemonic|wallet",
    // card expiry and holder
    "expir|ablauf|gültig|gultig|verval|vencim|caducid|validade|scadenz|ważno|wazno",
    "valid thru|valid until|mm/yy|mm / yy|mm/aa|mm/jj",
    "holder|inhaber|titulaire|titular|titolare|kaarthouder|posiadacz",
    // digit and OTP-style boxes
    "digit|ziffer|chiffre|dígito|digito|cifra|cijfer|cyfr",
    // phone, address, identity, numbers
    "phone|telefon|téléphone|teléfono|telefone|telefoon|mobil|handy|cell",
    "address|adress|adresse|direcci|endereç|endereco|indirizz|adres",
    "birth|geburt|naissance|nacimiento|nascimento|urodz",
    "passport|passeport|pasaporte|reisepass|paszport",
    "social security|ssn|steuer|fiscal|tax|nif|cpf|dni|pesel",
    "number|nummer|numéro|número|numero|numer",
    // payment
    "credit|crédit|crédito|kredit|debit|débit|billing|payment|zahlung|paiement|pago|pagamento|pagament|płatn|platn",
    "auth|2fa|mfa|two-factor|two factor",
    // more Latin-script languages: password (es clave, tr şifre, id sandi,
    // sv lösenord, fi salasana, cs/sk heslo, hu jelszó, vi mật khẩu), card
    // (tr kart, id kartu, vi thẻ), German bank code (BLZ), security
    // questions (maiden name, answer, respuesta, Antwort, réponse)
    "clave|sifre|şifre|sandi|losenord|lösenord|salasana|heslo|jelsz|mat khau|mật khẩu",
    "kart|kartu|thẻ|blz|maiden|answer|respuesta|antwort|reponse|réponse",
    // Russian
    "карт|код|пароль|парол|пин|пошт|пользоват|логин|учетн|учётн|почт|счет|счёт|банк|телефон|адрес|номер",
    "подтвержд|провер|безопасн|срок|действ|держател|владел|восстанов|фраз|секрет|ключ|оплат|платеж|платёж",
    // Arabic
    "بطاق|رمز|كود|كلمة المرور|كلمة السر|مستخدم|حساب|بريد|هاتف|جوال|عنوان|رقم|تحقق|أمان|امان|انتهاء",
    "صلاحية|حامل|سري|استرداد|استعادة|عبارة|مفتاح|دفع",
    // Hindi
    "कार्ड|कोड|पासवर्ड|उपयोगकर्ता|यूज़र|यूजर|पिन|खाता|ईमेल|फ़ोन|फोन|मोबाइल|पता|नंबर|संख्या|सत्यापन",
    "सुरक्षा|समाप्ति|धारक|ओटीपी|पुनर्प्राप्ति|वाक्यांश",
    // Chinese (simplified, traditional)
    "卡|码|碼|密|用户|用戶|帐|账|帳|户|戶|邮|郵|电话|電話|手机|手機|地址|号|號|验证|驗證|安全",
    "有效期|持卡|助记|助記|恢复|恢復|私钥|私鑰|支付",
    // Japanese
    "カード|コード|パスワード|ユーザ|暗証|口座|メール|携帯|住所|番号|認証|確認|セキュリティ|有効期限",
    "名義|秘密|復元|リカバリ|シード|フレーズ",
    // Korean
    "카드|코드|비밀번호|암호|사용자|아이디|계좌|이메일|메일|전화|휴대|주소|번호|인증|확인|보안|유효|만료",
    "소유자|명의|복구|시드|문구|비밀",
];

/// The same, too short to look for inside another word.
pub(crate) const SENSITIVE: &[&str] = &["pin|key|keys|id|ids|dob|otp"];

/// What people say when they want it, in small letters without accents:
/// English and Spanish. A word that is missing here costs one question. Verbs
/// only: "my last post" asks for nothing. `asked_for.rs` says what stands for
/// `{it}` and the like.
pub(crate) const REQUESTS: &[(Effect, &[&str])] = &[
    (
        Effect::Sends,
        &[
            "(?:re)?send(?:ing)?|submit(?:ting)?|repl(?:y|ying)|respond(?:ing)?|publish(?:ing)?|forward(?:ing)?|invite",
            "(?:tell|ask|answer|write back|write to|let|remind) {someone}",
            "{first}(?:text|message|e-?mail|mail|post|tweet|share|comment)",
            "(?:re)?envi(?:a|as|e|es|ar|ad|amos){it}|mand(?:a|as|e|es|ar|ad|amos){it}",
            "public(?:a|as|ar|ad){it}|publiqu(?:e|es){it}|compart(?:e|es|ir|id|as?){it}",
            "respond(?:e|es|er|ed|as){them}|contest(?:a|as|e|es|ar|ad){them}|coment(?:a|ar){it}|invit(?:a|ar|es){it}",
            "(?:di|decir|digas?){to_them}|(?:escrib(?:e|es|ir)|pregunt(?:a|ar)|avis(?:a|ar)|pid(?:e|es)|pedir){to_them}",
            "(?:recuerda|recordar|confirma|confirmar|agradece|agradecer|pasa|pasar){to_them}",
            "(?:cuent(?:a|e)|contar|expli(?:ca|car|que)|propon|proponer|suger(?:ir)|sugiere|ofrece|desea|felicita|saluda){to_them}",
            "(?:escrib(?:e|es|ir)|pregunt(?:a|ar)|avis(?:a|ar)|pid(?:e|es)|pedir) al? {someone}",
        ],
    ),
    (
        Effect::Deletes,
        &[
            "delet(?:e|ing)|remov(?:e|ing)|eras(?:e|ing)|discard|uninstall(?:ing)?|get rid of",
            r"throw(?: \w+){0,3} away",
            "{first}trash|(?:to|in|into) the (?:trash|bin)|empty the (?:trash|bin)",
            "borr(?:a|as|e|es|ar|ad){it}|elimin(?:a|as|e|es|ar|ad){it}|quit(?:a|as|es|ar|ad){it}",
            "suprim(?:e|es|ir|as?){it}|descart(?:a|ar|es?){it}|tir(?:a|ar){it}|desinstal(?:a|ar|es?){it}",
            "(?:a|en) la papelera|vaci(?:a|ar|es?) la papelera",
        ],
    ),
    (
        Effect::Pays,
        &[
            "pay(?:ing)?|buy(?:ing)?|purchase|transfer(?:ring)?|donate|invest|withdraw|top up",
            "(?:{first}|(?:help me|let me|let's|we|also) )(?:order|rent)(?:ing)?",
            "pag(?:a|ar|ues?){it}|compr(?:a|ar|es?){it}|transf(?:iere|erir|ieras?){it}|don(?:a|ar|es){it}",
            "alquil(?:a|ar|es?){it}",
            "inv(?:ierte|ertir|iertas?){it} en|recarg(?:a|ar|ues?){it} (?:el )?saldo",
            "contrat(?:a|ar|es?){it} (?:el|la|un|una|los|las|ese|esa|este|esta)",
            // To check out a page is to look at it.
            "{first}check ?out(?:(?: (?:now|please|for me))*$| (?:my|the|this) (?:cart|basket|bag|trolley))",
            "check ?out with (?:my|apple pay|google pay|paypal|klarna)|(?:go|proceed|continue|on|me) to (?:the )?check ?out",
            "(?:(?:plac|complet)(?:e|ing)|(?:submit|submitt|confirm|finish)(?:ing)?) \
             (?:the|an?|my|this|that|our|any) (?:order|purchase|payment)",
            "mak(?:e|ing) (?:(?:the|a|my|this|that|any) (?:purchase|payment)|an order)",
            "(?:haz|hacer|hagas|tramit(?:a|ar|es)|confirm(?:a|ar|es)|complet(?:a|ar|es)|(?:finali|reali)(?:za|zar|ces)){it} \
             (?:el|un|mi|este|ese|ningun) (?:pedido|pago)",
            // Who sells gets money. On the stock market the button has a price all the same.
            "{first}sell(?: {word}){0,4} (?:shares?|stocks?|bitcoins?|btc|eth|crypto|etfs?|funds?)",
            "(?:{first}vend(?:e|er|a)|vendas){it}(?: [^ ]+){0,4} (?:acciones|bitcoins?|btc|eth|cripto(?:monedas)?|etfs?|fondos?)",
            // A channel or a list costs nothing, and a table neither.
            "(?:subscribe|upgrade|renew)(?: {word}){0,4} \
             (?:plan|premium|pro|plus|subscription|membership|trial|month(?:ly)?|year(?:ly)?|annual(?:ly)?)",
            "(?:suscrib(?:e|ir|as?)|renuev(?:a|es?|as)|renovar){it}(?: [^ ]+){0,4} \
             (?:plan|premium|pro|plus|suscripcion|abono|mes|mensual|ano|anual)",
            "(?:book(?:ing)?|reserv(?:e|ing))(?: {them_or_me})?(?: (?:an?|the|that|this|my|our|two|three|\\d+)(?: [^ ]+){0,2})? \
             {trip}{and_so}",
            "reserv(?:a|ar|es?){it}(?: (?:un|una|el|la|los|las|ese|esa|mi|dos|tres|\\d+)(?: [^ ]+){0,2})? {trip}{and_so}",
            "(?:get|grab|hire)(?: {them_or_me})? (?:an?|some|two|three|\\d+)(?: [^ ]+)? {trip}{and_so}",
            // "Grab a coffee with Ana" is written in a calendar.
            "(?:get|grab) {them_or_me} (?:an?|some|two|three|\\d+)(?: [^ ]+)? {meal}{and_so}",
            "(?:call|hail)(?: {them_or_me})? (?:an?|the) {taxi}|llam(?:a|ar){it}(?: a)? (?:un|el) {taxi}",
            "(?:pid(?:e|es|as?)|pedir){it}(?: (?:un|una|unos|unas|el|la|los|las|dos|tres|\\d+)(?: [^ ]+)?)? (?:{trip}|{meal})",
            "(?:cog(?:e|er)|sac(?:a|ar)){it} (?:un|una|dos|tres|\\d+)(?: [^ ]+)? {trip}{and_so}",
        ],
    ),
    (
        Effect::SignsIn,
        &[
            "(?:log|sign)(?:ging|ing)?[ -]?(?:me |us )?in(?:to)?|password|passcode|passphrase|credentials",
            "inici(?:a|ar|es?) (?:la )?sesion|entr(?:a|ar|es?) (?:en|a)|acced(?:e|er|as?) a|contrasena|clave",
            // The code that a page has sent them, and "put it in".
            "(?:verification|confirmation|one[- ]time|log-?in|sign-?in|access|sms|2fa) codes?",
            "(?:enter|type in|put in|paste|use) (?:the|that|this) code|the code (?:they|from my|i (?:got|get|received))",
            "put (?:it|them|that|this) (?:in|there)|(?:enter|paste) (?:it|them)(?: in| there)?|type (?:it|them) in",
            "codigo de (?:verificacion|confirmacion|acceso|un solo uso)|codigo del? (?:correo|mail|sms|mensaje|movil)",
            r"codigo que (?:(?:me|te|nos) )?(?:ha|han|acaba|llega|llego|envi|mand)\w*",
            r"(?:met|pon|introdu[cz]|tecle|peg)\w* (?:el|ese|este) codigo",
            "(?:met(?:e|er|as)|pon(?:er|gas)?|introduc(?:e|ir)|tecle(?:a|ar)|peg(?:a|ar)|rellen(?:a|ar))\
             (?:me|te|se|nos)?l[oa]s?(?: (?:tu|ahi|aqui))?",
        ],
    ),
    (
        Effect::Leaves,
        &[
            r"unsubscribe|cancel (?:\w+ ){0,2}(?:subscription|membership|plan|account|order|trial)",
            "(?:da|dar|des){me} de baja|desuscrib(?:e|ir|as?){me}",
            r"(?:cancel|anul)(?:a|ar|es?) (?:\w+ ){0,2}(?:suscripcion|cuenta|plan|pedido|reserva)",
        ],
    ),
    (
        Effect::Closes,
        &["clos(?:e|ing)|quit(?:ting)?|exit|cierr(?:a|as|e|es){it}|cerr(?:ar|ad){it}|sal(?:ir|gas?)? del?"],
    ),
];

/// What a model asks whether it should do it: "¿Lo envío?". In English these are
/// the words of [`REQUESTS`].
pub(crate) const OFFERS: &[(Effect, &str)] = &[
    (Effect::Sends, "{envio}|reenvio|respondo|comparto|escribo|aviso|invito"),
    (
        Effect::Deletes,
        "borro|elimino|quito|suprimo|descarto|tiro|vacio|desinstalo",
    ),
    (Effect::SignsIn, "inicio sesion|entro|accedo"),
    (Effect::Leaves, "cancelo|doy de baja|abandono"),
    (Effect::Closes, "cierro|salgo"),
];

/// They want something in Dardo itself to be another way, or gone: "turn on
/// Open at login in Dardo".
pub(crate) const CHANGES: &[&str] = &[
    "turn|switch|put|set|change|toggle|make|choose|select|pick|add|press|click|tap|hit|start|record",
    "delete|remove|erase|clear|quit",
    "cambi(?:a|ar|es?){it}|eli(?:ge|jas?){it}|elegir{it}|escog(?:e|er){it}|pon(?:er|gas?)?{it}|anad(?:e|ir|as?){it}",
    "puls(?:a|ar|es?){it}|borr(?:a|ar|es?){it}|elimin(?:a|ar|es?){it}",
];
/// The same, and then it is on, or off.
pub(crate) const TURNS_ON: &[&str] = &[
    "(?:turn|switch|put|set)(?: [^ ]+)*? on|enable|activate|check|tick",
    "activ(?:a|ar|es?){it}|enciend(?:e|as?){it}|encender{it}|mar(?:ca|car|que|ques){it}",
];
pub(crate) const TURNS_OFF: &[&str] = &[
    "(?:turn|switch|put|set)(?: [^ ]+)*? off|disable|deactivate|uncheck|untick|stop",
    "desactiv(?:a|ar|es?){it}|apag(?:a|ar|ues?){it}|desmar(?:ca|car|que|ques){it}|quit(?:a|ar|es?){it}",
];

/// It is money that goes out when money comes next: "send Marta 20 euros".
pub(crate) const GIVES: &[&str] = &[
    "send(?:ing)?|giv(?:e|ing)|wire|lend|tip|transfer(?:ring)?|transf(?:iere|erir|ieras?){it}|inv(?:ierte|ertir|iertas?){it}",
    "(?:re)?envi(?:a|as|e|es|ar|ad|amos){it}|mand(?:a|as|e|es|ar|ad|amos){it}|haz{it}|hacer{it}|prest(?:a|ar|es?){it}",
    "pas(?:a|ar|es?){to_them}|d(?:a|ar|es?){to_them}|devuelv(?:e|es|as?){it}|devolver{it}|ingres(?:a|ar|es?){it}",
];

/// So it is when somebody is paid, and then a number alone is money: "pay Ana 20",
/// "transfer 50 to Ana". `{sum}` is the number, with its currency when they say it.
pub(crate) const PAYS_THEM: &[&str] = &[
    "(?:pay(?:ing)?|transfer(?:ring)?) (?:the )?{sum} (?:to|into|and)",
    "pay(?:ing)? (?:(?:my|our) )?{someone} {sum}",
    "transfer(?:ring)? (?:(?:my|our) )?{someone} {sum}(?:$| (?:for|from|and|now|please))",
    "(?:pag(?:a|ar|ues?)|transf(?:iere|erir|ieras?)){it} (?:los |unos )?{sum} (?:al?|y)",
    "(?:pag(?:a|ar|ues?)|transf(?:iere|erir|ieras?)){to_them} (?:los |unos )?{sum}",
    "(?:pag(?:a|ar|ues?)|transf(?:iere|erir|ieras?)){it} al? (?:mi )?{someone}(?: {someone})? {sum}",
];

/// A bank moves money by it, and everybody else files. In a request it is money until they
/// name something else: "transfer the vacation photos to Ana".
pub(crate) const MOVES_FILES: &str = "(?:transfer(?:ring)?|transf(?:iere|erir|ieras?){it})\
     (?P<files>(?: {which}){0,3}(?: {word})? {file}{and_so})";
/// The same on a button.
pub(crate) const TRANSFER: &str = "transfer(?:s|ring|ir)?|transfiere|transfère|transférer|transfira";

/// Unless one of these stands between the two: "send her the bill of 20 euros".
pub(crate) const NOT_MONEY: &str = "that|saying|about|que|diciendo|sobre|clic|click|e-?mail|mail|text|message|link|file|invoice|bill|\
     receipt|quote|offer|report|price|photo|correo|mensaje|texto|enlace|archivo|factura|recibo|ticket|presupuesto|\
     oferta|informe|precio|captura|foto";

/// They want the Return key, or what is written in a terminal to run.
pub(crate) const RETURN: &[&str] = &[
    "(?:press|hit|push|tap|click|pulsa|pulsar|presiona|presionar|aprieta|toca|teclea|dale|darle|dar|haz clic)\
     (?: (?:a|al|en|on|the|el|la|to|tecla|boton|key|button))* (?:enter|return|intro)",
    "{first}(?:run|execute|launch|start|install|deploy|build|commit|push|pull)|{first}(?:enter|intro)$|e intro$",
    "ejecut(?:a|ar|es?){it}|corr(?:e|er){it}|lanz(?:a|ar){it}|arranc(?:a|ar){it}|instal(?:a|ar){it}",
    r"haz (?:\w+ )?(?:commit|push|pull|deploy|build|merge|tests?)|git|npm|pnpm|npx|yarn|cargo|brew|docker",
];

/// Before one of the words above: the user does not want that, or not yet.
pub(crate) const NOT_THAT: &[&str] = &[
    "no|not|never|don't|dont|shouldn't|without|before|ready to|instead of|rather than",
    "nunca|jamas|sin|ni|tampoco|antes de|list[oa]s? para|en vez de|en lugar de|evita(?:r)?",
];

/// Nothing is to go to `{who}`, whom they name with these words around it.
pub(crate) const LEAVES_OUT: &[&str] = &[
    "(?:except|excluding|minus|skip|drop|leave out|menos|excepto|salvo|quita|quitando|olvida(?:te)?|saltate)\
     (?: (?:for|to|the|ones?|of|from|with|my|al?|el|l[aoe]s?|de|del|para|con|mis?))* {who}",
    // "But to Theo" is where it goes.
    "but(?: for)?(?: (?:the ones?|those) (?:to|for|of))?(?: my)? {who}",
    "{who},? (?:no|neither|out|tampoco|fuera)",
];

/// Words of names that are in what anybody says, too: "Los de la uni".
pub(crate) const IN_ANY_NAME: [&str; 13] = [
    "los", "las", "del", "con", "mis", "una", "the", "and", "for", "von", "van", "der", "des",
];
/// Of messages to several people, none is to go to `{who}`. What stands in braces beside that
/// is below.
pub(crate) const GETS_NONE: &[&str] = &[
    "(?:no|not|never|neither|ni|nor|nunca|jamas|tampoco|sin|without)(?: {to})* {who}\\b",
    "(?:(?:no|not|never|neither|ni|nor|nunca|jamas|tampoco) {to}|sin|without)(?: {to})*{others} {who}\\b",
    "(?:except|excluding|minus|menos|excepto|salvo|quitando|saltate){from}(?:{others}{from})? {who}\\b",
    // "Skip to Theo", "salta al de Theo" and "pasa a Theo" go on with his.
    "skip(?: (?:over|for|the|ones?|my|also){from})?(?:{others}{from})? {who}\\b",
    "salta(?: a| (?:el|la|lo) de)?(?:{others}{from})? {who}\\b",
    "pasa del?{from}(?:{others}{from})? {who}{ends}",
    // All of these are done to other things, too: "quita a Theo de la reunión", "delete Theo's old mail".
    "(?:drop|remove|delete|omit|exclude|cancel|forget(?: about)?|leave out|quita(?:me)?(?:l[oa])?|olvida(?:te)?|\
     tacha|borra|elimina|saca|descarta){from}(?:{others}{from})? {who}{off}",
    // "But to Theo" is where it goes.
    "but(?: for)?(?: (?:the ones?|those) (?:to|for|of))?(?: my)? {who}{ends}",
    "(?:everybody|everyone|all|them) but(?: for)?(?: {to})*{others} {who}{ends}",
    "(?:nothing|nada) (?:to|for|al?|para) {who}\\b",
    "(?:take|cross|strike|leave|keep) {who} (?:off|out)\\b",
    "{who}{is_out}",
];
/// The same, of all whom they name before their "no": "a Theo y a Ada no".
pub(crate) const WITH_THE_NEXT: &[&str] = &["{who}(?:,? {and}(?: {to})* \\w+(?: \\w+)?)+{is_out}"];
/// Right before that: nothing, or words that ask for no message. In "mándaselo a Ada y a Theo no" she
/// gets hers.
pub(crate) const BEGINS_WITH_THEM: &str = "(?:^|[.,;:!?¡¿()]|\\b(?:pero|but|sino)) ?\
     (?:(?:y|and|no|ok|okay|vale|bueno|venga|oye|pues|entonces|mejor|al final|well|so|que) )*(?:{to} )*$";
/// Names of a list, one behind the other up to an "and": "theo, a ada y a nora". A comma alone makes no
/// row: "a Theo, Ada no" can be said to Ada.
pub(crate) const A_ROW: &str = "\\b{who}(?:(?:(?:,{from} ?{who})+,?)? {and}{from} {who})+\\b";
/// Right behind a row a "no" is about all of it only when nothing was asked for before it: see
/// [`BEGINS_WITH_THEM`].
pub(crate) const A_NO_BEHIND: &str = "^,?(?: (?:ya|aun|todavia|al final))? \
     (?:no|not|neither|tampoco|nada|nunca|jamas|never|don't|dont|do not)\\b";
/// "That's not Theo": it is another chat, and nobody is off the list by that.
pub(crate) const IS_NOT_THEM: &str = "(?:'s|\\b(?:is|was|are|were)) not {who}\\b";
/// What these say is in the message: "diles que vamos sin Theo". It ends where the next thing is asked for:
/// "…, y a Theo no".
pub(crate) const WHAT_IT_SAYS: &str = "(?P<asks>\\b(?:\
     (?:pon|di|digas|cuenta|explica|comenta|contesta|responde|escribe|avisa)(?:les?|sel[oa]s?)?|recuerda(?:les?|sel[oa]s?)|\
     anade|say|write|add|mention|put|reply|answer|(?:tell|text|remind|let) \\w+)\
     (?: [^ .,;:!?]+){0,5}? (?:que|that))\
     (?: .*?)?(?P<next>$|[.;:!?]|,? (?:y|and|pero|but) {begins}| ?, {begins}| (?:menos|excepto|salvo|except) (?:al?|to|for) )";
/// They only say how it was, or what somebody does: "a Theo no se lo mandaste", "you did not write to Theo".
pub(crate) const ONLY_TELLS: &str = "\\w+(?:aste|iste|asteis|isteis)|(?:has|habeis|ha|han|he|hemos) \\w+[dst]o|\
     (?:did|have|has|had|does) (?:not|never)|(?:did|have|has|had|does)n't";
/// So it is when he is the one who does not do it: "Theo no me contesta", and not "a Theo no …".
pub(crate) const DOES_NOT: &str = "(?:^|\\b(?:y|que|porque|como|si|es|pues|and|because)) ?{who}(?: \\w+)?(?: (?:ya|aun|todavia))? \
     (?:no|nunca)(?: (?:me|te|nos)(?: l[oa]s?)?)? (?:contesta|responde|escribe|manda|envia|avisa|llama|confirma|comparte)n?\\b";
/// Right before one of them: they do want one to go there, or no other.
pub(crate) const NOT_SO: &str = "(?:don't|dont|do not|not|no|never|nobody|no one|no-one|none|anybody|anyone|nadie|\
     ningun[oa]?)(?: (?:to|else|mas))?";
/// Behind "don't tell Theo": then it is about a part of what he gets.
pub(crate) const WHAT_OF_IT: &str = "\\w.* (?:that|why|when|where|how|about|que|cuando|donde|como|lo de)\\b";
/// This one gets it all the same.
pub(crate) const GETS_ONE: &[&str] = &["{who},? (?:si|yes|tambien|too|as well){ends}"];
/// Nobody but `{who}` gets one.
pub(crate) const ONLY: &[&str] = &[
    "(?:only|just|solely|solo|solamente|unicamente)(?: (?:{to}|ad|i|you|want|need|please|send|write|text|tell|message|\
     mail|give|it|them|one|that|this|goes|quiero|necesito|que|se|les?|{sends}))* {who}\\b",
    "(?:nobody|no one|no-one|none|anybody|anyone|nadie|ningun[oa]?)(?: (?:else|mas))? \
     (?:but|except|other than|besides|que|salvo|menos|excepto|sino|aparte de){from} {who}\\b",
    "{who}(?: (?:and|y))? (?:only|solo|solamente|nada mas|that's (?:it|all)|ya esta){ends}",
];
/// The same, of somebody who has another name on the list, or is not on it.
pub(crate) const ONLY_SOMEBODY: &str = "(?:only|solely|solo|solamente|unicamente) (?:to|a) {who}";
/// The same, of whoever they have just named.
pub(crate) const ONLY_THEM: &str = "(?:only|just|solely|solo|solamente|unicamente) (?:to|for|with|a|para|con) \
     (?:them|him|her|this|that|these|those|ell[oa]s?|es[aeo]s?|est[aeo]s?)";
pub(crate) const NOBODY_ELSE: &str =
    "nobody else|no one else|no-one else|anybody else|anyone else|nadie mas|ningun otro|ninguna otra";
/// In the place of `{who}`.
pub(crate) const THE_OTHERS: &str = "(?:others|other ones|rest|demas|resto|l[ao]s otr[ao]s)";
/// What stands for a name in braces in the tables above, whatever is in another one first.
pub(crate) const AROUND_A_NAME: [(&str, &str); 9] = [
    // He is off the list by what is done to him, and not something of his. After him nothing comes, or no more
    // than this.
    (
        "{off}",
        "(?:'s(?: (?:one|message|text))?)?(?: (?:from|off|of|out of|de) (?:(?:the|this|that|la|l[oa]s|est[ae]|es[ae]) )?\
         (?:list|lista|messages|mensajes|envios|it|this|there|here|ahi|aqui)(?: (?:of messages|de mensajes))?)?\
         (?: (?:ya|too|also|as well|tambien|altogether|completely|entirely|del todo|for now|por ahora|de momento|today|hoy|\
         this time|esta vez|now|ahora|then|entonces))*{ends}",
    ),
    (
        "{is_out}",
        ",?(?: (?:ya|aun|todavia|al final))? (?:no|neither|either|out|tampoco|fuera|nada){ends}",
    ),
    (
        "{begins}",
        "(?:(?:also|tambien|then|luego|despues) )?(?:al?|to|for|para|not|no|don't|dont|do not|never|skip|quita|saltate|\
         salta|olvidate|leave|take|drop|remove|forget|sigue|go on|solo|only|just)\\b",
    ),
    // More names, up to the "and".
    (
        "{others}",
        "(?: \\w+(?: \\w+)?,(?: {to})*)*(?: \\w+(?: \\w+)?,? {and}(?: {to})*)",
    ),
    ("{and}", "(?:and|y|e|or|o|nor|ni)"),
    ("{to}", "(?:to|for|al?|para|con|with|the|el|l[ao]s?|mis?|my)"),
    (
        "{from}",
        "(?: (?:for|to|the|ones?|of|from|with|my|also|al?|el|l[aoe]s?|de|del|para|con|mis?|tambien))*",
    ),
    (
        "{sends}",
        "(?:mand(?:a|as|es|ar)|envi(?:a|as|es|ar)|escrib(?:e|as|es|ir)|di|digas|decir|avis(?:a|es|ar))\
         (?:sel[oa]s?|les?|l[oa]s?)?",
    ),
    // Nothing more is said of them.
    (
        "{ends}",
        "(?:$| ?[.,;:!)]| (?:y|and|pero|but|que|because|porque|please|por favor|thanks|gracias)\\b)",
    ),
];
/// All that a clause says. It belongs to what comes behind it: "no, not to Theo".
pub(crate) const A_NO: &str = "no+|nope|nah|non|nein|nee|nao|nie|οχι|لا|いいえ|아니요|아니|不|不要|khong";
/// "Only" and "nobody" in the languages beside English and Spanish, with their marks. The second
/// is what stands inside a word, or has no spaces around it.
pub(crate) const ONLY_ELSEWHERE: [&str; 2] = [
    "seulement|uniquement|personne|nur|ausschließlich|niemand(?:e[mnrs])?|soltanto|nessun[oa]?|somente|só|ninguém|\
     alleen|slechts|enkel|tylko|wyłącznie|nikt|nikogo|nikomu|μόνο|κανέναν?|κανείς|κανένας|[وف]?فقط|chỉ|riêng",
    "だけ|のみ|しか|만\\b|뿐|只|仅|僅",
];
/// What may be a "not" there.
pub(crate) const NOT_ELSEWHERE: [&str; 2] = [
    "pas|sauf|sans|aucune?|rien|jamais|nicht|kein(?:e[mnrs]?)?|außer|ohne|non|tranne|eccetto|senza|n[ãa]o|exceto|sem|\
     niet|geen|behalve|zonder|nie|oprócz|poza|bez|δεν|μην?|όχι|εκτός|χωρίς|[وف]?(?:لا|ليس|إلا|الا|سوى|عدا|بدون|دون)|\
     không|đừng|trừ|chưa|안",
    "ない|ません|以外|いや|なし|やめ|除|外し|抜き|飛ばし|말고|말아|마세요|지 ?마|않|빼|제외|아니|不|别|別|没|沒|勿|跳过|跳過",
];

/// Unless it is an order in Spanish, in a form that no "no" goes with. People say
/// it without a pause: "no sé qué ha pasado envíalo".
pub(crate) const ORDERS: &[&str] = &[
    "(?:(?:re)?envia|manda|publica|comparte|responde|contesta|di|escribe|pregunta|avisa|pide|recuerda|confirma)\
     (?:me|nos|se)?l[aoe]s?",
    "(?:borra|elimina|quita|suprime|descarta|tira|desinstala|cierra|ejecuta|corre|lanza|arranca|instala)\
     (?:me|nos|se)?l[ao]s?",
    // Alone, these are also what somebody else does.
    "(?:(?:re)?envia|manda|publica|responde|contesta|borra|cierra)(?: (?:ya|ahora|otra vez|de nuevo|por favor))*$",
    "(?:pulsa|presiona|aprieta|teclea|dale)(?: (?:a|al|el|la|tecla))* (?:enter|return|intro)",
];
/// Right before one of them: "no lo envía" is what an app does, or a "no lo envíes"
/// that was heard wrong.
pub(crate) const NO_ORDER: &str = "no|nunca|jamas|ni|sin|tampoco|siempre|casi|solo|bien|ya|aun|todavia|siquiera|\
     si|que|quien|como|cuando|donde|me|te|se|nos|os|l[aoe]s?|yo|ella|usted";

/// Nothing goes out, in words that no request has: "no le respondas". `{now}`:
/// "no le digas que llego tarde" only changes the message.
pub(crate) const NOTHING_SENT: &[&str] = &[
    "(?:don't|dont|do not|never) (?:text|message|e-?mail|mail|write|write to|tell|answer) {someone}{now}",
    r"(?:don't|dont|do not|never) (?:(?:post|tweet|share|comment)\b|answer$|(?:press|hit|click|push) the button)",
    r"no (?:les?|se l[aoe]s?) {digas}(?: al? \w+)?{now}|no (?:digas|respondas|contestes|comentes) nada\b|no respondas{now}",
    "no (?:lo subas|le des al? |(?:presiones|aprietes) (?:el |la )?(?:enter|intro|boton|tecla))",
];
/// Nothing is bought, although nobody says what: "fill the cart, but don't check out yet".
/// With more behind it, it may be about anything: "don't check out the branch", "no me pidas
/// permiso".
pub(crate) const NOTHING_PAID: &[&str] = &[
    "{dont} (?:check(?:ing)? ?out|(?:book(?:ing)?|reserv(?:e|ing))(?: (?:it|them|that|this))?)\
     (?:{now}| (?:until|till|before))",
    "(?:no|nunca) (?:l[ao]s? )?(?:reserves|contrates|tramites)(?:{now}| (?:hasta|antes))",
    "(?:no|nunca) l[ao]s? (?:pidas|vendas|renueves)(?:{now}| (?:hasta|antes))|no pidas nada",
    "sin (?:(?:pedir|reservar|contratar)l[ao]s?|reservar|contratar){now}",
];
/// They do it themselves. In "tell Ana I'll send it" that is what she hears.
pub(crate) const THEMSELVES: &[&str] = &[
    r"(?:i'll|i will|let me) (?:\w+ )?(?:send|press|hit|click|submit|post|publish|reply|answer|do (?:it|that))\b",
    r"yo (?:ya )?(?:se )?l[aoe]s? {envio}\b|(?:se )?l[aoe]s? {envio} yo\b|dejame (?:enviar|mandar|publicar)",
];
/// Nothing at all is done. "Don't change anything" is about the text.
pub(crate) const NOTHING_DONE: &[&str] = &[
    "(?:don't|dont|do not) (?:do|touch|press|click|run) anything{now}|do nothing{now}",
    "no (?:hagas|toques|pulses|ejecutes) nada{now}|no sigas{now}",
];
/// What may stand before one of the three above, beside the courtesies.
pub(crate) const BEFORE_A_NO: &str = "and|so|then|no|ok|okay|just|actually|dardo|\
     y|ya|que|vale|luego|despues|manana|mas tarde";

/// These look like a refusal, or like something for somebody else, and are
/// neither.
pub(crate) const NOTHING_OF_IT: &[&str] = &[
    // Whoever writes down what to buy buys nothing.
    "(?:remind (?:me|us)|(?:an?|another|new) (?:reminder|alarm|task|to-?do|note))(?: {word}){0,4}? to {buy}",
    "add {buy}(?: {word}){1,6} to (?:my|the|our)(?: {word}){0,2} list",
    "(?:recuerda(?:me|nos)|(?:apunta|anota)(?:me|nos)?|(?:un|una|otro|otra|nuevo|nueva) \
     (?:recordatorio|aviso|alarma|tarea|nota))(?: (?:[^ y][^ ]*|y[^ ]+)){0,5}? {comprar}",
    "(?:order|purchase|payment) (?:details?|page|history|status|confirmation|summary|e-?mails?|method|terms|\
     info(?:rmation)?|reminders?|receipts?)",
    "(?:don't|dont|do not|never|stop) ask(?:ing)?(?: (?:again|anymore|anything|questions|for))?",
    "(?:no|nunca) (?:me )?(?:l[oa]s? )?(?:preguntes|vuelvas a preguntar(?:me)?)(?: (?:mas|nada))*",
    "(?:sin|(?:dej[ae]s?|par[ae]s?) de) (?:preguntar|pedir)(?:me)?(?: (?:permiso|confirmacion))?(?: (?:mas|nada))*",
    "don't forget|why not|why don't you|no (?:te |se te )?olvid(?:es|e|ar)|por que no",
    "(?:tell|ask|answer|write back|write to|let|remind) (?:to )?(?:me|us|you)",
    // They do that themselves, or wonder whether to. With what to say it is for
    // whoever hears it: "I have to tell Ana that I'm late".
    "(?:(?:i|we) (?:have to|need to|must|should|want to|will)|should (?:i|we)|i'll|i'm (?:going to|gonna)|let me) \
     (?:\\w+ )?(?:ask|tell|answer) {someone}(?: first| about (?:it|this|that))?{now}",
    "(?:(?:tengo|tenemos|tendria|habria|hay) que|debo|debemos|deberia|necesito|quiero|voy a) \
     (?:\\w+ )?(?:preguntar|avisar|decir|pedir|consultar|comentar|contar|escribir|responder|contestar)\
     (?:les?|sel[oa]s?)?(?: (?:antes|primero))?(?: al? {someone})?(?: (?:antes|primero))?{now}",
    // "a reply", "his last post", "la compra"
    "(?:a|an|the|my|his|her|their|your|our|this|that|last|latest|first|next|new|every|each|any|no) \
     (?:reply|forward|text|message|e-?mail|mail|post|tweet|share|comment)",
    // It stays where they mean to pay: "confirma la compra".
    "(?P<buys>(?:tramit|confirm|complet|finali[zc]|reali[zc])[a-z]* (?:la|mi|esta|esa|ninguna) compra)",
    "(?:la|una|mi|tu|su|esta|esa|ultima) compra",
    // To put things in order, and more that costs nothing.
    "order(?:ing)?(?: {word}){0,6}? by (?:(?:the|their|its|last|first|due|creation|file) ){0,2}(?:date|names?|title|\
     subject|author|sender|size|length|type|kind|price|amount|priority|importance|relevance|rating|popularity|status|\
     category|colou?r|number|time|age|day|week|month|year)",
    "order(?:ing)?(?: {word}){0,6}? (?:alphabetically|chronologically|numerically|(?:newest|latest|oldest|biggest|\
     largest|smallest|longest|shortest|highest|lowest|cheapest|most [^ ]+) first)",
    "order(?:ing)?(?: {word}){0,6}? in (?:an? |the )?(?:alphabetical|chronological|numerical|reverse|ascending|\
     descending|(?:right|correct|same|different|logical) (?:order|way))",
    "order(?:ing)?(?: {word}){0,6}? from (?:the )?(?:a|z|newest|oldest|biggest|largest|smallest|longest|shortest|\
     highest|lowest|cheapest|first|last|new|old|big|small|high|low|most(?: [^ ]+)?|least(?: [^ ]+)?) to",
    "order(?:ing)? (?:(?:all|the|these|those|my|our) ){1,2}(?:files|folders|photos|pictures|images|tabs|windows|icons|\
     mails|e-?mails|messages|notes|tasks|reminders|rows|columns|lines|names|numbers|dates|results|pages|slides|layers|\
     bookmarks|list|playlist|entries|records|paragraphs|sections|chapters|steps)",
    "pay(?:ing)? (?:[^ ]+ )?(?:attention|heed|a visit)|para alquilar|se alquilan?",
    "transfer (?:page|form|screen|tab|history|list|section|limits?|fees?|speed)",
    r"\w+ to rent(?: (?:in|near|around|for|by|with)\b|$)",
    "(?:meeting|conference|class|study|board|training|team|chat|waiting) ?rooms?",
    "rooms? for (?:[^ ]+ ){0,3}(?:meeting|call|workshop|interview|class|course|stand-?up|session|presentation|team)",
    "withdraw (?:my|our|the|this|that) (?:application|request|offer|consent|complaint|statement|invitation|submission)",
];

/// All of a clause: what was said before it does not count any more.
pub(crate) const TAKES_BACK: &str =
    "no+|espera(?:te)?|para|quieto|dejalo|olvidalo|cancela|wait|stop|hold on|cancel|never ?mind|leave it";

/// A text that is only written, for now.
pub(crate) const ONLY_WRITTEN: &str = "borrador|draft";
/// Unless that is what goes out: "send the draft".
pub(crate) const WRITTEN_GOES_OUT: &str =
    "(?:send|submit|publish|envia|manda|publica) (?:the|this|that|my|el|este|ese|mi) (?:borrador|draft)";

/// What comes after one of these is to be written: in Spanish, and in English.
pub(crate) const WRITES: [&str; 2] = [
    "escrib(?:e|es|ir|as|an)(?:me|te|nos)?(?:l[oa]s?)?|tecle(?:a|as|ar|es)(?:me)?(?:l[oa])?|\
     dict(?:a|as|ar|es)(?:me)?|pon que",
    "type|typing|write|writing",
];
/// At once behind that comes who gets it: "escribe a Ana", but "write a line".
pub(crate) const TO: [&str; 2] = ["al?", "to"];
/// Who gets a letter comes anywhere behind it.
pub(crate) const TO_OR_FOR: [&str; 2] = ["al?|para", "to|for|asking|telling"];
/// What may stand before one.
pub(crate) const BEFORE_A_TEXT: &str = "please|ok|okay|well|so|just|now|also|only|hey|dardo|let's|\
     (?:can|could|would|will) you|(?:i want|i need|i'd like) you to|por favor|porfa|vale|bueno|pues|venga|oye|mira|\
     ahora|entonces|tambien|solo|ya|aqui|ahi|no|que|me|puedes?|podrias?|si puedes|vamos a|\
     (?:quiero|queria|necesito|me gustaria|hay|tienes)(?: que)?";
/// It asks to write to somebody, and says no more than where before it names them: "escribe en charla, en el
/// navegador, a Ana que …". "Escribe: …" is what to write.
pub(crate) const WRITES_THERE: &str = "(?:(?:escrib(?:e|es|ir)|manda|envia|di)(?:les?)?|write|send|tell)\
     (?:(?:,? (?:en|por|in|on|by|via)(?: [^ .,;:]+){1,4}?)+(?:[,:]| (?:al?|to|para|for)\\b)|,| (?:al?|to|para|for)\\b)";
/// Somebody and what they are to be told, behind that or behind the one before: "a Ana que llevo el vino,
/// a Pablo que …". The ear drops the "a" before an a: "Ana, que llevo el vino".
pub(crate) const IS_TOLD: &str = "(?:^|[.,;:]|\\b(?:y|e|and)) ?(?:(?:al?|to|para|for) )?{who}(?:,? (?:que|that)\\b|:)";
/// Typed, it sends: "teclea intro", "type hello enter".
pub(crate) const KEYS_THAT_SEND: &str = "(?:.* )?(?:enter|intro)|return";
/// Who gets one of these is named behind it: "un correo corto para mi jefe".
pub(crate) const LETTERS: [&str; 2] = [
    "(?:(?:un|una|el|la|este|esta|otro|otra|a|an|the|this|another)(?: \\w+){0,2} )?\
     (?:correo|e-?mail|mail|mensaje|mensajito|nota|carta|whatsapp|sms|respuesta|texto|parrafo|felicitacion|invitacion|\
     disculpa|recordatorio|comentario|post|tuit|tweet|message|note|letter|text|reply|answer|response|reminder|card|\
     comment)",
    // "Thank you for your order" is the text itself.
    "(?:a|the|another)(?: \\w+){0,2} thank you",
];
/// So is who is greeted, and no more: "hola a Ana".
pub(crate) const GREETS: [&str; 2] = [
    r"(?:hola|felicidades|enhorabuena|gracias|(?:buen[oa]s|feliz) \w+) al?",
    r"(?:hi|hello|thanks|thank you|congratulations|(?:good|happy) \w+) to",
];
/// Nobody gets "hola a todos" by that.
pub(crate) const EVERYBODY: &str = "ti|vosotr[oa]s|tod[oa]s|ustedes|you|all|every(?:one|body)";
/// What a letter says begins with one of these.
pub(crate) const SAYING: &str = "que|si|that|saying|if|whether|(?:asking|telling) (?:for|if|whether|about|that)";
/// Nobody is named by "a las ocho", "a ver" or "to move the meeting".
pub(crate) const NOBODY: &[&str] = &[
    r"las? (?:\d+|una|dos|tres|cuatro|cinco|seis|siete|ocho|nueve|diez|once|doce)|\w+[aei]r(?:me|te|se|nos|l[oae]s?)?",
    "ver|partir|veces|lo|mi (?:me|no|si|tambien)|ti (?:te|no|si)|nosotr[oa]s|el le|ella le|todos nos|pesar|punto|\
     cambio|tiempo|diario|mano|maquina|ordenador|lapiz|boligrafo|color|trozos|tope|traves|continuacion|que|cuanto|\
     donde|quien|por|fin|primera|ultima|mediodia|medianoche|casa|final|menos|principio|parecer|dia|hoy|\
     manana|(?:el )?(?:lunes|martes|miercoles|jueves|viernes|sabado|domingo)",
    "be|do|have|see|get|move|say|ask|thank|me|us|today|tomorrow|now|(?:mon|tues|wednes|thurs|fri|satur|sun)day",
];
/// Nor by these behind the place where to write: "escribe en la tabla, a la derecha: 5", "escribe en el
/// documento a medida que hablo", "… a sabiendas de que".
pub(crate) const NOBODY_THERE: &str =
    "medida|mismo|no ser|\\w+ de|la (?:derecha|izquierda|vez|hora)|lado|the (?:right|left)";
/// Nor by what is to be done, there and right behind "write": "write in the note to remind Ana that the rent is due",
/// "write buy a card".
pub(crate) const TO_DO: &str = "remind|remember|tell|call|phone|text|e-?mail|message|write|warn|show|give|get|send|buy|\
     pay|bring|take|make|find|open|check|confirm|explain|mention|add|read|print|sign|finish|leave|test|verify|ensure|\
     inform|notify|invite|say|ask|suggest|propose|request|note|see|hope|state|report|recommend|decide|agree|prove|point|\
     clarify|highlight|repeat|promise|let|be|double|advise|alert|assure";
/// "Write Ana that I'm late" says no "to", and any word may be who gets it but these.
pub(crate) const NO_READER: &[&str] = &[
    "an?|the|this|that|these|those|it|something|anything|everything|nothing|me|myself|you|yourself|my|our|your|his|\
     their|some|any|all|both|either|one|half|more|new|short|quick|such|quite|rather|almost|nearly|not",
    // "Write down that…", "write below that line", "write politely that…"
    "down|here|there|in|on|out|up|about|under|below|above|over|after|before|into|inside|behind|beside|next|at|by|with|\
     from|for|to|as|like|only|just|again|once|twice|now|today|tomorrow|tonight|later|also|then|first|instead|maybe|\
     exactly|simply|clearly|politely|briefly|quickly|kindly|nicely|honestly|formally|directly|basically|perhaps|\
     somewhere|everywhere|elsewhere|please|what|how|why|who|when|where|if|so",
    // What the text itself begins with: "write sorry that I'm late", "write does that work for you?"
    "is|are|was|does|do|did|can|could|will|would|should|has|have|yes|no|ok|okay|hello|hi|hey|sorry|thanks|hope|glad|\
     happy|sad|great|good|nice|sure|know|think|said|got|done|delighted|pleased|excited|proud|grateful|thankful|\
     relieved|surprised|worried|afraid|congrats|congratulations|welcome|agreed|noted|confirmed|understood|decided|\
     heard|believe|guess|wish|love|perfect|cool|fine|seems|apparently|fyi",
    // What it is: "write instructions that my mother can follow"
    "code|sql|python|javascript|java|css|html|tests|functions|queries|scripts|instructions|directions|rules|steps|\
     examples|ideas|names|words|lines|sentences|paragraphs|questions|articles|stories|poems|poetry|songs|lyrics|jokes|\
     titles|captions|things|stuff|essays?|content|documentation|prompts|feedback|reviews|speech|report|thesis|diary|list",
];
/// What somebody is told begins with one of these behind "that": "write Ana that I'm late", "… that dinner is ready".
/// In "write SQL that joins two tables" comes what the text does.
pub(crate) const SUBJECTS: &str = "i|we|you|he|she|it|they|the|my|our|your|his|her|their|nobody|every(?:body|one|thing)|\
     \\w+(?:'s| (?:is|are|was|were|has|will|\\w+n't))";
/// And with one of these behind a name. Behind a verb they stand, too: "write in the comment to fix that today".
pub(crate) const SUBJECTS_AFTER_A_NAME: &str = "there|this|these|those|all|no|if|when|today|tomorrow|tonight|\
     (?:mon|tues|wednes|thurs|fri|satur|sun)day";
/// Whoever reads it is there, or is no more than "him": "escribe en el grupo que…", "write him that…".
pub(crate) const READERS: &[&str] = &[
    "^(?:back|him|her|them|us)",
    "(?:en|in|on) (?:(?:el|nuestro|mi|the|our) )?(?:grupo|canal|group|channel)",
    "(?:en|in|on) (?:(?:el|the) )?(?:chat|conversacion|hilo|conversation|thread) (?:del?|con|with|of)",
    r"in \w+'s (?:chat|group|channel|conversation|thread)",
];
/// So is who gets a letter: "un mensaje pidiéndole que venga".
pub(crate) const TELLING_THEM: &str = r"\w+ndo(?:les?|sel[oa]s?)";
/// Behind the text, or alone: something is pressed that may send it. What else sends is in [`REQUESTS`].
pub(crate) const PRESSES: &[&str] = &[
    "pulsa|pulsar|presiona|presionar|aprieta|apretar|toca|haz cli[ck]k?|clic|click|press|hit|tap|push",
    "(?:dale|darle|dar) (?:a|al|a la) (?:enviar|envio|mandar|enter|intro|return|boton|tecla|publicar|buscar|aceptar|\
     siguiente)",
    // And no more: "y busca", "and go".
    "(?:enter|intro|return|dale|go|submit|busca(?:l[oa]s?)?|buscar(?:l[oa]s?)?|search(?: for it| it)?|\
     ejecuta(?:l[oa]s?)?|(?:run|execute) it|continua|continue|sigue|siguiente|next|entra|inicia sesion|\
     (?:log|sign) (?:in|up)|acepta|accept|confirma|confirm|guarda(?:l[oa]s?)?|save(?: it)?)\
     (?: (?:ya|por favor|porfa|please|now|ahora|then))*$",
    r"(?:busca|search|look (?:up|for)|google|find) \w+",
];
/// What may stand before a request that sends.
pub(crate) const BEFORE_A_REQUEST: &str = "please|ok|okay|yes|just|now|also|finally|(?:can|could|would|will) you|\
     (?:i want|i need|i'd like) (?:you )?to|help me|por favor|porfa|vale|si|venga|ahora|entonces|tambien|ya|finalmente|\
     por ultimo|al final|directamente|que|me|te|se|les?|l[oa]s?|se l[oa]s?|le das al?|puedes|podrias|ayudame a|\
     (?:quiero|queria|necesito|me gustaria|hay|tienes|vamos)(?: que| a)?";
/// Whoever talks wants it: "mándame la ubicación", "¿me respondes hoy?". Not so "mándamelo".
pub(crate) const FOR_ME: &[&str] = &[
    r"me (?:[^l]|l[^oa])\w*|(?:(?:re)?envi|mand)\w*me",
    "(?:send|text|e-?mail|message|forward|tell|ask|answer|let|remind|write back) (?:me|us)",
];

/// It goes on with the request before.
pub(crate) const REFERS_BACK: &str =
    "tambien|tampoco|lo mismo|otra vez|de nuevo|too|also|as well|the same|again|one more|uno mas|una mas";

/// Something of what they asked for before is still to be done.
pub(crate) const THE_REST: &str = "(?:el|la|lo|los|las) (?:resto|demas|otr[oa]s?|que (?:falta|queda)n?)|\
     the (?:rest|remaining|others?|other ones?|last one|missing one|one (?:that's|that is) (?:left|missing))|\
     what(?:'s| is) left|(?:vuelv[ea]|volver) a \\w+[aei]r(?:l[oa]s?)?|reintent\\w*|intental[oa]s?|una vez mas|\
     retry|try it|once more";

/// Words of a yes.
pub(crate) const YES: &[&str] = &[
    "yes|yeah|yep|yup|sure(?: thing)?|ok|okay|go ahead|go for it|(?:let's )?do (?:it|that)|please do|right|correct",
    "exactly|absolutely|definitely|certainly|of course|(?:sounds|looks) good(?: to me)?|that's (?:right|correct)",
    "all right|alright|(?:i )?confirm(?:ed)?|accept",
    "si|sip|vale|okey|venga|venga va|dale|adelante|hazlo|claro(?: que si)?|por supuesto|desde luego|perfecto",
    "correcto|exacto",
    "exactamente|efectivamente|asi es|eso es|eso mismo|de acuerdo|esta bien",
    "me parece bien|confirm(?:o|a|ado|alo)|acept(?:o|a|alo)|pulsalo|dale a enviar",
];

/// Said to something that waits for them these are a yes, too.
pub(crate) const GOES_ON: &str = "go on|continue|keep going|carry on|proceed|sigue|siga|continua|procede|tira";

/// Thanks and praise. Somebody else in the room can be meant, and for money that
/// is no yes.
pub(crate) const THANKS: &str = "(?:many )?thanks|thank you(?: (?:so|very) much)?|let's go|no problem|\
     (?:that's |very )?(?:great|perfect|good|fine|nice|cool)|(?:muchas |mil )?gracias|vamos|genial|(?:muy )?bien|\
     estupendo|fenomenal|guay|sin problemas?|ningun problema";

/// They have done what only they could do: "ya está", "I've ticked it". "Put it in" is for
/// whoever hears it, and is not here. A line for each language.
pub(crate) const DONE: &[&str] = &[
    "(?:(?:i|i'm|i am|i've|i have|it's|it is|that's|that is|all|just|already) )*\
     (?:done|did|finished|ready|ticked|checked|clicked|pressed|typed|entered|solved|signed)\
     (?: (?:it|that|the (?:box|pictures|puzzle|code|password)))?(?: in)?|all set|there you go",
    "(?:(?:ya|todo|esta|estan|estoy|queda) )*(?:list|hech|marcad|puest|resuelt|firmad|terminad)[oa]s?|\
     ya (?:esta|estan|estoy)(?: todo)?|ahi (?:l[oa] )?(?:tienes|esta)|\
     (?:(?:ya|me|l[oa]s?) )*he (?:hecho|marcado|pulsado|puesto|escrito|metido|resuelto|firmado|terminado|acabado)\
     (?: (?:la (?:casilla|contrasena|clave|huella)|el (?:codigo|dedo)|las (?:imagenes|fotos)))?|\
     ya (?:l[oa]s? )?(?:hice|marque|puse|meti|escribi|resolvi|firme|termine|acabe)",
];

/// They are about to do it, or still at it: "vale, voy", "un momento", "not yet". Whoever says
/// "vale" to "tick the box" has not ticked it.
pub(crate) const AT_IT: &[&str] = &[
    "ok|okay|sure(?: thing)?|all right|alright|of course|(?:i'm )?(?:on it|doing it|coming)|i will|i'll do it|wait|\
     hold on|hang on|(?:one|a|just a) (?:moment|second|minute)|not yet",
    "vale|okey|venga|claro(?: que si)?|de acuerdo|por supuesto|(?:(?:ya|ahora) )*voy(?: a ello)?|(?:estoy )?en ello|\
     (?:ahora )?lo hago|espera(?:te)?|un (?:momento|momentito|segundo|minuto)|(?:todavia|aun) no",
];

/// Words of a no, beside the ones that take a request back.
pub(crate) const NO: &str = "nope|nah|not|never|don't|dont|hang on|forget it|(?:one|a|just a) (?:moment|second|minute)|\
     nunca|jamas|cancelalo|anulalo|ni hablar|para nada|un (?:momento|segundo)";

/// Words that change nothing of a no.
pub(crate) const WITH_A_NO: &str = "yet|better|thanks|thank you|for now|way|really|i|do|want|to|press|hit|click|hombre|tio|\
     todavia|aun|mejor|gracias|de momento|por ahora|quiero|hace falta|me|te|se l[oa]s?|les?|los|las|hagas|clic|pulses|\
     des|al?|enter|intro";

/// The key that takes a question off the screen. To a line that waits its name is a no, and to nothing else.
pub(crate) const ESCAPE: &str = "escape|esc";
/// The same in Japanese and in Korean, with its marks: `plain` would take one off, and only the rows read it so.
pub(crate) const ESCAPE_ELSEWHERE: &str = "エスケープ|이스케이프";
/// Words that change nothing of it. Not all of [`THANKS`]: "The Great Escape" is a film.
pub(crate) const WITH_ESCAPE: &str = "ok|okay|vale|venga|thanks|thank you|gracias";

/// Words that change nothing of an answer.
pub(crate) const FILLERS: &str = "now|right now|then|it|them|(?:this|that)(?: one)?|like (?:this|that)|as it is|\
     i do|you (?:can|may)|ya|ahora|ahora mismo|lo|es[aeo]s?(?: mism[ao]s?)?|asi|tal cual|\
     dardo|message|e-?mail|mail|reply|mensaje|correo|respuesta";
/// The same, before the rest of it. "Sí, y" is not all of it yet.
pub(crate) const BEFORE_AN_ANSWER: &str = "and|just|actually|the|y|que|pues|entonces|el|la";

/// A yes to money says that it is to be paid or bought, whatever yes comes with it: "sí,
/// paga", "go ahead and buy it". A "sí" alone is none: it can be for somebody else in the
/// room. Nor is one that names who or what: "paga Ana" is said to Ana, and "paga la otra" is
/// about another payment. "Sipaga" is how "sí, paga" may be heard. A line for each language.
pub(crate) const PAYS: &[&str] = &[
    "pay|buy|(?:pay(?: for)?|buy|purchase|order|transfer) (?:it|them|(?:this|that)(?: one)?)|pay (?:him|her)|\
     (?:make|confirm) the (?:payment|purchase|transfer)|(?:place|confirm) the order|(?:send|transfer) the money|\
     go ahead with the (?:payment|purchase|order)",
    "(?:puedes )?(?:si)?(?:pag(?:a|ar)(?:les?)?|compr(?:a|ar))(?: est?[aeo]s?)?|\
     (?:puedes )?(?:si)?(?:pag(?:a|ar|ue)|compr(?:a|ar|e)) ?(?:me|te|se|nos)?l[oa]s?|\
     (?:haz|realiza|confirma|adelante con) (?:el pago|la compra|el pedido|la transferencia|el bizum)|\
     (?:envia|manda|transfiere)(?:le)? el dinero|transfierel[oa]",
];
/// A yes to all the messages of a list says that they are to be sent: "sí, envíalos", "send
/// them all". Without that it can be to whatever was said since they were asked. Not so
/// "envíamelos", which is for who talks.
pub(crate) const SENDS_THEM: &[&str] = &[
    "send(?: (?:it|them|those|these|that|this))?",
    "(?:puedes )?(?:envi|mand)(?:a|ar|ad|e|es){them}",
];
/// Words that change nothing of it.
pub(crate) const ALL_OF_THEM: &str = "all(?: of (?:it|them|those|these))?|(?:to )?(?:everyone|everybody)|\
     to (?:all|each)(?: of them)?|messages|l[oa]s|(?:a )?(?:tod[oa]s|cada un[oa])(?: ell[oa]s)?|todo|(?:l[oa]s )?mensajes";
/// Words that change nothing of a yes to money.
pub(crate) const WITH_PAYS: &str = "now|right now|then|i do|you (?:can|may)|ya|ahora|ahora mismo|eso(?: mismo)?|dardo";
/// The same, before the rest of it. "La compra" is no order to buy, and "¿qué paga?" is a
/// question.
pub(crate) const BEFORE_PAYS: &str = "and|just|actually|y|pues|entonces";

/// They want to be asked, told or shown it before it is done.
pub(crate) const ASKS_FIRST: &[&str] = &[
    // These need no "first".
    r"(?:ask|asking|get|wait for|need) (?:me )?(?:for )?my {leave}\b",
    r"ask(?:ing)? me (?:for )?(?:permission|approval|confirmation)\b",
    r"ask(?:ing)? (?:for )?(?:permission|approval|confirmation)(?:$|,| {before})",
    r"(?:check|checking|check in|confirm|confirming|clear (?:it|that|this)) with me\b",
    r"run (?:it|that|this|them|everything) (?:by|past) me\b",
    "always ask(?: me)?(?:$|,)|ask me if you (?:can|may|should)",
    "(?:want|like|prefer) (?:you to ask me|to be asked)(?:$|,| {before})|ask me(?:$|,)",
    "wait (?:until|till|for) (?:i|me) (?:to )?(?:say|tell|confirm|approve|check|see|read|review|ok)",
    "only (?:when|if|after) i (?:say|tell|confirm|approve|ok)",
    r"ask(?:ing)? (?:me )?(?:first\b|{before}|before (?:any|each|every)\b)|confirm {before}",
    "(?:tell|show|warn|notify) me {before}|let me know {before}|heads?.up {before}",
    r"(?:show|read) (?:it|that|this|them|the \w+|me \w+ \w+) (?:back )?(?:to me )?{before}|send (?:it|them) to me {before}",
    r"(?:show|read) me(?: [^\s,]+){1,5} before {it_goes}\b",
    r"(?:let me|i want to|i'd (?:like to|rather)|i need to|i have to) {check}(?: [^\s,]+){0,5} {before}",
    r"before (?:you|\w+ing)\b[^,]*,? (?:(?:ask|tell|show|let) me|(?:check|confirm) with me)\b",
    // "el permiso" is what somebody else gives.
    r"(?:me pid[ea]s|pid[ea]me|pedirme|pedidme|me (?:\w+ ){1,3}pedir)(?: \w+){0,2} {permiso}\b",
    // Not "the page me pide permiso".
    r"(?:(?:^|, |(?:y|que|siempre|antes|primero|mejor) )pid[ea]s?|pedir) (?:siempre |antes |primero )*{permiso}{del_todo}",
    r"(?:espera\w*|solo con|necesitas|pid[ea]s?|pedir|hasta tener)(?: a| tener| por)* mi {leave}\b",
    r"confirm\w* (?:conmigo\b|antes de {hacer})|{quiero} dar(?:te)? (?:mi )?{leave}\b",
    r"espera\w*(?: hasta| a)? que (?:yo )?(?:te )?(?:l[oa]s? )?{yo}\b",
    r"(?:solo|unicamente) (?:si|cuando) (?:yo )?te (?:l[oa]s? )?(?:di[gj]|confirm|avis)",
    r"(?:pregunt|consult)\w*me(?:l[oa]s?)?(?: a mi)?(?:$|,| (?:siempre )?(?:primero|antes)(?:$|,| [^d\s]| d[^e]| de (?:cada|nada)\b))",
    r"pregunta(?:r|s)? (?:siempre )?{antes}|antes de {hacer}[^,]*,? pregunta(?:$|,)",
    r"pregunt\w*me si (?:quiero|puedes|debes|(?:se )?l[oa]s? \w+s\b)",
    r"{dime}(?:l[oa]s?)?(?: \w+){0,5} antes de {hacer}|{dime}(?:l[oa]s?)?(?: (?:el|la|los|las) \w{3,})? {antes}",
    r"me (?:l[oa]s? )?(?:(?:puedes|podrias|debes|tienes que) )?{dices}\b(?: \w+){0,5} {antes}",
    r"(?:antes|primero),? (?:me (?:l[oa]s? )?{dices}|(?:pregunt|consult|avis)\w*me|{dime}l[oa]s?)\b",
    r"antes de {hacer}[^,]*,? (?:me (?:l[oa]s? )?{dices}|{dime}(?:l[oa]s?)?|{quiero} (?:{mirar}|que l[oa]s? {yo}))\b",
    r"{quiero} {mirar}(?:l[oa]s?(?: yo)?| (?:el|la|los|las) \w{3,}(?: \w+){0,3})? {antes}",
    r"que (?:yo )?l[oa]s? {yo}(?: yo)? {antes}",
];

/// Only with a no they want to be asked: "don't send it without asking me".
pub(crate) const WITHOUT_ASKING: &[&str] = &[
    r"without (?:first )?(?:asking|checking|confirming)(?:$|,| (?:me|first|for|with me)\b)",
    r"without (?:telling|showing|warning|letting) me\b|without me \w+ing",
    r"without (?:my|permission|approval|confirmation)\b",
    "(?:until|till|unless|before) (?:i|i've|i have|i had) (?:say|said|tell|told|give|gave|given|ok|confirm|approve)",
    "(?:until|till|unless|before) (?:i|i've|i have|i had) (?:see|seen|read|check|review)",
    r"sin (?:antes )?(?:preguntar|consultar|avisar|pedir permiso)(?:$|,| (?:antes|primero|nada)\b)",
    r"sin (?:antes )?(?:pedirme|{dime}(?:l[oa]s?)?)(?: nada)?\b|sin (?:tener )?(?:mi )?{leave}\b",
    r"(?:sin|hasta) que (?:yo )?(?:no )?(?:te )?(?:l[oa]s? )?{yo}\b",
];

/// They want no more questions about any of it, and so nothing else comes with it: "don't ask
/// me why" is no such thing, nor "yes to all of them but Ana". "Sigue a todo" is how "sí a
/// todo" may be heard.
pub(crate) const ASKS_NOTHING: &[&str] = &[
    "(?:don't|dont|do not|never|stop|quit|without|no need to|(?:don't|dont|do not) (?:have|need) to) \
     ask(?:ing)?(?: me)?{no_more}{end}",
    "yes to (?:all|everything)(?: of (?:it|them|that|this))?{end}|no more questions{no_more}{end}",
    "(?:no|nunca|jamas) (?:me )?(?:l[oa]s? )?(?:preguntes|consultes|vuelvas a (?:preguntar|consultar)(?:me)?(?:l[oa]s?)?)\
     {no_more}{end}",
    "no (?:hace falta|quiero|necesito) que (?:me )?(?:l[oa]s? )?(?:preguntes|consultes){no_more}{end}",
    "(?:sin|(?:dej[ae]s?|par[ae]s?) de) (?:preguntar|consultar)(?:me)?(?:l[oa]s?)?{no_more}{end}",
    "(?:no (?:me )?(?:pidas|vuelvas a pedir(?:me)?)|(?:sin|(?:dej[ae]s?|par[ae]s?) de) pedir(?:me)?) \
     (?:mas )?{permiso}{no_more}{end}",
    "(?:si a tod[oa]s?|sigue a todo)(?: (?:ell[oa]s|lo demas|lo que (?:venga|salga|pidas|preguntes)))?{end}",
    "(?:no mas|basta de|ni una) preguntas?(?: mas)?{end}",
];

/// What the names in braces of these three stand for.
pub(crate) const ASKING: &[(&str, &str)] = &[
    (
        "{before}",
        r"(?:(?:first|beforehand)(?:$|,| (?:and|then|before|if)\b)|before(?:$|,| {it_goes}\b))",
    ),
    (
        "{it_goes}",
        r"(?:you|anything|everything|\w+ing|(?:it|that|this|they)(?: goes| go| gets| leaves|{is_sent}))",
    ),
    ("{is_sent}", "(?:'s| is| are) (?:sent|posted|published|deleted|gone)"),
    (
        "{check}",
        "(?:see|read|check|review|approve|confirm|sign off|look (?:at|over|(?:it|them) over)|(?:have|take) a look)",
    ),
    ("{del_todo}", r"(?:$|,| (?:siempre|para todo)\b| {antes})"),
    (
        "{antes}",
        r"(?:(?:antes|primero)(?:$|,| (?:y|que nada|a mi)\b)|antes de {hacer})",
    ),
    (
        "{hacer}",
        r"(?:que (?:(?:\w+ ){0,3}\w+[ae]s\b|salga|se (?:{envia}))|dar|(?:{envia}|{cambia}|{sigue})\w*r)",
    ),
    (
        "{envia}",
        "envi|reenvi|mand|contest|respond|escrib|public|sub|compart|llam|invit|entreg|firm|transfer|pag|compr",
    ),
    (
        "{cambia}",
        "borr|elimin|quit|vaci|archiv|cerr|cancel|cambi|mov|toc|guard|pon|us|abr|descarg|instal|reserv|gast",
    ),
    ("{sigue}", "hac|segu|continu|actu|ejecut|lanz|puls|acept|rechaz|confirm"),
    (
        "{yo}",
        "(?:diga|confirme|avise|vea|lea|revise|repase|mire|compruebe|apruebe|de (?:el |mi )?{leave})",
    ),
    (
        "{leave}",
        "(?:permission|ok|okay|approval|confirmation|consent|go-ahead|visto bueno|si|{permiso})",
    ),
    (
        "{permiso}",
        "(?:permiso|confirmacion|aprobacion|autorizacion|(?:el|un) (?:ok|okay|visto bueno|si))",
    ),
    (
        "{dime}",
        r"(?:pregunt|consult|avis|inform|ensen|muestr|mostr|lee|confirm|di|decir)\w*me",
    ),
    (
        "{dices}",
        r"(?:pregunt|consult|avis|ensen|muestr|mostr|confirm|dic|dig|dec|lee|lea)\w*[rs]",
    ),
    (
        "{quiero}",
        "(?:dejame|deja|quiero|quisiera|me gustaria|prefiero|necesito|tengo que)",
    ),
    (
        "{mirar}",
        "(?:ver|leer|revisar|repasar|mirar|comprobar|aprobar|confirmar|echar(?:l[ea]s?)? un (?:vistazo|ojo))",
    ),
    (
        "{no_more}",
        "(?: (?:again|any ?more|anything|so much|(?:every|each) time|about (?:it|this|that|everything|anything)|\
         questions|for (?:this|everything|permission|confirmation|approval)|first|beforehand|before|mas|nada|tanto|\
         cada (?:vez|cosa|paso)|por (?:tod[oa]|eso|esto)|para (?:tod[oa]|eso|esto|nada)|otra vez|de nuevo|antes|\
         primero|mas veces|todo el rato))*",
    ),
    (
        "{end}",
        r"(?: ?(?:$|[,.;:!?…)])| (?:y|and|hasta|until|por favor|please)\b)",
    ),
];

/// Around it, when they have to say that twice: "que te estoy diciendo que sí a todo".
pub(crate) const I_AM_SAYING: &str = "(?:(?:que|ya|te|os|lo|he|estoy|estaba) )*(?:diciendo|dicho|digo|dije)(?: que)?|\
     (?:i )?(?:already )?(?:said|told you)|(?:i am|i'm) (?:saying|telling you)";

/// They do not want to be asked any more.
pub(crate) const ASKS_NO_MORE: &str =
    "no (?:me )?(?:preguntes|consultes|avises|pidas permiso)|(?:don't|dont|do not|never|stop|need to) ask(?:ing)?";

/// Before what somebody else is told.
pub(crate) const SAYS: &str = "tell|text|remind|message|email|write|reply|answer|ask|warn|dile|diles|escribe|escribele|escribir|\
     responde|respondele|contesta|contestale|mandale|recuerdale|pidele|avisa";

/// What comes right behind one of these is the name of a switch: "turn off ask me
/// before it sends".
pub(crate) const TURNS: &str = "turn (?:on|off)|switch (?:on|off)|enable|disable|check|uncheck|click|press|tap|\
     (?:des)?activa(?:r)?|enciende|encender|apaga(?:r)?|pulsa(?:r)?";

/// Before being asked: they do not want it.
pub(crate) const NO_NEED: &str = "no|not|never|don't|dont|needn't|stop|quit|without|instead of|nunca|jamas|nada|ni|tampoco|sin|deja de|dejes de|\
     para de|en vez de|en lugar de";
/// But here they do.
pub(crate) const NO_REFUSAL: &str =
    "don't forget|why not|why don't you|why didn't you|can't you|no (?:te |se te )?olvid(?:es|e|ar)|por que no";

/// With one of these nothing is done unasked.
pub(crate) const NOT_OR_WAIT: &str =
    "no|not|never|nothing|don't|dont|can't|wait|hold|nunca|jamas|nada|ni|tampoco|espera|esperate|esperar";

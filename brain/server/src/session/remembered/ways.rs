//! What people say when something is to hold from now on, or to hold no more, in the
//! languages that Dardo hears.

use std::sync::LazyLock;

use dardo_text::pattern::Pattern;
use dardo_text::unicode::lower_without_marks;

/// How one language says it, in small letters. `{any}` is what a word goes on with, and
/// `{some}` a few words.
struct Ways {
    /// There is a space between its words, so that only whole ones count. In the others a
    /// small word clings to the next, or not everybody writes the same spaces.
    is_apart: bool,
    /// It is to hold: "remember", "from now on".
    keep: &'static str,
    /// It holds each time: "always", "never". Many a sentence has one that asks for nothing
    /// to be kept: "write to her that I am never late".
    lasts: &'static str,
    /// "Forget it". What says not to forget stands in `keep`.
    forget: &'static str,
    /// It goes, or is no longer so. People say that of a mail and a window as well.
    gone: &'static str,
}

/// As [`Language::ALL`](dardo_text::Language::ALL) has them.
const ALL: [Ways; 14] = [
    // English
    Ways {
        is_apart: true,
        keep: "remember|memori[sz]e|(?:keep|bear) (?:that |this |it )?in mind|(?:don'?t|do not|never) forget|\
               note that|make a note|learn that|from (?:now|today|here) on|going forward",
        lasts: "in (?:the )?future|always|never(?! ?mind)|(?:every|each|any|next) time|whenever|by default|as a rule|\
               for good|forever",
        forget: "(?<!don't )(?<!dont )(?<!not )(?<!never )forget",
        gone: "no longer|any ?more|delet{any}|remov{any}|eras{any}|drop|clear|undo|\
               take {some}(?:out|away|off|back)|take (?:out|away|off|back)|get rid of|wrong|not (?:true|right|so)|stop|\
               chang{any}",
    },
    // Spanish
    Ways {
        is_apart: true,
        keep: "recuerd[ae][sn]?(?:l[oa]s?)?|record(?:ar|ad)(?:l[oa]s?)?|acuerd(?:ate|ese|[ae]s)|\
               acord(?:arte|arse|aos)|no (?:(?:te|se|lo|la) ){0,2}olvid{any}|memoriza{any}|apunta(?:l[oa]|te|telo)?|\
               anota(?:l[oa]|te|telo)?|ten(?:l[oa]|er|erl[oa]|gas?)? (?:en cuenta|presente)|que (?:lo )?sepas|\
               a partir de (?:ahora|hoy|ya)|en adelante|desde (?:ahora|hoy|ya)",
        lasts: "en (?:el )?futuro|siempre|nunca|jamás|cada vez|la próxima(?: vez)?|por (?:defecto|norma)",
        forget: "olvida(?:l[oa]s?|te|os)?|olvidar(?:l[oa]s?|te)?|que (?:te |l[oa] )?olvides",
        gone: "ya no|borr{any}|quit{any}|elimin{any}|suprim{any}|tach{any}|sac{any}|fuera|dej(?:a|es|ar) de|\
               no es (?:así|verdad|cierto|correcto)|está mal|equivoc{any}|cambi{any}",
    },
    // French
    Ways {
        is_apart: true,
        keep: "rappelle[- ]toi|rappelez[- ]vous|souviens[- ]toi|souvenez[- ]vous|retiens|retenez|retenir|\
               n'oubli{any} (?:pas|jamais)|ne pas oublier|gard{any} (?:ça |cela )?en (?:tête|mémoire)|mémoris{any}|\
               not(?:e|ez) (?:bien )?que|sach(?:e|ez) que|désormais|dorénavant|\
               à partir (?:de maintenant|d'aujourd'hui)|dès maintenant|à l'avenir",
        lasts: "toujours|jamais|chaque fois|la prochaine fois|par défaut",
        forget: "oubli(?:e|ez)(?:-l[ea])?|(?<!pas )oublier",
        gone: "ne {some}plus|n'{any} {some}?plus|plus besoin|supprim{any}|effac{any}|enlev{any}|retir{any}|faux|\
               pas vrai|arrêt{any}|chang{any}",
    },
    // German
    Ways {
        is_apart: true,
        keep: "merk(?:e|en)?|erinnere? dich|erinnern sie sich|(?:vergiss|vergesst) (?:das |es |bitte )?nicht|\
               nicht vergessen|denk(?:e|en)? (?:daran|dran)|behalt(?:e|en)?|notier(?:e|en)?|\
               ab (?:jetzt|sofort|heute|nun)|von (?:jetzt|nun|heute) an|fortan",
        lasts: "in zukunft|künftig|zukünftig|immer|nie|niemals|jedes ?mal|nächstes mal|beim nächsten mal|\
               standardmäßig|grundsätzlich",
        forget: "(?:vergiss|vergesst)(?! (?:das |es |bitte )?nicht )|(?<!nicht )vergessen",
        gone: "nicht mehr|kein{any} {some}?mehr|lösch{any}|entfern{any}|streich{any}|nimm {some}(?:raus|weg|heraus)|\
               stimmt nicht|falsch|hör auf|änder{any}|geändert",
    },
    // Italian
    Ways {
        is_apart: true,
        keep: "ricord(?:a|i|ati|alo|atelo|are|arti|arlo|artelo)|non (?:ti )?dimenticar{any}|\
               tien{any} (?:a mente|presente|conto)|memorizza{any}|annota{any}|appunta(?:ti|telo)?|segna(?:ti|telo)|\
               sappi che|d'ora in (?:poi|avanti)|da (?:ora|adesso|oggi) in (?:poi|avanti)|da oggi",
        lasts: "in futuro|sempre|mai|ogni volta|la prossima volta|di default",
        forget: "dimentica(?:l[oa]|ti|telo|tene)?|(?<!non )dimenticare",
        gone: "non {some}più|cancell{any}|elimin{any}|togli{any}|rimuov{any}|sbagliat{any}|non è vero|smett{any}|\
               cambia{any}",
    },
    // Portuguese
    Ways {
        is_apart: true,
        keep: "lembr(?:a|e|ar)(?:-?(?:te|se|lo))?|record(?:a|e|ar)(?:-?(?:te|se))?|\
               não (?:(?:te|se|me|o|a) ){0,2}esque{any}|memoriz{any}|anot[ae]|(?:tem|tenha|ter) em (?:conta|mente)|\
               a partir de (?:agora|hoje)|de agora em diante|daqui (?:em|por) diante|daqui (?:para a|pra) frente|\
               doravante",
        lasts: "no futuro|sempre|nunca|jamais|cada vez|toda vez|todas as vezes|[dn]?a próxima vez|\
               por (?:padrão|defeito)",
        forget: "(?<!não )(?<!te )(?<!se )(?<!me )esque(?:ce|ça|cer)(?:-?(?:o|a|te|se))?",
        gone: "já não|não {some}mais|apag{any}|elimin{any}|remov{any}|tir[ae]{any}|exclu{any}|errad{any}|\
               não é verdade|(?:deix|par)[ae]r? de|mud(?:a|e|ou|ei)",
    },
    // Dutch
    Ways {
        is_apart: true,
        keep: "onthoud?|onthouden|herinner je|vergeet (?:het |dat )?niet|niet vergeten|denk (?:eraan|erom)|\
               noteer|houd? er rekening|vanaf (?:nu|vandaag)|van nu af aan|voortaan|in het vervolg",
        lasts: "in de toekomst|altijd|nooit|(?:elke|iedere|volgende) keer|standaard",
        forget: "vergeet(?! (?:het |dat )?niet )|(?<!niet )vergeten",
        gone: "niet (?:langer|meer)|geen {some}meer|verwijder{any}|wis|haal {some}weg|schrap{any}|klopt niet|fout|\
               stop met|verander{any}",
    },
    // Polish
    Ways {
        is_apart: true,
        keep: "(?:za)?pamięta(?:j|jcie|ć|sz)|nie zapom{any}|miej na uwadze|weź pod uwagę|zanotuj|\
               od (?:teraz|dziś|dzisiaj)|od tej pory|odtąd",
        lasts: "na przyszłość|w przyszłości|zawsze|nigdy|za każdym razem|następnym razem|domyślnie",
        forget: "(?<!nie )zapomnij|(?<!nie )zapomnieć",
        gone: "już nie|nie {some}już|usuń|usunąć|skasuj|wykreśl|wymaż|nieprawda|błąd|źle|przestań|zmieni{any}",
    },
    // Greek
    Ways {
        is_apart: true,
        keep: "θυμήσου|θυμάσαι|θυμηθείς|μην? (?:το |την |τον )?ξεχ{any}|έχε υπόψη|σημείωσε|\
               από (?:εδώ|δω) και (?:πέρα|εμπρός|στο εξής)|από (?:τώρα|σήμερα)|στο εξής",
        lasts: "στο μέλλον|πάντα|πάντοτε|ποτέ|κάθε φορά|την επόμενη φορά",
        forget: "ξέχασε|ξέχνα|ξεχάστε",
        gone: "δεν {some}πια|όχι πια|διέγραψε|σβήσε|βγάλε|αφαίρεσε|λάθος|δεν ισχύει|σταμάτα|άλλαξ{any}",
    },
    // Arabic: "تذكرة" is a ticket.
    Ways {
        is_apart: false,
        keep: "تذكر(?![ةت])|لا تنس|في ذاكرتك|ضع في اعتبارك|من الآن|من اليوم",
        lasts: "دائما|أبدا|كل مرة|المرة القادمة|المرة المقبلة|في المستقبل|مستقبلا",
        forget: " انس | انسى | انسي | انسه | انسها ",
        gone: "لم يعد|لم تعد|لم أعد|احذف|امسح|أزل|خطأ|غير صحيح|توقف عن|تغير",
    },
    // Japanese
    Ways {
        is_apart: false,
        keep: "覚えて|覚えと|おぼえて|おぼえと|忘れないで|忘れずに|記憶して|メモして|今後|今日から|次から|今度から",
        lasts: "これから|以後|次回|いつも|必ず|常に|毎回|絶対|決して|二度と|ずっと|デフォルト",
        forget: "忘れて(?![ない])|忘れろ",
        gone: "もう|消して|削除|取り消して|外して|やめて|違う|違います|間違い|変わった|変わりました",
    },
    // Korean
    Ways {
        is_apart: false,
        keep: "기억해|기억하|잊지 ?[마말]|외워|메모해|명심|이제부터|지금부터|오늘부터|다음부터",
        lasts: "앞으로|항상|언제나|절대|매번|다음번|결코|기본으로",
        forget: "잊어",
        gone: "더 ?이상|더는|이제 ?안|이제 ?아니|지워|삭제|빼 ?줘|틀렸|틀려|그만|바뀌었|바꿨",
    },
    // Chinese (simplified, traditional)
    Ways {
        is_apart: false,
        keep: "记住|記住|记得|記得|记下|記下|[别別]忘|不要忘|从现在|從現在|从今|從今|从此|從此|今后|今後",
        lasts: "以后|以後|往后|往後|将来|將來|总是|總是|一直|永远|永遠|从不|從不|每次|每当|每當|下次|默认|默認|預設|始终|始終|一律",
        forget: "(?<![别別要])忘(?:了|掉|记|記)",
        gone: "不再|不用|删除|刪除|删掉|刪掉|去掉|不对|不對|错了|錯了|已经不|已經不|不是了|改了|变了|變了",
    },
    // Vietnamese
    Ways {
        is_apart: true,
        keep: "(?:hãy|ghi|phải) nhớ|nhớ (?:rằng|là|giúp|cho)|đừng (?:có )?quên|lưu ý|từ (?:nay|giờ|bây giờ|hôm nay)",
        lasts: "kể từ|về sau|sau này|trong tương lai|luôn|không bao giờ|đừng bao giờ|mỗi (?:khi|lần)|lần (?:sau|tới)|\
               mặc định|mãi mãi",
        forget: "(?<!đừng )(?<!đừng có )quên",
        gone: "không còn|không {some}nữa|xóa|bỏ|sai rồi|hết rồi|thay đổi|đổi rồi",
    },
];

/// How Dardo asks whether to, in the languages it is written in: "¿Lo apunto?".
const OFFERS_TO_KEEP: &str = " (?:note (?:that|this|it|down)|recuerdo|apunt[eo]|anot[eo])";
const OFFERS_TO_FORGET: &str = " olvid[eo]";

static KEEP: LazyLock<Pattern> = LazyLock::new(|| any(|ways| ways.keep));
static LASTS: LazyLock<Pattern> = LazyLock::new(|| any(|ways| ways.lasts));
static FORGET: LazyLock<Pattern> = LazyLock::new(|| any(|ways| ways.forget));
static GONE: LazyLock<Pattern> = LazyLock::new(|| any(|ways| ways.gone));

/// Any of what stands in this cell of all the languages, without marks.
fn any(cell: fn(&Ways) -> &'static str) -> Pattern {
    let of = |is_apart: bool| {
        let rows = ALL.iter().filter(|ways| ways.is_apart == is_apart);
        rows.map(cell).collect::<Vec<_>>().join("|")
    };
    let all = format!(" (?:{}) |{}", of(true), of(false));
    let all = all.replace("{any}", "[^ ]*").replace("{some}", "(?:[^ ]+ ){1,4}");
    Pattern::plain(&lower_without_marks(&all))
}

/// Only words and what is in the middle of one: "don't", "rappelle-toi".
fn is_in(ways: &Pattern, said: &str) -> bool {
    let said = lower_without_marks(said).replace('’', "'");
    let words = said.split(|c: char| !(c.is_alphanumeric() || "'-".contains(c)));
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    ways.is_in(&format!(" {} ", words.join(" ")))
}

/// Something of this is to hold from now on.
pub fn wants_it_kept(said: &str) -> bool {
    is_in(&KEEP, said)
}

/// Dardo asks them whether to keep something.
pub fn offers_to_keep(question: &str) -> bool {
    static OFFERS: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(OFFERS_TO_KEEP));
    wants_it_kept(question) || is_in(&OFFERS, question)
}

/// It is so each time, or never.
pub fn says_it_lasts(said: &str) -> bool {
    is_in(&LASTS, said)
}

/// Something of what they told Dardo is to be forgotten.
pub fn wants_it_forgotten(said: &str) -> bool {
    is_in(&FORGET, said)
}

/// Dardo asks them whether to forget something of it.
pub fn offers_to_forget(question: &str) -> bool {
    static OFFERS: LazyLock<Pattern> = LazyLock::new(|| Pattern::plain(OFFERS_TO_FORGET));
    wants_it_forgotten(question) || is_in(&OFFERS, question)
}

/// Something goes or is no longer so, whatever it is.
pub fn wants_it_gone(said: &str) -> bool {
    is_in(&GONE, said)
}

#[cfg(test)]
mod tests {
    use dardo_text::Language;

    use super::*;

    /// What is to hold, what is to be forgotten, what is no longer so, and what is none of
    /// these.
    const SAID: [[&str; 4]; 14] = [
        [
            "Remember that I take the train",
            "Forget what my terminal is",
            "I don't take the train any more",
            "Read me this page",
        ],
        [
            "De ahora en adelante escríbeme en inglés",
            "Olvida lo de la terminal",
            "Ya no voy en tren",
            "Escribe a mi madre que llego tarde",
        ],
        [
            "Souviens-toi que je prends le train",
            "Oublie ce que je t'ai dit de Marta",
            "Je ne prends plus le train",
            "Lis-moi cette page",
        ],
        [
            "Merk dir, dass ich Zug fahre",
            "Vergiss das mit dem Terminal",
            "Ich fahre nicht mehr Zug",
            "Lies mir diese Seite vor",
        ],
        [
            "D'ora in poi scrivimi in inglese",
            "Dimentica quello del terminale",
            "Non prendo più il treno",
            "Leggimi questa pagina e apri la mail",
        ],
        [
            "Lembra-te de que vou de comboio",
            "Esquece o que te disse da Marta",
            "Já não vou de comboio",
            "Lê-me esta página",
        ],
        [
            "Onthoud dat ik de trein neem",
            "Vergeet wat mijn terminal is",
            "Ik neem de trein niet meer",
            "Lees me deze pagina voor",
        ],
        [
            "Zapamiętaj, że jeżdżę pociągiem",
            "Zapomnij o terminalu",
            "Już nie jeżdżę pociągiem",
            "Przeczytaj mi tę stronę",
        ],
        [
            "Από εδώ και πέρα γράφε μου στα αγγλικά",
            "Ξέχασε τι είπα για τη Μάρτα",
            "Δεν παίρνω πια το τρένο",
            "Διάβασέ μου αυτή τη σελίδα",
        ],
        [
            "تذكر أنني أسافر بالقطار",
            "انس ما قلته عن مارتا",
            "لم أعد أسافر بالقطار",
            "افتح تذكرة القطار في انستغرام",
        ],
        [
            "私のターミナルは Ghostty だと覚えておいて",
            "ターミナルのことは忘れてください",
            "もう電車には乗りません",
            "このページを読んで",
        ],
        [
            "이제부터 영어로 답해 줘",
            "터미널 얘기는 잊어 줘",
            "이제 안 타요, 기차는",
            "이 페이지를 읽어 줘",
        ],
        [
            "记住我的终端是 Ghostty",
            "把终端的事忘了吧",
            "我不再坐火车了",
            "给我读一下这个网页",
        ],
        [
            "Từ nay hãy viết cho tôi bằng tiếng Anh",
            "Quên chuyện terminal đi",
            "Tôi không đi tàu nữa",
            "Đọc cho tôi trang này",
        ],
    ];

    #[test]
    fn each_language_can_say_it() {
        for (language, [keeps, forgets, goes, nothing]) in Language::ALL.into_iter().zip(SAID) {
            assert!(wants_it_kept(keeps), "{language:?}: {keeps}");
            assert!(!wants_it_forgotten(keeps), "{language:?}: {keeps}");
            assert!(wants_it_forgotten(forgets), "{language:?}: {forgets}");
            assert!(!wants_it_kept(forgets), "{language:?}: {forgets}");
            assert!(wants_it_gone(goes), "{language:?}: {goes}");
            for says in [wants_it_kept, wants_it_forgotten, wants_it_gone] {
                assert!(!says(nothing), "{language:?}: {nothing}");
            }
        }
    }

    #[test]
    fn not_to_forget_is_to_keep() {
        for said in [
            "Don’t forget that I take the train",
            "No te olvides de que voy en tren",
            "Que no se te olvide que voy en tren",
            "N'oublie pas que je prends le train",
            "Vergiss nicht, dass ich Zug fahre",
            "Non dimenticare che prendo il treno",
            "Não te esqueças de que vou de comboio",
            "Vergeet niet dat ik de trein neem",
            "Nie zapomnij, że jeżdżę pociągiem",
            "Μην ξεχάσεις ότι παίρνω το τρένο",
            "لا تنس أنني أسافر بالقطار",
            "電車に乗ることを忘れないで",
            "기차 타는 거 잊지 마",
            "别忘了我坐火车",
            "Đừng quên là tôi đi tàu",
        ] {
            assert!(wants_it_kept(said) && !wants_it_forgotten(said), "{said}");
        }
    }

    #[test]
    fn dardo_asks_whether_to_in_other_words_than_they_do() {
        for question in [
            "Shall I remember that?",
            "Do you want me to note that down?",
            "¿Lo apunto?",
            "¿Quieres que lo recuerde?",
            "¿Quieres que lo anote para otra vez?",
            "Soll ich mir das merken?",
        ] {
            assert!(offers_to_keep(question) && !offers_to_forget(question), "{question}");
        }
        for question in [
            "Shall I forget that?",
            "¿Olvido lo de tu jefe?",
            "¿Quieres que lo olvide?",
        ] {
            assert!(offers_to_forget(question) && !offers_to_keep(question), "{question}");
        }
        for question in ["Shall I open your notes?", "¿Borro ese correo?", "¿Abro tus notas?"] {
            assert!(!offers_to_forget(question) && !offers_to_keep(question), "{question}");
        }
    }

    #[test]
    fn what_is_always_so_is_not_to_be_kept_for_that() {
        for said in [
            "Write to her that I am never late",
            "Escríbele que siempre llego tarde",
            "Écris-lui que je suis toujours en retard",
            "Schreib ihr, dass ich immer zu spät komme",
            "Scrivile che arrivo sempre tardi",
            "Escreve-lhe que chego sempre tarde",
            "Schrijf haar dat ik altijd te laat ben",
            "Napisz jej, że zawsze się spóźniam",
            "Γράψε της ότι πάντα αργώ",
            "اكتب لها أنني أتأخر دائما",
            "いつも遅れると彼女に書いて",
            "나는 항상 늦는다고 써 줘",
            "告诉她我总是迟到",
            "Viết cho cô ấy là tôi luôn đến muộn",
        ] {
            assert!(says_it_lasts(said) && !wants_it_kept(said), "{said}");
        }
        assert!(!says_it_lasts("Never mind, close the window"));
        // To be told of it later is something else, and so is to save a file.
        for said in [
            "Remind me to call Ana",
            "Recuérdame que llame a Ana",
            "Rappelle-moi d'appeler Ana",
            "Erinnere mich daran, Ana anzurufen",
            "Ricordami di chiamare Ana",
            "Lembra-me de ligar à Ana",
            "Herinner me aan de trein",
            "احفظ الملف",
        ] {
            assert!(!wants_it_kept(said), "{said}");
        }
    }
}

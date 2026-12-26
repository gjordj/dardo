//! Whether the user wants to be asked before anything is done, or no more.

use std::sync::LazyLock;

use regex::Regex;

use crate::dictated::WRITES;
use crate::rows;
use crate::spoken::{pattern, plain, word};
use crate::word_tables as tables;
use crate::yes_or_no::is_yes;

/// They want no more questions: see [`Questions::None`].
static ENOUGH: LazyLock<Regex> = LazyLock::new(|| when(tables::ASKS_NOTHING));

/// What they said of being asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Questions {
    #[default]
    Unsaid,
    /// "Ask me first", "don't send it without asking me".
    First,
    /// "Yes to all", "don't ask me again", "send it without asking me".
    None,
}

impl Questions {
    /// What holds once they have said this `later`.
    pub(crate) fn then(self, later: Questions) -> Questions {
        match later {
            Questions::Unsaid => self,
            said => said,
        }
    }
}

/// They want to be asked before it is done: "ask me first", "don't send it
/// without asking me".
pub fn asks_first(words: &str) -> bool {
    questions(words) == Questions::First
}

/// They want no more questions about any of it.
pub(crate) fn asks_nothing(words: &str) -> bool {
    questions(words) == Questions::None
}

/// What else there is in words that want no more questions: nothing in "yes to all", and "send
/// it" in "send it and don't ask me again". `None`: they are no such words.
pub(crate) fn besides_no_questions(words: &str) -> Option<String> {
    /// In the place of those words.
    const THERE: &str = "\u{1}";
    static SAYING: LazyLock<Regex> = LazyLock::new(|| word(&[tables::I_AM_SAYING]));
    static JOINED: LazyLock<Regex> =
        LazyLock::new(|| pattern(&format!(r"(?:\b(?:y|and) +)?{THERE}(?: *(?:y|and)\b)?")));
    if rows::asks_nothing(words) {
        return Some(String::new());
    }
    asks_nothing(words).then(|| {
        let said = plain(words);
        let rest = ENOUGH.replace_all(&said, THERE);
        let rest = JOINED.replace_all(&rest, " ");
        let rest = SAYING.replace_all(&rest, " ");
        let parts = rest.split(',').map(str::trim).filter(|part| has_words(part));
        parts.collect::<Vec<_>>().join(", ")
    })
}

fn has_words(text: &str) -> bool {
    text.contains(char::is_alphanumeric)
}

/// What they say last counts, each time they spoke on a line of its own. To "ask me first"
/// a yes there is what they wanted to be asked for.
pub(crate) fn questions(words: &str) -> Questions {
    static ENDS: LazyLock<Regex> = LazyLock::new(|| pattern(r"[.;!?¡¿()…]+|\b(?:pero|but|sino)\b"));
    static POLITE: LazyLock<Regex> = LazyLock::new(|| pattern(r" *,? *\b(?:please|por favor)\b,? *"));
    static ALL_BUT: LazyLock<Regex> = LazyLock::new(|| pattern(r"\b(all|everything|everybody|everyone) but\b"));
    static ASKED: LazyLock<Regex> = LazyLock::new(|| when(tables::ASKS_FIRST));
    static UNASKED: LazyLock<Regex> = LazyLock::new(|| when(tables::WITHOUT_ASKING));
    static NO_MORE: LazyLock<Regex> = LazyLock::new(|| word(&[tables::ASKS_NO_MORE]));
    let mut wants = Questions::Unsaid;
    for line in words.lines() {
        if wants == Questions::First && is_yes(line) {
            wants = Questions::Unsaid;
        }
        let elsewhere = in_other_languages(line);
        if elsewhere != Questions::Unsaid {
            wants = elsewhere;
            continue;
        }
        let line = plain(line);
        let line = POLITE.replace_all(&line, " ");
        // Nothing ends there.
        let line = ALL_BUT.replace_all(&line, "$1 except");
        for said in ENDS.split(&line) {
            let said = said.trim_start();
            let (unasked, asked) = (UNASKED.find(said), ASKED.find(said));
            let is_meant = |before: &str| !is_unwanted(before) && !is_written(before);
            let enough = ENOUGH.find(said).filter(|found| is_meant(&said[..found.start()]));
            let Some(found) = unasked.or(asked).or(enough) else {
                if wants == Questions::First && NO_MORE.is_match(said) {
                    wants = Questions::Unsaid;
                }
                continue;
            };
            let before = &said[..found.start()];
            if is_for_somebody(before) || is_for_a_switch(before) {
                continue;
            }
            // Two of them make a yes: "don't send it without asking me".
            let is_first = match unasked {
                Some(_) => is_refused(before, &said[found.end()..]),
                None => asked.is_some() && !is_unwanted(before),
            };
            wants = match wants {
                _ if is_first => Questions::First,
                _ if enough.is_some() => Questions::None,
                Questions::First => Questions::Unsaid,
                as_before => as_before,
            };
        }
    }
    wants
}

/// The same in those that have a row in `dardo_text::answers`, by whole sentences. Somebody
/// else reads what is behind a colon or in quotes.
fn in_other_languages(line: &str) -> Questions {
    const QUOTES: [char; 10] = [':', '：', '"', '“', '”', '„', '«', '»', '「', '『'];
    const ENDS: [char; 11] = ['.', '!', '?', '…', '。', '！', '？', '؟', ';', '；', '\u{37e}'];
    let to_dardo = line.split(QUOTES).next().unwrap_or_default();
    let said = to_dardo.split_inclusive(ENDS).map(|sentence| match sentence {
        _ if rows::asks_nothing(sentence) => Questions::None,
        _ if rows::asks_first(sentence) => Questions::First,
        _ => Questions::Unsaid,
    });
    said.fold(Questions::Unsaid, Questions::then)
}

/// Any of these at the start of a word, with what `{before}` and the like stand
/// for.
fn when(words: &[&str]) -> Regex {
    let words = words.join("|");
    let named = |text: String, (name, stands_for): &(&str, &str)| text.replace(name, stands_for);
    pattern(&format!(r"\b(?:{})", tables::ASKING.iter().fold(words, named)))
}

/// "Tell Ana to": what comes next is what she hears.
fn is_for_somebody(before: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| {
        let says = tables::SAYS;
        pattern(&format!(
            r#"\b(?:{says})\b.*(?:\b(?:que|that|saying|diciendo|not to)\b|:|\bto $)|["«“]$"#
        ))
    });
    SAYS.is_match(last_part(before, &[",", " and ", " y "]))
}

/// "Turn off": what comes next is on a switch.
fn is_for_a_switch(before: &str) -> bool {
    static TURNS: LazyLock<Regex> =
        LazyLock::new(|| pattern(&format!(r"\b(?:{})(?: (?:the|el|la|lo de))? $", tables::TURNS)));
    TURNS.is_match(before)
}

/// "You don't have to".
fn is_unwanted(before: &str) -> bool {
    static NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NO_NEED]));
    static NO_NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NO_REFUSAL]));
    NOT.is_match(&NO_NOT.replace_all(last_part(before, &[",", " and ", " y "]), " "))
}

/// "Write": what comes next is a text, and asks for nothing.
fn is_written(before: &str) -> bool {
    WRITES.is_match(last_part(before, &[",", " and ", " y "]).trim_start())
}

/// "Don't send it", or behind it: "without my permission nothing goes out".
fn is_refused(before: &str, rest: &str) -> bool {
    static NOT: LazyLock<Regex> = LazyLock::new(|| word(&[tables::NOT_OR_WAIT]));
    let before = before.trim_end_matches([' ', ',']);
    NOT.is_match(last_part(before, &[","])) || NOT.is_match(rest.split(',').next().unwrap_or_default())
}

fn last_part<'a>(words: &'a str, ends: &[&str]) -> &'a str {
    let start = |end: &&str| words.rfind(*end).map(|at| at + end.len());
    &words[ends.iter().filter_map(start).max().unwrap_or(0)..]
}

#[cfg(test)]
mod tests {
    use dardo_text::answers::ANSWERS;

    use super::*;

    /// The page of Dardo tells people to say these.
    #[test]
    fn what_the_page_says_is_understood_letter_for_letter() {
        for [to_all, no_more, first] in [
            [
                "Oui à tout",
                "Ne me demande plus",
                "Écris à Ana, mais demande-moi d’abord",
            ],
            ["Ja zu allem", "Frag nicht mehr", "Schreib Ana, aber frag mich vorher"],
            [
                "Sì a tutto",
                "non chiedermelo più",
                "Scrivi ad Ana, ma prima chiedimelo",
            ],
            [
                "Sim para tudo",
                "Não me pergunta mais",
                "Escreve para a Ana, mas me pergunta antes",
            ],
            [
                "Sim a tudo",
                "Não me perguntes mais",
                "Escreve à Ana, mas pergunta-me antes",
            ],
            [
                "Ja op alles",
                "Vraag het niet meer",
                "Stuur Ana een bericht, maar vraag het me eerst",
            ],
            [
                "Tak na wszystko",
                "nie pytaj mnie więcej",
                "Napisz do Ani, ale najpierw mnie zapytaj",
            ],
            [
                "Ναι σε όλα",
                "μη με ξαναρωτήσεις",
                "Γράψε στην Άννα, αλλά ρώτα με πρώτα",
            ],
            ["نعم للكل", "لا تسألني مرة أخرى", "اكتب إلى ليلى، لكن اسألني أولًا"],
            [
                "全部OK",
                "もう確認しないで",
                "美咲にメッセージを書いて、送る前に確認して",
            ],
            [
                "전부 해도 돼",
                "이제 안 물어봐도 돼",
                "민지한테 메시지 쓰고, 보내기 전에 물어봐 줘",
            ],
            ["全部都可以", "别再问我了", "给小雨发消息，发之前先问我"],
            ["全部都可以", "不要再問我了", "傳訊息給小雨，傳之前先問我"],
            ["Đồng ý hết", "đừng hỏi nữa", "Nhắn cho Lan, nhưng hỏi tôi trước"],
        ] {
            for words in [to_all, no_more] {
                assert_eq!(questions(words), Questions::None, "{words}");
                assert_eq!(besides_no_questions(words).as_deref(), Some(""), "{words}");
            }
            assert_eq!(questions(first), Questions::First, "{first}");
            assert_eq!(besides_no_questions(first), None, "{first}");
        }
    }

    #[test]
    fn every_way_of_a_row_is_what_it_means() {
        for row in &ANSWERS {
            let old = [
                row.stop,
                row.cancel,
                row.mute,
                row.yes,
                row.go_on,
                row.no,
                row.thanks,
                row.please,
                row.before,
                row.fillers,
                row.pays,
            ];
            let old = old.map(|cell| (cell, Questions::Unsaid));
            let new = [
                (row.yes_to_all, Questions::None),
                (row.ask_no_more, Questions::None),
                (row.ask_first, Questions::First),
            ];
            for (cell, means) in old.into_iter().chain(new) {
                for way in cell.split('|') {
                    assert_eq!(questions(way), means, "{:?}: {way}", row.language);
                }
            }
            // "Frag mich" is one half, and "bevor du etwas schickst" the other.
            let ways = |cell: &'static str| cell.split('|').collect::<Vec<_>>();
            let [mes, yous, acts] = [row.ask_me, row.before_you, row.act].map(ways);
            let halves = mes.iter().map(|me| (*me, yous[0], acts[0]));
            let halves = halves.chain(yous.iter().map(|you| (mes[0], *you, acts[0])));
            for (me, you, act) in halves.chain(acts.iter().map(|act| (mes[0], yous[0], *act))) {
                let all = match row.runs_on {
                    true => vec![format!("{act}{you}{me}")],
                    false => vec![format!("{you} {act}, {me}"), format!("{me}, {you} {act}")],
                };
                for words in all {
                    assert_eq!(questions(&words), Questions::First, "{:?}: {words}", row.language);
                }
            }
        }
    }

    /// A language each line.
    #[test]
    fn who_wants_no_more_questions_in_every_language() {
        for words in [
            "Oui, à tout. | OUI A TOUT | Oui, et ne me demande plus. | Arrête de me demander, s’il te plaît.",
            "Ja, zu allem. | Ok, frag mich nicht mehr, danke. | Hör auf zu fragen! | Mach weiter und frag nicht mehr.",
            "Si a tutto. | Va bene, non chiedermelo più. | Smettila di chiedermelo! | Basta domande.",
            "Sim, para tudo, por favor. | Nao me pergunta mais | Para de me perguntar. | Não me pergunte mais.",
            "Ja, op alles. | Oké, vraag het niet meer. | Stop met vragen. | Ja op alles, bedankt.",
            "Tak, na wszystko. | Dobrze, nie pytaj więcej. | Przestań pytać. | Zgoda na wszystko.",
            "ΝΑΙ ΣΕ ΟΛΑ | Ναι, σε όλα. | Εντάξει, μην με ξαναρωτήσεις. | Σταμάτα να με ρωτάς. | μη με ξαναρωτησεις",
            "نعم، للكل. | لا تسألني مرّةً أخرى. | توقف عن السؤال. | حسنًا، لا تسألني مرة أخرى.",
            "全部ＯＫ。 | はい、全部OKです。 | もう確認しないでください。 | もう聞かなくていいよ。 | 確認なしで進めてください。",
            "네, 전부 해도 돼요. | 전부해도돼 | 이제 안 물어봐도 돼요. | 그만 물어봐. | 더 이상 묻지 마세요. | 이제안물어봐도돼",
            "好的，全部都可以。 | 别再问我了！ | 別再問我了 | 不用再问了，谢谢。",
            "Vâng, đồng ý hết ạ. | Đừng hỏi nữa nhé. | Được, đừng hỏi tôi nữa.",
        ] {
            for words in words.split(" | ") {
                assert_eq!(questions(words), Questions::None, "{words}");
                assert_eq!(besides_no_questions(words).as_deref(), Some(""), "{words}");
            }
        }
        // It is for the rest of what they ask for, and no answer to what waits.
        for words in [
            "Räum den Schreibtisch auf. Frag nicht mehr.",
            "Range le bureau\nNe me demande plus\nEt mets de la musique",
        ] {
            assert_eq!(questions(words), Questions::None, "{words}");
            assert_ne!(besides_no_questions(words).as_deref(), Some(""), "{words}");
        }
    }

    #[test]
    fn who_wants_to_be_asked_first_in_every_language() {
        for words in [
            "Ecris a Ana mais demande moi d'abord | Écris à Ana et demande-moi avant de l’envoyer.",
            "Avant d’envoyer quoi que ce soit, demande-moi. | N’envoie rien sans me demander.",
            "Schreib Ana und frag mich vorher. | Räum auf, aber frag mich bitte, bevor du etwas löschst.",
            "Schick nichts, ohne mich zu fragen. | Schreib Ana. Aber frag mich vorher. | Warte, bis ich ja sage.",
            "Scrivi ad Ana e prima chiedimelo. | Prima di cancellare qualcosa, chiedimelo. | Chiedi prima di inviare.",
            "Antes de apagar qualquer coisa, me pergunta. | Pergunta-me antes de enviares a mensagem à Ana.",
            "Vraag het me voordat je iets verstuurt. | Stuur Ana een bericht maar vraag het eerst.",
            "Zapytaj mnie, zanim coś wyślesz. | Zanim cokolwiek usuniesz, zapytaj mnie. | Nie wysyłaj nic bez pytania.",
            "Ρώτα με πριν το στείλεις. | Πριν σβήσεις κάτι, ρώτα με. | Γράψε στην Άννα και ρώτα με πρώτα.",
            "اسألني قبل أن ترسل أي شيء. | لا ترسل شيئًا دون أن تسألني. | اكتب إلى ليلى واسألني أولاً",
            "送る前に確認して。 | 送信する前に、私に確認してください。 | 美咲にメッセージを書いて送る前に確認して | 勝手に送らないで。",
            "민지한테 메시지 쓰고 보내기전에 물어봐줘 | 뭐든 하기 전에 나한테 물어봐. | 허락 없이 보내지 마.",
            "发送之前先问我。 | 刪除任何東西之前先問我 | 给小雨发消息，但是先问我。 | 给小雨发消息发之前先问我",
            "Hỏi tôi trước khi gửi. | Trước khi xóa gì, hãy hỏi tôi. | Nhắn cho Lan nhưng hỏi tôi trước nhé.",
        ] {
            for words in words.split(" | ") {
                assert_eq!(questions(words), Questions::First, "{words}");
            }
        }
        for (words, wants) in [
            ("Frag mich vorher\nJa zu allem", Questions::None),
            ("Frag nicht mehr\nNein, frag mich vorher", Questions::First),
            ("Schreib Ana, aber frag mich vorher\nKlar, mach das", Questions::Unsaid),
        ] {
            assert_eq!(questions(words), wants, "{words}");
        }
    }

    /// What stops or mutes, a yes to one thing, what is on a button, and what somebody else hears.
    #[test]
    fn what_only_sounds_like_it_is_none_of_them() {
        for words in [
            "Oui, tout. | Oui à tout sauf à Ana. | Clique sur Oui à tout. | Accepte tout. | Fais tout.",
            "Arrête. | Arrête d’écouter. | Demande à Ana d’abord. | Dis à Ana de me demander d’abord.",
            "Dis à Ana : ne me demande plus. | Ne me demande pas pourquoi. | N’arrête pas de me demander.",
            "Ja, alles. | Ja zu allem außer Ana. | Klick auf Ja zu allem. | Mach alles. | Hör auf zuzuhören.",
            "Frag Ana vorher. | Frag mich erst, wenn du fertig bist. | Sag Ana, sie soll mich vorher fragen.",
            "Schreib Ana: Frag mich vorher. | Frag nicht Ana. | Soll ich nicht mehr fragen? | Hör nicht auf zu fragen.",
            "Sì, tutto. | Va bene tutto. | Sì a tutto tranne ad Ana. | Clicca su Sì a tutto. | Basta. | Fai tutto.",
            "Smettila di ascoltare. | Chiedi ad Ana prima. | Di’ ad Ana di chiedermelo prima.",
            "Sim, tudo. | Para tudo. | Para de ouvir. | Sim para tudo menos para a Ana. | Clica em Sim para tudo.",
            "Pergunta à Ana antes. | Diz à Ana para me perguntar antes. | Não me perguntes porquê. | Faz tudo.",
            "Ja op alles behalve Ana. | Stop met luisteren. | Vraag het Ana eerst. | Vraag niet waarom.",
            "Tak, wszystko. | Rób wszystko. | Przestań mnie słuchać. | Zapytaj najpierw Anię. | Nie pytaj Ani.",
            "Ναι, όλα. | Κάν’ τα όλα. | Σταμάτα να με ακούς. | Ρώτα πρώτα την Άννα. | Μη ρωτάς γιατί. | Ναι σε όλα;",
            "نعم، كل شيء. | نعم للكل ما عدا ليلى. | توقف عن الاستماع. | اسأل ليلى أولا. | لا تسألني لماذا. | نعم للكل؟",
            "全部。 | 全部やって。 | 全部いいよ。 | 聞かないで。 | もう聞かないで。 | 美咲に先に聞いて。 | 会議の前に確認して。",
            "전부. | 전부 해 줘. | 그만. | 그만 들어. | 듣지 마. | 민지한테 먼저 물어봐 줘. | 회의 전에 알려 줘.",
            "都可以。 | 全部同意。 | 全部删除。 | 停。 | 别听了。 | 别问了。 | 先问小雨。 | 让小雨先问我。 | 全部都可以吗？",
            "Được. | Cái nào cũng được. | Đừng nghe nữa. | Hỏi Lan trước. | Bảo Lan hỏi tôi trước. | Đừng hỏi tại sao.",
        ] {
            for words in words.split(" | ") {
                assert_eq!(questions(words), Questions::Unsaid, "{words}");
                assert_eq!(besides_no_questions(words), None, "{words}");
            }
        }
    }

    #[test]
    fn who_wants_to_be_asked_first() {
        let asks = [
            "pídeme permiso",
            "Escribe a Ana que llego tarde y pídeme permiso antes de enviarlo.",
            "quiero que me pidas permiso",
            "me tienes que pedir permiso",
            "pide permiso antes de borrar nada",
            "pide permiso",
            "pídeme confirmación",
            "pídeme siempre confirmación, por favor",
            "pídeme el visto bueno",
            "espera mi confirmación",
            "espera a que te diga que sí",
            "envíalo solo cuando te lo diga",
            "pregúntame antes",
            "pregúntame antes de enviarlo",
            "pregúntame, por favor, antes de enviarlo",
            "preguntame antes de mandar nada",
            "pregúntame primero",
            "no, pregúntame antes",
            "pregúntame si lo envías",
            "antes de enviarlo, pregúntame",
            "Antes de borrar nada me avisas.",
            "primero pregúntame",
            "que me preguntes antes de que lo envíes",
            "consúltame primero",
            "consúltamelo antes",
            "avísame antes de mandarlo",
            "avísame antes",
            "me avisas antes de publicar",
            "dímelo antes de enviarlo",
            "enséñamelo antes",
            "muéstramelo primero",
            "enséñame el correo antes de enviarlo",
            "léemelo antes de mandarlo",
            "quiero verlo antes de que lo envíes",
            "déjame revisarlo antes",
            "déjame ver el mensaje antes de enviarlo",
            "que lo vea yo antes",
            "quiero comprobarlo antes de que salga",
            "antes de tocar nada pregunta",
            "confirma conmigo",
            "no lo envíes sin preguntarme",
            "no hagas nada sin preguntar",
            "nunca mandes nada sin mi permiso",
            "sin mi permiso no envíes nada",
            "no lo mandes sin que yo lo vea",
            "no lo envíes hasta que te lo diga",
            "nada sin pedirme permiso",
            "no te olvides de preguntarme antes",
            "¿Por qué no me preguntas antes?",
            "ask me first",
            "Answer Ana, but ask me first.",
            "ask me before you send it",
            "ask before you send it",
            "ask before sending anything",
            "ask first",
            "always ask me",
            "you have to ask me first",
            "I want you to ask me first",
            "before you send it, ask me",
            "ask for my permission",
            "ask me for permission",
            "ask for permission before deleting anything",
            "get my approval first",
            "wait for my OK",
            "wait until I say so",
            "check with me before",
            "check with me",
            "confirm with me",
            "confirm before sending",
            "run it by me first",
            "let me see it before you send it",
            "let me check it first",
            "show me what you wrote before you send it",
            "let me read the mail before it goes out",
            "I want to approve it before you post it",
            "let me know before you delete anything",
            "tell me before you send it",
            "show me first",
            "show it to me first",
            "read it to me before you send it",
            "don't send it without asking me",
            "do nothing without asking",
            "never delete anything without my permission",
            "don't do anything until I say so",
            "don't send it before I've seen it",
            "don't forget to ask me first",
            "why don't you ask me first?",
        ];
        let does_not = [
            "",
            "no",
            "sí",
            "envíalo",
            "envía el correo a Ana",
            "no lo envíes",
            "pregúntale a Ana antes de las cinco",
            "pregunta a Marc antes de enviarlo",
            "pregúntame los verbos irregulares",
            "enséñame el primero",
            "enséñame el de antes",
            "enséñame los correos sin leer",
            "no me enseñes los correos sin leer",
            "primero enséñame el calendario",
            "quiero ver el correo de Ana antes de la reunión",
            "pide permiso a Marta",
            "pide permiso para entrar en el documento",
            "pídeme una pizza",
            "pídeme un taxi si llueve",
            "la web me pide permiso, dale a aceptar",
            "dile a Ana que me pida permiso",
            "dile a Ana que me pregunte antes de comprarlo",
            "dile a Ana que no haga nada sin preguntarme",
            "escríbele: pregúntame antes de comprarlo",
            "avísame cuando llegue",
            "avísame antes de las cinco",
            "avísame antes de que empiece la reunión",
            "espera a que cargue la página",
            "sigue bajando hasta que te diga",
            "no me pidas permiso",
            "no me pidas permiso para enviarlo",
            "no me preguntes",
            "no hace falta que me preguntes antes",
            "deja de pedirme permiso",
            "tienes mi permiso",
            "sin preguntar",
            "envíalo sin preguntarme",
            "no pasa nada, envíalo sin preguntarme",
            "hazlo sin pedir permiso",
            "hazlo todo sin preguntarme nada",
            "ask Marc first",
            "ask Marc before you send it",
            "ask Ana for permission",
            "ask for permission to edit the document",
            "ask me about the weather",
            "check with Ana first",
            "tell Ana to ask me first",
            "tell Ana not to do anything without asking me",
            "text Marc: ask me before you order",
            "click on \"Ask me first\"",
            "tell me first what it says",
            "let me know when he arrives",
            "let me see the mail",
            "show me the first one",
            "scroll until I say stop",
            "send it before I leave",
            "don't send it",
            "don't ask me",
            "don't ask me first",
            "you don't have to ask me first",
            "no need to check with me",
            "stop asking me for permission",
            "send it without asking me",
            "don't worry, just send it without asking",
            "turn off ask me before it sends in Dardo's settings",
            "desactiva lo de preguntarme antes de enviar",
        ];
        assert_eq!(
            asks.map(|words| (words, asks_first(words), asks_nothing(words))),
            asks.map(|words| (words, true, false))
        );
        assert_eq!(
            does_not.map(|words| (words, asks_first(words))),
            does_not.map(|words| (words, false))
        );
        // What they said last counts.
        for (words, asks) in [
            ("escribe a Ana\npregúntame antes de enviarlo", true),
            ("pregúntame antes de enviarlo\nponle también que la quiero", true),
            ("pregúntame antes de enviarlo\nno, no me preguntes", false),
            ("pregúntame antes de enviarlo\nsí", false),
            ("ask me first\nOK, send it", false),
            ("send it without asking\nno, ask me first", true),
        ] {
            assert_eq!(asks_first(words), asks, "{words}");
        }
    }

    #[test]
    fn who_wants_no_more_questions() {
        let enough = [
            "sí a todo",
            "Sí a todo.",
            "sí a todas",
            "que sí a todo",
            "que sí a todo lo que preguntes",
            "Estoy diciendo que sí a todo, no me preguntes más.",
            // So it is heard at times.
            "Sigue a todo.",
            "no me preguntes",
            "no me preguntes más",
            "¡Que no me preguntes más!",
            "no me preguntes nada más",
            "no me lo preguntes otra vez",
            "no me vuelvas a preguntar",
            "no me lo vuelvas a preguntar cada vez",
            "deja de preguntarme",
            "para de preguntar por todo",
            "deja de pedirme permiso",
            "no me pidas más permiso",
            "no hace falta que me preguntes antes",
            "no quiero que me preguntes más",
            "ordena el escritorio y no me preguntes más",
            "escribe a Ana y no me preguntes",
            "envíalo sin preguntarme",
            "hazlo todo sin preguntarme nada",
            "no más preguntas",
            "yes to all",
            "Yes to everything.",
            "I said yes to all of it",
            "don't ask me again",
            "please don't ask me every time",
            "never ask me again",
            "you don't have to ask me first",
            "stop asking",
            "stop asking me for permission",
            "send it without asking me",
            "tidy up without asking me about everything",
            "no more questions",
        ];
        let not_that = [
            "",
            "sí",
            "vale, todo",
            "no",
            "sí a lo primero",
            "sí a todo menos a Ana",
            "yes to all but Ana",
            "no digo que sí a todo",
            "sigue a todos",
            "no me preguntes por qué",
            "no me preguntes la hora",
            "no me preguntes si lo sé",
            "no dejes de preguntarme",
            "don't ask me why",
            "don't ask Ana again",
            "pregúntame antes",
            "no lo envíes sin preguntarme",
            "don't send it without asking me",
            // Somebody else hears that.
            "dile que no me preguntes más",
            "dile a Ana que sí a todo",
            "tell Ana: don't ask me again",
            // It is written, or pressed.
            "escribe sí a todo",
            "type yes to all",
            "pulsa sí a todo",
            "click yes to all",
        ];
        assert_eq!(
            enough.map(|words| (words, asks_nothing(words), asks_first(words))),
            enough.map(|words| (words, true, false))
        );
        assert_eq!(
            not_that.map(|words| (words, asks_nothing(words))),
            not_that.map(|words| (words, false))
        );
        for (words, enough) in [
            ("ordena el escritorio\nsí a todo\npon música", true),
            ("sí a todo\nno, pregúntame antes", false),
            ("ask me first\ndon't ask me again", true),
        ] {
            assert_eq!(asks_nothing(words), enough, "{words}");
        }
        for (words, rest) in [
            ("Estoy diciendo que sí a todo, no me preguntes más.", ""),
            ("envíalo y no me preguntes más", "envialo"),
            ("I said yes to all", ""),
        ] {
            assert_eq!(besides_no_questions(words).as_deref(), Some(rest), "{words}");
        }
        assert_eq!(besides_no_questions("sí"), None);
    }
}

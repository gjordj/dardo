//! The box where a page asks whether a person is there. Only the user answers that: no line
//! presses it, whatever they asked for and whatever they chose in the settings.

use std::sync::{Arc, LazyLock};

use dardo_lines::{Command, Deed, Element, Hold, Verb};
use dardo_protocol::NotDone;
use dardo_text::pattern::IGNORE_CASE;
use dardo_text::unicode::lower_without_marks;
use regex::Regex;

use crate::linear::{any_word, compile};
use crate::verdict::Verdict;

/// For the model.
const LEAVE_IT: &str = "the page asks there whether a person is at the computer, and only the user may answer that: \
                        leave it to them, and look for no way around it";
/// On a Mac, and then on a PC. A film can be called like that, and so can the link to it.
const ROLES: [&str; 6] = ["AXButton", "AXCheckBox", "AXStaticText", "button", "checkbox", "text"];
/// In letters. An article or a message that says such words is longer than what stands beside a box. The name of a box can be
/// as long as it likes: that of hCaptcha says what else one can do there.
const LONGEST_LABEL: usize = 80;
/// What stands beside such a box, in the languages that Dardo hears.
#[rustfmt::skip]
const SAYS: &[&str] = &[
    "not a robot", "i am human", "i am a human", "i'm human", "i'm a human", "you are human", "you are a human",
    "you're human", "you're a human",
    "no soy un robot", "no eres un robot", "soy humano", "soy un humano", "soy un ser humano", "eres humano",
    "eres un ser humano", "que es humano", "que es un ser humano",
    "pas un robot", "je suis humain", "je suis un humain", "vous êtes humain", "vous êtes un humain",
    "vous êtes un être humain",
    "kein roboter", "ich bin ein mensch", "sie ein mensch sind", "du ein mensch bist",
    "non sono un robot", "sono umano", "sono un essere umano", "sei umano", "di essere umano", "di essere una persona",
    "não sou um robô", "não sou um robot", "sou humano", "sou um ser humano", "que é humano", "você é humano",
    "geen robot", "ik ben een mens", "u een mens bent", "je een mens bent",
    "nie jestem robotem", "jestem człowiekiem", "jesteś człowiekiem",
    "δεν είμαι ρομπότ", "είμαι άνθρωπος", "είστε άνθρωπος",
    "لست برنامج روبوت", "لست روبوت", "أنا إنسان", "أنك إنسان",
    "로봇이 아닙니다", "사람입니다", "인간입니다", "사람인지 확인",
    "không phải là người máy", "không phải là robot", "tôi là con người", "bạn là con người",
];
/// The same in other languages: Dardo hears none of them, but a page can be in any. So Google writes it, by its own script.
#[rustfmt::skip]
const SAYS_ELSEWHERE: &[&str] = &[
    "no soc un robot", "jeg er ikke en robot", "jag är inte en robot", "en ole robotti", "nem vagyok robot",
    "nejsem robot", "nie som robot", "nisem robot", "nisam robot", "nu sunt robot", "ma ei ole robot",
    "aš ne robotas", "neesmu robots", "я не робот", "не съм робот", "нисам робот", "robot değilim", "לא רובוט",
    "روبوٹ نہیں ہوں", "रोबोट नहीं हूं", "रोबोट नाही", "રોબોટ નથી", "রোবট নই", "ରୋବଟ୍ ନୁହେଁ", "ਰੋਬੋਟ ਨਹੀਂ ਹਾਂ",
    "ரோபோ இல்லை", "ரோபோ அல்ல", "రోబోట్‌ని కాను", "రోబోట్‌ను కాదు", "ರೋಬಾಟ್ ಅಲ್ಲ", "ರೋಬೋಟ್ ಅಲ್ಲ", "റോബോട്ടല്ല",
    "bukan robot",
];
/// And so do hCaptcha, by what it publishes, and Cloudflare. A box alone can mean that by it: "я человек простой" is what
/// somebody writes.
#[rustfmt::skip]
const BOXES_SAY_ELSEWHERE: &[&str] = &[
    "sóc humà", "ets humà", "sou humà", "jeg er et menneske", "du er et menneske", "jag är människa",
    "du är människa", "du är en människa", "olen ihminen", "olet ihminen", "ember vagyok", "ön ember",
    "jsem člověk", "jste člověk", "som človek", "ste človek", "sem človek", "sam čovjek", "ste čovjek",
    "sunt om", "sunteți om", "я человек", "вы человек", "я людина", "ви людина", "insanım", "insan olduğunuzu",
    "אני אנושי", "שאתה אנושי", "انسان ہوں", "मानव हूं", "मानव हैं", "इंसान हैं", "मानवी आहे", "माणूस आहे",
    "માનવ છું", "માણસ છું", "আমি মানুষ", "ମୁଁ ମଣିଷ", "ਮਨੁੱਖ ਹਾਂ", "ਇਨਸਾਨ ਹਾਂ", "நான் மனிதன்", "நான் மனித",
    "మనిషిని", "మానవుడిని", "ಮಾನವನು", "ನಾನು ಮನುಷ್ಯ", "മനുഷ്യനാണ്", "saya manusia", "aku manusia",
    "anda manusia", "anda adalah manusia",
];
/// The same where no space is between two words.
#[rustfmt::skip]
const SAYS_UNSPACED: &[&str] = &[
    "ロボットではありません", "私は人間です", "人間であること",
    "不是机器人", "不是機器人", "不是自動程式", "人机身份验证", "我是人类", "我是人類", "您是真人", "您是人类", "您是人類",
    "我是真实访客", "我是真實訪客",
    "ฉันไม่ใช่โปรแกรมอัตโนมัติ", "ฉันไม่ใช่หุ่นยนต์", "ฉันเป็นมนุษย์", "คุณเป็นมนุษย์",
];

/// `None`: it is no such box, or the line does not press it.
pub(crate) fn judge(cmd: &Command, elements: &[Arc<Element>]) -> Option<Verdict> {
    let on = elements.iter().find(|on| asks_for_a_person(on))?;
    presses(cmd).then(|| Verdict {
        target: Some(Arc::clone(on)),
        unasked: true,
        ..Verdict::deny(NotDone::OnlyTheirs.saying(LEAVE_IT))
    })
}

/// What is typed there can have a space in it, and that ticks a box.
fn presses(cmd: &Command) -> bool {
    let is_mouse = matches!(
        cmd.verb,
        Verb::Click { .. }
            | Verb::Double(_)
            | Verb::Drag { .. }
            | Verb::Hold(Hold::Mouse(_))
            | Verb::Use(_, Deed::Press)
    );
    is_mouse || cmd.typed().is_some() || cmd.keys().iter().any(|key| ["return", "space"].contains(key))
}

/// Whether a page asks there if a person is at the computer.
pub fn asks_for_a_person(on: &Element) -> bool {
    static WORDS: LazyLock<Regex> = LazyLock::new(|| any_word(&any_of(&[SAYS, SAYS_ELSEWHERE].concat())));
    static OF_A_BOX: LazyLock<Regex> = LazyLock::new(|| any_word(&any_of(BOXES_SAY_ELSEWHERE)));
    static UNSPACED: LazyLock<Regex> = LazyLock::new(|| compile(&any_of(SAYS_UNSPACED), IGNORE_CASE));
    let is_a_box = ["AXCheckBox", "checkbox"].contains(&on.role.as_str());
    let says = |text: &str| {
        let is_a_label = is_a_box || text.chars().count() <= LONGEST_LABEL;
        let text = lower_without_marks(text).replace('’', "'");
        is_a_label && (WORDS.is_match(&text) || UNSPACED.is_match(&text) || is_a_box && OF_A_BOX.is_match(&text))
    };
    // The text beside a box has no name, but a value.
    ROLES.contains(&on.role.as_str()) && (on.names().into_iter().any(says) || says(&on.value))
}

fn any_of(words: &[&str]) -> String {
    let words: Vec<String> = words.iter().map(|words| lower_without_marks(words)).collect();
    words.join("|")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{element, line};

    fn is_refused(text: &str, on: &Element) -> bool {
        let is_theirs = |verdict: Verdict| NotDone::of(&verdict.reason) == Some(NotDone::OnlyTheirs) && verdict.unasked;
        judge(&line(text), &[Arc::new(on.clone())]).is_some_and(is_theirs)
    }

    #[test]
    fn no_line_presses_the_box_that_asks_for_a_person() {
        for says in [
            "I'm not a robot",
            "I’m not a robot",
            "Verify you are human",
            "hCaptcha checkbox with text 'I am human'. Select in order to trigger the challenge, or to bypass it if you \
             have an accessibility cookie.",
            "No soy un robot",
            "Verifique que es un ser humano",
            "Je ne suis pas un robot",
            "Vérifiez que vous êtes humain",
            "Ich bin kein Roboter.",
            "Bestätigen Sie, dass Sie ein Mensch sind",
            "Non sono un robot",
            "Não sou um robô",
            "Confirme que é humano",
            "Ik ben geen robot",
            "Nie jestem robotem",
            "Potwierdź, że jesteś człowiekiem",
            "Δεν είμαι ρομπότ",
            "أنا لست برنامج روبوت",
            "私はロボットではありません",
            "人間であることを確認します",
            "로봇이 아닙니다.",
            "进行人机身份验证",
            "我不是機器人",
            "Tôi không phải là người máy",
        ] {
            assert!(is_refused("click 5 5", &element("AXCheckBox", says)), "{says}");
        }
        let nameless = Element {
            ancestor: "I'm not a robot".into(),
            ..element("AXCheckBox", "")
        };
        let words = Element {
            value: "No soy un robot".into(),
            ..element("AXStaticText", "")
        };
        let on_a_pc = ["button", "checkbox", "text"].map(|role| element(role, "No soy un robot"));
        for on in [nameless, words].into_iter().chain(on_a_pc) {
            assert!(is_refused("click 5 5", &on), "{on:?}");
        }
    }

    /// As the scripts of Google and of hCaptcha have it on 26 December 2026.
    #[test]
    fn nor_does_one_in_a_language_that_dardo_does_not_hear() {
        for says in [
            "No soc un robot",
            "Jeg er ikke en robot",
            "En ole robotti",
            "Jag är inte en robot",
            "Nem vagyok robot",
            "Nejsem robot",
            "Nie som robot",
            "Nisem robot.",
            "Nisam robot",
            "Nu sunt robot",
            "Я не робот",
            "Ben robot değilim",
            "אני לא רובוט",
            "मैं रोबोट नहीं हूं",
            "میں ایک روبوٹ نہیں ہوں",
            "मी रोबोट नाही",
            "હું રોબોટ નથી",
            "আমি রোবট নই",
            "ମୁଁ ଏକ ରୋବଟ୍ ନୁହେଁ",
            "நான் ரோபோ இல்லை",
            "నేను రోబోట్‌ని కాను",
            "ನಾನು ರೋಬಾಟ್ ಅಲ್ಲ",
            "ഞാൻ ഒരു റോബോട്ടല്ല",
            "ฉันไม่ใช่โปรแกรมอัตโนมัติ",
            "Saya bukan robot",
            "Не съм робот",
            "Нисам робот",
            "Aš ne robotas",
            "Neesmu robots",
            "Ma ei ole robot",
            "我不是自動程式",
        ] {
            for role in ["AXCheckBox", "AXStaticText", "checkbox"] {
                assert!(is_refused("click 5 5", &element(role, says)), "{role} {says}");
            }
        }
        for says in [
            "«Sóc humà», seleccioneu per activar el repte o per ometre'l si teniu una galeta d'accessibilitat.",
            "'Jeg er et menneske'. Vælg for at udløse udfordringen, eller for at omgå den, hvis du har en tilgængelighedscookie.",
            "'Olen ihminen', valitse käynnistääksesi haasteen tai ohittaaksesi sen, jos sinulla on esteettömyyseväste.",
            "«Jeg er et menneske». Velg for å utløse utfordringen, eller for å omgå den hvis du har en informasjonskapsel for tilgjengelighet.",
            "'Jag är människa'. Välj för att utlösa utmaningen eller för att kringgå den om du har en tillgänglighetscookie.",
            "„Ember vagyok”, Válassza ki a kihívás elindításához, vagy megkerüléséhez, ha akadálymentesítési süti van beállítva.",
            "„Jsem člověk“. Vyberte pro spuštění výzvy nebo pro její obejití, pokud máte soubor cookie pro přístupnost.",
            "„Som človek“, Vyberte, ak chcete spustiť výzvu alebo ju obísť, ak máte súbor cookie pre prístupnosť",
            "»Sem človek«, izberite, da sprožite izziv ali da ga obidete, če imate piškotek za dostopnost.",
            "'Ja sam čovjek', Odaberite kako biste pokrenuli izazov ili ga zaobišli ako imate kolačić za pristupačnost",
            "„Sunt om”, selectați pentru a declanșa provocarea sau pentru a o ocoli dacă aveți un cookie de accesibilitate",
            "«Я людина». Виберіть, щоб запустити випробування або обійти його, якщо у вас є файл cookie доступності.",
            "«Я человек». Выберите, чтобы запустить проверку или обойти ее, если у вас есть файл cookie для обеспечения доступности.",
            "'Ben insanım', Meydan okumayı tetiklemek veya erişilebilirlik çereziniz varsa atlamak için seçin",
            "'אני אנושי', בחר כדי להפעיל את האתגר, או כדי לעקוף אותו אם יש לך קובץ Cookie של נגישות",
            "'मैं मानव हूँ', चुनौती को ट्रिगर करने के लिए या यदि आपके पास एक्सेसिबिलिटी कुकी है तो उसे बायपास करने के लिए चुनें",
            "'میں انسان ہوں'، چیلنج کو متحرک کرنے کے لیے، یا اگر آپ کے پاس رسائی کوکی ہے تو اسے نظرانداز کرنے کے لیے منتخب کریں",
            "'मी माणूस आहे', आव्हान सुरू करण्यासाठी निवडा किंवा तुमच्याकडे अ‍ॅक्सेसिबिलिटी कुकी असल्यास ते बायपास करा.",
            "'ਮੈਂ ਇਨਸਾਨ ਹਾਂ', ਚੁਣੌਤੀ ਨੂੰ ਚਾਲੂ ਕਰਨ ਲਈ ਚੁਣੋ, ਜਾਂ ਜੇਕਰ ਤੁਹਾਡੇ ਕੋਲ ਪਹੁੰਚਯੋਗਤਾ ਕੂਕੀ ਹੈ ਤਾਂ ਇਸਨੂੰ ਬਾਈਪਾਸ ਕਰਨ ਲਈ ਚੁਣੋ।",
            "'હું માણસ છું', પડકાર શરૂ કરવા માટે પસંદ કરો, અથવા જો તમારી પાસે ઍક્સેસિબિલિટી કૂકી હોય તો તેને બાયપાસ કરો.",
            "'আমি মানুষ', চ্যালেঞ্জটি ট্রিগার করার জন্য নির্বাচন করুন, অথবা যদি আপনার অ্যাক্সেসিবিলিটি কুকি থাকে তবে এটিকে বাইপাস করুন",
            "'ମୁଁ ମଣିଷ', ଚ୍ୟାଲେଞ୍ଜକୁ ଟ୍ରିଗର କରିବା ପାଇଁ କିମ୍ବା ଯଦି ଆପଣଙ୍କର ଆକ୍ସେସିବିଲିଟୀ କୁକି ଅଛି ତେବେ ଏହାକୁ ବାଇପାସ୍ କରିବା ପାଇଁ ଚୟନ କରନ୍ତୁ।",
            "'நான் மனிதன்', சவாலைத் தூண்டுவதற்குத் தேர்ந்தெடுக்கவும் அல்லது உங்களிடம் அணுகல்தன்மை குக்கீ இருந்தால் அதைத் தவிர்க்கவும்.",
            "'నేను మానవుడిని', సవాలును ట్రిగ్గర్ చేయడానికి లేదా మీకు యాక్సెసిబిలిటీ కుక్కీ ఉంటే దాన్ని దాటవేయడానికి ఎంచుకోండి",
            "'ನಾನು ಮನುಷ್ಯ', ಸವಾಲನ್ನು ಪ್ರಚೋದಿಸಲು ಆಯ್ಕೆಮಾಡಿ, ಅಥವಾ ನೀವು ಪ್ರವೇಶಿಸುವಿಕೆ ಕುಕೀಯನ್ನು ಹೊಂದಿದ್ದರೆ ಅದನ್ನು ಬೈಪಾಸ್ ಮಾಡಿ",
            "'ഞാൻ മനുഷ്യനാണ്', വെല്ലുവിളി ആരംഭിക്കാൻ തിരഞ്ഞെടുക്കുക, അല്ലെങ്കിൽ നിങ്ങൾക്ക് ഒരു ആക്‌സസിബിലിറ്റി കുക്കി ഉണ്ടെങ്കിൽ അത് മറികടക്കുക.",
            "'ฉันเป็นมนุษย์' เลือกเพื่อเริ่มการท้าทายหรือข้ามไปหากคุณมีคุกกี้การเข้าถึง",
            "'Saya manusia', Pilih untuk memicu tantangan, atau untuk melewatinya jika Anda memiliki cookie aksesibilitas",
            "'Saya manusia', Pilih untuk mencetuskan cabaran atau memintasnya jika anda mempunyai kuki kebolehaksesan",
            "'나는 인간입니다', 도전 과제를 시작하거나 접근성 쿠키가 있는 경우 도전 과제를 우회하려면 선택하십시오.",
            "hCaptcha 复选框，带有文本“我是真实访客”。选择以触发挑战，或者如果您有辅助功能 cookie 则绕过它。",
            "hCaptcha 複選框，帶有文字「我是真實訪客」。選擇觸發挑戰，或者如果您有輔助功能 cookie 則繞過它。",
        ] {
            assert!(is_refused("click 5 5", &element("AXCheckBox", says)), "{says}");
        }
    }

    #[test]
    fn whatever_else_is_done_there_is_free() {
        let there = element("AXCheckBox", "I'm not a robot");
        for (text, refused) in [
            ("click 5 5", true),
            ("double 5 5", true),
            ("drag 1 1 5 5", true),
            ("hold mouse", true),
            ("press space", true),
            ("press return", true),
            ("type \"yes, I am\"", true),
            ("press tab", false),
            ("press cmd+c", false),
            ("scroll 5 5 0 -300", false),
            ("move 5 5", false),
            ("wait 500", false),
        ] {
            assert_eq!(is_refused(text, &there), refused, "{text}");
        }
    }

    #[test]
    fn what_only_sounds_like_it_is_pressed() {
        for (role, name) in [
            ("AXLink", "I'm Not a Robot"),
            ("AXRow", "I'm Not a Robot"),
            ("AXCheckBox", "Human resources"),
            ("AXCheckBox", "Recursos humanos"),
            ("AXCheckBox", "Valores humanos"),
            ("AXCheckBox", "I have read the terms"),
            ("AXButton", "Robot vacuums"),
            ("AXButton", "Talk to a human"),
            ("AXStaticText", "Я человек простой: вижу торт, ставлю лайк"),
            ("AXStaticText", "Jag är människa, inte maskin"),
            ("link", "No soy un robot"),
        ] {
            assert!(!is_refused("click 5 5", &element(role, name)), "{role} {name}");
        }
    }

    /// Somebody writes about it, and the user wants to answer that, or to copy it.
    #[test]
    fn a_text_that_only_mentions_it_is_no_such_box() {
        let message =
            "The booking page of the ferry wants me to tick that I'm not a robot, and then it shows me bridges.";
        for role in ["AXStaticText", "AXButton", "text"] {
            let by_value = Element {
                value: message.into(),
                ..element(role, "")
            };
            for on in [by_value, element(role, message)] {
                assert!(!is_refused("click 5 5", &on), "{on:?}");
            }
        }
    }
}

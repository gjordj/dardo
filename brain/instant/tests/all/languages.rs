//! The orders that need no model, in the twelve languages beside English and Spanish, as a speech model writes them.

use dardo_gate::{is_yes_or_no, says_to_pay};
use dardo_instant::{Intent, Last, Situation, by_name, is_taken, meaning, recognize, tab_alone};
use dardo_kernel::Platform;
use dardo_kernel::config::SpokenShortcut;
use dardo_speech::{is_mute, is_stop};
use dardo_text::Language;
use dardo_text::tongue::Tongue;

use crate::spoken::{LIVE, after, assert_for_the_model};

/// They turned to Dardo to say it.
const ASKED: Situation = Situation {
    overheard: false,
    ..LIVE
};

/// Each sentence in English, and what means the same.
fn assert_the_same(situation: &Situation, table: &[(&str, &[&str])]) {
    for (english, texts) in table {
        let order = recognize(english, situation);
        assert!(order.is_some(), "{english}");
        for text in *texts {
            assert_eq!(recognize(text, situation), order, "{text}, as “{english}”");
        }
    }
}

#[test]
fn an_order_is_the_same_in_every_language() {
    let table: &[(&str, &[&str])] = &[
        (
            "Scroll down.",
            &[
                "Défile vers le bas.",
                "Scroll bitte nach unten.",
                "Scorri verso il basso.",
                "Rola para baixo.",
                "Scrol naar beneden.",
                "Przewiń w dół.",
                "Κύλησε προς τα κάτω.",
                "مرر لأسفل.",
                "下にスクロールして。",
                "아래로 스크롤해 줘.",
                "向下滚动。",
                "向下捲動",
                "Cuộn xuống đi.",
            ],
        ),
        (
            "Scroll up a bit.",
            &[
                "Défile un peu vers le haut.",
                "Scroll ein bisschen nach oben.",
                "Scorri un po’ verso l’alto.",
                "Rola um pouco para cima.",
                "Scrol een beetje naar boven.",
                "Przewiń trochę w górę.",
                "Κύλησε λίγο προς τα πάνω.",
                "مرر قليلا لأعلى.",
                "もう少し上にスクロールして。",
                "위로 조금만 스크롤해 주세요.",
                "往上滑一点。",
                "Cuộn lên một chút.",
            ],
        ),
        (
            "Scroll to the bottom.",
            &[
                "Défile jusqu’en bas.",
                "Scroll ganz nach unten.",
                "Scorri fino in fondo alla pagina.",
                "Rola até o fim da página.",
                "Scrol helemaal naar beneden.",
                "Przewiń na sam dół.",
                "Κύλησε μέχρι το τέλος της σελίδας.",
                "مرر إلى نهاية الصفحة.",
                "一番下までスクロールして。",
                "맨 아래로 스크롤해 줘.",
                "滑到最下面。",
                "Cuộn xuống cuối trang.",
            ],
        ),
        (
            "Go to the top.",
            &[
                "Remonte tout en haut de la page.",
                "Geh zurück zum Seitenanfang.",
                "Torna all’inizio della pagina.",
                "Volta para o topo.",
                "Ga terug naar het begin van de pagina.",
                "Wróć na samą górę.",
                "Πήγαινε στην αρχή της σελίδας.",
                "انتقل إلى أعلى الصفحة.",
                "ページの一番上に戻って。",
                "맨 위로 가 줘.",
                "回到頂部",
                "Lên đầu trang.",
            ],
        ),
        (
            "Go back.",
            &[
                "Reviens en arrière.",
                "Geh zurück.",
                "Torna alla pagina precedente.",
                "Voltar.",
                "Ga terug.",
                "Wróć do poprzedniej strony.",
                "Πήγαινε πίσω.",
                "رجوع",
                "前のページに戻って。",
                "뒤로 가기",
                "返回上一页",
                "Quay lại trang trước.",
            ],
        ),
        (
            "Reload the page.",
            &[
                "Actualise la page.",
                "Lade die Seite neu.",
                "Ricarica la pagina.",
                "Recarregue a página.",
                "Vernieuw de pagina.",
                "Odśwież stronę.",
                "Ανανέωσε τη σελίδα.",
                "أعد تحميل الصفحة.",
                "ページを更新して。",
                "새로고침해 줘.",
                "刷新页面",
                "Tải lại trang.",
            ],
        ),
        (
            "New tab.",
            &[
                "Ouvre un nouvel onglet.",
                "Öffne einen neuen Tab.",
                "Apri una nuova scheda.",
                "Abre uma nova aba.",
                "Abra uma nova guia.",
                "Open een nieuw tabblad.",
                "Otwórz nową kartę.",
                "Άνοιξε μια νέα καρτέλα.",
                "افتح علامة تبويب جديدة.",
                "新しいタブを開いて。",
                "새 탭 열어 줘.",
                "打开一个新的标签页。",
                "開新分頁",
                "Mở tab mới.",
            ],
        ),
        (
            "Next tab.",
            &[
                "Passe à l’onglet suivant.",
                "Wechsle zum nächsten Tab.",
                "Vai alla scheda successiva.",
                "Próxima aba.",
                "Separador seguinte.",
                "Ga naar het volgende tabblad.",
                "Następna karta.",
                "Επόμενη καρτέλα.",
                "علامة التبويب التالية.",
                "次のタブに切り替えて。",
                "다음 탭으로 이동.",
                "下一个标签页。",
                "Chuyển sang tab tiếp theo.",
            ],
        ),
        (
            "Previous tab.",
            &[
                "Onglet précédent.",
                "Vorheriger Tab.",
                "Scheda precedente.",
                "Volta para a aba anterior.",
                "Vorig tabblad.",
                "Poprzednia karta.",
                "Προηγούμενη καρτέλα.",
                "ارجع إلى علامة التبويب السابقة.",
                "前のタブに戻って。",
                "이전 탭으로 돌아가 줘.",
                "回到上一个标签页。",
                "Tab trước.",
            ],
        ),
        (
            "Louder.",
            &[
                "Monte le son.",
                "Lauter.",
                "Mach die Musik lauter.",
                "Volume più alto.",
                "Aumenta o volume, por favor.",
                "Zet het geluid harder.",
                "Głośniej.",
                "Δυνάμωσέ το.",
                "ارفع الصوت.",
                "音量を上げてください。",
                "소리 키워 줘.",
                "大声一点。",
                "Vặn to lên.",
            ],
        ),
        (
            "Turn it down a bit.",
            &[
                "Baisse un peu le son.",
                "Mach es etwas leiser.",
                "Abbassa un po’ il volume.",
                "Abaixa um pouco o som.",
                "Zet de muziek een beetje zachter.",
                "Trochę ciszej.",
                "Χαμήλωσε λίγο τον ήχο.",
                "اخفض الصوت قليلاً.",
                "少し音を小さくして。",
                "볼륨 조금만 줄여 줘.",
                "把音量调低一点。",
                "Giảm âm lượng một chút.",
            ],
        ),
        (
            "Mute.",
            &[
                "Coupe le son.",
                "Ton aus.",
                "Togli l’audio.",
                "Tira o som.",
                "Geluid uit.",
                "Wycisz dźwięk.",
                "Κλείσε τον ήχο.",
                "اكتم الصوت.",
                "音を消して。",
                "음소거.",
                "静音",
                "Tắt tiếng.",
            ],
        ),
        (
            "Unmute.",
            &[
                "Remets le son.",
                "Ton wieder an.",
                "Riattiva l’audio.",
                "Liga o som.",
                "Zet het geluid weer aan.",
                "Włącz dźwięk.",
                "Άνοιξε τον ήχο.",
                "شغل الصوت.",
                "ミュートを解除して。",
                "음소거 해제해 줘.",
                "取消静音",
                "Mở lại tiếng.",
            ],
        ),
        (
            "Pause the music.",
            &[
                "Mets la musique en pause.",
                "Halte die Musik an.",
                "Metti in pausa la musica.",
                "Pausa a música.",
                "Zet de muziek op pauze.",
                "Zatrzymaj muzykę.",
                "Σταμάτα τη μουσική.",
                "أوقف الموسيقى مؤقتا.",
                "音楽を一時停止して。",
                "음악 멈춰 줘.",
                "暂停音乐",
                "Tạm dừng nhạc.",
            ],
        ),
        (
            "Next song.",
            &[
                "Chanson suivante.",
                "Nächstes Lied.",
                "Prossima canzone.",
                "Próxima música.",
                "Volgende nummer.",
                "Następny utwór.",
                "Επόμενο τραγούδι.",
                "الأغنية التالية.",
                "次の曲にして。",
                "다음 노래 틀어 줘.",
                "下一首歌",
                "Bài hát tiếp theo.",
            ],
        ),
        (
            "Brightness up.",
            &[
                "Augmente la luminosité.",
                "Mach den Bildschirm heller.",
                "Aumenta la luminosità dello schermo.",
                "Aumenta o brilho da tela.",
                "Maak het scherm helderder.",
                "Rozjaśnij ekran.",
                "Κάνε την οθόνη πιο φωτεινή.",
                "ارفع سطوع الشاشة.",
                "画面を明るくして。",
                "화면 밝기 올려 줘.",
                "把屏幕调亮。",
                "Tăng độ sáng màn hình.",
            ],
        ),
        (
            "Copy this.",
            &[
                "Copie ça.",
                "Kopier das.",
                "Copialo.",
                "Copia isso.",
                "Kopieer dit.",
                "Skopiuj to.",
                "Αντίγραψέ το.",
                "انسخ هذا.",
                "これをコピーして。",
                "이거 복사해 줘.",
                "複製這個",
                "Sao chép cái này.",
            ],
        ),
        (
            "Paste.",
            &[
                "Colle-le ici.",
                "Füg es hier ein.",
                "Incolla qui.",
                "Cola aqui.",
                "Plak het hier.",
                "Wklej tutaj.",
                "Επικόλληση.",
                "الصق هنا.",
                "ここに貼り付けて。",
                "여기에 붙여넣어 줘.",
                "貼上",
                "Dán vào đây.",
            ],
        ),
        (
            "Undo.",
            &[
                "Annule la dernière action.",
                "Mach das rückgängig.",
                "Annulla l’ultima modifica.",
                "Desfaz isso.",
                "Maak dat ongedaan.",
                "Cofnij ostatnią zmianę.",
                "Αναίρεση.",
                "تراجع",
                "元に戻して。",
                "실행 취소.",
                "撤销",
                "Hoàn tác.",
            ],
        ),
        (
            "Take a screenshot.",
            &[
                "Fais une capture d’écran.",
                "Mach einen Screenshot.",
                "Fai uno screenshot.",
                "Tira um print da tela.",
                "Maak een schermafbeelding.",
                "Zrób zrzut ekranu.",
                "Βγάλε ένα στιγμιότυπο οθόνης.",
                "التقط لقطة شاشة.",
                "スクショを撮って。",
                "화면 캡처해 줘.",
                "截个图",
                "Chụp màn hình.",
            ],
        ),
        (
            "What's on my list?",
            &[
                "Qu’est-ce qu’il y a sur ma liste ?",
                "Was steht auf meiner Liste?",
                "Cosa c’è sulla mia lista?",
                "O que tem na minha lista?",
                "Wat staat er op mijn lijst?",
                "Co mam na liście?",
                "Τι έχω στη λίστα μου;",
                "ماذا يوجد في قائمتي؟",
                "私のリストに何がありますか？",
                "내 목록에 뭐가 있어?",
                "我的清单上有什么？",
                "Có gì trong danh sách của tôi?",
            ],
        ),
    ];
    assert_the_same(&ASKED, table);
    assert_the_same(&LIVE, table);
}

/// The same sounds can be written in other words: these are orders as Dardo's own ear wrote them down.
#[test]
fn an_order_is_one_as_the_ear_writes_it() {
    let heard = [
        // French: "mets", "fais", "clic" and "qu'y".
        ("Mais en pause la musique.", "Pause the music."),
        ("Mais le morceau suivant.", "Next song."),
        ("Met la chanson précédente.", "Previous song."),
        ("Mais la musique moins fort.", "Quieter."),
        ("Fait défiler vers le haut.", "Scroll up."),
        ("Clique droit.", "Right click."),
        ("Colle le presse-papier.", "Paste."),
        ("Capture d'écran dans le presse-papier.", "Copy the screen."),
        ("Qui a-t-il sur ma liste ?", "What's on my list?"),
        // German: "Tab", and a "t" that nobody hears.
        ("Nächster TAP", "Next tab."),
        ("Ein TAP weiter.", "Next tab."),
        ("Zum vorherigen TAP wechseln.", "Previous tab."),
        ("Noch ein TAP.", "New tab."),
        ("Öffne ein DAP.", "New tab."),
        ("Mach den TAP zu.", "Close the tab."),
        ("Geht zum Ende.", "Go to the bottom."),
        ("Geht zur vorherigen Seite.", "Go back."),
        ("Hebt die Stummschaltung auf.", "Unmute."),
        ("Ganz runterscrollen", "Scroll to the bottom."),
        ("Neuladen", "Reload the page."),
        ("Kopie das.", "Copy this."),
        // Italian.
        ("Ingrandissi la pagina.", "Zoom in."),
        ("Rimpicciolissi la pagina.", "Zoom out."),
        // Portuguese: "seção", and "o" in "o volume" and "o separador".
        ("Próxima sessão.", "Next section."),
        ("Vai para a sessão seguinte.", "Next section."),
        ("Volta à sessão anterior.", "Previous section."),
        ("Põe um volume mais alto.", "Louder."),
        ("Vai para um separador 5.", "Go to the fifth tab."),
        ("Abre um separador 8.", "Go to tab 8."),
        // Dutch: "laad", "alles" and "hervat de".
        ("Laat de pagina opnieuw.", "Reload the page."),
        ("Alle selecteren.", "Select all."),
        ("Hervatte muziek.", "Resume the music."),
        // Polish: "przewiń" and "ostatnią".
        ("Przywiń w dół.", "Scroll down."),
        ("Przywim wyżej.", "Scroll up."),
        ("Przewim do początku.", "Scroll to the top."),
        ("Cofnij ostatnio zmianę.", "Undo."),
        // Greek: "scroll" in the letters of both, and words that it spells in its own way.
        ("Κάνει σκroll κάτω.", "Scroll down."),
        ("Κάνεις κρόλ πάνω.", "Scroll up."),
        ("Κάνε σκroll μέχρι το τέλος.", "Scroll to the bottom."),
        ("Βρε στη σελίδα.", "Find on the page."),
        ("Ανέρεσε το.", "Undo."),
        ("Κάνε ζουν.", "Zoom in."),
        ("Στιγμοιότυπο", "Take a screenshot."),
        ("Κατάργηση σήγασης", "Unmute."),
        ("Διπλόκλικ.", "Double click."),
        // Arabic: the end of one word at the beginning of the next.
        ("التبوي بالتالي", "Next tab."),
        ("التبوي بالسابق", "Previous tab."),
        ("صوتي أعلى", "Louder."),
        ("صوتي أقل", "Quieter."),
        ("اخفض صوتي الموسيقى", "Quieter."),
        // Japanese.
        ("下の方にスクロールして。", "Scroll down."),
        ("上の方にスクロールして。", "Scroll up."),
        // Korean: "가 줘" is said as "가죠".
        ("다음 탭으로 가죠.", "Next tab."),
        ("뒤로 가죠.", "Go back."),
        ("페이지 맨 위로 가죠.", "Go to the top."),
        ("다음 곡으로 가죠.", "Next song."),
        ("내 목록 보여주어.", "What's on my list?"),
        ("소리 꺼져.", "Mute."),
        ("세 탭 하나 열어줘.", "New tab."),
        ("스크롤타운.", "Scroll down."),
        ("음향업.", "Louder."),
        // Italian: "scheda" before a number.
        ("Vai alla Sky da 3.", "Go to the third tab."),
        ("Apri la Sky da 3.", "Go to the third tab."),
        // Chinese: another character of the same sound.
        ("切换到第三个标签也。", "Go to the third tab."),
        ("往前一野。", "Go forward."),
        ("道上一部分。", "Previous section."),
        ("重新加在页面。", "Reload the page."),
        ("回车捡", "Press enter."),
        ("接个图", "Take a screenshot."),
        ("截图倒剪贴板", "Copy the screen."),
        ("画一首歌", "Next song."),
        ("吊高音量", "Louder."),
        ("音量掉低。", "Quieter."),
        ("掉低屏幕亮度", "Brightness down."),
        ("屏幕调案", "Brightness down."),
        ("调按屏幕", "Brightness down."),
        ("踮两下", "Double click."),
        // Vietnamese: "tab", "vặn", "sao" and "dừng".
        ("Mở tao mới", "New tab."),
        ("Mở tang mới", "New tab."),
        ("Đóng tao hiện tại", "Close the tab."),
        ("Quay lại tao trước", "Previous tab."),
        ("Tang số 3", "Go to the third tab."),
        ("Chuyển sang tao thứ 3", "Go to the third tab."),
        ("Vạn nhạc to", "Louder."),
        ("vạn nhỏ", "Quieter."),
        ("Sau chép màn hình", "Copy the screen."),
        ("rừng nhạc", "Pause the music."),
    ];
    for (text, english) in heard {
        assert_the_same(&ASKED, &[(english, &[text])]);
        assert_eq!(recognize(text, &LIVE), recognize(english, &LIVE), "{text}");
    }
}

/// These sound like an order or an answer, too, and people say them to each other: nothing comes of any.
#[test]
fn what_people_say_to_each_other_is_neither_an_order_nor_an_answer() {
    // "Geht in Slack" would go there.
    let (open, apps) = ([String::from("GitHub")], [String::from("Slack")]);
    let there = [ASKED, LIVE].map(|situation| Situation {
        open: &open,
        apps: &apps,
        ..situation
    });
    for words in [
        // "But", at the beginning of more, and an app.
        "Mais le son… | Mais en pause… | Mais plus fort. | Zoom.",
        // Of a price, of what a key does, and of an app where something works.
        "Geht runter. | Geht hoch. | Geht zurück. | Schließt den Tab. | Geht in Slack. | Geht auf GitHub. | Kopie.",
        // Somebody in a call: "I can't hear you any more".
        "Nicht mehr zu hören. | Du bist nicht mehr zu hören.",
        // "One more" of nothing, "a print", "leave it there", "are you all right there".
        "Mais um. | Um print. | Está bem aí. | Tá bem aí?",
        // "Yes, ask away", "late again", "unfortunately" in German.
        "Ja, vraag. | Opnieuw laat. | Leider.",
        "Pokaż moje listy. | Wyłącz następną piosenkę.",
        // "He takes a break", and "a pact".
        "Κάνει παύση. | Σύμφωνο. | Σύμφωνο;",
        // "And", "let's get off", "let's put it up", "to cut".
        "アンド… | アンドして。 | 내리죠. | 올리죠. | 切割。",
        // "Me first!", "me after you", "I have just…", "mourning".
        "Tao trước! | Tao sau. | Tao mới… | Tang.",
    ] {
        for words in words.split(" | ") {
            for situation in &there {
                assert_for_the_model(situation.clone(), &[words]);
            }
            assert!(!is_yes_or_no(words) && !says_to_pay(words), "{words}");
            assert!(!is_stop(words) && !is_mute(words), "{words}");
        }
    }
}

#[test]
fn a_question_is_an_order_when_it_is_for_dardo() {
    let quieter: &[&str] = &[
        "Tu peux baisser le son ?",
        "Kannst du bitte die Musik leiser machen?",
        "Puoi abbassare il volume?",
        "Você pode baixar o volume?",
        "Kun je het geluid zachter zetten?",
        "Możesz ściszyć muzykę?",
        "音量を下げてくれますか？",
        "볼륨 줄여 줄래?",
        "你能把音量调低吗？",
        "Bạn có thể giảm âm lượng được không?",
    ];
    let third: &[&str] = &["Kannst du zum dritten Tab gehen?", "Puoi andare alla scheda tre?"];
    for asked in [
        ("Can you turn the volume down?", quieter),
        ("Can you go to the third tab?", third),
    ] {
        assert_the_same(&ASKED, &[asked]);
        assert_for_the_model(LIVE, asked.1);
    }
    assert_the_same(
        &LIVE,
        &[(
            "Dardo, can you turn the volume down?",
            &[
                "Dardo, kannst du die Musik leiser machen?",
                "Dardo, tu peux baisser le son ?",
            ],
        )],
    );
    // No other question is one.
    assert_for_the_model(
        ASKED,
        &["Nächster Tab?", "Plus de volume ?", "次のタブ？", "الأغنية التالية؟"],
    );
}

#[test]
fn one_word_behind_another_is_for_anybody() {
    let words = [
        "Ok, pausa.",
        "Also, stummschalten.",
        "じゃあ、一時停止して。",
        "Proszę, głośniej.",
    ];
    assert_for_the_model(LIVE, &words);
    for word in words {
        assert!(recognize(word, &ASKED).is_some(), "{word}");
    }
    let alone = [
        "Pausa.",
        "Stummschalten.",
        "一時停止して。",
        "Głośniej.",
        "Alors, coupe le son.",
    ];
    for word in alone {
        assert!(recognize(word, &LIVE).is_some(), "{word}");
    }
}

/// "Weiter" is "go on" to a question that waits, and nothing at all when nothing went before it.
#[test]
fn what_goes_on_is_about_what_was_done_last() {
    let goes_on = [
        "Continue.",
        "Weiter.",
        "Avanti.",
        "Continua.",
        "Ga verder.",
        "Dalej.",
        "Συνέχισε.",
        "استمر.",
        "続けて。",
        "계속해 줘.",
        "继续",
        "Tiếp tục.",
    ];
    assert_for_the_model(LIVE, &goes_on);
    assert_for_the_model(ASKED, &goes_on);
    assert_the_same(&after("scroll 640 400 down"), &[("Keep going.", &goes_on)]);
    let next: &[&str] = &[
        "Suivante.",
        "Weiter.",
        "Avanti.",
        "Próxima.",
        "Verder.",
        "Dalej.",
        "Το επόμενο.",
        "التالي",
        "次へ",
        "다음",
        "下一个",
        "Tiếp theo.",
    ];
    assert_the_same(&after("press nexttrack"), &[("Next.", next)]);
    assert_the_same(&after("press control+tab"), &[("Next.", next)]);
    let previous: &[&str] = &["Le précédent.", "Zurück.", "Indietro.", "Terug.", "上一个", "Trước đó."];
    assert_the_same(&after("press nexttrack"), &[("Previous.", previous)]);
    let go_on: &[(&str, &[&str])] = &[
        (
            "Next.",
            &[
                "Va au suivant.",
                "Geh zum nächsten.",
                "Vai al prossimo.",
                "Vai para a próxima.",
                "Ga naar de volgende.",
                "Idź do następnej.",
                "Πήγαινε στο επόμενο.",
                "انتقل إلى التالي",
                "次に行って。",
                "다음으로 가 줘.",
                "跳到下一个。",
                "Chuyển sang cái tiếp theo.",
            ],
        ),
        (
            "Previous.",
            &[
                "Reviens au précédent.",
                "Zurück zum vorherigen.",
                "Torna al precedente.",
                "Volta para a anterior.",
                "Ga terug naar de vorige.",
                "Wróć do poprzedniej.",
                "Γύρνα στο προηγούμενο.",
                "ارجع إلى السابق",
                "前のに戻って。",
                "이전 걸로 돌아가 줘.",
                "回到上一个。",
                "Quay lại cái trước.",
            ],
        ),
    ];
    assert_the_same(&after("press control+tab"), go_on);
    for (_, texts) in go_on {
        assert_for_the_model(LIVE, texts);
    }
    // After nothing they go to the page before.
    assert_the_same(&LIVE, &[("Go back.", &["Zurück.", "Indietro.", "Terug."])]);
}

/// They have the terminal in front, whose tabs are called by their number.
const IN_THE_TERMINAL: Situation = Situation {
    app: Some("Terminal"),
    ..LIVE
};

#[test]
fn a_tab_goes_by_its_number_in_every_language() {
    let table: &[(&str, &[&str])] = &[
        (
            "Go to tab 3.",
            &[
                "Va à l’onglet 3.",
                "Passe au troisième onglet.",
                "Onglet numéro trois.",
                "Va au 3e onglet.",
                "Geh zum Tab drei.",
                "Wechsle zum dritten Tab.",
                "Geh zum 3. Tab.",
                "Vai alla scheda tre.",
                "Vai alla terza scheda.",
                "Apri la scheda 3.",
                "Vai para a aba três.",
                "Muda para a terceira guia.",
                "Aba três.",
                "Ga naar tabblad drie.",
                "Ga naar het derde tabblad.",
                "Przejdź do karty trzy.",
                "Idź do trzeciej karty.",
                "Przełącz się na trzecią kartę.",
                "Πήγαινε στην καρτέλα τρία.",
                "Πήγαινε στην τρίτη καρτέλα.",
                "انتقل إلى علامة التبويب الثالثة.",
                "اذهب إلى التبويب 3",
                "علامة التبويب ٣",
                "3番目のタブに行って。",
                "タブ3に切り替えて。",
                "3つ目のタブを開いて",
                "3번 탭으로 가 줘.",
                "세 번째 탭으로 이동.",
                "切换到第三个标签页。",
                "打开标签3",
                "切換到第三個分頁",
                "Chuyển sang tab số ba.",
                "Mở tab 3.",
            ],
        ),
        (
            "Go to tab 1.",
            &[
                "Va au premier onglet.",
                "Onglet un.",
                "Geh zum ersten Tab.",
                "Tab eins.",
                "Vai alla prima scheda.",
                "Scheda uno.",
                "Vai para a primeira aba.",
                "Aba um.",
                "Ga naar het eerste tabblad.",
                "Tabblad één.",
                "Idź do pierwszej karty.",
                "Karta jeden.",
                "Πήγαινε στην πρώτη καρτέλα.",
                "Καρτέλα ένα.",
                "انتقل إلى علامة التبويب الأولى.",
                "最初のタブに行って。",
                "첫 번째 탭으로 가 줘.",
                "切换到第一个标签页。",
                "Chuyển sang tab đầu tiên.",
            ],
        ),
        (
            "The last tab.",
            &[
                "Va au dernier onglet.",
                "Dernier onglet.",
                "Geh zum letzten Tab.",
                "Vai all’ultima scheda.",
                "Vai para a última aba.",
                "Ga naar het laatste tabblad.",
                "Przejdź do ostatniej karty.",
                "Τελευταία καρτέλα.",
                "انتقل إلى علامة التبويب الأخيرة.",
                "最後のタブに行って。",
                "마지막 탭으로 가 줘.",
                "跳到最后一个标签页。",
                "Chuyển sang tab cuối.",
            ],
        ),
    ];
    for situation in [LIVE, IN_THE_TERMINAL] {
        assert_the_same(&situation, table);
    }
}

#[test]
fn in_a_terminal_a_number_is_enough_in_every_language() {
    let table: &[(&str, &[&str])] = &[
        (
            "Go to number 3.",
            &[
                "Va à la trois.",
                "Va à la troisième.",
                "Geh zur drei.",
                "Geh auf die drei.",
                "Geh zum dritten.",
                "Vai alla tre.",
                "Vai alla terza.",
                "Vai para a três.",
                "Vai para a terceira.",
                "Ga naar drie.",
                "Ga naar de derde.",
                "Idź do trójki.",
                "Idź do trzeciej.",
                "Πήγαινε στο τρία.",
                "Πήγαινε στην τρίτη.",
                "انتقل إلى الثالثة",
                "اذهب إلى رقم ثلاثة",
                "3番に行って。",
                "3번으로 가 줘.",
                "세 번째로 가 줘.",
                "跳到第三个。",
                "去三号",
                "Chuyển sang số ba.",
            ],
        ),
        (
            "Go to the last one.",
            &[
                "Va au dernier.",
                "Geh zum letzten.",
                "Vai all’ultima.",
                "Vai para a última.",
                "Ga naar de laatste.",
                "Idź do ostatniej.",
                "Πήγαινε στην τελευταία.",
                "انتقل إلى الأخيرة",
                "最後のに行って",
                "마지막 걸로 가 줘.",
                "跳到最后一个。",
                "Chuyển sang cái cuối cùng.",
            ],
        ),
    ];
    assert_the_same(&IN_THE_TERMINAL, table);
    // Elsewhere it may be one of a list.
    for (_, texts) in table {
        assert_for_the_model(LIVE, texts);
    }
}

#[test]
fn a_number_alone_is_a_tab_of_the_terminal_in_every_language() {
    let alone: &[&str] = &[
        "Trois.",
        "Numéro trois.",
        "Drei.",
        "Okay, drei.",
        "Nummer drei.",
        "Numero tre.",
        "Três.",
        "Drie.",
        "Trzy.",
        "Τρία.",
        "ثلاثة",
        "٣",
        "3番",
        "3번.",
        "Số ba.",
    ];
    assert_the_same(&LIVE, &[("Three.", alone)]);
    for text in alone {
        assert_eq!(tab_alone(text, None), Some(3), "{text}");
    }
    let off = Situation { numbers: false, ..LIVE };
    assert_for_the_model(off, alone);
}

#[test]
fn a_number_that_may_say_something_else_is_no_tab() {
    let said = [
        // An article, a new one, "you are", a father, this one, what somebody at work goes by.
        "Un…",
        "Neuf.",
        "Sei.",
        "Due.",
        "Um…",
        "Vai para uma…",
        "Een…",
        "Ga naar een…",
        "Jeden.",
        "Ένα…",
        "واحد",
        "Ba.",
        "Tiên.",
        "이.",
        "이번.",
        "사번.",
        "に",
        "三",
        "九",
        // An hour or a day.
        "三号",
        "À trois heures.",
        "Va à la une.",
        "Um drei.",
        "Stell auf drei.",
        "Alle tre.",
        "Vai alle tre.",
        "Às três.",
        "Passa para as três.",
        "Om drie uur.",
        "Idź na trzecią.",
        "O trzeciej.",
        "Στις τρεις.",
        "Πήγαινε στις τρεις.",
        "الساعة الثالثة",
        "3時に行って",
        "세 시.",
        "去三点",
        "Thứ ba.",
        // How many, how often, or who won.
        "Trois onglets.",
        "Encore trois.",
        "Drei Tabs.",
        "Drei Tabs weiter.",
        "Noch drei.",
        "Dritter!",
        "Tre schede.",
        "Três abas.",
        "Mais duas.",
        "Drie tabbladen.",
        "Nog drie.",
        "Trzy karty.",
        "Piątka!",
        "Τρεις καρτέλες.",
        "ثلاث علامات تبويب",
        "3つ",
        "세 번",
        "再来三次",
        "Ba tab.",
        // One of something else.
        "Va à trois rues d’ici.",
        "Va au dernier moment.",
        "Reviens dans 5.",
        "Geh in den dritten Stock.",
        "L’ultima.",
        "De laatste.",
        "最後",
        "第三个",
        // Something is said of it, or done to it.
        "Tab drei ist kaputt.",
        "L’onglet trois est vide.",
        "Ferme l’onglet trois.",
        "Schließ Tab drei.",
        "Chiudi la scheda tre.",
        "Fecha a aba três.",
        "Sluit tabblad drie.",
        "Zamknij kartę trzy.",
        "Κλείσε την καρτέλα τρία.",
        "أغلق علامة التبويب الثالثة",
        "タブ3を閉じて。",
        "3번 탭 닫아 줘.",
        "关闭标签3",
        "Đóng tab ba.",
        // There are not that many.
        "Tab 41.",
        "Va à l’onglet 0.",
    ];
    assert_for_the_model(IN_THE_TERMINAL, &said);
    assert_for_the_model(LIVE, &said);
}

#[test]
fn right_after_an_order_a_word_is_enough() {
    let more: &[&str] = &[
        "Encore.",
        "Noch mal.",
        "Ancora.",
        "Mais uma vez.",
        "Nog een keer.",
        "Jeszcze raz.",
        "Κι άλλο.",
        "مرة أخرى",
        "もう一度",
        "한 번 더",
        "再来一次",
        "Lần nữa.",
    ];
    for line in ["scroll 640 400 down", "press volumeup"] {
        assert_the_same(&after(line), &[("Again.", more)]);
    }
    assert_for_the_model(LIVE, more);
    assert_the_same(
        &after("press volumeup"),
        &[
            (
                "Más alto.",
                &[
                    "Plus fort.",
                    "Più forte.",
                    "Mais alto.",
                    "Nog harder.",
                    "再大一点",
                    "To hơn nữa.",
                ],
            ),
            (
                "Un poco más bajo.",
                &["Un peu moins fort.", "Un po’ più piano.", "Λίγο πιο σιγά."],
            ),
        ],
    );
    let louder = ["Plus fort.", "Più forte.", "Mais alto.", "Nog harder.", "Πιο σιγά."];
    assert_for_the_model(LIVE, &louder);
    assert_for_the_model(after("scroll 640 400 down"), &louder);
}

/// The key is one for pause and play, so with nothing playing the music would begin.
#[test]
fn a_break_does_not_start_the_music() {
    let said = [
        "En pause.",
        "Auf Pause.",
        "In pausa.",
        "Op pauze.",
        "Pauze.",
        "Even pauze.",
        "Nu pauze.",
        "Teraz pauza.",
        "No, pauza.",
    ];
    assert_for_the_model(ASKED, &said);
    let music: &[&str] = &[
        "Mets en pause.",
        "Mets la musique en pause.",
        "Mach die Musik auf Pause.",
        "Metti in pausa.",
        "Pauzeer.",
        "Zet op pauze.",
        "Wstrzymaj muzykę.",
    ];
    assert_the_same(&ASKED, &[("Pause.", music)]);
}

/// They wonder why a video is silent.
#[test]
fn that_there_is_no_sound_does_not_take_it_away() {
    let said = [
        "Sem som.",
        "Bez dźwięku.",
        "Χωρίς ήχο.",
        "بدون صوت",
        "Pas de son.",
        "Kein Ton.",
        "Geen geluid.",
    ];
    assert_for_the_model(ASKED, &said);
}

/// Whoever wants it to be quiet says so, and music would begin.
#[test]
fn who_wants_dardo_to_pause_hears_no_music() {
    let said = ["Pause Dardo.", "Pausa Dardo.", "Mets en pause Dardo", "Pauzeer Dardo"];
    assert_for_the_model(ASKED, &said);
    let called: &[&str] = &[
        "Pausa, Dardo.",
        "Dardo, pausa.",
        "Mets en pause, Dardo.",
        "一時停止、Dardo",
    ];
    assert_the_same(&ASKED, &[("Pause the music.", called)]);
}

/// "Baisse le son." "Mais… pas trop." In Portuguese it is "more".
#[test]
fn a_but_is_not_more_of_it() {
    for line in ["scroll 640 400 down", "press volumedown", "press volumeup"] {
        assert_for_the_model(after(line), &["Mais…", "Mais.", "Mais euh"]);
    }
}

/// In some languages it is one word for a card of Dardo and for a tab. With a card in front they mean that one.
#[test]
fn a_card_in_front_is_closed_and_not_the_tab_behind_it() {
    let close: &[&str] = &[
        "Chiudi la scheda.",
        "Chiudi questa scheda.",
        "Zamknij kartę.",
        "Zamknij tę kartę.",
        "Đóng thẻ.",
        "Đóng thẻ này.",
    ];
    let with_a_card = Situation {
        last: Some(Last::stays(LIVE.now - 99.0)),
        ..LIVE
    };
    assert_the_same(&with_a_card, &[("Close it.", close)]);
    assert_the_same(&LIVE, &[("Close this tab.", close)]);
}

/// What is closed or sent is gone, so only the plainest words do it.
#[test]
fn what_loses_something_is_said_in_the_plainest_words() {
    let close: &[&str] = &[
        "Ferme cet onglet.",
        "Ferme l’onglet.",
        "Schließ den Tab.",
        "Mach diesen Tab zu.",
        "Chiudi questa scheda.",
        "Fecha a aba.",
        "Feche esta guia.",
        "Sluit dit tabblad.",
        "Zamknij tę kartę.",
        "Κλείσε αυτή την καρτέλα.",
        "أغلق علامة التبويب هذه.",
        "このタブを閉じて。",
        "이 탭 닫아 줘.",
        "关闭这个标签页。",
        "關閉分頁",
        "Đóng tab này.",
    ];
    assert_the_same(&LIVE, &[("Close this tab.", close)]);
    let in_notes = Situation {
        app: Some("Notes"),
        ..ASKED
    };
    assert_for_the_model(in_notes, close);
    let send_it: &[&str] = &[
        "Envoie.",
        "Ok, envoie ça.",
        "Envoie-le maintenant.",
        "Schick es.",
        "Schick es ab.",
        "Schick das bitte los.",
        "Und jetzt abschicken.",
        "Invialo.",
        "Envia isso.",
        "Verstuur.",
        "Wyślij ją.",
        "Στείλε το τώρα.",
        "أرسلها.",
        "送信して。",
        "これ送って。",
        "보내 줘.",
        "发送",
        "把它發出去。",
        "Gửi đi.",
        "Gửi cái này đi.",
    ];
    for line in ["type \"Hola\"", "press cmd+v"] {
        for text in send_it {
            let sent = recognize(text, &after(line));
            assert!(matches!(sent, Some(Intent::Send { .. })), "{text}");
        }
    }
    assert_for_the_model(LIVE, send_it);
    assert_for_the_model(after("press cmd+c"), send_it);
    // They say something else, or no.
    let other = [
        "Ferme tous les onglets.",
        "Ferme l’onglet de la banque.",
        "Ne ferme pas l’onglet.",
        "Ferme la fenêtre.",
        "Schließ alle Tabs.",
        "Schließ das Fenster.",
        "Chiudi la finestra.",
        "Chiudi il pannello.",
        "Fecha a janela.",
        "Sluit het venster.",
        "Zamknij okno.",
        "Κλείσε το παράθυρο.",
        "أغلق النافذة.",
        "ウインドウを閉じて。",
        "창 닫아 줘.",
        "关闭窗口",
        "Đóng cửa sổ.",
        "N’envoie pas.",
        "Envoie-le à Anna.",
        "Schick es nicht.",
        "Schick es morgen ab.",
        "Non inviarlo.",
        "Nie wysyłaj.",
        "送信しないで。",
        "보내지 마.",
        "别发送",
        "Đừng gửi.",
    ];
    assert_for_the_model(ASKED, &other);
    assert_for_the_model(after("type \"Hola\""), &other);
}

/// Nobody gets a message back. "Send me that" is said to somebody else, and where the thing is still to be named the
/// order is not over: in many languages "it" and "that" are the words for "the".
#[test]
fn what_is_for_them_or_not_named_yet_is_not_sent() {
    let said = [
        "Schick mir das.",
        "Bitte schick mir das.",
        "Schick es mir.",
        "Schick mir das mal ab.",
        "Wyślij mi to.",
        "Wyślij mi ją.",
        "Manda isso pra mim.",
        "Manda pra mim.",
        "Envie isto para mim, por favor.",
        "这个给我发送",
        "给我发送这个。",
        "Gửi cho tôi.",
        "Gửi cho mình cái này.",
        "Schick das…",
        "Schick den…",
        "Schick die",
        "Sende das…",
        "Und schick das…",
        "Stuur de…",
        "Stuur het…",
        "Verstuur het…",
        "Verstuur dit",
        "Stuur haar…",
        "Envoie le…",
        "Envoie la",
        "Et maintenant envoie le…",
        "Invia questo…",
        "Invia questa",
        "Envia o…",
        "Envia a…",
        "Wyślij to…",
        "Wyślij tę",
        "Στείλε το…",
        "Στείλε αυτό",
        "أرسل هذا",
        "发送这个",
        // In Spanish these begin with whom it is for.
        "Envía a…",
        "Manda a…",
        "Mandar a…",
    ];
    for line in ["type \"hello\"", "press cmd+v"] {
        assert_for_the_model(after(line), &said);
    }
    // To anything else, "for me" adds nothing.
    let others = [
        ("Quieter.", &["Mach mir das leiser.", "Ścisz mi to."][..]),
        (
            "Take a screenshot.",
            &["Mach mir mal einen Screenshot.", "给我截个图", "Chụp màn hình cho tôi."],
        ),
        (
            "New tab.",
            &["Öffne mir einen neuen Tab.", "Abre uma nova aba para mim."],
        ),
    ];
    assert_the_same(&LIVE, &others);
}

/// They think of the word for the thing, and what is in the clipboard would be lost by then.
#[test]
fn nothing_is_copied_or_pasted_before_it_is_named() {
    let said = [
        "Kopier den…",
        "Kopiere die…",
        "Kopier diesen",
        "Kopieer de…",
        "Kopieer deze",
        "Copie le…",
        "Copia questa…",
        "Kopiuj tę…",
        "Αντίγραψε το…",
        "Colle le…",
        "Plak de…",
        "Wklej ten",
        "Επικόλλησε το…",
    ];
    assert_for_the_model(ASKED, &said);
    let whole = [
        (
            "Copy this.",
            &[
                "Kopier das.",
                "Kopiere es.",
                "Kopieer dit.",
                "Copie ça.",
                "Copia questo.",
                "Kopiuj to.",
            ][..],
        ),
        (
            "Paste.",
            &["Das einfügen.", "Plak dit.", "Colle ça.", "Colle-le ici.", "Wklej to."],
        ),
        ("Copy the screen.", &["Kopier den Bildschirm.", "Copie l’écran."]),
    ];
    assert_the_same(&ASKED, &whole);
}

/// "I'm closing the tab, OK?" is for whoever sits beside them.
#[test]
fn what_they_are_doing_themselves_is_no_order() {
    let said = [
        "タブ閉じるね。",
        "タブ閉じてる",
        "タブを閉じてるね",
        "戻るね。",
        "ページ更新するね。",
        "コピーしてる",
        "コピーするね",
        "ミュートしてる",
        "今送るね。",
        "今送信する",
        "Slackを開くね",
        "Slack開いてる",
        "탭 닫아요.",
        "지금 보내요.",
        "복사해요.",
        "뒤로 가요.",
        "슬랙 열어요.",
    ];
    assert_for_the_model(ASKED, &said);
    assert_for_the_model(after("type \"hello\""), &said);
    let asked = [
        (
            "Close the tab.",
            &[
                "タブ閉じてね。",
                "タブを閉じて下さいね。",
                "タブを閉じる",
                "탭 닫아 줘요.",
                "탭 닫아 주세요.",
            ][..],
        ),
        ("Go back.", &["戻ってね。", "戻る", "뒤로 가 줘."]),
    ];
    assert_the_same(&ASKED, &asked);
}

/// In French "it is done" and "do it" differ in the mark on the last letter. The ear writes it.
#[test]
fn what_is_done_already_is_no_order() {
    let said = [
        "Collé !",
        "Copié !",
        "Copiée.",
        "Rechargé.",
        "Fermé l’onglet.",
        "Coupé le son.",
        "Baissé le volume.",
        "Envoyé !",
        // In Spanish it was they who did it.
        "Copié.",
    ];
    assert_for_the_model(ASKED, &said);
    assert_for_the_model(after("type \"hello\""), &said);
    // Other words end in that letter, too, and not everybody writes the mark.
    let others = [
        ("Copy.", &["Copie !", "Copier"][..]),
        ("Paste.", &["Colle !", "Coller"]),
        (
            "Turn up the brightness.",
            &["Augmente la luminosité.", "augmente la luminosite"],
        ),
        ("Press enter.", &["Appuie sur entrée.", "appuie sur entree"]),
        (
            "Scroll to the bottom.",
            &["Rola até o fim da página.", "rola ate o fim"],
        ),
    ];
    assert_the_same(&ASKED, &others);
}

/// Whoever talks to others says it, too, and where one word is the whole order nothing tells who it is for. "Okay, back."
/// was no order near an open microphone before.
#[test]
fn one_word_behind_an_okay_is_for_somebody_else() {
    let said = [
        "Okay, zurück.",
        "Dann zurück.",
        "Ok, terug.",
        "E indietro.",
        "Ok, wstecz.",
        "Bom, voltar.",
        "Ok, vernieuw.",
        "Okay, recharge.",
        "Ok, odśwież.",
        "Okay, weiter.",
        "じゃあ、戻って。",
        "那返回",
    ];
    for last in [LIVE.last, after("scroll 640 400 down").last] {
        assert_for_the_model(Situation { last, ..LIVE }, &said);
    }
    // Where nobody else hears it, it is for Dardo, and so it is with its name or in more words.
    let asked = [
        (
            "Go back.",
            &["Okay, zurück.", "Dann zurück.", "Ok, terug.", "Ok, wstecz.", "那返回"][..],
        ),
        (
            "Reload the page.",
            &["Okay, recharge.", "Ok, vernieuw.", "Ok, odśwież."],
        ),
    ];
    assert_the_same(&ASKED, &asked);
    let named = [
        (
            "Go back.",
            &["Dardo, zurück.", "Okay, Dardo, zurück.", "Okay, geh zurück.", "Zurück."][..],
        ),
        ("Reload the page.", &["Ok, Dardo, recharge.", "Ok, recharge la page."]),
    ];
    assert_the_same(&LIVE, &named);
    // A text that waits may be sent so.
    let sent = recognize("Ok, inviala.", &after("type \"hello\""));
    assert_eq!(sent, Some(Intent::Send { may_go_on: false }));
}

/// What more may follow waits for the end of the sentence, in ultra fast, too.
#[test]
fn what_may_go_on_is_not_sent_at_the_first_pause() {
    for (text, may_go_on) in [
        ("Envoie.", true),
        ("Envoie ça.", true),
        ("Envoie ça maintenant.", false),
        ("Abschicken.", true),
        ("Schick es ab.", false),
        ("Inviala.", false),
        ("Envia isso.", true),
        ("Envia isso agora.", false),
        ("Verstuur.", true),
        ("أرسله", false),
        ("これ送って。", false),
        ("이거 보내 줘.", false),
        ("发送", true),
        ("发出去", false),
        ("Gửi cái này.", true),
        ("Gửi nó ngay.", false),
    ] {
        let sent = recognize(text, &after("type \"hello\""));
        assert_eq!(sent, Some(Intent::Send { may_go_on }), "{text}");
    }
}

#[test]
fn an_app_opens_by_its_name_in_every_language() {
    let table: &[(&str, &[&str])] = &[
        (
            "Open Slack.",
            &[
                "Ouvre Slack.",
                "Ouvre-moi Slack, s’il te plaît.",
                "Lance Slack.",
                "Ouvre l’application Slack.",
                "Öffne Slack.",
                "Mach bitte mal Slack auf.",
                "Slack öffnen",
                "Öffne die Slack-App.",
                "Apri Slack.",
                "Avvia l’app Slack, per favore.",
                "Abre o Slack.",
                "Abra o aplicativo Slack, por favor.",
                "Open de app Slack.",
                "Slack openen",
                "Otwórz Slack.",
                "Uruchom aplikację Slack.",
                "Άνοιξε το Slack.",
                "Άνοιξε την εφαρμογή Slack, παρακαλώ.",
                "افتح Slack",
                "افتح تطبيق Slack من فضلك",
                "Slackを開いて。",
                "Slackのアプリを起動してください。",
                "Slack 열어 줘.",
                "Slack 앱 좀 열어 주세요.",
                "打开Slack。",
                "请帮我把Slack打开",
                "開啟 Slack 應用程式",
                "Mở Slack.",
                "Mở ứng dụng Slack giúp tôi.",
            ],
        ),
        ("Open メモ.", &["メモを開いて。", "あの、メモアプリを開いてください。"]),
        ("Open 메모.", &["메모 열어 줘.", "음, 메모를 열어 줘."]),
        ("Open 备忘录.", &["打开备忘录。", "打开一下备忘录吧"]),
        ("Open الملاحظات.", &["افتح الملاحظات"]),
        ("Open Σημειώσεις.", &["Άνοιξε τις Σημειώσεις."]),
        ("Open Ghi chú.", &["Mở Ghi chú.", "Mở ứng dụng Ghi chú."]),
        (
            "Open Réglages Système.",
            &["Ouvre Réglages Système.", "Ouvre les Réglages Système."],
        ),
        (
            "Open Final Cut Pro.",
            &["Final Cut Proを開いて。", "Öffne Final Cut Pro."],
        ),
        ("Open example.com.", &["Ouvre example.com.", "Öffne example.com."]),
        ("Open Dardo.", &["Ouvre Dardo.", "Öffne Dardo.", "Mở Dardo."]),
        (
            "Open the App Store.",
            &[
                "Ouvre l’App Store.",
                "Öffne den App Store.",
                "App Store öffnen",
                "Apri l’App Store.",
                "Open de App Store.",
                "Mở App Store.",
            ],
        ),
    ];
    assert_the_same(&LIVE, table);
    assert_the_same(&ASKED, table);
    let asks = [
        "Kannst du bitte Slack öffnen?",
        "Tu peux ouvrir Slack ?",
        "Slack 열어 줄래?",
        "Mi puoi aprire Slack?",
    ];
    assert_the_same(&ASKED, &[("Can you open Slack?", &asks)]);
    assert_for_the_model(LIVE, &asks);
}

/// The computer knows Safari by no other name, and the ears write it in the letters of the language.
#[test]
fn an_app_is_known_in_the_letters_of_their_language() {
    let opens: &[(&str, &[&str])] = &[
        (
            "Open Safari.",
            &[
                "サファリを開いて。",
                "사파리를 열어 줘.",
                "Άνοιξε το σαφάρι.",
                "افتح سافاري",
            ],
        ),
        (
            "Open Slack.",
            &[
                "スラックのアプリを開いて。",
                "슬랙 앱 좀 열어 주세요.",
                "افتح تطبيق سلاك من فضلك",
            ],
        ),
        (
            "Open Zoom.",
            &["ズームを開いて。", "줌 열어 줘.", "Άνοιξε το Ζουμ.", "افتح زوم"],
        ),
        ("Open サファリパーク.", &["サファリパークを開いて。"]),
    ];
    assert_the_same(&LIVE, opens);
    assert_the_same(&ASKED, opens);
    let apps = [String::from("Slack")];
    let there = Situation { apps: &apps, ..LIVE };
    let goes = [
        "スラックに切り替えて。",
        "슬랙으로 가 줘.",
        "Πήγαινε στο σλακ.",
        "انتقل إلى سلك",
    ];
    assert_the_same(&there, &[("Go to Slack.", &goes)]);
}

#[test]
fn who_goes_to_a_name_goes_to_what_is_there() {
    let (open, apps) = ([String::from("Facturation 2026")], [String::from("Slack")]);
    let there = Situation {
        open: &open,
        apps: &apps,
        ..LIVE
    };
    let table: &[(&str, &[&str])] = &[
        (
            "Go to Slack.",
            &[
                "Va sur Slack.",
                "Wechsle zu Slack.",
                "Vai su Slack.",
                "Vai para o Slack.",
                "Ga naar Slack.",
                "Przełącz na Slack.",
                "Πήγαινε στο Slack.",
                "انتقل إلى Slack",
                "Slackに切り替えて。",
                "Slack으로 가 줘.",
                "切换到Slack",
                "Chuyển sang Slack.",
            ],
        ),
        (
            "Go to Facturation.",
            &["Va sur Facturation.", "Geh zu Facturation.", "Vai a Facturation."],
        ),
        (
            "Go to the Facturation tab.",
            &[
                "Passe à l’onglet Facturation.",
                "Geh zum Tab Facturation.",
                "Vai alla scheda Facturation.",
                "Vai para a aba Facturation.",
                "Ga naar het tabblad Facturation.",
                "Przejdź do karty Facturation.",
                "Πήγαινε στην καρτέλα Facturation.",
                "انتقل إلى علامة التبويب Facturation",
                "Facturationのタブに切り替えて。",
                "Facturation 탭으로 가 줘.",
                "切换到Facturation标签页",
                "Chuyển sang tab Facturation.",
            ],
        ),
    ];
    assert_the_same(&there, table);
    let nowhere = [
        "Va sur Notion.",
        "Geh in die Küche.",
        "Notionに切り替えて。",
        "切换到Notion",
    ];
    assert_for_the_model(there, &nowhere);
}

/// Whoever thinks of the rest of the name stops there, and the ear hears "de" for "deux".
#[test]
fn a_name_is_more_than_a_small_word() {
    let open = [
        "Banque de France",
        "Lista di Ana",
        "Dicas do banco",
        "Dag van de zee",
        "Αγορά του σπιτιού",
        "Lịch của tôi",
        "我的 日历",
        "이번 주 일정",
    ];
    let open = open.map(String::from);
    let there = Situation { open: &open, ..LIVE };
    let unfinished = [
        "Va à l’onglet de",
        "Vai alla scheda di",
        "Vai para a aba do",
        "Ga naar het tabblad van",
        "Przejdź do karty od",
        "Πήγαινε στην καρτέλα του",
        "Chuyển sang tab của",
        "切换到标签的",
        "이번 탭으로 가 줘.",
    ];
    assert_for_the_model(there.clone(), &unfinished);
    let whole = ["Va à l’onglet Banque de France.", "이번 주 일정 탭으로 가 줘."];
    for (text, name) in whole.into_iter().zip([&open[0], &open[7]]) {
        let order = recognize(text, &there);
        assert_eq!(order, recognize(&format!("Go to the {name} tab."), &there), "{text}");
        assert!(order.is_some(), "{text}");
    }
}

/// "Mach das Licht an", and all that names no app.
#[test]
fn what_is_no_app_does_not_open() {
    let other = [
        "Ouvre la porte.",
        "Ouvre-le.",
        "Ouvre Notes et écris bonjour.",
        "Lance la musique.",
        "Mach das Fenster auf.",
        "Mach mal auf.",
        "Öffne Notizen und schreib hallo.",
        "Öffne eine Datei.",
        "Datei öffnen",
        "Slack neu starten.",
        "Apri la finestra.",
        "Apri Note e scrivi ciao.",
        "Abre o Slack e escreve olá.",
        "Otwórz drzwi.",
        "Otwórz to.",
        "Άνοιξε το παράθυρο.",
        "افتح الباب",
        "افتح هذا",
        "これを開いて。",
        "ドアを開けて。",
        "Slackを再起動して。",
        "ゴミ箱に移動",
        "문 열어 줘.",
        "이거 열어 줘.",
        "打开灯",
        "打开这个",
        "Mở cửa.",
        "Mở nhạc.",
        // As in English: the preview of what is in front, most often.
        "Öffne die Vorschau.",
        "Ouvre l’aperçu.",
    ];
    assert_for_the_model(LIVE, &other);
    assert_for_the_model(ASKED, &other);
}

/// "Mach Bluetooth an" is nearly "mach Slack auf", and some words mean both.
#[test]
fn a_button_and_a_switch_go_by_what_is_on_the_screen() {
    let said = [
        "Active le Bluetooth.",
        "Clique sur Enregistrer.",
        "Mach Bluetooth an.",
        "Schalte bitte das Bluetooth ein.",
        "Klick auf Speichern.",
        "Accendi il Bluetooth.",
        "Premi Salva.",
        "Liga o Bluetooth.",
        "Clica em Salvar.",
        "Zet Bluetooth aan.",
        "Klik op Opslaan.",
        "Włącz Bluetooth.",
        "Kliknij Zapisz.",
        "Άναψε το Bluetooth.",
        "Πάτα Αποθήκευση.",
        "شغل البلوتوث.",
        "اضغط على حفظ",
        "Bluetoothをオンにして。",
        "保存を押して。",
        "블루투스 켜줘.",
        "저장 눌러줘.",
        "开启蓝牙。",
        "点击保存。",
        "Bật Bluetooth lên.",
        "Bấm Lưu.",
    ];
    assert_for_the_model(ASKED, &said);
    for text in said {
        assert!(by_name(text, false).is_some(), "{text}");
    }
}

/// All that English asks of the app in front counts for them, too.
#[test]
fn an_order_counts_where_it_does_in_english() {
    let new_tab = [
        "Neuer Tab.",
        "Abre uma nova aba.",
        "Open een nieuw tabblad.",
        "新しいタブ",
    ];
    let in_mail = Situation {
        app: Some("Mail"),
        ..ASKED
    };
    assert_for_the_model(in_mail, &new_tab);
    let sound = ["Lauter.", "Coupe le son.", "次の曲"];
    for platform in [Platform::Linux, Platform::Windows] {
        assert_for_the_model(Situation { platform, ..ASKED }, &sound);
    }
    // "Nach unten" alone may be about anything where there is nothing to read.
    let in_a_chat = Situation {
        app: Some("Slack"),
        ..LIVE
    };
    assert_eq!(
        recognize("Nach unten.", &in_a_chat),
        recognize("Hacia abajo.", &in_a_chat)
    );
    assert_the_same(
        &LIVE,
        &[(
            "Hacia abajo.",
            &["Nach unten.", "Vers le bas.", "Naar beneden.", "W dół."],
        )],
    );
}

#[test]
fn a_sentence_that_goes_on_is_for_the_model() {
    let talk = [
        "Défile vers le bas et ouvre le premier lien.",
        "La chanson suivante est la meilleure.",
        "Der nächste Tab ist kaputt.",
        "Das war gestern viel lauter.",
        "La prossima canzone è la mia preferita.",
        "A próxima música é minha.",
        "Het volgende nummer is mooi.",
        "Następna piosenka jest ładna.",
        "Το επόμενο τραγούδι είναι ωραίο.",
        "الأغنية التالية جميلة.",
        "次の曲は何ですか？",
        "다음 곡은 뭐야?",
        "下一首歌是什么？",
        "Bài tiếp theo là gì?",
        "Schreib „lauter“ in die Notiz.",
        "« Copier »",
        // They stop, answer or thank.
        "Annule.",
        "Abbrechen.",
        "Basta.",
        "Não.",
        "Proszę.",
        "やめて。",
        "그만해 줘.",
        "谢谢。",
        // They may mean something else.
        "Retour.",
        "Vorwärts.",
        "Harder.",
        "Cofnij.",
        "تكبير",
        "取消",
        "Quay lại.",
    ];
    assert_for_the_model(LIVE, &talk);
    assert_for_the_model(ASKED, &talk);
}

/// A shortcut goes before an order that they can say in another way, as long as it was there first.
#[test]
fn a_shortcut_that_somebody_has_stays_theirs() {
    let own = [SpokenShortcut {
        says: "copie".into(),
        means: "ouvre Notes".into(),
    }];
    assert_eq!(meaning("Copie.", &own).as_deref(), Some("ouvre Notes"));
    // In the two languages that had orders before, it was none then either.
    let own = [SpokenShortcut {
        says: "pausa".into(),
        means: "abre Notas".into(),
    }];
    assert_eq!(meaning("Pausa.", &own), None);
    assert!(matches!(recognize("Pausa.", &LIVE), Some(Intent::Press(_))));
}

/// Nobody has to keep free what only others say.
#[test]
fn a_new_shortcut_may_be_an_order_in_a_language_that_is_not_theirs() {
    for (says, language) in [
        ("monte", Language::French),
        ("encore", Language::French),
        ("recharge", Language::French),
        ("copie", Language::French),
        ("colar", Language::Portuguese),
        ("lauter", Language::German),
        ("次のタブ", Language::Japanese),
    ] {
        assert!(is_taken(says, Tongue::chosen(language.code(), &[])), "{says}");
        for tongue in [
            Tongue::UNKNOWN,
            Tongue::ENGLISH,
            Tongue::SPANISH,
            Tongue::ONLY_SPANISH,
            Tongue::chosen("el", &[]),
        ] {
            assert!(!is_taken(says, tongue), "{says}, for {tongue:?}");
        }
    }
    for says in ["courrier", "Mittagspause", "mais"] {
        assert!(!is_taken(says, Tongue::chosen("fr", &[])), "{says}");
    }
    // These two are heard whatever the computer is in, and so is what stops.
    for says in ["scroll down", "baja", "stop", "arrête"] {
        assert!(is_taken(says, Tongue::chosen("fr", &[])), "{says}");
        assert!(is_taken(says, Tongue::SPANISH), "{says}");
    }
}

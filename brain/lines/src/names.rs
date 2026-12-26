//! What is written on the buttons of nearly every app, in its menus and beside its switches, in the languages that
//! Dardo hears. Data only: `buttons.rs` says what it is for.
//!
//! One meaning is a row, with a word for each language, or a few with `|` between them. Nearly all of them are the
//! words of the Mac itself. Behind those stand the ones of Windows and of the web, where they say it in another way.
//!
//! A word that means one thing in one language and another in the next is in no row: "Apagar" deletes in Portuguese and
//! turns off in Spanish. Nor is one that also does more than its row says: "Transférer" forwards a mail, and money. A
//! button of that name is still found by who says just that.

use dardo_text::Language;

use crate::buttons::Does::{self, Agrees, Confirms, Deletes, Leaves, Nothing, Orders, Pays, Quits, Sends, SignsIn};

/// How many languages there are.
const LANGUAGES: usize = Language::ALL.len();

pub(crate) struct Row {
    pub does: Does,
    /// In the order of `Language`. Empty: the word that they have for it is left out.
    pub words: [&'static str; LANGUAGES],
}

const fn row(does: Does, words: [&'static str; LANGUAGES]) -> Row {
    Row { does, words }
}

// English, Spanish, French, German, Italian, Portuguese, Dutch,
// Polish, Greek, Arabic, Japanese, Korean, Chinese (of the mainland, then of Taiwan), Vietnamese.
#[rustfmt::skip]
pub(crate) const NAMES: &[Row] = &[
    // What a dialog asks.
    row(Agrees, [
        "OK|Okay", "Aceptar|OK|Vale", "OK", "OK", "OK", "OK", "OK",
        "OK", "ΟΚ|OK", "موافق|حسنًا", "OK", "확인", "好|好的|确定|確定", "OK",
    ]),
    row(Nothing, [
        "Cancel", "Cancelar", "Annuler", "Abbrechen", "Annulla", "Cancelar", "Annuleer|Annuleren",
        "Anuluj", "Ακύρωση|Άκυρο", "إلغاء", "キャンセル", "취소", "取消", "Hủy",
    ]),
    row(Agrees, [
        "Yes", "Sí", "Oui", "Ja", "Sì", "Sim", "Ja",
        "Tak", "Ναι", "نعم", "はい", "예|네", "是", "Có",
    ]),
    row(Nothing, [
        "No", "No", "Non", "Nein", "No", "Não", "Nee",
        "Nie", "Όχι", "لا", "いいえ", "아니요|아니오", "否", "Không",
    ]),
    row(Agrees, [
        "Accept|I Accept|Agree|I Agree", "Aceptar|Acepto|Estoy de acuerdo", "Accepter|J’accepte",
        "Annehmen|Akzeptieren|Zustimmen", "Accetta|Accetto", "Aceitar|Aceito|Concordar|Concordo",
        "Accepteer|Accepteren|Akkoord",
        "Przyjmij|Akceptuj|Akceptuję|Zaakceptuj", "Αποδοχή|Αποδέχομαι", "قبول|موافقة|أوافق",
        "同意する|同意|承認|受け入れる", "동의|동의함|수락", "接受|同意", "Chấp nhận|Đồng ý",
    ]),
    row(Nothing, [
        "Decline|Reject|Deny|Disagree", "Rechazar|Denegar|No acepto", "Refuser|Rejeter", "Ablehnen|Verweigern",
        "Rifiuta|Non accetto", "Recusar|Rejeitar|Negar", "Weiger|Weigeren|Afwijzen|Niet akkoord",
        "Odrzuć|Odmów|Nie akceptuję", "Απόρριψη|Άρνηση", "رفض", "拒否|拒否する|辞退|同意しない", "거절|거부",
        "拒绝|拒絕", "Từ chối",
    ]),
    row(Nothing, [
        "Accept All|Allow All|Accept All Cookies", "Aceptar todo|Aceptar todas|Aceptar todas las cookies|Permitir todas",
        "Tout accepter|Accepter tout|Tout autoriser", "Alle akzeptieren|Alles akzeptieren|Alle annehmen|Alle erlauben",
        "Accetta tutto|Accetta tutti|Accetta tutti i cookie", "Aceitar tudo|Aceitar todos|Aceitar todos os cookies",
        "Alles accepteren|Accepteer alles|Alle cookies accepteren",
        "Zaakceptuj wszystko|Zaakceptuj wszystkie|Akceptuj wszystkie", "Αποδοχή όλων", "قبول الكل",
        "すべて受け入れる|すべて同意する|すべて許可", "모두 수락|모두 동의|모두 허용", "全部接受|接受全部|接受所有",
        "Chấp nhận tất cả",
    ]),
    row(Nothing, [
        "Reject All|Decline All", "Rechazar todo|Rechazar todas|Rechazar todas las cookies",
        "Tout refuser|Refuser tout", "Alle ablehnen|Alles ablehnen", "Rifiuta tutto|Rifiuta tutti",
        "Rejeitar tudo|Rejeitar todos|Recusar tudo", "Alles weigeren|Alles afwijzen",
        "Odrzuć wszystko|Odrzuć wszystkie", "Απόρριψη όλων", "رفض الكل", "すべて拒否|すべて拒否する",
        "모두 거부|모두 거절", "全部拒绝|拒绝全部|拒绝所有|全部拒絕", "Từ chối tất cả",
    ]),
    row(Nothing, [
        "Allow", "Permitir", "Autoriser", "Erlauben|Zulassen", "Consenti|Permetti", "Permitir|Autorizar",
        "Sta toe|Toestaan",
        "Pozwól|Pozwalaj|Zezwól|Zezwalaj", "Να επιτρέπεται|Να επιτραπεί", "السماح", "許可|許可する", "허용",
        "允许|允許", "Cho phép",
    ]),
    row(Nothing, [
        "Don’t Allow", "No permitir", "Ne pas autoriser", "Nicht erlauben|Nicht zulassen",
        "Non consentire|Non permettere", "Não permitir", "Sta niet toe|Niet toestaan",
        "Nie pozwalaj|Nie pozwól|Nie zezwalaj", "Να μην επιτρέπεται|Να μην επιτραπεί", "عدم السماح", "許可しない",
        "허용 안 함", "不允许|不允許", "Không cho phép",
    ]),
    // In Korean it is the word for OK.
    row(Confirms, [
        "Confirm", "Confirmar", "Confirmer|Valider", "Bestätigen", "Conferma", "Confirmar", "Bevestig|Bevestigen",
        "Potwierdź", "Επιβεβαίωση", "تأكيد", "確認", "", "确认|確認", "Xác nhận",
    ]),
    row(Nothing, [
        "Apply", "Aplicar", "Appliquer", "Anwenden|Übernehmen", "Applica", "Aplicar", "Pas toe|Toepassen",
        "Zastosuj", "Εφαρμογή", "تطبيق", "適用|適用する", "적용", "应用|應用|套用", "Áp dụng",
    ]),
    row(Nothing, [
        "Continue", "Continuar", "Continuer", "Fortfahren|Fortsetzen|Weiter", "Continua|Prosegui", "Continuar",
        "Ga door|Ga verder|Doorgaan",
        "Dalej|Kontynuuj", "Συνέχεια", "متابعة|استمرار", "続ける|続行", "계속|계속하기", "继续|繼續", "Tiếp tục",
    ]),
    row(Nothing, [
        "Next", "Siguiente", "Suivant", "Weiter", "Avanti", "Seguinte|Próximo|Próxima|Avançar", "Volgende",
        "Dalej|Następny|Następna|Następne", "Επόμενο|Επόμενη", "التالي", "次へ|次", "다음",
        "下一步|下一个|下一個", "Tiếp|Tiếp theo",
    ]),
    row(Nothing, [
        "Back|Go Back", "Atrás|Volver", "Retour|Précédent", "Zurück", "Indietro", "Voltar", "Vorige|Terug",
        "Wróć|Wstecz", "Πίσω", "رجوع", "戻る", "뒤로", "返回|上一步", "Quay lại|Trở lại",
    ]),
    row(Nothing, [
        "Previous", "Anterior", "Précédent", "Zurück|Vorherige|Vorheriges", "Precedente", "Anterior", "Vorige",
        "Poprzedni|Poprzednia|Poprzednie", "Προηγούμενο|Προηγούμενη", "السابق", "前へ|前", "이전",
        "上一个|上一個", "Trước|Trước đó",
    ]),
    // In Spanish, French and Portuguese the Mac says OK. In Polish and in Japanese "finish" is the word for Quit.
    row(Agrees, [
        "Done|Finish", "Listo|Hecho|Finalizar|Terminar", "Terminé|Terminer", "Fertig|Fertigstellen|Fertig stellen",
        "Fine|Fatto|Termina", "Concluído|Concluir|Finalizar|Terminar|Pronto", "Gereed|Klaar|Voltooi|Voltooien",
        "Gotowe", "Τέλος|Ολοκλήρωση", "تم", "完了", "완료", "完成", "Xong|Hoàn tất",
    ]),
    row(Nothing, [
        "Skip", "Omitir|Saltar", "Ignorer|Passer", "Überspringen", "Salta", "Ignorar|Pular|Saltar",
        "Sla over|Overslaan",
        "Pomiń", "Παράλειψη", "تخطي|تخط", "スキップ", "건너뛰기", "跳过|跳過|略過", "Bỏ qua",
    ]),
    row(Nothing, [
        "Not Now|Later|Maybe Later|Remind Me Later", "Ahora no|Más tarde|Recordar más tarde",
        "Plus tard|Pas maintenant|Me le rappeler plus tard", "Später|Nicht jetzt|Jetzt nicht|Später erinnern",
        "Non ora|Non adesso|Più tardi|Ricordamelo più tardi", "Agora não|Mais tarde|Depois|Lembrar mais tarde",
        "Niet nu|Later|Vraag later opnieuw",
        "Nie teraz|Później|Przypomnij mi później", "Όχι τώρα|Αργότερα|Υπενθύμιση αργότερα",
        "ليس الآن|لاحقًا|تذكيري لاحقًا", "今はしない|あとで|後で|あとで通知", "지금 안 함|나중에|나중에 다시 알리기",
        "以后|稍后|稍后提醒我|稍後|稍後再說|稍後提醒", "Để sau|Nhắc tôi sau",
    ]),
    // In Arabic it is a word for OK.
    row(Nothing, [
        "Got It|I Understand", "Entendido", "J’ai compris|Compris|D’accord", "Alles klar|Verstanden", "Ho capito",
        "Entendi|Percebi", "Begrepen",
        "Rozumiem", "Κατάλαβα", "", "了解|わかりました", "알겠습니다", "知道了|我知道了|瞭解", "Đã hiểu",
    ]),
    row(Nothing, [
        "Try Again|Retry",
        "Reintentar|Volver a intentar|Inténtalo de nuevo|Inténtalo otra vez|Intentar de nuevo|Intentar otra vez|\
         Probar de nuevo|Probar otra vez",
        "Réessayer|Réessayez|Essayer à nouveau", "Erneut versuchen|Wiederholen|Nochmal versuchen|Noch einmal versuchen",
        "Riprova|Prova di nuovo", "Tentar novamente|Repetir|Voltar a tentar|Tentar de novo|Tente novamente",
        "Opnieuw|Probeer opnieuw|Opnieuw proberen",
        "Ponów|Spróbuj ponownie", "Νέα δοκιμή|Δοκιμάστε ξανά|Προσπαθήστε ξανά",
        "إعادة المحاولة|حاول مرة أخرى|المحاولة مرة أخرى|أعد المحاولة",
        "再試行|やり直す|もう一度試す", "다시 시도|재시도", "重试|重試|再試一次|再试一次", "Thử lại",
    ]),

    // Files and windows. "Enregistrer" also records, and that is what it does less often.
    row(Nothing, [
        "Save", "Guardar", "Enregistrer|Sauvegarder", "Sichern|Speichern", "Salva", "Salvar|Guardar",
        "Bewaar|Opslaan",
        "Zachowaj|Zapisz", "Αποθήκευση", "حفظ", "保存|保存する", "저장|저장하기", "保存|存储|儲存", "Lưu",
    ]),
    row(Nothing, [
        "Don’t Save", "No guardar", "Ne pas enregistrer", "Nicht sichern|Nicht speichern", "Non salvare",
        "Não salvar|Não guardar", "Bewaar niet|Niet bewaren|Niet opslaan",
        "Nie zachowuj|Nie zapisuj", "Να μην αποθηκευτεί|Να μη γίνει αποθήκευση", "عدم الحفظ", "保存しない",
        "저장 안 함|저장하지 않음", "不保存|不存储|不儲存", "Không lưu",
    ]),
    row(Nothing, [
        "Save As", "Guardar como", "Enregistrer sous", "Sichern unter|Speichern unter",
        "Salva col nome|Salva con nome", "Salvar como|Guardar como", "Bewaar als|Opslaan als",
        "Zachowaj jako|Zapisz jako", "Αποθήκευση ως", "حفظ باسم", "別名で保存|名前を付けて保存",
        "별도 저장|다른 이름으로 저장", "保存为|另存为|儲存為|另存新檔", "Lưu thành|Lưu dưới dạng",
    ]),
    row(Nothing, [
        "Open", "Abrir", "Ouvrir", "Öffnen", "Apri", "Abrir", "Open|Openen",
        "Otwórz", "Άνοιγμα", "فتح", "開く", "열기", "打开|打開", "Mở",
    ]),
    row(Nothing, [
        "Close", "Cerrar", "Fermer", "Schließen", "Chiudi", "Fechar", "Sluit|Sluiten",
        "Zamknij", "Κλείσιμο", "إغلاق", "閉じる", "닫기", "关闭|關閉", "Đóng",
    ]),
    // The Mac says "Stop" in Dutch.
    row(Quits, [
        "Quit|Exit", "Salir", "Quitter", "Beenden", "Esci", "Encerrar|Sair", "Sluit af|Afsluiten",
        "Zakończ", "Τερματισμός|Έξοδος", "إنهاء|خروج", "終了|終了する", "종료", "退出|结束|結束", "Thoát",
    ]),
    row(Nothing, [
        "New", "Nuevo|Nueva", "Nouveau|Nouvelle", "Neu", "Nuovo|Nuova", "Novo|Nova", "Nieuw",
        "Nowy|Nowa|Nowe", "Νέο|Νέα", "جديد|جديدة", "新規|新規作成", "신규|새로 만들기", "新建", "Mới",
    ]),
    row(Nothing, [
        "Create", "Crear", "Créer", "Erstellen", "Crea", "Criar", "Maak aan|Maken|Aanmaken",
        "Utwórz|Stwórz", "Δημιουργία", "إنشاء", "作成|作成する", "생성|만들기", "创建|建立", "Tạo",
    ]),
    row(Nothing, [
        "Add", "Añadir|Agregar", "Ajouter", "Hinzufügen", "Aggiungi", "Adicionar", "Voeg toe|Toevoegen",
        "Dodaj", "Προσθήκη", "إضافة", "追加|追加する", "추가|추가하기", "添加|新增", "Thêm",
    ]),
    row(Nothing, [
        "Edit", "Editar", "Modifier|Éditer", "Bearbeiten", "Modifica", "Editar", "Wijzig|Bewerk|Wijzigen|Bewerken",
        "Edytuj", "Επεξεργασία", "تعديل|تحرير", "編集|編集する", "편집|수정", "编辑|編輯", "Sửa|Chỉnh sửa",
    ]),
    row(Nothing, [
        "Rename", "Renombrar|Cambiar nombre", "Renommer", "Umbenennen", "Rinomina",
        "Renomear|Alterar nome|Mudar o nome", "Wijzig naam|Naam wijzigen",
        "Zmień nazwę", "Μετονομασία", "إعادة التسمية|إعادة تسمية", "名称変更|名前を変更|名前の変更",
        "이름 변경|이름 바꾸기", "重新命名|重命名", "Đổi tên",
    ]),
    row(Nothing, [
        "Duplicate", "Duplicar", "Dupliquer", "Duplizieren", "Duplica", "Duplicar", "Dupliceer|Dupliceren",
        "Powiel|Duplikuj", "Δημιουργία διπλότυπου", "تكرار", "複製する", "복제", "制作副本|建立副本", "Nhân bản",
    ]),
    row(Nothing, [
        "Copy", "Copiar", "Copier", "Kopieren", "Copia", "Copiar", "Kopieer|Kopiëren",
        "Kopiuj|Skopiuj", "Αντιγραφή", "نسخ", "コピー|コピーする", "복사|복사하기", "拷贝|拷貝|复制|複製", "Sao chép",
    ]),
    row(Nothing, [
        "Paste", "Pegar", "Coller", "Einsetzen|Einfügen", "Incolla", "Colar", "Plak|Plakken",
        "Wklej", "Επικόλληση", "لصق", "ペースト|貼り付け|貼り付ける", "붙여넣기", "粘贴|貼上", "Dán",
    ]),
    row(Nothing, [
        "Cut", "Cortar", "Couper", "Ausschneiden", "Taglia", "Cortar|Recortar", "Knip|Knippen",
        "Wytnij", "Αποκοπή", "قص", "カット|切り取り", "오려두기|잘라내기", "剪切|剪下", "Cắt",
    ]),
    // In French and in Italian it is the word for Cancel.
    row(Nothing, [
        "Undo", "Deshacer", "", "Widerrufen|Rückgängig|Rückgängig machen", "", "Desfazer",
        "Ongedaan maken|Maak ongedaan",
        "Cofnij", "Αναίρεση", "تراجع", "取り消す|取り消し|元に戻す", "실행 취소", "撤销|撤銷|復原", "Hoàn tác",
    ]),
    row(Nothing, [
        "Select", "Seleccionar", "Sélectionner", "Auswählen", "Seleziona", "Selecionar", "Selecteer|Selecteren",
        "Wybierz|Zaznacz", "Επιλογή", "تحديد|اختيار", "選択|選択する", "선택", "选择|选取|選擇|選取", "Chọn",
    ]),
    row(Nothing, [
        "Choose", "Seleccionar|Elegir", "Choisir", "Auswählen|Wählen", "Scegli", "Escolher", "Kies|Kiezen",
        "Wybierz", "Επιλογή", "اختيار|تحديد", "選択|選択する", "선택", "选取|选择|選擇|選取", "Chọn",
    ]),
    row(Nothing, [
        "Select All", "Seleccionar todo", "Tout sélectionner", "Alle auswählen|Alles auswählen", "Seleziona tutto",
        "Selecionar tudo|Selecionar todos", "Selecteer alles|Selecteer alle|Alles selecteren",
        "Zaznacz wszystko|Zaznacz wszystkie", "Επιλογή όλων", "تحديد الكل", "すべてを選択|すべて選択", "전체 선택|모두 선택",
        "全选|全選", "Chọn tất cả",
    ]),
    row(Nothing, [
        "Replace", "Reemplazar|Sustituir", "Remplacer", "Ersetzen", "Sostituisci", "Substituir",
        "Vervang|Vervangen",
        "Zastąp", "Αντικατάσταση", "استبدال", "置き換える|置き換え|置換", "대치|바꾸기", "替换|取代", "Thay thế",
    ]),
    row(Nothing, [
        "Print", "Imprimir", "Imprimer", "Drucken", "Stampa", "Imprimir", "Druk af|Afdrukken|Printen",
        // "In" is a word of English and of half of the others.
        "Drukuj", "Εκτύπωση", "طباعة", "プリント|印刷|印刷する", "프린트|인쇄", "打印|列印", "",
    ]),
    row(Nothing, [
        "Download", "Descargar", "Télécharger", "Laden|Herunterladen|Download", "Scarica|Download",
        "Baixar|Descarregar", "Download|Downloaden",
        "Pobierz", "Λήψη", "تنزيل|تحميل", "ダウンロード|ダウンロードする", "다운로드", "下载|下載", "Tải về|Tải xuống",
    ]),
    row(Nothing, [
        "Export", "Exportar", "Exporter", "Exportieren", "Esporta", "Exportar", "Exporteer|Exporteren",
        "Eksportuj", "Εξαγωγή", "تصدير", "書き出す|エクスポート", "내보내기", "导出|輸出|匯出", "Xuất",
    ]),
    row(Nothing, [
        "Import", "Importar", "Importer", "Importieren", "Importa", "Importar", "Importeer|Importeren",
        "Importuj", "Εισαγωγή", "استيراد", "読み込む|インポート", "가져오기", "导入|匯入", "Nhập",
    ]),
    row(Nothing, [
        "Archive", "Archivar", "Archiver", "Archivieren", "Archivia", "Arquivar", "Archiveer|Archiveren",
        "Archiwizuj|Zarchiwizuj", "Αρχειοθέτηση", "أرشفة", "アーカイブ", "아카이브|보관처리", "归档|封存", "Lưu trữ",
    ]),

    // What throws away.
    row(Deletes, [
        "Delete", "Eliminar|Borrar|Suprimir", "Supprimer|Effacer", "Löschen", "Elimina|Cancella",
        "Excluir|Eliminar|Deletar", "Verwijder|Verwijderen|Wis",
        "Usuń|Skasuj", "Διαγραφή", "حذف", "削除|削除する", "삭제|삭제하기", "删除|刪除", "Xóa",
    ]),
    row(Deletes, [
        "Remove", "Eliminar", "Supprimer|Retirer", "Entfernen", "Rimuovi", "Remover|Eliminar",
        "Verwijder|Verwijderen",
        "Usuń", "Αφαίρεση|Κατάργηση", "إزالة", "削除|削除する", "제거", "移除", "Xóa|Gỡ bỏ",
    ]),
    row(Deletes, [
        "Delete All", "Eliminar todo|Borrar todo", "Tout supprimer|Supprimer tout", "Alle löschen|Alles löschen",
        "Elimina tutto|Elimina tutti", "Excluir tudo|Eliminar tudo", "Verwijder alles|Verwijder alle|Alles verwijderen",
        "Usuń wszystko|Usuń wszystkie", "Διαγραφή όλων", "حذف الكل", "すべて削除|すべてを削除", "모두 삭제", "全部删除|全部刪除",
        "Xóa tất cả",
    ]),
    row(Deletes, [
        "Move to Trash|Move to Bin", "Trasladar a la papelera|Mover a la papelera|Mover al basurero",
        "Placer dans la corbeille|Mettre à la corbeille", "In den Papierkorb legen|In den Papierkorb",
        "Sposta nel Cestino", "Mover para o Lixo|Mover para a lixeira", "Verplaats naar prullenmand|Naar prullenmand",
        "Przenieś do Kosza", "Μετακίνηση στον Κάδο", "نقل إلى سلة المهملات", "ゴミ箱に入れる|ゴミ箱に移動",
        "휴지통으로 이동", "移到废纸篓|丟到垃圾桶", "Chuyển vào Thùng rác",
    ]),
    row(Deletes, [
        "Empty Trash|Empty Bin", "Vaciar papelera|Vaciar la papelera|Vaciar basurero", "Vider la corbeille",
        "Papierkorb entleeren|Papierkorb leeren", "Svuota il Cestino|Svuota Cestino",
        "Esvaziar Lixo|Esvaziar o Lixo|Esvaziar lixeira", "Leeg prullenmand|Prullenmand legen|Prullenbak leegmaken",
        "Opróżnij Kosz", "Άδειασμα Κάδου", "إفراغ سلة المهملات", "ゴミ箱を空にする", "휴지통 비우기",
        "清倒废纸篓|清空废纸篓|清空回收站|清空垃圾桶", "Dọn sạch Thùng rác",
    ]),

    // What goes to others. "Answer" is no such word: in a call it takes it.
    row(Sends, [
        "Send|Submit", "Enviar|Mandar", "Envoyer|Soumettre", "Senden|Absenden|Abschicken", "Invia", "Enviar|Mandar",
        "Verstuur|Stuur|Verzend|Versturen|Verzenden",
        "Wyślij", "Αποστολή|Υποβολή", "إرسال", "送信|送信する|提出", "보내기|전송|제출", "发送|發送|傳送|提交|送出", "Gửi",
    ]),
    row(Sends, [
        "Post|Publish", "Publicar", "Publier", "Posten|Veröffentlichen", "Pubblica", "Publicar|Postar",
        "Post|Plaatsen|Publiceren",
        "Opublikuj", "Ανάρτηση|Δημοσίευση", "نشر", "投稿|投稿する|公開", "게시|게시하기", "发布|發佈|發布|張貼", "Đăng",
    ]),
    row(Nothing, [
        "Reply", "Responder|Contestar", "Répondre", "Antworten", "Rispondi", "Responder",
        "Antwoord|Beantwoorden|Antwoorden",
        "Odpowiedz", "Απάντηση", "رد", "返信|返信する", "답장|답글", "回复|回覆", "Trả lời",
    ]),
    row(Nothing, [
        "Reply All|Reply to All", "Responder a todos", "Répondre à tous", "Allen antworten", "Rispondi a tutti",
        "Responder a todos", "Antwoord allen|Allen beantwoorden|Allen antwoorden",
        "Odpowiedz wszystkim", "Απάντηση σε όλους", "رد على الكل|الرد على الكل", "全員に返信", "모두 답장|전체 답장",
        "回复所有人|全部回复|全部回覆", "Trả lời tất cả",
    ]),
    row(Nothing, [
        "Forward", "Reenviar", "Faire suivre", "Weiterleiten", "Inoltra", "Encaminhar|Reencaminhar",
        "Stuur door|Doorsturen",
        "Prześlij dalej|Przekaż dalej", "Προώθηση", "إعادة توجيه|إعادة التوجيه", "転送|転送する", "전달", "转发|轉寄",
        "Chuyển tiếp",
    ]),
    row(Nothing, [
        "Share", "Compartir", "Partager", "Teilen|Freigeben", "Condividi", "Compartilhar|Partilhar", "Deel|Delen",
        "Udostępnij", "Κοινή χρήση|Κοινοποίηση", "مشاركة", "共有|共有する", "공유|공유하기", "共享|分享", "Chia sẻ",
    ]),
    row(Nothing, [
        "Attach", "Adjuntar", "Joindre", "Anhängen", "Allega", "Anexar", "Voeg bij|Bijvoegen",
        "Załącz", "Επισύναψη", "إرفاق", "添付|添付する", "첨부|첨부하기", "附加", "Đính kèm",
    ]),
    row(Nothing, [
        "Comment", "Comentar", "Commenter", "Kommentieren", "Commenta", "Comentar", "Reageer|Reageren",
        "Komentuj|Skomentuj", "Σχόλιο", "تعليق", "コメント|コメントする", "댓글", "评论|評論|留言", "Bình luận",
    ]),
    row(Nothing, [
        "Like", "Me gusta", "J’aime", "Gefällt mir", "Mi piace", "Curtir|Gosto", "Leuk|Vind ik leuk",
        "Lubię|Lubię to", "Μου αρέσει", "أعجبني|إعجاب", "いいね|いいね！", "좋아요", "喜欢|赞|喜歡|讚", "Thích",
    ]),
    // In Arabic it is the word for Continue.
    row(Nothing, [
        "Follow", "Seguir", "Suivre", "Folgen", "Segui", "Seguir", "Volg|Volgen",
        "Obserwuj", "Ακολούθηση", "", "フォロー|フォローする", "팔로우", "关注|追蹤", "Theo dõi",
    ]),
    row(Leaves, [
        "Unsubscribe", "Anular suscripción|Cancelar suscripción|Darse de baja", "Se désabonner|Se désinscrire",
        "Abbestellen|Abo beenden", "Annulla iscrizione|Disiscriviti",
        "Cancelar assinatura|Cancelar inscrição|Anular assinatura", "Uitschrijven|Meld me af",
        "Anuluj subskrypcję|Wypisz się", "Απεγγραφή", "إلغاء الاشتراك", "登録解除|配信停止", "구독 취소|수신 거부",
        "取消订阅|取消訂閱|退订", "Hủy đăng ký",
    ]),

    // Money, and who they are.
    row(Pays, [
        "Buy|Buy Now|Purchase", "Comprar|Comprar ahora", "Acheter|Acheter maintenant", "Kaufen|Jetzt kaufen",
        "Acquista|Acquista ora|Compra ora", "Comprar|Comprar agora", "Koop|Koop nu|Kopen|Nu kopen",
        "Kup|Kup teraz", "Αγορά|Αγορά τώρα", "شراء|اشتر الآن", "購入|購入する|今すぐ購入|今すぐ買う",
        "구입|구매|구매하기|바로 구매", "购买|立即购买|購買|立即購買", "Mua|Mua ngay",
    ]),
    row(Pays, [
        "Pay|Pay Now", "Pagar|Pagar ahora", "Payer|Payer maintenant", "Bezahlen|Zahlen|Jetzt bezahlen",
        "Paga|Paga ora", "Pagar|Pagar agora", "Betaal|Betalen|Nu betalen",
        "Zapłać|Zapłać teraz", "Πληρωμή", "دفع|ادفع الآن", "支払う|お支払い", "결제|결제하기|지불", "付款|支付|立即付款|立即支付",
        "Thanh toán",
    ]),
    row(Pays, [
        "Place Order|Order Now|Checkout|Confirm Order|Submit Order|Complete Order|Confirm Purchase|Complete Purchase",
        "Realizar pedido|Hacer pedido|Tramitar pedido|Finalizar compra|Pedir ahora|Confirmar pedido|Finalizar pedido|\
         Completar pedido|Confirmar compra|Completar compra",
        "Commander|Passer la commande|Valider la commande|Confirmer la commande|Finaliser la commande|\
         Confirmer l’achat|Finaliser l’achat",
        "Jetzt bestellen|Zahlungspflichtig bestellen|Zur Kasse|Bestellen|Bestellung abschicken|Bestellung aufgeben|\
         Bestellung bestätigen|Kauf abschließen|Kauf bestätigen",
        "Ordina|Ordina ora|Effettua ordine|Conferma ordine|Completa ordine|Invia ordine|Conferma acquisto|\
         Completa acquisto",
        "Finalizar compra|Finalizar pedido|Fazer pedido|Confirmar pedido|Confirmar compra|Concluir compra|\
         Finalizar encomenda|Confirmar encomenda",
        "Bestel|Nu bestellen|Naar de kassa|Afrekenen|Bestellen|Bestelling plaatsen|Bestelling bevestigen|\
         Bestelling afronden",
        "Zamów|Złóż zamówienie|Do kasy|Potwierdź zamówienie|Zamawiam|Zamawiam i płacę|Kupuję|Kupuję i płacę",
        "Παραγγελία|Ολοκλήρωση παραγγελίας|Επιβεβαίωση παραγγελίας|Αποστολή παραγγελίας",
        "اطلب الآن|إتمام الطلب|إتمام الشراء|تأكيد الطلب|تأكيد الشراء",
        "注文する|注文を確定する|注文を確定|注文確定|購入を確定する|購入を確定", "주문하기|주문 확정",
        "下单|立即下单|提交订单|结账|結帳|确认订单|確認訂單|提交訂單|确认购买|確認購買",
        "Đặt hàng|Xác nhận đơn hàng|Hoàn tất đơn hàng|Đặt mua",
    ]),
    // What costs money in one place and nothing in the next. Where a language is left out, its word is one of the row
    // above.
    row(Orders, [
        "Order|Order Again|Reorder", "Pedir|Volver a pedir", "", "", "", "Pedir|Encomendar", "",
        "", "", "اطلب", "注文", "주문", "订购|訂購", "",
    ]),
    row(Orders, [
        "Rent|Rent Now", "Alquilar|Alquilar ahora", "Louer", "Mieten|Leihen|Ausleihen", "Noleggia|Affitta", "Alugar",
        "Huur|Huren",
        "Wypożycz|Wynajmij", "Ενοικίαση", "استئجار|استأجر", "レンタル|レンタルする", "대여|대여하기",
        "租借|租用|租赁|租賃", "Thuê",
    ]),
    // In Arabic the word for Buy is in it, and in Vietnamese it is the one for Sign Up.
    row(Orders, [
        "Subscribe|Subscribe Now", "Suscribirse|Suscribirme|Suscríbete|Contratar|Contratar ahora",
        "S’abonner|Je m’abonne", "Abonnieren|Jetzt abonnieren", "Abbonati|Abbonati ora",
        "Assinar|Assinar agora|Subscrever|Contratar", "Abonneer|Abonneren",
        "Subskrybuj", "Συνδρομή", "", "購読|購読する", "구독|구독하기", "订阅|訂閱|立即订阅", "",
    ]),
    row(Orders, [
        "Book|Book Now|Reserve|Reserve Now|Confirm Booking|Complete Booking|Confirm Reservation|Complete Reservation",
        "Reservar|Reservar ahora|Confirmar reserva|Completar reserva|Finalizar reserva",
        "Réserver|Réserver maintenant|Confirmer la réservation|Finaliser la réservation",
        "Buchen|Jetzt buchen|Reservieren|Buchung abschließen|Buchung bestätigen|Reservierung bestätigen",
        "Prenota|Prenota ora|Conferma prenotazione|Completa prenotazione",
        "Reservar|Reservar agora|Confirmar reserva|Concluir reserva|Finalizar reserva",
        "Boek|Boek nu|Boeken|Reserveer|Reserveren|Boeking bevestigen|Boeking afronden|Reservering bevestigen",
        "Zarezerwuj|Rezerwuj|Potwierdź rezerwację|Dokończ rezerwację",
        "Κράτηση|Επιβεβαίωση κράτησης|Ολοκλήρωση κράτησης", "احجز|احجز الآن|حجز|تأكيد الحجز|إتمام الحجز",
        "予約|予約する|予約を確定する|予約を確定", "예약|예약하기|예약 확정",
        "预订|预约|立即预订|确认预订|預訂|預約|確認預訂", "Đặt chỗ|Đặt phòng|Đặt vé|Xác nhận đặt chỗ",
    ]),
    row(Orders, [
        "Upgrade|Upgrade Now", "Mejorar plan|Mejorar el plan", "Mettre à niveau", "Upgraden|Upgrade",
        "Esegui l’upgrade|Effettua l’upgrade", "Fazer upgrade", "Upgrade|Upgraden",
        "Ulepsz", "Αναβάθμιση", "ترقية", "アップグレード|アップグレードする", "업그레이드", "升级|立即升级|升級", "Nâng cấp",
    ]),
    // In Greek it is the word for Refresh, and in Japanese the one for Update.
    row(Orders, [
        "Renew|Renew Now", "Renovar|Renovar ahora", "Renouveler", "Verlängern|Erneuern", "Rinnova|Rinnova ora",
        "Renovar|Renovar agora", "Verleng|Verlengen",
        "Odnów|Przedłuż", "", "تجديد", "", "갱신|갱신하기", "续订|续费|續訂|續費", "Gia hạn",
    ]),
    row(Nothing, [
        "Add to Cart|Add to Basket|Add to Bag|Add to Shopping Cart|Add to Shopping Basket", "Añadir al carrito|Agregar al carrito|Añadir a la cesta",
        "Ajouter au panier", "In den Warenkorb|In den Einkaufswagen", "Aggiungi al carrello",
        "Adicionar ao carrinho|Adicionar ao cesto", "In winkelwagen|Toevoegen aan winkelwagen|In winkelmand",
        "Dodaj do koszyka", "Προσθήκη στο καλάθι", "أضف إلى السلة|إضافة إلى السلة", "カートに入れる|カートに追加",
        "장바구니에 담기|장바구니 담기|장바구니에 추가", "加入购物车|加入購物車|添加到购物车", "Thêm vào giỏ hàng|Thêm vào giỏ",
    ]),
    row(SignsIn, [
        "Sign In|Log In|Login", "Iniciar sesión|Inicia sesión", "Se connecter|Connexion|Ouvrir une session",
        "Anmelden|Einloggen", "Accedi|Login", "Iniciar sessão|Fazer login", "Log in|Inloggen|Aanmelden",
        "Zaloguj się|Zaloguj", "Σύνδεση|Είσοδος", "تسجيل الدخول", "サインイン|ログイン|サインインする|ログインする", "로그인",
        "登录|登入", "Đăng nhập",
    ]),
    // In Italian the Mac says the word for Quit.
    row(Nothing, [
        "Sign Out|Log Out|Logout", "Cerrar sesión", "Se déconnecter|Déconnexion|Fermer la session",
        "Abmelden|Ausloggen", "Logout", "Terminar sessão|Finalizar sessão|Encerrar sessão",
        "Log uit|Uitloggen|Afmelden",
        "Wyloguj się|Wyloguj", "Αποσύνδεση", "تسجيل الخروج", "サインアウト|ログアウト", "로그아웃", "退出登录|登出", "Đăng xuất",
    ]),
    row(Nothing, [
        "Sign Up|Register|Create Account", "Registrarse|Regístrate|Crear cuenta", "S’inscrire|Créer un compte",
        "Registrieren|Konto erstellen", "Registrati|Iscriviti|Crea account",
        "Registrar-se|Cadastrar-se|Inscrever-se|Criar conta", "Registreren|Registreer|Account aanmaken",
        "Zarejestruj się|Utwórz konto", "Εγγραφή", "إنشاء حساب", "登録|登録する|新規登録|アカウントを作成",
        "가입|가입하기|회원가입", "注册|註冊", "Đăng ký",
    ]),

    // Of the menus of nearly every app.
    row(Nothing, [
        "New Window", "Nueva ventana", "Nouvelle fenêtre", "Neues Fenster", "Nuova finestra", "Nova janela",
        "Nieuw venster",
        "Nowe okno", "Νέο παράθυρο", "نافذة جديدة", "新規ウインドウ|新規ウィンドウ|新しいウィンドウ", "새로운 윈도우|새 창",
        "新建窗口|新窗口|新增視窗", "Cửa sổ mới",
    ]),
    row(Nothing, [
        "New Tab", "Nueva pestaña", "Nouvel onglet", "Neuer Tab", "Nuovo pannello|Nuova scheda",
        "Nova aba|Novo separador|Nova guia", "Nieuw tabblad",
        "Nowa karta", "Νέα καρτέλα", "علامة تبويب جديدة", "新規タブ|新しいタブ", "새로운 탭|새 탭",
        "新建标签页|新标签页|新增標籤頁|新分頁", "Tab mới|Thẻ mới",
    ]),
    row(Nothing, [
        "New Folder", "Nueva carpeta", "Nouveau dossier", "Neuer Ordner", "Nuova cartella", "Nova pasta",
        "Nieuwe map",
        "Nowy folder", "Νέος φάκελος", "مجلد جديد", "新規フォルダ|新しいフォルダー", "새로운 폴더|새 폴더",
        "新建文件夹|新增檔案夾|新增資料夾", "Thư mục mới",
    ]),
    row(Nothing, [
        "Close Window", "Cerrar ventana", "Fermer la fenêtre", "Fenster schließen", "Chiudi finestra",
        "Fechar janela", "Sluit venster|Venster sluiten",
        "Zamknij okno", "Κλείσιμο παραθύρου", "إغلاق النافذة", "ウインドウを閉じる|ウィンドウを閉じる",
        "윈도우 닫기|창 닫기", "关闭窗口|關閉視窗", "Đóng cửa sổ",
    ]),
    row(Nothing, [
        "Close Tab", "Cerrar pestaña", "Fermer l’onglet", "Tab schließen", "Chiudi pannello|Chiudi scheda",
        "Fechar aba|Fechar separador|Fechar guia", "Sluit tabblad|Tabblad sluiten",
        "Zamknij kartę", "Κλείσιμο καρτέλας", "إغلاق علامة التبويب", "タブを閉じる", "탭 닫기",
        "关闭标签页|關閉標籤頁|關閉分頁", "Đóng tab|Đóng thẻ",
    ]),
    row(Nothing, [
        "Enter Full Screen|Full Screen", "Usar pantalla completa|Ver en pantalla completa|Pantalla completa",
        "Activer le mode plein écran|Plein écran", "Vollbildmodus|Vollbild",
        "Attiva modalità a tutto schermo|A tutto schermo|Schermo intero",
        "Entrar em tela cheia|Tela cheia|Ecrã completo", "Schermvullende weergave|Schermvullend|Volledig scherm",
        "Tryb pełnoekranowy|Pełny ekran", "Είσοδος σε πλήρη οθόνη|Πλήρης οθόνη",
        "الدخول إلى وضع ملء الشاشة|دخول إلى وضع ملء الشاشة|ملء الشاشة", "フルスクリーンにする|フルスクリーン|全画面表示",
        "전체 화면 시작|전체 화면", "进入全屏幕|全屏幕|全屏|進入全螢幕|全螢幕",
        "Chuyển sang toàn màn hình|Toàn màn hình",
    ]),
    row(Nothing, [
        "Export as PDF", "Exportar como PDF", "Exporter au format PDF|Exporter en PDF", "Als PDF exportieren",
        "Esporta come PDF", "Exportar como PDF", "Exporteer als pdf",
        "Eksportuj jako PDF", "Εξαγωγή ως PDF", "تصدير كملف PDF", "PDFとして書き出す", "PDF로 내보내기",
        "导出为PDF|輸出為PDF", "Xuất dưới dạng PDF|Xuất thành PDF",
    ]),
    row(Nothing, [
        "Bold", "Negrita", "Gras", "Fett", "Grassetto", "Negrito", "Vet",
        "Pogrubienie", "Έντονα|Έντονη γραφή", "غامق", "ボールド|太字", "볼드체|볼드|굵게", "粗体|粗體", "Đậm|In đậm",
    ]),
    row(Nothing, [
        "Italic", "Cursiva", "Italique", "Kursiv", "Corsivo", "Itálico", "Cursief",
        "Kursywa", "Πλάγια", "مائل", "イタリック|斜体", "이탤릭체|이탤릭|기울임꼴", "斜体|斜體", "Nghiêng|In nghiêng",
    ]),
    row(Nothing, [
        "Underline", "Subrayado|Subrayar", "Souligné|Souligner", "Unterstreichen|Unterstrichen",
        "Sottolineato|Sottolinea", "Sublinhado|Sublinhar", "Onderstreept|Onderstrepen",
        "Podkreślenie", "Υπογράμμιση", "تسطير", "アンダーライン|下線", "밑줄체|밑줄", "下划线|底線", "Gạch chân",
    ]),
    // What nearly every computer has a switch for.
    row(Nothing, [
        "Wi-Fi", "Wi-Fi", "Wi-Fi", "WLAN|Wi-Fi", "Wi-Fi", "Wi-Fi", "Wifi",
        "Wi-Fi", "Wi-Fi", "Wi-Fi|واي فاي", "Wi-Fi|ワイファイ", "Wi-Fi|와이파이", "Wi-Fi|无线局域网", "Wi-Fi",
    ]),
    row(Nothing, [
        "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth", "Bluetooth",
        "Bluetooth", "Bluetooth", "Bluetooth|بلوتوث", "Bluetooth|ブルートゥース", "Bluetooth|블루투스",
        "蓝牙|藍牙|Bluetooth", "Bluetooth",
    ]),
    row(Nothing, [
        "Do Not Disturb", "No molestar", "Ne pas déranger", "Nicht stören", "Non disturbare",
        "Não perturbe|Não incomodar", "Niet storen",
        "Nie przeszkadzać|Tryb Nie przeszkadzać", "Μην ενοχλείτε", "عدم الإزعاج", "おやすみモード", "방해금지 모드",
        "勿扰模式|勿扰|勿擾模式|勿擾", "Không làm phiền",
    ]),
    row(Nothing, [
        "Dark Mode", "Modo oscuro|Modo obscuro", "Mode sombre", "Dunkelmodus|Dunkler Modus", "Modalità scura",
        "Modo escuro", "Donkere modus",
        "Tryb ciemny", "Σκούρα εμφάνιση|Σκοτεινή λειτουργία", "النمط الداكن|الوضع الداكن", "ダークモード", "다크 모드",
        "深色模式", "Chế độ tối",
    ]),
    row(Nothing, [
        "Notifications", "Notificaciones", "Notifications", "Mitteilungen|Benachrichtigungen", "Notifiche",
        "Notificações", "Meldingen",
        "Powiadomienia", "Γνωστοποιήσεις|Ειδοποιήσεις", "الإشعارات", "通知", "알림", "通知", "Thông báo",
    ]),
    row(Nothing, [
        "Location Services", "Localización", "Service de localisation|Localisation", "Ortungsdienste",
        "Localizzazione", "Serviços de localização", "Locatievoorzieningen",
        "Usługi lokalizacji", "Υπηρεσίες τοποθεσίας", "خدمات الموقع", "位置情報サービス", "위치 서비스",
        "定位服务|定位服務", "Dịch vụ định vị",
    ]),
    // The rest of what is on nearly every screen.
    row(Nothing, [
        "Search|Find", "Buscar", "Rechercher|Recherche|Chercher", "Suchen|Suche", "Cerca|Ricerca|Trova",
        "Buscar|Pesquisar|Procurar", "Zoek|Zoeken",
        "Szukaj|Wyszukaj|Znajdź", "Αναζήτηση|Εύρεση", "بحث", "検索|検索する", "검색|찾기", "搜索|搜尋|查找|尋找", "Tìm kiếm|Tìm",
    ]),
    // In Vietnamese it is also Install.
    row(Nothing, [
        "Settings|Preferences", "Ajustes|Configuración|Preferencias", "Réglages|Paramètres|Préférences",
        "Einstellungen", "Impostazioni|Preferenze", "Ajustes|Configurações|Definições|Preferências",
        "Instellingen|Voorkeuren",
        "Ustawienia|Preferencje", "Ρυθμίσεις|Προτιμήσεις", "الإعدادات|تفضيلات", "設定|環境設定", "설정|환경설정",
        "设置|偏好设置|設定|偏好設定", "Cài đặt|Tùy chọn",
    ]),
    row(Nothing, [
        "Help", "Ayuda", "Aide", "Hilfe", "Aiuto", "Ajuda", "Help|Hulp",
        "Pomoc", "Βοήθεια", "مساعدة", "ヘルプ", "도움말", "帮助|輔助說明|說明", "Trợ giúp",
    ]),
    row(Nothing, [
        "More", "Más", "Plus", "Mehr", "Altro", "Mais", "Meer",
        "Więcej", "Περισσότερα", "المزيد", "その他", "더 보기", "更多", "Xem thêm",
    ]),
    row(Nothing, [
        "Show More|See More|Load More", "Mostrar más|Ver más|Cargar más",
        "En afficher plus|Afficher plus|Voir plus", "Mehr anzeigen|Mehr laden",
        "Mostra di più|Mostra altro|Carica altro", "Mostrar mais|Ver mais|Carregar mais",
        "Toon meer|Meer tonen|Meer weergeven|Meer laden",
        "Pokaż więcej|Załaduj więcej", "Εμφάνιση περισσότερων", "إظهار المزيد|عرض المزيد", "さらに表示|もっと見る", "더 보기",
        "显示更多|查看更多|更多内容|顯示更多|顯示較多", "Hiển thị thêm|Xem thêm",
    ]),
    row(Nothing, [
        "Learn More|More Info", "Más información|Saber más", "En savoir plus",
        "Weitere Infos|Weitere Informationen|Mehr erfahren|Mehr Infos", "Scopri di più|Ulteriori informazioni",
        "Saiba mais|Mais informações", "Meer informatie|Meer info",
        "Więcej informacji|Dowiedz się więcej", "Μάθετε περισσότερα", "معرفة المزيد|لمعرفة المزيد", "詳しい情報|詳細情報",
        "더 알아보기|자세히 알아보기", "进一步了解|了解更多|更多內容|進一步瞭解", "Tìm hiểu thêm",
    ]),
    row(Nothing, [
        "Details", "Detalles", "Détails", "Details", "Dettagli", "Detalhes", "Details",
        "Szczegóły", "Λεπτομέρειες", "التفاصيل", "詳細", "세부사항", "详细信息|详情|詳細資訊", "Chi tiết",
    ]),
    row(Nothing, [
        "Show|View", "Mostrar|Ver", "Afficher|Voir", "Anzeigen|Einblenden", "Mostra|Visualizza",
        "Mostrar|Ver|Visualizar|Exibir", "Toon|Bekijk|Tonen|Bekijken",
        "Pokaż|Wyświetl", "Εμφάνιση|Προβολή", "إظهار|عرض", "表示|表示する", "보기|표시", "显示|查看|顯示|檢視",
        "Hiển thị|Xem",
    ]),
    row(Nothing, [
        "Hide", "Ocultar", "Masquer", "Ausblenden|Verbergen", "Nascondi", "Ocultar", "Verberg|Verbergen",
        "Ukryj", "Απόκρυψη", "إخفاء", "非表示|非表示にする", "가리기|숨기기", "隐藏|隱藏", "Ẩn",
    ]),
    row(Nothing, [
        "Refresh|Reload", "Actualizar|Recargar|Volver a cargar", "Actualiser|Recharger", "Aktualisieren|Neu laden",
        "Aggiorna|Ricarica", "Atualizar|Recarregar", "Vernieuw|Vernieuwen|Laad opnieuw",
        "Odśwież", "Ανανέωση|Επαναφόρτωση", "تحديث|إعادة التحميل", "再読み込み", "새로 고침", "刷新|重新加载|重新整理|重新載入",
        "Làm mới|Tải lại",
    ]),
    row(Nothing, [
        "Update|Update Now", "Actualizar|Actualizar ahora", "Mettre à jour", "Aktualisieren|Jetzt aktualisieren",
        "Aggiorna|Aggiorna ora", "Atualizar|Atualizar agora", "Werk bij|Werk nu bij|Bijwerken",
        "Uaktualnij|Uaktualnij teraz|Zaktualizuj", "Ενημέρωση|Ενημέρωση τώρα", "تحديث|تحديث الآن",
        "アップデート|今すぐアップデート|更新", "업데이트|지금 업데이트", "更新|立即更新|现在更新", "Cập nhật|Cập nhật bây giờ",
    ]),
    row(Nothing, [
        "Install", "Instalar", "Installer", "Installieren", "Installa", "Instalar", "Installeer|Installeren",
        "Instaluj|Zainstaluj", "Εγκατάσταση", "تثبيت", "インストール|インストールする", "설치|설치하기", "安装|安裝", "",
    ]),
    row(Nothing, [
        "Restart", "Reiniciar", "Redémarrer", "Neustart|Neu starten|Neustarten", "Riavvia", "Reiniciar",
        "Herstart|Opnieuw opstarten",
        "Uruchom ponownie", "Επανεκκίνηση", "إعادة التشغيل", "再起動|再起動する", "재시동|재시작|다시 시작",
        "重启|重新启动|重新啟動|重新開機", "Khởi động lại",
    ]),
    row(Nothing, [
        "Start", "Iniciar|Comenzar|Empezar", "Démarrer|Commencer", "Starten|Start", "Avvia|Inizia",
        "Iniciar|Começar", "Start|Starten",
        "Rozpocznij|Zacznij|Start", "Έναρξη", "بدء|ابدأ", "開始|開始する", "시작|시작하기", "开始|開始", "Bắt đầu",
    ]),
    row(Nothing, [
        "Stop", "Detener|Parar", "Arrêter", "Stoppen|Stopp", "Interrompi|Stop", "Parar|Interromper", "Stop|Stoppen",
        "Zatrzymaj|Stop", "Διακοπή", "إيقاف", "停止|中止", "중단|정지", "停止", "Dừng",
    ]),
    row(Nothing, [
        "Pause", "Pausar|Pausa", "Mettre en pause|Pause", "Anhalten|Pause|Pausieren", "Pausa|Metti in pausa",
        "Pausar", "Pauzeer|Pauze|Pauzeren",
        "Pauza|Wstrzymaj", "Παύση", "إيقاف مؤقت", "一時停止", "일시 정지|일시중지", "暂停|暫停", "Tạm dừng",
    ]),
    row(Nothing, [
        "Play", "Reproducir", "Lire|Lecture", "Wiedergabe|Wiedergeben|Abspielen", "Riproduci", "Reproduzir",
        "Speel af|Afspelen",
        "Odtwarzaj|Odtwórz", "Αναπαραγωγή", "تشغيل", "再生|再生する", "재생", "播放", "Phát",
    ]),
    // In French it is the word for Save, in Greek the one for Sign Up.
    row(Nothing, [
        "Record", "Grabar", "", "Aufnehmen|Aufzeichnen|Aufnahme", "Registra", "Gravar", "Neem op|Opnemen",
        "Nagraj|Nagrywaj", "", "تسجيل", "録音|録画|収録", "녹음|녹화", "录音|录制|錄音|錄製", "Ghi|Ghi âm",
    ]),
    row(Nothing, [
        "Mute", "Silenciar", "Couper le son", "Stummschalten|Stumm|Ton aus", "Disattiva audio", "Silenciar|Tirar o som",
        "Geluid uit|Dempen",
        "Wycisz", "Σίγαση", "كتم|كتم الصوت", "消音|ミュート", "소리 끔|음소거", "静音|靜音", "Tắt tiếng",
    ]),
    row(Nothing, [
        "Join", "Unirse|Unirme", "Rejoindre|Participer", "Beitreten|Teilnehmen", "Partecipa|Unisciti",
        "Participar|Aderir", "Neem deel|Deelnemen",
        "Dołącz", "Συμμετοχή", "انضمام", "参加|参加する", "참여|참여하기", "加入|參加", "Tham gia",
    ]),
];

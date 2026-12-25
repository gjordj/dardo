//! How people ask for a control by its name, a language after the other. Data only: `press.rs` reads a sentence with
//! it.
//!
//! In each cell `|` stands between words that do the same, all of them in small letters. `_` is where the name goes.
//! Signs and apostrophes do not count, and in Japanese, Korean and Chinese neither do spaces.
//!
//! Beside a language stands what is left out of it, and why. In all of them: "choose" and "select", which also mark a
//! text, and "open" and "close", which are for apps and windows, also where people say them of a switch.

use dardo_lines::buttons::Language;

pub struct Ways {
    pub language: Language,
    /// Keys are pressed with the same words.
    pub presses: &'static str,
    /// Only what is on the screen is.
    pub clicks: &'static str,
    /// These mean something else, too, unless a word for the kind of control is with the name.
    pub with_a_kind: &'static str,
    /// A switch, which is pressed only when it does not stand so already.
    pub turns_on: &'static str,
    pub turns_off: &'static str,
    /// Beside the name or the kind: "the", and "on" where the verb is an order also without it.
    pub the: &'static str,
    /// Between the kind and the name.
    pub of: &'static str,
    pub button: &'static str,
    pub tab: &'static str,
    pub link: &'static str,
    /// To tick, or to write in.
    pub tickbox: &'static str,
    pub menu: &'static str,
    /// A control of any kind.
    pub thing: &'static str,
    /// Before or after all of it.
    pub please: &'static str,
    /// What they point at. It is no name.
    pub there: &'static str,
    /// Of keys, beside their names in English.
    pub keys: &'static str,
}

#[rustfmt::skip]
pub const WAYS: [Ways; 14] = [
    // "Push the changes" is for a repository. "Key" is no kind: "press the A key". "Check" also looks something up.
    Ways {
        language: Language::English,
        presses: "press _|hit _|tap _",
        clicks: "click _|left click _",
        with_a_kind: "push _",
        turns_on: "turn on _|turn _ on|switch on _|switch _ on|enable _|activate _",
        turns_off: "turn off _|turn _ off|switch off _|switch _ off|disable _|deactivate _",
        the: "on|the|that|this",
        of: "that says|which says|saying|called|named|labeled|labelled|marked|with",
        button: "button", tab: "tab", link: "link", tickbox: "checkbox|check box|box|field", menu: "menu|dropdown",
        thing: "icon|option|item|switch|toggle",
        please: "please|now|for me|thanks|thank you",
        there: "here|there|it|that|this|these|those|them|one|that one|this one|something|anything",
        keys: "enter|return|tab|space|space bar|spacebar|delete|backspace|escape|esc|shift|option|alt|control|ctrl|\
               command|cmd|function|caps lock|up|down|left|right|arrow|page up|page down",
    },
    // "Dale" alone is "go on", and "dale, cerrar" is said by who agrees. "Toca cerrar" is "it is time to close", and
    // "toca en Madrid" is a concert. "Marca" also dials a number. "Tecla" is a key. "Pon" also plays and writes,
    // "quita" also deletes, and "conecta" joins a network.
    Ways {
        language: Language::Spanish,
        presses: "pulsa _|pulse _|pulsar _|presiona _|presione _|presionar _|aprieta _|apriete _|apretar _|\
                  dale a _|dale al _|darle a _|darle al _|dele a _|dele al _",
        clicks: "haz clic _|haz click _|hacer clic _|hacer click _|haga clic _|haga click _|dale clic a _|\
                 dale click a _|dale clic _|dale click _|da clic _|da click _|clic _|click _|clica _|clicar _|\
                 cliquea _|clickea _|pincha _|pinchar _",
        with_a_kind: "toca _|toque _|tocar _",
        turns_on: "enciende _|encienda _|encender _|activa _|active _|activar _|habilita _|habilitar _|prende _|\
                   prender _",
        turns_off: "apaga _|apague _|apagar _|desactiva _|desactive _|desactivar _|deshabilita _|deshabilitar _",
        the: "en|sobre|el|la|los|las|ese|esa|este|esta",
        of: "de|del|que pone|que dice|que se llama|donde pone|llamado|llamada|con",
        button: "botón|boton", tab: "pestaña|pestana|tab|solapa", link: "enlace|link|vínculo",
        tickbox: "casilla|cuadro|recuadro|campo", menu: "menú|menu|desplegable",
        thing: "icono|ícono|opción|opcion|interruptor",
        please: "por favor|porfa|ahora|ya|gracias",
        there: "aquí|aqui|ahí|ahi|allí|alli|eso|esto|ese|esa|este|esta|él|lo|la|algo|otra vez",
        keys: "intro|retorno|espacio|barra espaciadora|suprimir|supr|retroceso|tabulador|mayúsculas|mayúscula|opción|\
               comando|función|arriba|abajo|izquierda|derecha|flecha",
    },
    // "Touche" is a key: "la touche entrée". "Presse" is also the newspapers, and "clique" a gang. "Valide" agrees.
    // "Coupe" also cuts.
    Ways {
        language: Language::French,
        presses: "appuie sur _|appuyez sur _|appuyer sur _|tape sur _|tapez sur _|taper sur _",
        clicks: "clique sur _|cliquez sur _|cliquer sur _|clic sur _|fais clic sur _|fais un clic sur _|\
                 faites un clic sur _|faire un clic sur _",
        with_a_kind: "presse _|pressez _|clique _|cliquez _",
        turns_on: "active _|activez _|activer _|allume _|allumez _|allumer _",
        turns_off: "désactive _|désactivez _|désactiver _|éteins _|éteignez _|éteindre _",
        the: "le|la|les|l|ce|cet|cette",
        of: "de|d|du|des|qui dit|intitulé|appelé|nommé|marqué|avec",
        button: "bouton", tab: "onglet", link: "lien", tickbox: "case|case à cocher|champ|zone", menu: "menu",
        thing: "icône|option|interrupteur",
        please: "s'il te plaît|s'il vous plaît|s'il te plait|s'il vous plait|stp|svp|maintenant|merci",
        there: "ici|là|la|ça|cela|ceci|dessus|celui-ci|celui-là",
        keys: "entrée|retour|espace|barre d'espace|échap|échappement|suppr|retour arrière|tabulation|maj|\
               majuscule|contrôle|commande|haut|bas|gauche|droite|flèche",
    },
    // "Drucke" prints. "Taste" is a key. "Drück Speichern", without "auf", is not said, but "drück mal" is.
    Ways {
        language: Language::German,
        presses: "drück auf _|drücke auf _|drücken sie auf _|drück mal auf _|drück bitte auf _|drücke bitte auf _|\
                  drück bitte mal auf _|auf _ drücken|tipp auf _|tippe auf _|tippen sie auf _|tipp mal auf _|\
                  tippe bitte auf _|auf _ tippen",
        clicks: "klick auf _|klicke auf _|klicken sie auf _|klick mal auf _|klick bitte auf _|klicke bitte auf _|\
                 klick bitte mal auf _|auf _ klicken|klick _ an|klicke _ an|klicken sie _ an|_ anklicken",
        with_a_kind: "drück _|drücke _|drücken sie _|_ drücken|klick _|klicke _",
        turns_on: "schalte _ ein|schalte _ an|schalt _ ein|schalt _ an|schalten sie _ ein|schalten sie _ an|\
                   _ einschalten|_ anschalten|mach _ an|mache _ an|stell _ an|stelle _ an|aktiviere _|\
                   aktivieren sie _|_ aktivieren",
        turns_off: "schalte _ aus|schalt _ aus|schalten sie _ aus|_ ausschalten|mach _ aus|mache _ aus|stell _ aus|\
                    stelle _ aus|deaktiviere _|deaktivieren sie _|_ deaktivieren",
        the: "den|die|das|der|dem|diesen|diese|dieses",
        of: "mit der aufschrift|mit dem namen|mit|namens|von",
        button: "button|knopf|schaltfläche", tab: "tab|reiter|registerkarte", link: "link",
        tickbox: "kästchen|kontrollkästchen|checkbox|feld", menu: "menü",
        thing: "symbol|icon|option|schalter|eintrag",
        please: "bitte|mal|jetzt|danke",
        there: "hier|da|dort|das|es|dies|dieses|drauf|darauf|das da",
        keys: "eingabe|eingabetaste|leertaste|entf|tabulator|umschalt|umschalttaste|steuerung|strg|befehl|wahltaste|\
               hoch|runter|oben|unten|links|rechts|pfeil",
    },
    // "Tocca a te" is "it is your turn". "Tasto" is a key and a button, so it is a kind: the keys have their names.
    Ways {
        language: Language::Italian,
        presses: "premi _|premere _|premete _|prema _|schiaccia _|schiacciare _|pigia _",
        clicks: "clicca _|cliccare _|cliccate _|clicchi _|clic _|fai clic _|fai click _|fare clic _|fate clic _|\
                 faccia clic _|tocca su _",
        with_a_kind: "tocca _|toccare _",
        turns_on: "attiva _|attivare _|attivate _|attivi _|accendi _|accendere _|accendete _|accenda _|abilita _|\
                   abilitare _",
        turns_off: "disattiva _|disattivare _|disattivate _|disattivi _|spegni _|spegnere _|spegnete _|spenga _|\
                    disabilita _|disabilitare _",
        the: "il|lo|la|i|gli|le|l|su|sul|sullo|sulla|sull|sui|sugli|sulle|quel|quella|questo|questa",
        of: "di|del|dello|della|dell|che dice|con scritto|con la scritta|chiamato|chiamata|con",
        button: "pulsante|bottone|tasto", tab: "scheda|tab", link: "link|collegamento",
        tickbox: "casella|casella di controllo|campo|riquadro", menu: "menu|menù",
        thing: "icona|opzione|voce|interruttore",
        please: "per favore|per piacere|per cortesia|ora|adesso|grazie",
        there: "qui|qua|lì|là|questo|quello|questa|quella|ancora",
        keys: "invio|spazio|barra spaziatrice|canc|tabulatore|maiusc|maiuscolo|controllo|comando|opzione|giù|\
               sinistra|destra|freccia",
    },
    // "Carrega o ficheiro" loads a file: without "em" it needs the kind. "Prima" is "cousin". "Tecla" is a key. "Apaga"
    // also deletes.
    Ways {
        language: Language::Portuguese,
        presses: "carrega em _|carrega no _|carrega na _|carregue em _|carregue no _|carregue na _|carregar em _|\
                  carregar no _|carregar na _|aperta _|aperte _|apertar _|pressiona _|pressione _|pressionar _",
        clicks: "clica _|clique em _|clique no _|clique na _|clicar _|faz clique _|faça clique _|dá um clique _|\
                 toca em _|toca no _|toca na _|toque em _|toque no _|toque na _",
        with_a_kind: "carrega _|carregue _|clique _|toca _|toque _|prime _|prima _",
        turns_on: "liga _|ligue _|ligar _|ativa _|ative _|ativar _|activa _|active _|activar _",
        turns_off: "desliga _|desligue _|desligar _|desativa _|desative _|desativar _|desactiva _|desactive _|\
                    desactivar _",
        the: "o|a|os|as|em|no|na|nos|nas|esse|essa|este|esta",
        of: "de|do|da|dos|das|que diz|chamado|chamada|com",
        button: "botão|botao", tab: "aba|separador|guia", link: "link|ligação|hiperligação",
        tickbox: "caixa|caixa de seleção|campo", menu: "menu",
        thing: "ícone|icone|opção|interruptor",
        please: "por favor|se faz favor|faz favor|agora|obrigado|obrigada",
        there: "aqui|aí|ali|isso|isto|esse|essa|este|esta|nele|nela|de novo",
        keys: "retorno|espaço|barra de espaço|controle|controlo|comando|opção|cima|para cima|baixo|para baixo|\
               esquerda|direita|seta",
    },
    // "Toets" is a key.
    Ways {
        language: Language::Dutch,
        presses: "druk op _|druk even op _|druk eens op _|op _ drukken|tik op _|tik even op _|op _ tikken",
        clicks: "klik op _|klik even op _|klik eens op _|op _ klikken|klik _ aan|_ aanklikken",
        with_a_kind: "druk _|druk _ in|klik _|_ indrukken",
        turns_on: "zet _ aan|schakel _ in|doe _ aan|_ aanzetten|_ inschakelen|activeer _",
        turns_off: "zet _ uit|schakel _ uit|doe _ uit|_ uitzetten|_ uitschakelen|deactiveer _",
        the: "de|het|een|die|dat|deze|dit",
        of: "van|met|met de tekst|genaamd|waar op staat|waarop staat",
        button: "knop|button", tab: "tabblad|tab", link: "link|koppeling",
        tickbox: "vakje|selectievakje|aankruisvakje|veld|hokje", menu: "menu",
        thing: "icoon|pictogram|optie|schakelaar",
        please: "alsjeblieft|alstublieft|even|nu|dank je|bedankt",
        there: "hier|daar|dit|dat|die|deze|erop|hierop|daarop",
        keys: "spatie|spatiebalk|omhoog|omlaag|links|rechts|pijltje",
    },
    // It has no articles: "w" and "na" are "on". "Klawisz" is a key.
    Ways {
        language: Language::Polish,
        presses: "naciśnij _|nacisnąć _|wciśnij _|przyciśnij _|stuknij _",
        clicks: "kliknij _|kliknąć _",
        with_a_kind: "dotknij _",
        turns_on: "włącz _|włączyć _|aktywuj _",
        turns_off: "wyłącz _|wyłączyć _|dezaktywuj _",
        the: "w|na|ten|tę|tą|to",
        of: "z napisem|o nazwie|z",
        button: "przycisk|przycisku|guzik", tab: "kartę|karta|zakładkę|zakładka", link: "link|odnośnik|łącze",
        tickbox: "pole wyboru|pole|okienko", menu: "menu",
        thing: "ikonę|ikona|ikonkę|opcję|opcja|przełącznik",
        please: "proszę|teraz|dzięki|dziękuję",
        there: "tu|tutaj|tam|to|ten|tego|tę|jeszcze raz",
        keys: "spację|spacja|w górę|w dół|w lewo|w prawo|strzałkę|strzałka",
    },
    // "Πλήκτρο" is a key. "Άνοιξε" and "κλείσε" also open and close, and "σβήσε" also deletes.
    Ways {
        language: Language::Greek,
        presses: "πάτα _|πάτησε _|πατήστε _|πίεσε _|πιέστε _",
        clicks: "κάνε κλικ _|κάντε κλικ _|κλικ _",
        with_a_kind: "",
        turns_on: "ενεργοποίησε _|ενεργοποιήστε _|άναψε _|ανάψτε _",
        turns_off: "απενεργοποίησε _|απενεργοποιήστε _",
        the: "σε|το|τη|την|τον|ο|η|τα|τις|τους|στο|στη|στην|στον|στα|στις|στους",
        of: "που λέει|που γράφει|με όνομα|με|του|της",
        button: "κουμπί", tab: "καρτέλα", link: "σύνδεσμο|σύνδεσμος|λινκ|link", tickbox: "πλαίσιο|κουτάκι|πεδίο",
        menu: "μενού",
        thing: "εικονίδιο|επιλογή|διακόπτη",
        please: "παρακαλώ|σε παρακαλώ|τώρα|ευχαριστώ",
        there: "εδώ|εκεί|αυτό|αυτή|αυτήν|αυτόν|πάλι|ξανά",
        keys: "έντερ|κενό|πάνω|κάτω|αριστερά|δεξιά",
    },
    // The article is written onto the word: "الزر". "مفتاح" is a key.
    Ways {
        language: Language::Arabic,
        presses: "اضغط _|اضغطي _|إضغط _|أضغط _|اكبس _|دوس _",
        clicks: "انقر _|انقري _|إنقر _|أنقر _",
        with_a_kind: "",
        turns_on: "شغل _|شغّل _|شغلي _|شغّلي _|فعل _|فعّل _|فعلي _|فعّلي _",
        turns_off: "أوقف تشغيل _|أوقف _|أوقفي _|أطفئ _|اطفئ _|أطفئي _|عطل _|عطّل _",
        the: "على|فوق",
        of: "باسم|المسمى|المسماة",
        button: "زر|الزر", tab: "علامة التبويب|علامة تبويب|تبويب|التبويب", link: "رابط|الرابط",
        tickbox: "مربع|المربع|خانة|الخانة|حقل|الحقل", menu: "قائمة|القائمة",
        thing: "أيقونة|الأيقونة|خيار|الخيار",
        please: "من فضلك|لو سمحت|رجاء|الآن|شكرا",
        there: "هنا|هناك|هذا|هذه|ذلك|عليه|عليها",
        keys: "إنتر|انتر|إدخال|الإدخال|مسافة|المسافة",
    },
    // The verb comes last, and the kind behind the name. "キー" is a key. "押さないで" is "do not press". "消して" also
    // deletes.
    Ways {
        language: Language::Japanese,
        presses: "_押して|_押してください|_押してくれ|_押す|_押せ|_タップ|_タップして|_タップしてください|_タップする",
        clicks: "_クリック|_クリックして|_クリックしてください|_クリックする",
        with_a_kind: "",
        turns_on: "_オン|_オンにして|_オンにしてください|_オンにする|_つけて|_つけてください|_有効にして|_有効にしてください|\
                   _有効にする",
        turns_off: "_オフ|_オフにして|_オフにしてください|_オフにする|_切って|_切ってください|_無効にして|_無効にしてください|\
                    _無効にする",
        the: "を|は|その|この|あの",
        of: "の|という|と書いてある|と書かれた",
        button: "ボタン", tab: "タブ", link: "リンク", tickbox: "チェックボックス|ボックス|欄", menu: "メニュー",
        thing: "アイコン|項目|オプション|スイッチ",
        please: "お願いします|お願い|ね",
        there: "ここ|そこ|あそこ|これ|それ|あれ|もう一度",
        keys: "エンター|リターン|スペース|エスケープ|タブ|シフト|デリート|コントロール|コマンド|オプション|上|下|左|右",
    },
    // The verb comes last, and the kind behind the name. "키" is a key. "누르지 마" is "do not press". "활성화" is also the
    // end of "비활성화", which is the opposite.
    Ways {
        language: Language::Korean,
        presses: "_눌러|_눌러 줘|_눌러 줘요|_눌러요|_눌러 주세요|_누르세요|_눌러 봐|_탭해|_탭해 줘|_탭해 주세요|_터치해 줘",
        clicks: "_클릭|_클릭해|_클릭해 줘|_클릭해 줘요|_클릭해요|_클릭해 주세요|_클릭하세요",
        with_a_kind: "",
        turns_on: "_켜|_켜 줘|_켜 줘요|_켜 주세요|_켜세요|_켜요|_켜 봐",
        turns_off: "_꺼|_꺼 줘|_꺼 줘요|_꺼 주세요|_끄세요|_꺼요|_꺼 봐",
        the: "을|를|좀|그|이",
        of: "이라는|라는|라고 쓰인|라고 적힌",
        button: "버튼|단추", tab: "탭", link: "링크", tickbox: "체크박스|확인란|입력란|칸", menu: "메뉴",
        thing: "아이콘|옵션|항목|스위치",
        please: "제발|지금|부탁해",
        there: "여기|거기|저기|이거|그거|저거|이것|그것|저것|다시",
        keys: "엔터|리턴|스페이스|스페이스바|이스케이프|탭|시프트|딜리트|백스페이스|컨트롤|커맨드|옵션|위|아래|왼쪽|오른쪽",
    },
    // The kind comes behind the name. "键" is a key. "打开", "关闭", "关掉" and, in Taiwan, "開啟" also open and close. Of the
    // mainland, and then of Taiwan.
    Ways {
        language: Language::Chinese,
        presses: "按一下_|按下_|按_|轻触_|轻点_|輕觸_|輕點_",
        clicks: "点击一下_|点击_|点一下_|点开_|点按_|点选_|点_|单击_|點擊一下_|點擊_|點一下_|點開_|點按_|點選_|點_|單擊_",
        with_a_kind: "",
        turns_on: "开启_|把_开启|启用_|啟用_",
        turns_off: "停用_|把_停用|禁用_",
        the: "那个|这个|那個|這個|一下",
        of: "的|叫|写着|寫著",
        button: "按钮|按鈕", tab: "标签页|标签|选项卡|標籤頁|標籤|分頁", link: "链接|超链接|連結",
        tickbox: "复选框|勾选框|输入框|核取方塊|輸入框", menu: "菜单|選單",
        thing: "图标|选项|开关|圖示|選項|開關",
        please: "请|帮我|请帮我|麻烦|谢谢|吧|請|幫我|請幫我|麻煩|謝謝",
        there: "这里|那里|这儿|那儿|这个|那个|这|那|它|這裡|那裡|這個|那個|這",
        keys: "回车|空格|退格|回車|上|下|左|右",
    },
    // It has no articles: "vào" is "on". "Phím" is a key. "Mở" also opens.
    Ways {
        language: Language::Vietnamese,
        presses: "nhấn _|bấm _|ấn _",
        clicks: "nhấp _|nhấp chuột _|click _|kích vào _|chạm vào _",
        with_a_kind: "",
        turns_on: "bật _|bật _ lên|kích hoạt _",
        turns_off: "tắt _|vô hiệu hóa _",
        the: "vào|cái",
        of: "có chữ|tên là|tên|của",
        button: "nút", tab: "tab|thẻ", link: "liên kết|đường dẫn|link", tickbox: "ô|hộp kiểm|ô chọn", menu: "menu",
        thing: "biểu tượng|mục|tùy chọn|công tắc",
        please: "làm ơn|xin|giúp tôi|giùm tôi|đi|nhé|ngay|cảm ơn",
        there: "đây|đó|kia|vào đây|vào đó|này|cái này|cái đó|nó|lại",
        keys: "dấu cách|lên|xuống|trái|phải",
    },
];

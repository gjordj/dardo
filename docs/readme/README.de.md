<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <b>Deutsch</b> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/logo-dark.webp"><img src="../../assets/readme/de/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">So bedienst du deinen Mac<br>mit beiden Händen an der Kaffeetasse</h1>

<p align="center">Sag deinem Mac, was er tun soll. Er schaut auf den Bildschirm, klickt, tippt und prüft, ob es geklappt hat.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="Mehr als 4.400 Tests, alle bestanden"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="Die neueste Version"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Sterne"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="Für macOS 14 oder neuer, mit Apple-Chip"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Von Apple beglaubigt"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="In Rust geschrieben"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="MIT-Lizenz"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="Dardo erledigt vier Dinge, um die er in einem Atemzug gebeten wurde. Sie stehen als Liste oben rechts auf dem Bildschirm, und was erledigt ist, wird durchgestrichen" width="830">
  </picture>
  <br><sub>Das ist eine Zeichnung. Der Film, ohne Schnitt und mit laufender Uhr, kommt als Nächstes.</sub>
</p>

Dardo ist ein Open-Source-Agent für deinen Computer, mit dem du redest. Er hört dich über eine Spracherkennung, die auf deinem eigenen Mac läuft, und er denkt mit dem Claude- oder ChatGPT-Abo, das du schon hast, oder mit deinem eigenen Modell.

Angefangen hat Dardo als [Freefall von Walid Boulanouar](https://github.com/walidboulanouar/freefall), und er ist eine unabhängige Neufassung davon in Rust: ein einziges Programm mit 44 MB statt einer Swift-App mit einem Python-Programm daneben. [Was anders ist](../../DIFFERENCES.md) (auf Englisch).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Für den Mac herunterladen</a></b>, oder <a href="#let-claude-install-it">überlass Claude die Installation</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/how-dark.webp"><img src="../../assets/readme/de/how-light.webp" alt="Du sagst es, Dardo schaut hin und macht es" width="830"></picture></p>

## Was du sagen kannst

<table>
<tr><th></th><th align="left">Du sagst</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>Sofort</b></td><td>„Öffne Notizen“</td><td>Öffnet Notizen</td></tr>
<tr><td>„Scroll runter“</td><td>Schiebt die Seite weiter</td></tr>
<tr><td>„Nächster Tab“</td><td>Geht zum nächsten Tab</td></tr>
<tr><td>„Drück auf Sichern“</td><td>Drückt den Knopf, der so heißt</td></tr>
<tr><td rowspan="2">✍️ <b>Schreiben</b></td><td>„Schreib, dass ich später komme, und schick es ab“</td><td>Tippt es da, wo du gerade bist, und schickt es ab</td></tr>
<tr><td>„Sag Ana, dass Donnerstag um zwei passt“</td><td>Sucht ihre Mail und antwortet darauf</td></tr>
<tr><td rowspan="2">🔎 <b>Finden</b></td><td>„Wann ist das Mittagessen mit Marta?“</td><td>Schaut in deinen Kalender und sagt es dir</td></tr>
<tr><td>„Zeig mir, wo die Uhr ist“</td><td>Zeigt darauf und klickt nichts an</td></tr>
<tr><td rowspan="2">📋 <b>Lange Aufgaben</b></td><td>„Such einen Zug, trag ihn in meinen Kalender ein und sag Marta Bescheid“</td><td>Macht eins nach dem anderen und hakt es auf einer Liste ab</td></tr>
<tr><td>„Mach, was auf dieser Seite steht“</td><td>Liest zuerst alle Schritte und hakt jeden ab, sobald er sieht, dass es geklappt hat</td></tr>
<tr><td rowspan="2">⏳ <b>Aufpassen</b></td><td>“Tell me when the second tab is done”</td><td>Behält diesen Tab deines Terminals im Auge und sagt, wenn Claude Code oder Codex fertig ist oder dich etwas fragt. Vorerst auf Englisch oder Spanisch</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>Schreibt das einmal dort hinein und schickt es ab</td></tr>
<tr><td rowspan="2">📌 <b>Merken</b></td><td>„Setz Milch auf meine Liste“</td><td>Schreibt es auf. Deine Liste bleibt klein in einer Ecke des Bildschirms</td></tr>
<tr><td>„Merk dir, dass ich Safari benutze“</td><td>Richtet sich von da an danach</td></tr>
<tr><td>💳 <b>Bezahlen</b></td><td>„Bezahl die Wasserrechnung“</td><td>Geht hin, sagt dir, was es kostet, und wartet auf dein „ja, bezahlen“</td></tr>
<tr><td rowspan="2">✋ <b>Stoppen</b></td><td>„Stopp“</td><td>Hört auf</td></tr>
<tr><td>Esc, zweimal</td><td>Hält alles an, in weniger als 50 Millisekunden</td></tr>
</table>

Dardo versteht 14 Sprachen. „Öffne Notizen“, „scroll runter“ und „drück auf Sichern“ klappen in jeder davon sofort. [Alles, was er versteht](../../docs/REFERENCE.md#what-you-can-say) (auf Englisch).

Lieber Mensch mit Mac,

zwei Tage. So lange haben meine Credits gereicht, als ich Skydive benutzt habe.

Dardo hat keine Credits. Und du kannst jede Zeile von ihm lesen, bevor du ihn an deine Maus lässt.

Das hier bekommst du.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/list-dark.webp"><img src="../../assets/readme/de/list-light.webp" alt="Drei Wünsche auf einmal. Dardo erfüllt alle drei." width="830"></picture>

Sie erscheinen als Liste und werden abgehakt. Sag noch etwas, während Dardo arbeitet, und es kommt dazu. Stoppst du ihn, genügt „weiter“, und er macht da weiter, wo er war.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/write-dark.webp"><img src="../../assets/readme/de/write-light.webp" alt="Du redest. Dardo tippt." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/mouse-dark.webp"><img src="../../assets/readme/de/mouse-light.webp" alt="Dardo arbeitet. Du behältst die Maus." width="410"></picture>

Egal in welcher App, immer da, wo dein Cursor steht. Dann sag „schick es ab“.<br>Schalte **Hinter meinen Fenstern arbeiten** ein und mach weiter mit dem, was du gerade tust.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/cancel-dark.webp"><img src="../../assets/readme/de/cancel-light.webp" alt="Drei Sekunden Bedenkzeit." width="830"></picture>

Bevor Dardo etwas sendet, löscht oder schließt, worum du nicht gebeten hast, sagt er Bescheid. „Stopp“ genügt. In den Einstellungen wählst du: eine bis zehn Sekunden, jedes Mal eine Frage oder gar keine Wartezeit.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/pay-dark.webp"><img src="../../assets/readme/de/pay-light.webp" alt="Dardo gibt keinen Cent aus, den du nicht erwähnt hast." width="830"></picture>

Dardo sagt dir, was es kostet und wer das Geld bekommt, und wartet. Nur bei „ja, bezahlen“ wird bezahlt, denn ein „ja“ allein könnte jemand anderem im Raum gelten. Eine Frage zu viel? Schalte in den Einstellungen **Bezahlen** ein, und was er für dich kaufen soll, kauft er nach drei Sekunden. Weiß er nicht, ob eine Zahlung durchgegangen ist, fragt er, bevor er noch einmal bezahlt.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/word-dark.webp"><img src="../../assets/readme/de/word-light.webp" alt="Ein Wort genügt." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/where-dark.webp"><img src="../../assets/readme/de/where-light.webp" alt="Du findest es nicht? Dardo zeigt drauf." width="410"></picture>

Sag „wenn ich Mail sage, öffne meine Mails“. Von da an genügt „Mail“. Ein Wort kann auch für fünf Dinge hintereinander stehen.<br>Frag, wo etwas ist. Dardo zieht einen Kreis darum und klickt nichts an.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/home-dark.webp"><img src="../../assets/readme/de/home-light.webp" alt="Deine Stimme bleibt auf deinem Mac." width="830"></picture>

Ein Modell auf deinem Mac macht Text daraus. Claude bekommt die Worte und, wenn nötig, ein Bild vom Bildschirm. In der App im Vordergrund sind die Felder für Passwörter, Kartendaten und Codes auf diesem Bild schwarz.

### Der Rest passt in ein kleines Menü

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Das Menü von Dardo: wie es ihm geht, mit den Tasten und dem Schalter für sein Mikrofon, worum er zuletzt gebeten wurde, der Schalter für das Arbeiten hinter den Fenstern, die Tokens von heute, Settings und Quit" width="460"></picture>

Klick auf den Pfeil in der Menüleiste. Da steht, worum du zuletzt gebeten hast, was schiefgegangen ist und was Dardo heute verbraucht hat. Der Schalter oben macht sein Mikrofon aus, zweimal Control auch. Was er gerade tut, läuft weiter.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/window-dark.webp"><img src="../../assets/readme/de/window-light.webp" alt="Das Fenster von Dardo, geöffnet bei dem, was du sagen kannst: links eine Liste der Seiten, rechts die Sätze, jeweils mit dem, was sie bewirken, und einem Knopf zum Ausprobieren" width="830"></picture>

Das Fenster öffnest du im Menü mit **Einstellungen**. Darin steht, was du sagen kannst, vieles davon mit einem Knopf zum Ausprobieren. Auch deine Wörter findest du da, deine Kürzel, was jede neue Version gebracht hat und alles, worum du gebeten hast, Schritt für Schritt.

</div>

<a id="compare"></a>

## Dardo, Skydive und die anderen

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/hours-dark.webp"><img src="../../assets/readme/de/hours-light.webp" alt="Wie viele Stunden pro Woche die beiden dir zuhören können. Dardo: alle 168. Skydive: 25 mit dem Abo für 500 Dollar im Monat, 10 mit dem für 200 und 5 mit dem für 100" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Kostenlos</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Denkt mit einem Abo, das du vielleicht schon hast</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ Deine Stimme bleibt auf deinem Computer</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 Du musst keine Taste halten</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ Du behältst die Maus, während er arbeitet</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Schickt Bilder, kein Live-Video</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Von Apple geprüft</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 Der Code ist offen</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Funktioniert in Europa</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ Du kannst ihm auch schreiben</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Spiele und Videos</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ ja &nbsp; 🟡 teilweise, oder wenn du es einrichtest &nbsp; ❌ nein

**Nimm Skydive**, wenn du etwas für Spiele und Videos suchst.

**Nimm Dardo**, wenn du den ganzen Tag mit deinem Mac reden willst, ohne auf einen Zähler zu schauen, oder wenn deine Stimme zu Hause bleiben soll.

<sub>Worum du Dardo bittest, wird auf die Limits deines Claude-Abos angerechnet. Das Zuhören nicht. Die Angaben stammen von den Seiten der einzelnen Projekte, Stand 24. Dezember 2026: <a href="https://openai.com/index/meet-skydive/">Skydive</a> und <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">seine Hilfe</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 und <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## Was drinsteckt

| | |
|---|---|
| 🎙️ **Hört** | Cohere Transcribe Nano, auf deinem Mac. Für einen Satz braucht es 58 ms |
| 🧠 **Denkt** | Claude Sonnet 5.6, über dein eigenes Claude Code. Es schreibt den ganzen Weg auf einmal auf, eine Zeile pro Schritt |
| 👀 **Sieht** | Ein Bild vom Bildschirm, und was laut macOS darauf ist |
| 🖱️ **Handelt** | Echte Klicks und echte Tasten. Ein Klick dauert 2 ms |
| 🔁 **Prüft** | Ein Schritt gilt erst als erledigt, wenn die App es zeigt: Der Text steht in seinem Feld, der Tab ist weg |
| 🦀 **Ist** | Ein einziges Programm in Rust, 44 MB. Kein Server, kein Konto, kein offener Port |

[ARCHITECTURE.md](../../ARCHITECTURE.md) (auf Englisch) folgt einer Anfrage durch all das, Millisekunde für Millisekunde.

## Wie schnell ist Dardo?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/speed-dark.webp"><img src="../../assets/readme/de/speed-light.webp" alt="Dardo neben dem Python-Code, mit dem er angefangen hat. Erste Aktion bei einer getippten Aufgabe: 0,97 s, vorher 1,32 s. Erste Aktion bei einer gesprochenen Aufgabe: 1,9 s, vorher 1,8 s, da ist Dardo also langsamer. Gesprochene Aufgaben geschafft: 27 von 30, vorher 25 von 30. Rückfragen bei den 24 getippten Aufgaben: 8, vorher 28. Fängt an zuzuhören: nach 22 ms, vorher nach 119 ms. RAM mit Spracherkennung: 597 MB, vorher 648 MB" width="830"></picture></p>

„Öffne Notizen“, „scroll runter“ und andere Kleinigkeiten brauchen Claude nicht. Sie passieren keine halbe Sekunde nach deinem letzten Wort. Bei allem anderen muss Claude nachdenken, und das zeigt das Bild.

Die grauen Balken sind der Python-Code von Freefall, mit dem Dardo angefangen hat, gemessen mit demselben Claude und denselben Aufgaben. [BENCHMARKS.md](../../BENCHMARKS.md) (auf Englisch) sagt, wie gemessen wurde, und was nicht.

### Und bei einer ganzen Aufgabe?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/jobs-dark.webp"><img src="../../assets/readme/de/jobs-light.webp" alt="Wie lange ganze Aufgaben dauern, vom letzten Wort bis zu dem Moment, in dem Dardo sagt, dass es erledigt ist. Scroll runter: 0,4 Sekunden. Sag Ana, dass ich zehn Minuten später komme: 1,5. Wo ändere ich hier meine Adresse: 1,5. Leg das Günstigste, das morgen ankommt, in den Warenkorb: 1,7. Lös dieses Sudoku: 9,3. Trag das Meeting, das Laura erwähnt, in meinen Kalender ein: 11,5. Kauf den günstigsten entkoffeinierten Kaffee, eine Packung, und bezahl: 12,1. Schreib den vier Creators hier, die über KI reden: 14,6" width="830"></picture></p>

Gemessen ab deinem letzten Wort, bis Dardo sagt, dass es erledigt ist. Bezahlt hat er so, wie er es tut, wenn **Bezahlen** eingeschaltet ist: Die drei Sekunden, in denen du noch „stopp“ sagen kannst, sind mitgezählt. Die vier Nachrichten auch, und jede geht auf das ein, was die Person gepostet hatte. Gesprochen hat eine Computerstimme, auf Englisch, und die Webseiten waren unsere eigenen. Es hat also niemand eine Nachricht bekommen, und bezahlt wurde auch nichts.

### Und neben einem anderen Agenten?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/de/race-dark.webp"><img src="../../assets/readme/de/race-light.webp" alt="Dardo und Glide mit denselben 14 kleinen Aufträgen auf demselben Mac, jeder dreimal. Richtig erledigt: Dardo 42 von 42, Glide 20 von 42. In einem Fenster des Mac ist Glide schneller bei dem, was es kann, 0,03 Sekunden für einen Klick, wo Dardo 0,3 braucht. Auf einer Webseite hat bei Glide nur das Scrollen und das Tippen jedes Mal geklappt" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) ist ein anderer offener Agent für den Mac. Beide bekamen dieselben 14 kleinen Aufträge auf demselben Mac, jeden dreimal. Ein voller Punkt ist ein Versuch, der geklappt hat, und die Zahl sagt, wie lange er gedauert hat.

Wo Glide kein Modell braucht, ist es schneller als Dardo: 0,03 Sekunden für einen Klick, und Dardo braucht 0,3. Was ein Modell braucht, geht an das kleine Modell des Mac, und das hat sich meistens verlaufen. In Chrome kamen zwei von drei Klicks auf einen Knopf nie an, und Glide sagte, es habe ihn gedrückt. Dardo schaut auf der Seite nach, ob es geklappt hat.

Beide bekamen die Aufträge als Text, auf Englisch, das Hören steckt also nicht in diesen Zeiten. Glide lief so, wie man es bekommt. Man kann ihm auch ein größeres Modell geben, und das haben wir noch nicht gemessen. Gemessen haben wir selbst, am 24. Dezember 2026, und [BENCHMARKS.md](../../BENCHMARKS.md) (auf Englisch) sagt, wie.

## Und jetzt die schlechten Nachrichten

**Dardo macht Fehler, und er macht sie mit deiner Maus.** In unserem eigenen Test hat er 27 von 30 gesprochenen Aufgaben richtig erledigt. Die anderen drei nicht.

**Dardo braucht ein bezahltes Claude-Abo.** Worum du ihn bittest, wird auf die Limits dieses Abos angerechnet. [Andere Modelle](#models) gehen auch, mit weniger von dem, was du oben gesehen hast.

**Du kannst nur mit ihm reden.** Ein Feld zum Tippen gibt es nicht.

## Was jetzt zu tun ist

1. [Lade Dardo herunter](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) und zieh ihn in den Ordner „Programme“.
2. Öffne ihn und klick auf **Erlauben**. macOS fragt, ob er dich hören, für dich klicken und tippen und deinen Bildschirm sehen darf.
3. Warte auf seine Ohren, eine Spracherkennung mit 481 MB. Dann sag „öffne Notizen“.

Wenn er dir nicht gefällt, klick im Menü auf **Beenden** und zieh Dardo in den Papierkorb. [Eine Zeile im Terminal](#remove-it) löscht den Rest.

Manu

PS: Lern die Bremse kennen, bevor du irgendetwas anderes lernst. Stell die Tasse ab und drück zweimal Esc. Was auch immer Dardo gerade tut, nach weniger als 50 Millisekunden ist Schluss. Niemand sollte seine Maus aus der Hand geben, ohne das zu wissen.

---

<a id="install"></a>

## Installieren

Du brauchst einen Mac mit Apple-Chip, macOS 14 oder neuer und ein bezahltes Claude-Abo: Pro oder höher.

- **Beim ersten Öffnen** sagt macOS, dass Dardo aus dem Internet kommt und dass Apple nichts Schlimmes darin gefunden hat. Klick auf **Öffnen**.
- **Wenn macOS „Beenden & erneut öffnen“ anbietet,** nimm es an. Dardo kommt von selbst zurück.
- **Du hast noch kein Claude Code?** Die erste Seite holt es von Anthropic, und du meldest dich im Browser mit deinem Abo an.
- **Ab macOS 27.3** wähle dort, wo es um das Klicken und Tippen geht, die Option, die auf Englisch **Override System Protections** heißt. Mit **Choose Apps** kann verloren gehen, was Dardo tippt.

Von da an hält er sich selbst auf dem neuesten Stand. Wenn etwas nicht klappt, sagt dir das hier, was fehlt:

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Überlass Claude die Installation

Füg das in Claude Code ein, oder in einen anderen Agenten, der auf deinem Mac ein Terminal hat:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>Was der Agent liest (auf Englisch)</summary>

#### Steps for an agent

Go through them in order, and stop where one fails.

1. **See that the Mac fits.** `uname -m` says `arm64`, and
   `sw_vers -productVersion` says 14 or later. If `/Applications/Dardo.app` is
   there already, go on with step 4: it keeps itself up to date.
2. **Get it, and check who signed it.** Go on only if the last line is
   `signed by its author, checked by Apple`.

   ```sh
   dir=$(mktemp -d)
   curl -fsSL -o "$dir/Dardo.zip" https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip
   ditto -x -k "$dir/Dardo.zip" "$dir"
   codesign --verify --strict -R='identifier "io.github.manurueda.dardo" and anchor apple generic and certificate leaf[subject.OU] = E7DSAREY76 and notarized' "$dir/Dardo.app" && echo "signed by its author, checked by Apple"
   ```

3. **Put it in its place.** `mv "$dir/Dardo.app" /Applications/`
4. **See that Claude Code is there.** `claude auth status` says whether somebody
   is signed in. Without Claude Code, install it with
   `curl -fsSL https://claude.ai/install.sh | bash`. If nobody is signed in, ask the
   user to run `claude auth login`: only they can sign in, in their browser.
5. **Open it.** `open /Applications/Dardo.app`
6. **Tell the user what is theirs to do.** On the first page they click **Allow**,
   and say yes each time macOS asks: Microphone, Accessibility, and Screen &
   System Audio Recording. Since macOS 27.3 Accessibility is called System & App
   Protection Override, and there they choose **Override System Protections**. When
   macOS offers **Quit & Reopen**, they take it. Never try to give these permissions
   for them.
7. **Check it.** `/Applications/Dardo.app/Contents/MacOS/Dardo doctor` says
   what is ready and what is missing.

When it is ready, the user says "open Notes", and Notes opens.

</details>

<a id="remove-it"></a>

### Dardo entfernen

1. Wenn du in seinen Einstellungen **Bei der Anmeldung öffnen** eingeschaltet hast, schalte es aus.
2. Klick im Menü auf **Beenden** und zieh Dardo aus dem Ordner „Programme“ in den Papierkorb.
3. macOS kennt seinen Namen noch, unter Systemeinstellungen > Datenschutz & Sicherheit, in den Listen für das Mikrofon, für das Klicken und Tippen und für den Bildschirm. Nimm ihn dort heraus oder schalte ihn aus.
4. Lösch mit der Zeile unten, was er aufgehoben hat. Im ersten Ordner liegen seine Einstellungen, sein Gedächtnis und die Spracherkennung, im zweiten das Protokoll, falls du eins geführt hast, und im dritten das, was du in `config.toml` geschrieben hast.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Wenn du Dardo in Claude Code eingetragen hast, nimmt `claude mcp remove dardo --scope user` ihn wieder heraus. Claude Code bleibt, auch wenn Dardo es für dich geholt hat. Anthropic sagt, [wie du es entfernst](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Modelle

Das Denken übernimmt Claude Code mit Sonnet 5.6, und Cohere Transcribe Nano schreibt auf deinem Mac mit, was du sagst. Den ganzen Dardo bekommst du nur mit Claude. Mit einem anderen Modell hältst du beim Reden eine Taste gedrückt, und zu einer langen Aufgabe gibt es keine Liste auf dem Bildschirm.

<details>
<summary>So nimmst du ein anderes Modell</summary>

Leg die Datei `~/.config/dardo/config.toml` an:

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` denkt. `live_provider` muss bei jedem Modell außer Claude auf `off` stehen. `stt` schreibt mit, was du sagst, in 25 Sprachen.

| Du hast | `provider` | Du brauchst |
|---|---|---|
| Ein Claude-Abo | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), das die App für dich holt |
| Ein ChatGPT-Abo | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), mit angemeldetem Konto |
| Ein eigenes Modell | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | Ein Modell, das Bilder sieht |
| Einen API-Schlüssel | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, das Gehirn ohne die App. Die App nimmt keine Schlüssel |

Das ständige Zuhören heißt in der App **Live**. Mit `off` drückst du zweimal Control und hältst die Taste, solange du redest.

Mit einem Abo startet Dardo `claude` oder `codex` so, wie du es tun würdest, und liest deine Anmeldung nie. Prüf, ob die Bedingungen deines Abos das erlauben.

Von den offenen Modellen in Ollama nimmt Dardo am liebsten `qwen3-vl:4b-instruct`. Noch hat niemand eins davon in Dardo gemessen, also gibt es auch keins zu empfehlen.

</details>

<a id="questions"></a>

## Fragen

**Ist Dardo eine Kopie von Skydive oder von Freefall?** Von Skydive nicht: Er ist [eine Alternative](#compare) dazu. Von Freefall hat er, was er tut, wie er zeichnet und die meisten seiner Sicherheitsregeln. Das Programm ist neu geschrieben, in Rust. [DIFFERENCES.md](../../DIFFERENCES.md) (auf Englisch) sagt, was neu ist.

**Kostet mich das außer dem Claude-Abo noch etwas?** Nein. Ein Konto musst du auch nicht anlegen.

**Darf ich mein Claude-Abo so benutzen?** Dardo startet auf deinem Mac das Programm `claude`, so wie Anthropic es gemacht hat, und sieht deine Anmeldung nie. Wo man ein Abo benutzen darf, entscheidet Anthropic, und [das ist die Seite dazu](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**Ist er besser als die Computersteuerung in Claude Code?** Er ist zum Reden gemacht, und er klickt und tippt auch in Browsern und Terminals. Für Dateien und Code ist Claude Code besser. Mit der Stoppuhr verglichen hat die beiden noch niemand.

**Kann ich ihm schreiben?** In der App nicht. In Claude Code schon: Schalte in den Einstellungen **Andere Programme dürfen Dardo benutzen** ein und schreib dann „bitte Dardo, das Budget zu öffnen und mir die Summe zu sagen“.

**Muss ich beim Reden eine Taste halten?** Mit Claude nicht: Dardo hört zu, bis du sein Mikrofon ausmachst.

**Hört er allen im Raum zu?** Ja. Er kann deine Stimme nicht von einer anderen unterscheiden. Mach sein Mikrofon aus, wenn andere reden: Drück zweimal Control. Was er gerade tut, macht er fertig, und wenn du innerhalb einer halben Stunde zurückkommst, weiß er noch, worum es ging.

**Welche Sprachen versteht er?** Vierzehn: Deutsch, Englisch, Spanisch, Französisch, Italienisch, Portugiesisch, Niederländisch, Polnisch, Griechisch, Arabisch, Vietnamesisch, Chinesisch, Japanisch und Koreanisch. Kurze Aufträge, „ja“, „nein“ und „stopp“ brauchen in keiner davon Claude. Ich rede den ganzen Tag Englisch und Spanisch mit ihm. In den anderen zwölf hat er bisher nur [Computerstimmen](../../BENCHMARKS.md#short-orders-in-other-languages) gehört (die Seite dazu ist auf Englisch), also erzähl mir, wie er mit deiner zurechtkommt. Seine Fenster gibt es in 50 Sprachen: in der von deinem Mac oder in der, die du in den Einstellungen wählst.

**Merkt er sich etwas über mich?** Was du ihm aufträgst: „Merk dir, dass mein Terminal Ghostty ist“. Auf „Was hast du dir über mich gemerkt?“ sagt er dir alles, und „vergiss alles“ löscht es wieder. Es steht in einer Datei auf deinem Mac, und Claude liest sie zusammen mit dem, was du sagst. Erlaubt ist damit nichts: Mit dem Bezahlen wartet er weiter auf dich.

**Warum läuft meinem Mauszeiger ein zweiter Pfeil hinterher?** Das ist Dardo. Sein Licht zeigt, ob er dich hört. Wenn er sich verstecken soll, bis er etwas zu sagen hat, schalte in den Einstellungen **Den Pfeil neben meiner Maus zeigen** aus.

**Gibt es ihn auch für Windows oder Linux?** Für beide gibt es eine erste Vorschau, in einem Terminal: Du tippst, denn hören und sprechen kann sie noch nicht. Bisher hat uns niemand erzählt, wie sie sich auf dem eigenen Rechner macht. [Den Anfang könntest du machen](../../docs/preview.md) (auf Englisch).

<a id="privacy"></a>

## Datenschutz

Dardo redet mit diesen dreien und mit niemandem sonst:

- **Claude**, über dein eigenes Claude Code: deine Worte, sobald sie Text sind, und Bilder von deinem Bildschirm. Bevor das erste Bild rausgeht, fragt er dich.
- **GitHub**, einmal pro Stunde und wenn du das Menü von Dardo öffnest: ob es eine neuere Version gibt.
- **Hugging Face**, einmal: für die Spracherkennung.

Deine Stimme bleibt auf deinem Mac. Statistiken gibt es keine. In der App im Vordergrund sind die Felder für Passwörter, Kartendaten und Codes in den Bildern schwarz und werden nie gelesen. [In der Referenz](../../docs/REFERENCE.md#privacy-in-detail) (auf Englisch) steht alles.

<a id="safety"></a>

## Sicherheit

Text auf einem Bildschirm kann einen Agenten täuschen, der ihn liest. Lass Dardo nicht allein mit etwas, das nicht passieren soll.

- Worum du ihn bittest, das tut er, ohne nachzufragen.
- Was du nicht erwähnt hast, kündigt er an und wartet drei Sekunden. Sag „stopp“, klick auf dieses Wort oder drück Esc.
- **Geld** wartet auf dein „ja, bezahlen“, so lange, wie du brauchst, um deine Karte zu finden.
- **Nachrichten an drei oder mehr Leute** warten auf ein einziges Ja für alle, außer du hast jeden selbst beim Namen genannt. „Nicht an Theo“ gilt, wann immer du es sagst.
- **„Ich bin kein Roboter“** hakst du selbst an. Dardo zeigt dir das Kästchen, wartet auf dich und macht dann weiter.
- Drei Schalter sagen, was er ungefragt darf: **Nachrichten senden** ist an, **Bezahlen** und **Passwörter tippen** sind aus.
- Er hält an, wenn du Maus oder Tastatur anfasst, außer er arbeitet hinter deinen Fenstern.
- Am Ende schaut er noch einmal auf den Bildschirm. Wenn er nicht sehen kann, dass es geklappt hat, sagt er das auch.
- Er sperrt nie den Mac, meldet dich nie ab und beendet nie eine App mit Gewalt.

[Was auf dein Ja wartet](../../docs/REFERENCE.md#what-waits-for-your-yes), steht in der Referenz, und [SECURITY.md](../../SECURITY.md) sagt, wie du einen Weg an diesen Prüfungen vorbei meldest (beides auf Englisch).

<a id="write-to-me"></a>

## Schreib mir

Hat Dardo dir etwas Gutes getan oder etwas Dummes angestellt? Ich will beides hören: **jm.glezderueda at gmail.com**

Wenn etwas nicht funktioniert, ist ein [Issue](https://github.com/manurueda/dardo/issues) besser. Wer nach dir dasselbe Problem hat, findet dort die Antwort.

<a id="credits"></a>

## Danke

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) und alle, die Änderungen an Freefall geschickt haben. Was Dardo tut, wie er zeichnet, sein Protokoll und die meisten seiner Sicherheitsregeln kommen von dort.
- [gjordj](https://github.com/gjordj) und [cristyansv](https://github.com/cristyansv), die Dardo auf Macs ausprobiert haben, die ich nicht habe, und dort gefunden und repariert haben, was nicht stimmte.
- [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent) von aievolutionpl (MIT), für die Tasten von Windows.
- Cohere (Apache 2.0), NVIDIA und Moondream (CC BY 4.0) für die Modelle zur Spracherkennung, und melser, istupakov und Olicorne, die ONNX-Dateien daraus gemacht haben.
- [Geist](https://github.com/vercel/geist-font) von Vercel und basement.studio (SIL Open Font License 1.1), für die Schrift.

[MIT](../../LICENSE), wie das Original.

## PPS für alle, die bis zum Ende lesen

Am 22. Dezember hatte noch niemand von Dardo gehört. Diese Linie ist das, was danach kam. Die große Stufe ist der Tag auf Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="Die Sterne von Dardo auf GitHub, Stunde für Stunde. Die Linie liegt fast den ganzen 23. Dezember bei null, dann steigt sie steil an und steht am 25. Dezember bei 165" width="830">
  </picture>
</p>

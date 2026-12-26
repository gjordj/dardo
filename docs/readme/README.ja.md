<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <b>日本語</b> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/logo-dark.webp"><img src="../../assets/readme/ja/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">両手でコーヒーカップを包んだまま<br>Macを使う方法</h1>

<p align="center">してほしいことをMacに言ってください。Macが画面を見て、クリックして、文字を打って、うまくいったかどうかを確かめます。</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="4,400件を超えるテスト、すべて合格"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="最新バージョン"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="スター"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="macOS 14以降、Appleシリコン搭載のMac用"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Appleの公証済み"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Rustで書かれています"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="MITライセンス"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="ひと息で頼まれた4つのことを、Dardoがこなしていきます。頼みごとは画面の右上にリストで並び、済んだものには線が引かれます" width="830">
  </picture>
  <br><sub>これは絵です。時計を映しながら一発で撮った動画は、次に載せます。</sub>
</p>

Dardoは、声で話しかけて使う、オープンソースのパソコン用エージェントです。声は、お使いのMacの中で動く音声モデルが聞き取ります。考えるときは、すでにお持ちのClaudeかChatGPTのプラン、または自前のモデルを使います。

Dardoは[Walid BoulanouarさんのFreefall](https://github.com/walidboulanouar/freefall)から始まりました。それをRustで独自に書き直したものです。Swiftのアプリの横でPythonのプログラムが動く形だったのが、44MBのプログラム1つになりました。[違いはこちら](../../DIFFERENCES.md)（英語）。

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Mac版をダウンロード</a></b>、または<a href="#let-claude-install-it">Claudeにインストールを頼む</a>。</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/how-dark.webp"><img src="../../assets/readme/ja/how-light.webp" alt="話しかけると、Dardoが画面を見て、やってくれます" width="830"></picture></p>

## こんなことを頼めます

<table>
<tr><th></th><th align="left">こう言うと</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>すぐに</b></td><td>「メモを開いて」</td><td>メモを開きます</td></tr>
<tr><td>「下にスクロールして」</td><td>ページを動かします</td></tr>
<tr><td>「次のタブ」</td><td>次のタブに移ります</td></tr>
<tr><td>「保存を押して」</td><td>その名前のボタンを押します</td></tr>
<tr><td rowspan="2">✍️ <b>書く</b></td><td>「『遅れます』と打って、送って」</td><td>カーソルのある場所に打って、送ります</td></tr>
<tr><td>「木曜の2時で大丈夫だとAnaさんに伝えて」</td><td>Anaさんのメールを探して、返信します</td></tr>
<tr><td rowspan="2">🔎 <b>探す</b></td><td>「Martaさんとのランチはいつ？」</td><td>カレンダーを見て、答えます</td></tr>
<tr><td>「時計がどこにあるか教えて」</td><td>その場所を指します。クリックはしません</td></tr>
<tr><td rowspan="2">📋 <b>長い用事</b></td><td>「電車を探して、カレンダーに入れて、<br>Martaさんに知らせて」</td><td>1つずつ順番に片付けて、<br>リストの済んだものに線を引きます</td></tr>
<tr><td>「このページに書いてあるとおりにやって」</td><td>先に手順を全部読み、できたのを見届けて、<br>リストに1つずつ線を引きます</td></tr>
<tr><td rowspan="2">⏳ <b>見張る</b></td><td>“Tell me when the second tab is done”</td><td>ターミナルのそのタブを見張り、Claude CodeやCodexが終わったときや、<br>何か聞いてきたときに知らせます。今のところ英語かスペイン語で</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>そこに一度だけ入力して、送ります</td></tr>
<tr><td rowspan="2">📌 <b>覚える</b></td><td>「リストに牛乳を入れて」</td><td>書き留めます。<br>リストは画面の隅に小さく残ります</td></tr>
<tr><td>「Safariを使っていると覚えておいて」</td><td>それからは、そのつもりで動きます</td></tr>
<tr><td>💳 <b>払う</b></td><td>「水道代を払って」</td><td>支払いのページへ行き、金額を伝えて、<br>「はい、払って」を待ちます</td></tr>
<tr><td rowspan="2">✋ <b>止める</b></td><td>「キャンセル」</td><td>止まります</td></tr>
<tr><td>Escを2回</td><td>何もかも止めます。50ミリ秒もかかりません</td></tr>
</table>

14の言語がわかります。「メモを開いて」「下にスクロールして」「保存を押して」は、どの言語で言ってもすぐに動きます。 [Dardoに通じる言葉のすべて](../../docs/REFERENCE.md#what-you-can-say)（英語）。

Macをお使いのあなたへ

2日。Skydiveを使ったとき、私のクレジットがもった日数です。

Dardoにクレジットはありません。それに、マウスに近づける前に、コードを1行残らず読むことができます。

手に入るのは、こういうものです。

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/list-dark.webp"><img src="../../assets/readme/ja/list-light.webp" alt="3つ頼めば、 3つともやります。" width="830"></picture>

頼んだことはリストに並び、済むと線が引かれます。作業の途中でもう1つ言えば、それもリストに加わります。止めても、「続けて」と言えば、その続きから始めます。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/write-dark.webp"><img src="../../assets/readme/ja/write-light.webp" alt="話すのはあなた。 打つのはDardo。" width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/mouse-dark.webp"><img src="../../assets/readme/ja/mouse-light.webp" alt="Dardoは作業中。 マウスはあなたの手に。" width="410"></picture>

どのアプリでも、カーソルのある場所に打ちます。終わったら「送って」と言ってください。<br>**ウインドウの裏で作業する**をオンにして、そのまま自分の作業を続けてください。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/cancel-dark.webp"><img src="../../assets/readme/ja/cancel-light.webp" alt="気が変わったら、 3秒以内にどうぞ。" width="830"></picture>

頼まれていないものを送ったり、消したり、閉じたりする前には、ひと言知らせます。「キャンセル」と言えば止まります。待ち方は設定で選べます。1秒から10秒まで待つか、毎回たずねるか、まったく待たないか。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/pay-dark.webp"><img src="../../assets/readme/ja/pay-light.webp" alt="頼まれていないことには、 1円も使いません。" width="830"></picture>

いくらかかるか、誰に払うかを伝えて、待ちます。払うのは「はい、払って」と言われたときだけです。「はい」だけでは、部屋にいるほかの人への返事かもしれないからです。いちいち聞かれたくなければ、設定で**支払う**をオンにしてください。買うように頼んだものは、3秒後に支払いへ進みます。支払いができたかどうかわからないときは、もう一度払う前にたずねます。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/word-dark.webp"><img src="../../assets/readme/ja/word-light.webp" alt="ひと言で足ります。" width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/where-dark.webp"><img src="../../assets/readme/ja/where-light.webp" alt="見つかりませんか？ 指して教えます。" width="410"></picture>

「『メール』と言ったら、メールを開いて」と伝えておけば、それからは「メール」だけで開きます。ひと言で、5つのことを続けてさせることもできます。<br>どこにあるのか聞いてください。丸で囲んで教えます。クリックはしません。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/home-dark.webp"><img src="../../assets/readme/ja/home-light.webp" alt="あなたの声は、 Macから出ません。" width="830"></picture>

声は、Macの中のモデルが文字にします。Claudeに届くのは、その言葉と、必要なときの画面の画像です。いちばん手前のアプリでは、パスワード、カード情報、確認コードの欄は画像の中で黒く塗ってあります。

### 残りは小さなパネル1つに収まります

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Dardoのパネル。今の状態と、ミュートするキーとスイッチ、最後に頼まれたこと、ウインドウの裏で作業するスイッチ、今日使ったトークン、設定、終了" width="460"></picture>

メニューバーの矢印をクリックしてください。最後に頼んだこと、うまくいかなかったこと、今日使った量が見られます。マイクをミュートするには、上のスイッチを使うか、Controlキーを2回押します。やりかけのことは、そのまま続きます。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/window-dark.webp"><img src="../../assets/readme/ja/window-light.webp" alt="Dardoのウインドウ。頼めることのページを開いたところ。左にページの一覧、右に言い方が並び、それぞれに、何をするかの説明と、試すためのボタンがあります" width="830"></picture>

パネルの**設定**で開きます。どんなことを言えるかがそこにまとまっていて、多くには、その場で試せるボタンが付いています。覚えさせた単語、ショートカット、新しいバージョンごとの変更点もあり、これまでに頼んだことは、手順を1つずつたどれます。

</div>

<a id="compare"></a>

## Dardo、Skydive、そのほか

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/hours-dark.webp"><img src="../../assets/readme/ja/hours-light.webp" alt="1週間に何時間、あなたの声を聞けるか。Dardoは168時間すべて。Skydiveは、月500ドルのプランで25時間、200ドルで10時間、100ドルで5時間" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 無料</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 手持ちのプランで動く</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ 声がパソコンの外に出ない</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 キーを押し続けなくていい</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ 作業中もマウスを自分で使える</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ ライブ映像ではなく画像を送る</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Appleが確認済み</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 コードが公開されている</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 ヨーロッパで使える</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ 文字を打っても頼める</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windowsで使える</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 ゲームや動画に使える</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ はい &nbsp; 🟡 一部だけ、または自分で設定すれば &nbsp; ❌ いいえ

ゲームや動画に使いたいなら、**Skydiveをどうぞ**。

メーターを気にせず一日中Macに話しかけたいなら、または自分の声を家から出したくないなら、**Dardoをどうぞ**。

<sub>Dardoに頼んだことは、Claudeのプランの利用上限に数えられます。声を聞いているだけなら、数えられません。ここに書いた事実は、2026年12月24日の時点で、それぞれのプロジェクトのページにあったものです：<a href="https://openai.com/index/meet-skydive/">Skydive</a>とその<a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">ヘルプ</a>、<a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1、<a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12、<a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2。</sub>

## Dardoの中身

| | |
|---|---|
| 🎙️ **聞く** | Cohere Transcribe Nano。Macの中で動きます。1文に58ミリ秒 |
| 🧠 **考える** | Claude Sonnet 5.6。お使いのClaude Codeを通して動きます。<br>最後までの手順を一度に、1つにつき1行で書きます |
| 👀 **見る** | 画面の画像と、そこに何があるかを教えるmacOSの情報 |
| 🖱️ **動かす** | 本物のクリックと本物のキー入力。クリック1回に2ミリ秒 |
| 🔁 **見直す** | アプリの画面に表れて、はじめて1つの手順が済んだことになります。<br>文字が欄に入っている、タブが閉じている、など |
| 🦀 **正体** | Rustで書いた44MBのプログラム1つ。サーバーなし、アカウントなし、開いたポートなし |

[ARCHITECTURE.md](../../ARCHITECTURE.md)（英語）では、1つの頼みごとがこの全部を通っていく様子を、1ミリ秒ずつ追っています。

## どのくらい速い？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/speed-dark.webp"><img src="../../assets/readme/ja/speed-light.webp" alt="Dardoと、もとになったPythonのコード。文字で頼んで最初の操作まで：0.97秒、もとは1.32秒。声で頼んで最初の操作まで：1.9秒、もとは1.8秒で、ここはDardoのほうが遅い。声で頼んでうまくいった数：30件中27件、もとは30件中25件。文字で頼んだ24件で質問してきた回数：8回、もとは28回。聞き始めるまで：22ミリ秒、もとは119ミリ秒。音声モデルを含むメモリ：597MB、もとは648MB" width="830"></picture></p>

「メモを開いて」や「下にスクロールして」のような小さなことに、Claudeは要りません。言い終えてから0.5秒以内に動きます。それ以外はClaudeが考える必要があり、図に出ているのはその時間です。

灰色の棒は、DardoのもとになったFreefallのPythonコードです。同じClaudeに、同じ仕事をさせました。どう測ったか、何を測っていないかは[BENCHMARKS.md](../../BENCHMARKS.md)（英語）にあります。

### では、仕事をまるごと頼んだら？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/jobs-dark.webp"><img src="../../assets/readme/ja/jobs-light.webp" alt="仕事をまるごと頼んだときにかかる時間。言い終えてから、終わったとDardoが言うまで。下にスクロールして：0.4秒。10分遅れるとAnaさんに伝えて：1.5秒。このページのどこで住所を変えられる：1.5秒。明日届く中でいちばん安いのをカートに入れて：1.7秒。この数独を解いて：9.3秒。Lauraさんが言っている打ち合わせをカレンダーに入れて：11.5秒。いちばん安いデカフェを1袋買って、支払って：12.1秒。ここでAIの話をしているクリエイター4人にメッセージを書いて：14.6秒" width="830"></picture></p>

言い終えてから、終わったとDardoが言うまでの時間です。支払いは**支払う**をオンにしたときのやり方で、まだ「キャンセル」と言える3秒もこの中に入っています。4通のメッセージも入っていて、どれも相手の投稿に触れた内容です。頼んだのはコンピュータの声で、言葉は英語、ページは自作です。だから誰にも何も届いていませんし、お金も動いていません。

### では、ほかのエージェントと並べたら？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ja/race-dark.webp"><img src="../../assets/readme/ja/race-light.webp" alt="DardoとGlideに、同じMacで、同じ14の小さな指示を3回ずつ。うまくいった回数は、Dardoが42回中42回、Glideが42回中20回。Macのウインドウでは、できることならGlideのほうが速く、クリックに0.03秒、Dardoは0.3秒。Webページで毎回うまくいったのは、スクロールと文字の入力だけ" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide)も、Mac用のオープンなエージェントです。同じMacで、同じ14の小さな指示を、どちらにも3回ずつ出しました。塗りつぶした丸はうまくいった回、数字はかかった時間です。

モデルが要らないところでは、GlideはDardoより速いです。クリックにGlideは0.03秒、Dardoは0.3秒かかります。モデルが要ることはMacに入っている小さなモデルに回され、そちらはたいてい道に迷いました。Chromeでは、ボタンへの3回のクリックのうち2回が届かなかったのに、Glideは押したと言いました。Dardoはページを見て、うまくいったかどうかを確かめます。

指示はどちらにも英語の文字で渡したので、聞き取りの時間は入っていません。Glideは手を加えずに動かしました。もっと大きなモデルを使わせることもできますが、それはまだ測っていません。これは2026年12月24日に私たち自身が測ったもので、測り方は[BENCHMARKS.md](../../BENCHMARKS.md)（英語）にあります。

## さて、悪い知らせです

**間違えます。しかも、あなたのマウスで。** 私たちのテストでは、声で頼んだ30件のうち27件がうまくいきました。残りの3件はだめでした。

**Claudeの有料プランが必要です。** 頼んだことは、そのプランの利用上限に数えられます。[ほかのモデル](#models)でも動きますが、ここまでに見たことの一部ができなくなります。

**声でしか頼めません。** 文字を打つ場所はありません。

## 次にすること

1. [Dardoをダウンロード](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip)して、「アプリケーション」フォルダにドラッグします。
2. 開いて、**許可**をクリックします。声を聞いてよいか、代わりにクリックや文字入力をしてよいか、画面を見てよいかを、macOSがたずねます。
3. 耳が届くのを待ちます。481MBの音声モデルです。届いたら「メモを開いて」と言ってください。

気に入らなければ、パネルの**終了**をクリックして、Dardoをゴミ箱に入れてください。残りは[ターミナルで1行](#remove-it)打てば消えます。

Manu

追伸：何よりも先に、ブレーキを覚えてください。カップを置いて、Escを2回押します。Dardoが何をしていても、50ミリ秒もかからずに止まります。それを知らずに、マウスを人に預けるものではありません。

---

<a id="install"></a>

## インストール

必要なのは、Appleシリコンを搭載したMac、macOS 14以降、そしてClaudeの有料プラン（Pro以上）です。

- **初めて開くとき**、インターネットから来たものであることと、Appleが調べて悪いものは見つからなかったことを、macOSが知らせます。**開く**をクリックしてください。
- **macOSに「終了して再度開く」と出たら**、それを選んでください。Dardoはひとりでに戻ってきます。
- **Claude Codeをまだお持ちでなければ**、最初のページがAnthropicから取ってきます。プランへのサインインは、ブラウザでしてください。
- **macOS 27.3以降では**、クリックと文字入力の許可を求められたら、英語で**Override System Protections**という名前の項目を選んでください。英語で**Choose Apps**という名前のほうにすると、Dardoの打った文字が届かないことがあります。

そのあとは、Dardoが自分で最新の状態を保ちます。うまく動かないときは、次の1行で、何が足りないかがわかります。

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Claudeにインストールを頼む

次の文を、Claude Codeか、お使いのMacでターミナルを使えるエージェントに貼り付けてください。

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>エージェントが読むもの（英語）</summary>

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

### 削除する

1. 設定で**ログイン時に開く**をオンにしていたら、オフにします。
2. パネルの**終了**をクリックして、Dardoを「アプリケーション」からゴミ箱にドラッグします。
3. macOSには、まだDardoの名前が残っています。「システム設定」>「プライバシーとセキュリティ」の、マイク、クリックと文字入力、画面のそれぞれのリストです。そこから外すか、オフにしてください。
4. Dardoが保存していたものは、下の1行で消します。1つ目のフォルダには設定と記憶と音声モデル、2つ目には記録（残すようにしていた場合）、3つ目には`config.toml`に書いたことが入っています。

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Claude CodeにDardoを追加していたら、`claude mcp remove dardo --scope user`で外せます。Claude Codeは、Dardoが入れた場合でも残ります。[その消し方](https://code.claude.com/docs/en/setup#uninstall-claude-code)（英語）はAnthropicが説明しています。

<a id="models"></a>

## モデル

考えるのはClaude Codeで動くSonnet 5.6、話した言葉をMacの中で文字にするのはCohere Transcribe Nanoです。Dardoの全部が使えるのは、Claudeのときだけです。ほかのモデルでは、話す間キーを押し続けます。長い頼みごとをしても、画面にリストは出ません。

<details>
<summary>ほかのモデルを使うには</summary>

`~/.config/dardo/config.toml`というファイルを作ります。

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider`が考えます。`live_provider`は、Claude以外のモデルでは必ずoffにします。`stt`は、話した言葉を文字にします。この`parakeet:ultra`が知っているのはヨーロッパの25の言語で、日本語は入っていません。日本語で話すなら、`stt`の行は書かないでください。そうすれば、いつものCohere Transcribe Nanoが聞き取ります。

| お持ちのもの | `provider` | 必要なもの |
|---|---|---|
| Claudeのプラン | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com)。アプリが取ってきます |
| ChatGPTのプラン | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex)。サインインしておきます |
| 自前のモデル | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | 画像を見られるモデル |
| APIキー | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`。アプリなしの、頭脳だけのものです。アプリはキーを受け付けません |

ずっと聞いている状態を、アプリでは**Live**と呼びます。`off`のときは、Controlキーを2回押し、2回目は話し終わるまで押したままにします。

プランを使う場合、Dardoは`claude`や`codex`を、手で起動するときと同じように起動します。どうサインインしているかを読むことはありません。プランの規約で認められているかどうかは、ご自分で確かめてください。

Ollamaのオープンなモデルの中では、Dardoは`qwen3-vl:4b-instruct`を選びます。ただ、Dardoで測った人はまだいないので、おすすめできるものはありません。

</details>

<a id="questions"></a>

## 質問

**SkydiveかFreefallのコピーですか？** Skydiveのコピーではありません。その[代わりになるもの](#compare)です。Freefallから受け継いだのは、できること、画面への描き方、そして安全のための決まりのほとんどです。プログラムはRustで新しく書きました。何が新しいかは[DIFFERENCES.md](../../DIFFERENCES.md)（英語）にあります。

**Claudeのプランのほかに、お金はかかりますか？** かかりません。アカウントを作る必要もありません。

**Claudeのプランを、こんなふうに使っていいのですか？** Dardoは、お使いのMacの`claude`というプログラムを、Anthropicが作ったままの形で起動します。サインインの中身を見ることはありません。プランをどこで使ってよいかを決めるのはAnthropicで、[これがそのページ](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)（英語）です。

**Claude Codeのコンピュータ操作より優れていますか？** Dardoは話しかけて使うために作られていて、ブラウザやターミナルでもクリックや文字入力をします。ファイルやコードのことなら、Claude Codeのほうが上です。どちらが速いかを測った人は、まだいません。

**文字を打って頼めますか？** アプリではできません。Claude Codeからならできます。設定で**ほかのプログラムからDardoを使う**をオンにして、「Dardoに頼んで、予算表を開いて合計を教えて」と書いてください。

**話す間、キーを押していないといけませんか？** Claudeなら必要ありません。ミュートするまで聞いています。

**部屋にいる全員の声を聞いているのですか？** はい。あなたの声とほかの人の声の区別がつきません。ほかの人が話すときは、Controlキーを2回押してミュートしてください。やりかけのことは終わらせます。30分以内に戻れば、何の話をしていたかもまだ覚えています。

**どの言語がわかりますか？** 14の言語です。日本語、英語、スペイン語、フランス語、ドイツ語、イタリア語、ポルトガル語、オランダ語、ポーランド語、ギリシャ語、アラビア語、ベトナム語、中国語、韓国語。短い指示と「はい」「いいえ」「止めて」は、どの言語でもClaudeなしで通じます。私は一日中、英語とスペイン語で話しかけています。日本語を含むほかの12の言語では、Dardoはまだ[コンピュータの声](../../BENCHMARKS.md#short-orders-in-other-languages)（ページは英語）しか聞いたことがありません。あなたの声ではどうだったか、教えてください。ウインドウは50の言語に対応しています。Macと同じ言語で表示され、設定で変えられます。

**私のことを覚えますか？** 覚えてと言われたことは覚えます。たとえば「ターミナルはGhosttyだと覚えておいて」。「私のことで何を覚えてる？」と聞けば全部教え、「全部忘れて」と言えば消します。お使いのMacのファイル1つに入っていて、Claudeは話しかけられた言葉と一緒にそれを読みます。覚えたことが何かの許可になることはありません。支払いは、これまでどおり返事を待ちます。

**ポインタについてくる2つ目の矢印は何ですか？** それがDardoです。声が聞こえているかどうかが、光でわかります。言うことがあるときだけ姿を見せるようにするには、設定で**マウスの横に矢印を出す**をオフにしてください。

**Windows版やLinux版はありますか？** どちらにも最初のプレビュー版があります。ターミナルで動き、文字を打って頼みます。声はまだありません。自分のパソコンでどうだったかを教えてくれた人は、まだいません。[最初の1人になれます](../../docs/preview.md)（英語）。

<a id="privacy"></a>

## プライバシー

Dardoがやり取りする相手は、次の3つだけです。

- **Claude**：お使いのClaude Codeを通して、文字になった言葉と、画面の画像を送ります。最初の画像を送る前に、送ってよいかたずねます。
- **GitHub**：1時間に1回と、パネルを開いたとき。新しいバージョンがあるかどうかを見ます。
- **Hugging Face**：1回だけ。音声モデルを取ってきます。

あなたの声はMacから出ません。統計は取っていません。いちばん手前のアプリでは、パスワード、カード情報、確認コードの欄は画像の中で黒く塗られ、読まれることもありません。全部、[詳しい説明](../../docs/REFERENCE.md#privacy-in-detail)（英語）に書いてあります。

<a id="safety"></a>

## 安全

画面の文章は、それを読むエージェントをだますことがあります。されては困ることがあるときは、Dardoをひとりにしないでください。

- 頼まれたことは、聞き返さずにやります。
- 頼まれていないことは、先に知らせて3秒待ちます。止めたいときは、「キャンセル」と言うか、その言葉をクリックするか、Escを押してください。
- **お金**は、「はい、払って」と言われるまで待ちます。カードを探している間、いつまででも。
- **3人以上へのメッセージ**は、全員分まとめて1回の「はい」を待ちます。全員の名前を自分で言ったときは、待ちません。「Theoさんには送らないで」は、いつ言っても効きます。
- 「**私はロボットではありません**」のチェックは、あなたが入れます。Dardoはその場所を示して待ち、終わったら続けます。
- 聞かずにやってよいことは、3つのスイッチで決まります。最初は、**メッセージを送る**がオン、**支払う**と**パスワードを入力する**がオフです。
- マウスやキーボードに触れると、止まります。ウインドウの裏で作業しているときは別です。
- 終わりにもう一度、画面を見ます。うまくいったことが確かめられなければ、そう言います。
- Macをロックすること、ログアウトさせること、アプリを強制終了することは、決してありません。

[「はい」を待つもの](../../docs/REFERENCE.md#what-waits-for-your-yes)は詳しい説明に、こうした確認をすり抜ける方法を見つけたときの知らせ方は[SECURITY.md](../../SECURITY.md)にあります（どちらも英語）。

<a id="write-to-me"></a>

## お便りください

Dardoは何か役に立ちましたか。それとも、ばかなことをしましたか。どちらも聞かせてください：**jm.glezderueda at gmail.com**

うまく動かないところがあれば、[issue](https://github.com/manurueda/dardo/issues)のほうが助かります。同じことで困った次の人が、そこで答えを見つけられます。

<a id="credits"></a>

## お世話になった方々

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall)さんと、Freefallに変更を送ったすべての方々。できること、画面への描き方、プロトコル、安全のための決まりのほとんどは、そこから来ています。
- [gjordj](https://github.com/gjordj)さんと[cristyansv](https://github.com/cristyansv)さん。私が持っていないMacでDardoを試し、そこで悪いところを見つけて、直してくれました。
- aievolutionplさんの[Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent)（MIT）。Windowsのキーの扱いは、ここからです。
- 音声モデルのCohere（Apache 2.0）、NVIDIAとMoondream（CC BY 4.0）。そのONNXファイルを作ってくれたmelserさん、istupakovさん、Olicorneさん。
- Vercelとbasement.studioの[Geist](https://github.com/vercel/geist-font)（SIL Open Font License 1.1）。文字の形をもらいました。

元のFreefallと同じ[MIT](../../LICENSE)ライセンスです。

## 最後まで読んでくださった方へ、追伸をもう1つ

12月22日には、Dardoのことは誰も知りませんでした。この線は、そのあとに起きたことです。大きな段は、Hacker Newsに載った日です。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="GitHubでのDardoのスターの数、1時間ごと。12月23日はほとんどの間0で、そのあと急に上がり、12月25日には165になっています" width="830">
  </picture>
</p>

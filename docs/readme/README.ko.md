<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <b>한국어</b> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/logo-dark.webp"><img src="../../assets/readme/ko/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">커피잔을 두 손으로 감싼 채<br>Mac을 쓰는 방법</h1>

<p align="center">Mac에게 할 일을 말해 보세요. 화면을 보고, 클릭하고, 글자를 입력하고, 제대로 됐는지까지 확인해요.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="4,400개가 넘는 테스트, 모두 통과"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="최신 버전"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="스타"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="macOS 14 이상, Apple Silicon Mac용"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Apple의 공증을 받았어요"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Rust로 만들었어요"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="MIT 라이선스"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="한꺼번에 부탁한 네 가지 일을 Dardo가 해내요. 할 일은 화면 오른쪽 위에 목록으로 뜨고, 끝난 일에는 줄이 그어져요" width="830">
  </picture>
  <br><sub>이건 그림이에요. 시계를 켜 놓고 한 번에 찍은 영상은 이어서 올릴게요.</sub>
</p>

Dardo는 말로 시키는 오픈 소스 컴퓨터 에이전트예요. 말은 Mac 안에서 돌아가는 음성 모델이 알아듣고, 생각은 이미 쓰고 있는 Claude나 ChatGPT 요금제로 해요. 직접 마련한 모델을 써도 돼요.

Dardo는 [Walid Boulanouar의 Freefall](https://github.com/walidboulanouar/freefall)에서 출발했고, 그걸 Rust로 따로 다시 쓴 프로그램이에요. Swift 앱 옆에서 Python 프로그램이 돌아가던 것이 44MB짜리 프로그램 하나가 됐어요. [무엇이 다른지 보기](../../DIFFERENCES.md)(영어).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Mac용 다운로드</a></b>, 또는 <a href="#let-claude-install-it">Claude에게 설치 맡기기</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/how-dark.webp"><img src="../../assets/readme/ko/how-light.webp" alt="말하면, 화면을 보고, 해 줘요" width="830"></picture></p>

## 이런 걸 부탁할 수 있어요

<table>
<tr><th></th><th align="left">이렇게 말하면</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>바로</b></td><td>“메모 열어 줘”</td><td>메모를 열어요</td></tr>
<tr><td>“아래로 스크롤해 줘”</td><td>페이지를 움직여요</td></tr>
<tr><td>“다음 탭”</td><td>다음 탭으로 가요</td></tr>
<tr><td>“저장 눌러 줘”</td><td>그 이름의 버튼을 눌러요</td></tr>
<tr><td rowspan="2">✍️ <b>쓰기</b></td><td>“늦는다고 써서 보내 줘”</td><td>커서가 있는 곳에 써서 보내요</td></tr>
<tr><td>“Ana한테 목요일 두 시 괜찮다고 해 줘”</td><td>Ana의 메일을 찾아 답장해요</td></tr>
<tr><td rowspan="2">🔎 <b>찾기</b></td><td>“Marta랑 점심 약속 언제야?”</td><td>캘린더를 보고 알려 줘요</td></tr>
<tr><td>“시계가 어디 있는지 보여 줘”</td><td>그곳을 가리켜요. 클릭은 하지 않아요</td></tr>
<tr><td rowspan="2">📋 <b>긴 작업</b></td><td>“기차편 찾아서 캘린더에 넣고<br>Marta한테 알려 줘”</td><td>하나씩 차례대로 하고, 끝난 건 목록에서 줄을 그어요</td></tr>
<tr><td>“이 페이지에 적힌 대로 해 줘”</td><td>먼저 단계를 모두 읽고,<br>제대로 된 걸 확인할 때마다 목록에서 줄을 그어요</td></tr>
<tr><td rowspan="2">⏳ <b>지켜보기</b></td><td>“Tell me when the second tab is done”</td><td>터미널의 그 탭을 지켜보다가 Claude Code나 Codex가 끝나거나<br>뭔가 물어보면 알려 줘요. 지금은 영어나 스페인어로만 돼요</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>거기에 한 번 입력하고 보내요</td></tr>
<tr><td rowspan="2">📌 <b>기억</b></td><td>“목록에 우유 적어 줘”</td><td>적어 둬요. 목록은 화면 구석에 작게 떠 있어요</td></tr>
<tr><td>“내가 Safari를 쓴다는 걸 기억해 줘”</td><td>그때부터는 거기에 맞춰요</td></tr>
<tr><td>💳 <b>결제</b></td><td>“수도 요금 내 줘”</td><td>납부 페이지로 가서 얼마인지 알려 주고,<br>“네, 결제해 주세요”를 기다려요</td></tr>
<tr><td rowspan="2">✋ <b>멈추기</b></td><td>“취소해 주세요”</td><td>멈춰요</td></tr>
<tr><td>Esc 두 번</td><td>전부 멈춰요. 50밀리초도 안 걸려요</td></tr>
</table>

14개 언어를 알아들어요. “메모 열어 줘”, “아래로 스크롤해 줘”, “저장 눌러 줘”는 어떤 언어로 말해도 바로 돼요. [Dardo가 알아듣는 말 전부](../../docs/REFERENCE.md#what-you-can-say)(영어).

Mac을 쓰시는 분께

이틀. Skydive를 썼을 때 제 크레딧은 딱 그만큼 갔어요.

Dardo에는 크레딧이 없어요. 그리고 마우스를 맡기기 전에, 코드를 한 줄도 빠짐없이 읽어 볼 수 있어요.

여러분이 받는 건 이런 거예요.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/list-dark.webp"><img src="../../assets/readme/ko/list-light.webp" alt="세 가지를 부탁하면 세 가지를 다 해요." width="830"></picture>

부탁한 일은 목록으로 뜨고, 끝나면 줄이 그어져요. 일하는 동안 하나 더 말하면 그것도 목록에 들어가요. 멈췄다가 “계속해 줘”라고 하면 하던 데서부터 이어서 해요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/write-dark.webp"><img src="../../assets/readme/ko/write-light.webp" alt="말은 내가 하고 글은 Dardo가 써요." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/mouse-dark.webp"><img src="../../assets/readme/ko/mouse-light.webp" alt="일은 Dardo가 하고 마우스는 내가 써요." width="410"></picture>

어떤 앱에서든 커서가 있는 곳에 써요. 다 쓰면 “보내 줘”라고 하세요.<br>**내 창 뒤에서 일하기**를 켜고, 하던 일을 계속하세요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/cancel-dark.webp"><img src="../../assets/readme/ko/cancel-light.webp" alt="마음 바꿀 시간, 3초 드려요." width="830"></picture>

부탁하지 않은 것을 보내거나, 지우거나, 닫기 전에는 먼저 말해 줘요. “취소해 주세요” 한마디면 멈춰요. 얼마나 기다릴지는 설정에서 골라요. 1초에서 10초까지 기다리거나, 매번 물어보거나, 아예 기다리지 않거나요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/pay-dark.webp"><img src="../../assets/readme/ko/pay-light.webp" alt="말하지 않은 돈은 한 푼도 안 써요." width="830"></picture>

얼마인지, 누구에게 가는지 알려 주고 기다려요. “네, 결제해 주세요”라고 해야만 결제해요. “네”만으로는 방에 있는 다른 사람한테 한 대답일 수도 있으니까요. 매번 묻는 게 번거롭다면 설정에서 **결제하기**를 켜세요. 그러면 사 달라고 한 것은 3초 뒤에 결제돼요. 결제가 됐는지 알 수 없으면 다시 결제하기 전에 물어봐요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/word-dark.webp"><img src="../../assets/readme/ko/word-light.webp" alt="한마디면 돼요." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/where-dark.webp"><img src="../../assets/readme/ko/where-light.webp" alt="못 찾겠어요? Dardo가 가리켜요." width="410"></picture>

“메일이라고 하면, 메일을 열어 줘”라고 말해 두세요. 그때부터는 “메일”이라고만 해도 열려요. 말 한마디로 다섯 가지 일을 줄줄이 시킬 수도 있어요.<br>어디 있는지 물어보세요. 동그라미를 그려서 알려 주고, 클릭은 하지 않아요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/home-dark.webp"><img src="../../assets/readme/ko/home-light.webp" alt="내 목소리는 Mac에 남아요." width="830"></picture>

Mac에 있는 모델이 목소리를 글로 바꿔요. Claude에게는 그 글이 가고, 필요할 때는 화면 이미지도 가요. 맨 앞에 있는 앱의 비밀번호, 카드 정보, 인증 코드 칸은 이미지에서 검게 가려져 있어요.

### 나머지는 작은 패널 하나에 다 들어가요

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="Dardo의 패널. 지금 상태, 음소거하는 키와 스위치, 마지막으로 부탁받은 일, 창 뒤에서 일하게 하는 스위치, 오늘 쓴 토큰, 설정, 종료" width="460"></picture>

메뉴 막대의 화살표를 클릭하세요. 마지막으로 부탁한 일, 잘 안 된 일, 오늘 쓴 양이 보여요. 위쪽 스위치로 마이크를 음소거할 수 있고, Control 키를 두 번 눌러도 돼요. 하던 일은 계속해요.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/window-dark.webp"><img src="../../assets/readme/ko/window-light.webp" alt="Dardo의 창. 할 수 있는 말을 모은 페이지가 열려 있어요. 왼쪽에는 페이지 목록, 오른쪽에는 할 수 있는 말이 있고, 말마다 무슨 일을 하는지와 해 보는 버튼이 있어요" width="830"></picture>

패널의 **설정**을 누르면 열려요. 할 수 있는 말이 거기 다 있고, 바로 해 볼 수 있게 버튼이 달린 것도 많아요. 가르쳐 준 단어와 단축어, 새 버전마다 달라진 점도 거기 있고, 지금까지 부탁한 일은 한 단계씩 되짚어 볼 수 있어요.

</div>

<a id="compare"></a>

## Dardo, Skydive, 그리고 나머지

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/hours-dark.webp"><img src="../../assets/readme/ko/hours-light.webp" alt="일주일에 몇 시간 동안 내 말을 들을 수 있는지. Dardo는 168시간 전부. Skydive는 월 500달러 요금제로 25시간, 200달러로 10시간, 100달러로 5시간" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 무료</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 이미 쓰는 요금제로 작동해요</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ 목소리가 컴퓨터 밖으로 나가지 않아요</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 키를 누르고 있지 않아도 돼요</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ 작업 중에도 마우스를 쓸 수 있어요</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ 실시간 영상이 아니라 이미지를 보내요</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Apple이 확인했어요</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 코드가 공개되어 있어요</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 유럽에서 쓸 수 있어요</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ 글로도 시킬 수 있어요</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows에서 쓸 수 있어요</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 게임과 영상에 쓸 수 있어요</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ 네 &nbsp; 🟡 일부만, 또는 직접 설정하면 &nbsp; ❌ 아니요

게임이나 영상에 쓸 거라면 **Skydive를 고르세요**.

미터기를 보지 않고 하루 종일 Mac에게 말을 걸고 싶거나, 목소리가 집 밖으로 나가면 안 된다면 **Dardo를 고르세요**.

<sub>Dardo에게 부탁한 일은 Claude 요금제의 사용 한도에 들어가요. 듣고만 있는 건 들어가지 않아요. 여기 적은 사실은 2026년 12월 24일에 각 프로젝트의 페이지에 있던 내용이에요: <a href="https://openai.com/index/meet-skydive/">Skydive</a>와 <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">그 도움말</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12, <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## Dardo 속에 든 것

| | |
|---|---|
| 🎙️ **듣기** | Cohere Transcribe Nano. Mac 안에서 돌아가요. 한 문장에 58밀리초 |
| 🧠 **생각** | Claude Sonnet 5.6. 이미 쓰고 있는 Claude Code를 통해서 돌아가요.<br>끝까지 가는 길을 한꺼번에, 한 단계에 한 줄씩 적어요 |
| 👀 **보기** | 화면 이미지, 그리고 화면에 무엇이 있는지 macOS가 알려 주는 내용 |
| 🖱️ **동작** | 진짜 클릭과 진짜 키 입력. 클릭 한 번에 2밀리초 |
| 🔁 **확인** | 앱에 나타나야 한 단계가 끝난 거예요. 글자가 칸에 들어갔다든지, 탭이 닫혔다든지 |
| 🦀 **정체** | Rust로 쓴 44MB짜리 프로그램 하나. 서버도, 계정도, 열린 포트도 없어요 |

[ARCHITECTURE.md](../../ARCHITECTURE.md)(영어)는 부탁 하나가 이 모든 곳을 지나가는 길을 1밀리초씩 따라가요.

## 얼마나 빠른가요?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/speed-dark.webp"><img src="../../assets/readme/ko/speed-light.webp" alt="Dardo와 그 출발점이 된 Python 코드. 글로 시켰을 때 첫 동작까지: 0.97초, 전에는 1.32초. 말로 시켰을 때 첫 동작까지: 1.9초, 전에는 1.8초라서 여기서는 Dardo가 더 느려요. 말로 시켜서 제대로 된 일: 30개 중 27개, 전에는 30개 중 25개. 글로 시킨 일 24개를 하면서 질문한 횟수: 8번, 전에는 28번. 듣기 시작할 때까지: 22밀리초, 전에는 119밀리초. 음성 모델을 포함한 메모리: 597MB, 전에는 648MB" width="830"></picture></p>

“메모 열어 줘”, “아래로 스크롤해 줘” 같은 작은 일에는 Claude가 필요 없어요. 말이 끝나고 0.5초 안에 돼요. 나머지는 Claude가 생각해야 하고, 그림에 나온 게 그 시간이에요.

회색 막대는 Dardo의 출발점이 된 Freefall의 Python 코드예요. 같은 Claude에게 같은 일을 시켰어요. 어떻게 쟀는지, 무엇을 재지 않았는지는 [BENCHMARKS.md](../../BENCHMARKS.md)(영어)에 있어요.

### 그럼 일을 통째로 맡기면요?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/jobs-dark.webp"><img src="../../assets/readme/ko/jobs-light.webp" alt="일을 통째로 맡겼을 때 걸리는 시간. 말이 끝난 순간부터 Dardo가 다 됐다고 할 때까지. 아래로 스크롤해 줘: 0.4초. Ana한테 10분 늦는다고 전해 줘: 1.5초. 이 페이지에서 주소는 어디서 바꿔: 1.5초. 내일 도착하는 것 중에 제일 싼 걸 장바구니에 담아 줘: 1.7초. 이 스도쿠 풀어 줘: 9.3초. Laura가 말한 회의를 캘린더에 넣어 줘: 11.5초. 제일 싼 디카페인 원두 한 봉지 사고 결제까지 해 줘: 12.1초. 여기서 AI 이야기를 하는 크리에이터 네 명한테 메시지 써 줘: 14.6초" width="830"></picture></p>

말이 끝난 순간부터 Dardo가 다 됐다고 할 때까지 걸린 시간이에요. 결제는 **결제하기**를 켰을 때처럼 했으니, 아직 “취소해 주세요”라고 할 수 있는 3초도 여기에 들어 있어요. 메시지 네 통도 들어 있는데, 하나하나 그 사람이 올린 글을 두고 쓴 거예요. 시킨 건 컴퓨터 목소리였고, 말은 영어였고, 페이지는 저희가 만든 거였어요. 그래서 메시지를 받은 사람도 없고, 나간 돈도 없어요.

### 다른 에이전트와 나란히 놓으면요?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/ko/race-dark.webp"><img src="../../assets/readme/ko/race-light.webp" alt="Dardo와 Glide에게 같은 Mac에서 같은 작은 명령 14개를 세 번씩 시켰어요. 제대로 된 횟수는 Dardo가 42번 중 42번, Glide가 42번 중 20번. Mac의 창에서는 할 수 있는 일이라면 Glide가 더 빨라서, 클릭 한 번에 0.03초, Dardo는 0.3초. 웹페이지에서 매번 제대로 된 건 스크롤과 글자 입력뿐" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide)도 Mac용 오픈 소스 에이전트예요. 둘 다 같은 Mac에서 같은 작은 명령 14개를 세 번씩 받았어요. 꽉 찬 점은 제대로 된 시도이고, 숫자는 걸린 시간이에요.

모델이 필요 없는 일에서는 Glide가 Dardo보다 빨라요. 클릭 한 번에 Glide는 0.03초, Dardo는 0.3초가 걸려요. 모델이 필요한 일은 Mac에 들어 있는 작은 모델에게 넘어가는데, 그 모델은 대개 길을 잃었어요. Chrome에서는 버튼을 클릭한 세 번 중 두 번이 닿지 않았는데도, Glide는 눌렀다고 했어요. Dardo는 페이지를 보고 제대로 됐는지 확인해요.

명령은 둘 다 영어로 된 글로 받았으니, 듣는 시간은 들어 있지 않아요. Glide는 받은 그대로 돌렸어요. 더 큰 모델을 붙일 수도 있는데, 그건 아직 재 보지 않았어요. 2026년 12월 24일에 저희가 직접 잰 거고, 방법은 [BENCHMARKS.md](../../BENCHMARKS.md)(영어)에 있어요.

## 이제 나쁜 소식이에요

**실수를 해요. 그것도 여러분의 마우스로요.** 저희 테스트에서는 말로 시킨 일 30개 중 27개를 제대로 했어요. 나머지 세 개는 못 했어요.

**Claude 유료 요금제가 필요해요.** 부탁한 일은 그 요금제의 사용 한도에 들어가요. [다른 모델](#models)로도 돌아가지만, 위에서 본 것 중에 안 되는 게 생겨요.

**말로만 시킬 수 있어요.** 글을 쓸 자리는 없어요.

## 이제 할 일

1. [Dardo를 다운로드](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip)해서 응용 프로그램 폴더로 드래그하세요.
2. 열고 **허용**을 클릭하세요. 말을 들어도 되는지, 대신 클릭하고 입력해도 되는지, 화면을 봐도 되는지 macOS가 물어봐요.
3. 귀가 도착할 때까지 기다리세요. 481MB짜리 음성 모델이에요. 그다음 “메모 열어 줘”라고 말하세요.

마음에 들지 않으면 패널에서 **종료**를 클릭하고 Dardo를 휴지통으로 드래그하세요. 나머지는 [터미널에서 한 줄](#remove-it)이면 지워져요.

Manu

추신. 다른 것보다 브레이크부터 익혀 두세요. 잔을 내려놓고 Esc를 두 번 누르세요. Dardo가 뭘 하고 있든 50밀리초도 안 돼서 멈춰요. 그것도 모르고 마우스를 남에게 맡기면 안 되죠.

---

<a id="install"></a>

## 설치

Apple Silicon이 들어 있는 Mac, macOS 14 이상, 그리고 Claude 유료 요금제(Pro 이상)가 필요해요.

- **처음 열 때** macOS가 인터넷에서 온 앱이라는 것과, Apple이 살펴봤지만 나쁜 것은 찾지 못했다는 것을 알려 줘요. **열기**를 클릭하세요.
- **macOS가 “종료 및 다시 열기”를 권하면** 그걸 고르세요. Dardo는 알아서 돌아와요.
- **Claude Code가 아직 없다면** 첫 페이지가 Anthropic에서 받아 와요. 요금제 로그인은 브라우저에서 하세요.
- **macOS 27.3 이상에서는** 클릭과 입력을 허용할지 물을 때, 영어로 **Override System Protections**라고 하는 항목을 고르세요. 영어로 **Choose Apps**라고 하는 쪽을 고르면 Dardo가 입력한 글자가 사라질 수 있어요.

그다음부터는 Dardo가 스스로 최신 상태를 유지해요. 안 되는 게 있으면, 무엇이 빠졌는지 이 한 줄이 알려 줘요.

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Claude에게 설치 맡기기

이걸 Claude Code나, Mac에서 터미널을 쓸 수 있는 에이전트에 붙여넣으세요.

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>에이전트가 읽는 내용(영어)</summary>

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

### 제거하기

1. 설정에서 **로그인할 때 열기**를 켰다면 끄세요.
2. 패널에서 **종료**를 클릭하고, 응용 프로그램 폴더의 Dardo를 휴지통으로 드래그하세요.
3. macOS에는 아직 Dardo의 이름이 남아 있어요. 시스템 설정 > 개인정보 보호 및 보안에서 마이크 목록, 클릭과 입력 목록, 화면 목록을 열고, 거기서 빼거나 끄세요.
4. Dardo가 저장해 둔 것은 아래 한 줄로 지우세요. 첫 번째 폴더에는 설정과 기억과 음성 모델이, 두 번째에는 기록이(남기도록 해 두었다면), 세 번째에는 `config.toml`에 쓴 내용이 들어 있어요.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Claude Code에 Dardo를 추가했다면 `claude mcp remove dardo --scope user`로 빼면 돼요. Claude Code는 Dardo가 설치해 준 것이라도 그대로 남아요. [지우는 방법](https://code.claude.com/docs/en/setup#uninstall-claude-code)(영어)은 Anthropic이 알려 줘요.

<a id="models"></a>

## 모델

생각은 Claude Code의 Sonnet 5.6이 하고, 말은 Cohere Transcribe Nano가 Mac 안에서 받아 적어요. Dardo의 모든 걸 쓰려면 Claude여야 해요. 다른 모델을 쓰면 말하는 동안 키를 누르고 있어야 하고, 긴 부탁을 해도 화면에 목록이 뜨지 않아요.

<details>
<summary>다른 모델을 쓰려면</summary>

`~/.config/dardo/config.toml` 파일을 만드세요.

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider`는 생각을 해요. `live_provider`는 Claude가 아닌 모델이면 꼭 off여야 해요. `stt`는 말을 글로 옮겨요. 여기 적힌 `parakeet:ultra`는 유럽의 25개 언어를 알지만 한국어는 몰라요. 한국어로 말한다면 `stt` 줄은 쓰지 마세요. 그러면 원래대로 Cohere Transcribe Nano가 받아 적어요.

| 가진 것 | `provider` | 필요한 것 |
|---|---|---|
| Claude 요금제 | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com). 앱이 받아 와요 |
| ChatGPT 요금제 | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex). 로그인해 두세요 |
| 직접 마련한 모델 | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | 이미지를 볼 수 있는 모델 |
| API 키 | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`. 앱 없이 두뇌만 있는 거예요. 앱은 키를 받지 않아요 |

계속 듣고 있는 걸 앱에서는 **Live**라고 불러요. `off`일 때는 Control 키를 두 번 누르되, 두 번째에는 말이 끝날 때까지 누르고 계세요.

요금제를 쓰면 Dardo는 `claude`나 `codex`를 손으로 실행할 때와 똑같이 실행하고, 어떻게 로그인했는지는 절대 읽지 않아요. 요금제 약관에서 허용하는지는 직접 확인하세요.

Ollama의 공개 모델 중에서 Dardo는 `qwen3-vl:4b-instruct`를 먼저 골라요. 아직 Dardo에서 재 본 사람이 없으니, 추천할 만한 건 없어요.

</details>

<a id="questions"></a>

## 질문

**Skydive나 Freefall을 베낀 건가요?** Skydive는 아니에요. Skydive를 [대신할 수 있는 것](#compare)이에요. Freefall에서는 하는 일과 화면에 그리는 방식, 그리고 안전 규칙 대부분을 이어받았어요. 프로그램은 Rust로 새로 썼어요. 무엇이 새로운지는 [DIFFERENCES.md](../../DIFFERENCES.md)(영어)에 있어요.

**Claude 요금제 말고 돈이 더 드나요?** 아니요. 만들어야 할 계정도 없어요.

**Claude 요금제를 이렇게 써도 되나요?** Dardo는 Mac에 있는 `claude` 프로그램을 Anthropic이 만든 그대로 실행하고, 로그인 정보는 절대 보지 않아요. 요금제를 어디에 써도 되는지는 Anthropic이 정할 일이고, [여기가 그 페이지](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)(영어)예요.

**Claude Code의 컴퓨터 조작 기능보다 나은가요?** Dardo는 말로 시키려고 만들었고, 브라우저와 터미널에서도 클릭하고 입력해요. 파일과 코드라면 Claude Code가 더 나아요. 어느 쪽이 빠른지 재 본 사람은 아직 없어요.

**글로 시킬 수도 있나요?** 앱에서는 안 돼요. Claude Code에서는 돼요. 설정에서 **다른 프로그램이 Dardo를 쓰게 하기**를 켜고, “Dardo한테 예산표를 열어서 합계를 알려 달라고 해 줘”라고 쓰세요.

**말하는 동안 키를 누르고 있어야 하나요?** Claude라면 아니에요. 음소거할 때까지 듣고 있어요.

**방에 있는 모든 사람의 말을 듣나요?** 네. 여러분의 목소리와 다른 사람의 목소리를 구별하지 못해요. 다른 사람이 말할 때는 Control 키를 두 번 눌러 음소거하세요. 하던 일은 끝까지 하고, 30분 안에 돌아오면 무슨 이야기를 하고 있었는지도 아직 기억하고 있어요.

**어떤 언어를 알아듣나요?** 열네 개예요. 한국어, 영어, 스페인어, 프랑스어, 독일어, 이탈리아어, 포르투갈어, 네덜란드어, 폴란드어, 그리스어, 아랍어, 베트남어, 중국어, 일본어. 짧은 명령과 “네”, “아니요”, “멈춰”는 어떤 언어로 말해도 Claude가 필요 없어요. 저는 하루 종일 영어와 스페인어로 말을 걸어요. 한국어를 포함한 나머지 열두 개 언어로는 Dardo가 아직 [컴퓨터 목소리](../../BENCHMARKS.md#short-orders-in-other-languages)(영어 페이지)만 들어 봤으니, 여러분의 목소리는 잘 알아듣는지 알려 주세요. 창은 50개 언어로 나와요. Mac과 같은 언어로 나오고, 설정에서 바꿀 수 있어요.

**저를 기억하나요?** 기억해 달라고 한 건 기억해요. “내 터미널은 Ghostty라고 기억해 줘”처럼요. “나에 대해 뭘 기억해?”라고 하면 전부 알려 주고, “다 잊어 줘”라고 하면 지워요. 기억은 Mac에 있는 파일 하나에 들어 있고, Claude는 여러분이 하는 말과 함께 그걸 읽어요. 그렇다고 무언가를 허락하는 건 아니에요. 결제는 여전히 여러분의 대답을 기다려요.

**왜 포인터 옆에 화살표가 하나 더 따라다니나요?** 그게 Dardo예요. 말이 들리는지는 빛을 보면 알 수 있어요. 할 말이 있을 때만 나오게 하려면 설정에서 **마우스 옆에 화살표 표시**를 끄세요.

**Windows나 Linux용도 있나요?** 둘 다 첫 시험판이 있어요. 터미널에서 돌아가고, 글로 시켜요. 목소리는 아직 없어요. 자기 컴퓨터에서 어땠는지 알려 준 사람이 아직 없으니, [첫 번째가 되어 보세요](../../docs/preview.md)(영어).

<a id="privacy"></a>

## 개인정보

Dardo가 연락하는 곳은 이 셋뿐이에요.

- **Claude**: 여러분의 Claude Code를 통해서, 글로 바뀐 말과 화면 이미지를 보내요. 첫 이미지를 보내기 전에 먼저 물어봐요.
- **GitHub**: 한 시간에 한 번, 그리고 패널을 열 때. 새 버전이 있는지 봐요.
- **Hugging Face**: 딱 한 번. 음성 모델을 받아 와요.

목소리는 Mac에 남아요. 통계는 모으지 않아요. 맨 앞에 있는 앱의 비밀번호, 카드 정보, 인증 코드 칸은 이미지에서 검게 가려지고, 읽지도 않아요. 전부 [자세한 설명](../../docs/REFERENCE.md#privacy-in-detail)(영어)에 있어요.

<a id="safety"></a>

## 안전

화면에 있는 글이 그걸 읽는 에이전트를 속일 수 있어요. 일어나면 안 되는 일이 걸려 있다면 Dardo를 혼자 두지 마세요.

- 부탁한 일은 되묻지 않고 해요.
- 부탁하지 않은 일은 먼저 알리고 3초를 기다려요. 멈추려면 “취소해 주세요”라고 하거나, 그 말을 클릭하거나, Esc를 누르세요.
- **돈**은 “네, 결제해 주세요”를 기다려요. 카드를 찾는 동안 얼마든지요.
- **세 명 이상에게 보내는 메시지**는 “네”를 기다려요. 모두 합쳐 한 번이면 돼요. 받는 사람 이름을 모두 직접 말했다면 기다리지 않아요. “Theo에게는 보내지 마세요”는 언제 말해도 통해요.
- **“로봇이 아닙니다”** 칸은 직접 체크해 주세요. Dardo가 칸을 보여 주고, 기다렸다가 이어서 해요.
- 묻지 않고 해도 되는 일은 스위치 세 개로 정해요. 처음에는 **메시지 보내기**가 켜져 있고, **결제하기**와 **비밀번호 입력하기**는 꺼져 있어요.
- 마우스나 키보드를 건드리면 멈춰요. 창 뒤에서 일할 때는 아니에요.
- 끝나면 화면을 다시 봐요. 제대로 됐는지 확인할 수 없으면 그렇다고 말해요.
- Mac을 잠그거나, 로그아웃하거나, 앱을 강제로 종료하는 일은 절대 없어요.

[무엇이 여러분의 “네”를 기다리는지](../../docs/REFERENCE.md#what-waits-for-your-yes)는 자세한 설명에, 이런 확인을 피해 가는 길을 찾았을 때 알리는 방법은 [SECURITY.md](../../SECURITY.md)에 있어요(둘 다 영어).

<a id="write-to-me"></a>

## 편지 주세요

Dardo가 좋은 일을 했나요, 아니면 바보 같은 짓을 했나요? 둘 다 듣고 싶어요. **jm.glezderueda at gmail.com**

안 되는 게 있으면 [이슈](https://github.com/manurueda/dardo/issues)로 남겨 주시는 게 더 좋아요. 같은 문제를 겪는 다음 사람이 거기서 답을 찾을 수 있으니까요.

<a id="credits"></a>

## 고마운 분들

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) 님과 Freefall에 고친 것을 보내 주신 모든 분. 하는 일, 화면에 그리는 방식, 프로토콜, 안전 규칙 대부분이 거기서 왔어요.
- [gjordj](https://github.com/gjordj) 님과 [cristyansv](https://github.com/cristyansv) 님. 제게 없는 Mac에서 Dardo를 써 보고, 거기서 잘못된 것을 찾아 고쳐 주셨어요.
- aievolutionpl 님의 [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent)(MIT). Windows의 키는 여기서 왔어요.
- 음성 모델을 만든 Cohere(Apache 2.0), NVIDIA와 Moondream(CC BY 4.0). 그걸 ONNX 파일로 만들어 주신 melser 님, istupakov 님, Olicorne 님.
- Vercel과 basement.studio의 [Geist](https://github.com/vercel/geist-font)(SIL Open Font License 1.1). 글자 모양을 빌렸어요.

원본인 Freefall과 같은 [MIT](../../LICENSE) 라이선스예요.

## 끝까지 읽어 주신 분께, 추신 하나 더

12월 22일에는 Dardo를 아는 사람이 아무도 없었어요. 이 선은 그 뒤에 일어난 일이에요. 크게 뛰어오른 곳이 Hacker News에 오른 날이에요.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="GitHub에서 Dardo가 받은 스타 수를 한 시간 단위로 나타낸 선. 12월 23일에는 거의 내내 0이다가 그 뒤로 가파르게 올라, 12월 25일에는 165개예요" width="830">
  </picture>
</p>

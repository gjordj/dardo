<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <a href="../../docs/readme/README.pt.md">Português</a> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <b>简体中文</b></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/logo-dark.webp"><img src="../../assets/readme/zh/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">双手捧着咖啡<br>怎么用 Mac？</h1>

<p align="center">想做什么，跟 Mac 说一声就行。它看屏幕、点鼠标、打字，做完再检查一遍成没成。</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="4,400 多项测试，全部通过"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="最新版本"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="星标数"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="需要 macOS 14 或更高版本，以及 Apple 芯片"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="已通过 Apple 公证"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="用 Rust 编写"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="MIT 许可证"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="一口气交代的四件事，Dardo 全都做了。它们在屏幕右上角列成清单，做完一件划掉一件" width="830">
  </picture>
  <br><sub>这段是画出来的。真正的视频随后就来：一镜到底，画面里带着时钟。</sub>
</p>

Dardo 是一个开源的电脑智能体，你跟它说话就行。听你说话，靠的是你自己 Mac 上的语音模型；动脑子，靠的是你已有的 Claude 或 ChatGPT 订阅，或者你自己的模型。

Dardo 是从 [Walid Boulanouar 的 Freefall](https://github.com/walidboulanouar/freefall) 起步的，用 Rust 独立重写：原来是一个 Swift 应用，旁边还跑着一个 Python 程序，现在只有一个 44 MB 的程序。[有什么不同](../../DIFFERENCES.md)（英文）。

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">下载 Mac 版</a></b>，或者<a href="#let-claude-install-it">让 Claude 帮你装</a>。</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/how-dark.webp"><img src="../../assets/readme/zh/how-light.webp" alt="你说，它看，它做" width="830"></picture></p>

## 你可以说什么

<table>
<tr><th></th><th align="left">你说</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>立刻</b></td><td>“打开备忘录”</td><td>备忘录就打开了</td></tr>
<tr><td>“往下翻”</td><td>页面往下走</td></tr>
<tr><td>“下一个标签页”</td><td>切到下一个标签页</td></tr>
<tr><td>“点一下保存”</td><td>点那个写着“保存”的按钮</td></tr>
<tr><td rowspan="2">✍️ <b>写</b></td><td>“输入我会晚点到，然后发出去”</td><td>光标在哪儿就打在哪儿，然后发出去</td></tr>
<tr><td>“告诉 Ana，周四两点可以”</td><td>找到她的邮件，回复她</td></tr>
<tr><td rowspan="2">🔎 <b>找</b></td><td>“我和 Marta 什么时候吃午饭？”</td><td>翻一下你的日历，告诉你</td></tr>
<tr><td>“指给我看时钟在哪儿”</td><td>指给你看，什么也不点</td></tr>
<tr><td rowspan="2">📋 <b>长任务</b></td><td>“找一趟火车，加进日历，再告诉 Marta”</td><td>一件接一件地做，做完一件就从清单上划掉</td></tr>
<tr><td>“照这个页面上写的做”</td><td>先把所有步骤读完，看到一步做成了，才划掉一步</td></tr>
<tr><td rowspan="2">⏳ <b>盯着</b></td><td>“Tell me when the second tab is done”</td><td>盯着终端里的那个标签页，Claude Code 或 Codex 做完了或有事问你时告诉你。目前只能用英语或西班牙语说</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>在那里输入一次，然后发送</td></tr>
<tr><td rowspan="2">📌 <b>记</b></td><td>“把牛奶加到我的清单上”</td><td>记下来。清单缩得小小的，待在屏幕一角</td></tr>
<tr><td>“记住我用的是 Safari”</td><td>以后都照这个来</td></tr>
<tr><td>💳 <b>付款</b></td><td>“把水费交了”</td><td>打开缴费页面，告诉你多少钱，等你说“好的，确认付款”</td></tr>
<tr><td rowspan="2">✋ <b>停</b></td><td>“取消”</td><td>停下</td></tr>
<tr><td>按两下 Esc</td><td>全部停下，不到 50 毫秒</td></tr>
</table>

它听得懂 14 种语言。“打开备忘录”“往下翻”“点一下保存”，用哪一种说，都是说完就做。 [它听得懂的全部说法](../../docs/REFERENCE.md#what-you-can-say)（英文）。

亲爱的 Mac 用户：

两天。我用 Skydive 的时候，额度就撑了这么久。

Dardo 没有额度这回事。而且它的每一行代码，你都可以先读过，再让它靠近你的鼠标。

你能得到的，就是下面这些。

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/list-dark.webp"><img src="../../assets/readme/zh/list-light.webp" alt="你说三件事 它三件都办" width="830"></picture>

这些事会列成一张清单，做完一件划掉一件。它正忙着，你又想起一件？说一声，就加进去了。中途叫停了，说“继续”，它就从停下的地方接着做。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/write-dark.webp"><img src="../../assets/readme/zh/write-light.webp" alt="你动嘴 它打字" width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/mouse-dark.webp"><img src="../../assets/readme/zh/mouse-light.webp" alt="它忙它的 鼠标归你" width="410"></picture>

哪个应用都行，光标在哪儿就打在哪儿。然后说一声“发出去”。<br>打开**在我的窗口后面干活**，接着忙你的就好。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/cancel-dark.webp"><img src="../../assets/readme/zh/cancel-light.webp" alt="给你三秒 改主意还来得及" width="830"></picture>

你没开口要它发送、删除或关掉的东西，它动手之前会先说一声。一句“取消”就够了。在设置里可以选：等一到十秒，每次都问你，或者干脆不等。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/pay-dark.webp"><img src="../../assets/readme/zh/pay-light.webp" alt="你没说要花的 它一分都不花" width="830"></picture>

它告诉你多少钱、付给谁，然后等着。只有“好的，确认付款”才会付钱，因为光一句“好的”，可能是说给屋里别人听的。嫌它多问这一句？在设置里打开**付款**，你让它买的东西，三秒后就直接付了。要是看不出上一笔付没付成，它会先问你，再重新付。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/word-dark.webp"><img src="../../assets/readme/zh/word-light.webp" alt="一个词就够了" width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/where-dark.webp"><img src="../../assets/readme/zh/where-light.webp" alt="找不到？ 它指给你看" width="410"></picture>

跟它说“我一说‘邮件’，就打开我的邮件”。从此说声“邮件”就行。一个词也可以代表一连串五件事。<br>问它某样东西在哪儿，它就在那儿画个圈，什么也不点。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/home-dark.webp"><img src="../../assets/readme/zh/home-light.webp" alt="你的声音 不出你的 Mac" width="830"></picture>

你 Mac 上的模型把声音转成文字。Claude 拿到的是文字，需要的时候再加一张屏幕截图。截图里，最前面那个应用的密码、银行卡和验证码输入框都是黑的。

### 剩下的，一块小面板就装得下

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="它的面板：现在的状态，旁边是关掉麦克风的按键和开关；上次让它做的事；在窗口后面干活的开关；今天用掉的 token；设置和退出" width="460"></picture>

点菜单栏里的箭头，就能看到你上次让它做了什么、哪里出了错、今天用了多少。顶上的开关可以关掉它的麦克风，按两下 Control 也行。它正在做的事不受影响。

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/window-dark.webp"><img src="../../assets/readme/zh/window-light.webp" alt="它的窗口，停在“你可以说什么”这一页：左边是页面列表，右边是可以说的话，每句都写着有什么用，还有一个试用按钮" width="830"></picture>

点面板里的**设置**就能打开它。你可以说的话都在里面，很多句旁边还有按钮，点一下就能试。你教它的词、你的快捷口令、每个新版本带来了什么，还有你让它做过的每一件事，一步一步，也都在里面。

</div>

<a id="compare"></a>

## Dardo、Skydive 和其他几家

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/hours-dark.webp"><img src="../../assets/readme/zh/hours-light.webp" alt="每一家一周能听你说多少小时。Dardo：168 小时，一刻不少。Skydive：每月 500 美元的订阅是 25 小时，200 美元的是 10 小时，100 美元的是 5 小时" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 免费</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 用你可能已有的订阅来思考</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ 声音留在你的电脑上</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 不用按住任何键</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ 它干活时，鼠标还是你的</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ 发的是图片，不是实时视频</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 经过 Apple 检查</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 代码开源</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 在欧洲能用</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ 也可以打字给它</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 游戏和视频</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ 是 &nbsp; 🟡 部分可以，或者要你自己配置 &nbsp; ❌ 否

想要一个能用在游戏和视频上的，**选 Skydive**。

想整天跟 Mac 说话，不用盯着计价器跳字，或者觉得自己的声音就该留在家里，**选 Dardo**。

<sub>你让 Dardo 做的事，会计入你 Claude 订阅的用量。光是听，不算。以上信息来自各个项目自己的页面，以 2026 年 12 月 24 日当天为准：<a href="https://openai.com/index/meet-skydive/">Skydive</a> 和<a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">它的帮助页面</a>、<a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1、<a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 和 <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2。</sub>

## 里面有什么

| | |
|---|---|
| 🎙️ **听** | Cohere Transcribe Nano，就在你的 Mac 上。一句话只要 58 毫秒 |
| 🧠 **想** | Claude Sonnet 5.6，通过你自己的 Claude Code。整条路线一次写完，一步一行 |
| 👀 **看** | 一张屏幕截图，再加上 macOS 说屏幕上有什么 |
| 🖱️ **做** | 真的点击，真的按键。点一下 2 毫秒 |
| 🔁 **查** | 应用里看得到结果，这一步才算做完：文字进了输入框，标签页关掉了 |
| 🦀 **本体** | 一个 Rust 程序，44 MB。没有服务器，不用账号，不开端口 |

[ARCHITECTURE.md](../../ARCHITECTURE.md)（英文）跟着一个请求从头走到尾，一毫秒一毫秒地讲。

## 它有多快？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/speed-dark.webp"><img src="../../assets/readme/zh/speed-light.webp" alt="Dardo 和它最初的 Python 代码放在一起比。文字任务的第一个动作：0.97 秒，原来是 1.32 秒。语音任务的第一个动作：1.9 秒，原来是 1.8 秒，这一项 Dardo 慢一些。做对的语音任务：30 个里 27 个，原来是 30 个里 25 个。24 个文字任务里提问的次数：8 次，原来是 28 次。开始听你说话：22 毫秒，原来是 119 毫秒。内存占用，含语音模型：597 MB，原来是 648 MB" width="830"></picture></p>

“打开备忘录”“往下翻”这类小事用不着 Claude，你话音落下不到半秒就做好了。别的事都要 Claude 想一想，图里比的就是这些。

灰条是 Freefall 的 Python 代码，也就是 Dardo 最初的样子，用的是同一个 Claude、同样的任务。[BENCHMARKS.md](../../BENCHMARKS.md)（英文）写了是怎么测的，还有哪些没测。

### 要是一整件事呢？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/jobs-dark.webp"><img src="../../assets/readme/zh/jobs-light.webp" alt="做完一整件事要多久：从你说完最后一个字，到 Dardo 说做好了。往下翻：0.4 秒。告诉 Ana 我晚十分钟到：1.5 秒。这里哪儿能改地址：1.5 秒。明天能到的里面，挑最便宜的放进购物车：1.7 秒。把这道数独解了：9.3 秒。把 Laura 说的那个会加到我的日历里：11.5 秒。买最便宜的低因咖啡，一袋，把钱付了：12.1 秒。给这里聊 AI 的四位博主发私信：14.6 秒" width="830"></picture></p>

从你说完最后一个字，到它说做好了为止。付款那次，**付款**是打开的：你还能说“取消”的那三秒，也算在里面。四条私信也算在里面，每一条都聊到了那个人发过的东西。这些话是电脑合成的声音用英语说的，页面是我们自己做的，所以没有人收到私信，也没有花出去一分钱。

### 跟别家的比呢？

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/zh/race-dark.webp"><img src="../../assets/readme/zh/race-light.webp" alt="Dardo 和 Glide 在同一台 Mac 上执行同样的 14 个小指令，每个三遍。做对的：Dardo 42 次里 42 次，Glide 42 次里 20 次。在 Mac 的窗口里，Glide 会做的事做得更快，点一下 0.03 秒，Dardo 要 0.3 秒。在网页里，Glide 只有滚动和打字每次都成" width="830"></picture></p>

[Glide](https://github.com/wrong-nebula/glide) 是另一个开源的 Mac 智能体。两边在同一台 Mac 上拿到同样的 14 个小指令，每个三遍。实心圆点是做对的一次，数字是花了多久。

用不着模型的事，Glide 比 Dardo 快：点一下 0.03 秒，Dardo 要 0.3 秒。用得着模型的，Glide 交给 Mac 自带的小模型，而那个小模型多半会迷路。在 Chrome 里，它点了三次按钮，两次根本没点到，它却说已经按了。Dardo 会看一眼页面，确认到底成没成。

两边拿到的都是写好的英文指令，所以听的时间不算在里面。Glide 装好是什么样，就用什么样。它也可以换上更大的模型，这个我们还没测。这些都是我们自己在 2026 年 12 月 24 日测的，[BENCHMARKS.md](../../BENCHMARKS.md)（英文）写了测法。

## 现在说坏消息

**它会犯错，而且是用你的鼠标犯错**。我们自己测的时候，30 个语音任务它做对了 27 个。剩下那三个，没做对。

**你得有付费的 Claude 订阅**。你让它做的事，都算进这份订阅的用量。[别的模型](#models)也能用，只是你在上面看到的，会少掉一些。

**你只能跟它说话**。没有打字的地方。

## 接下来怎么做

1. [下载 Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip)，把它拖进“应用程序”。
2. 打开它，点**允许**。macOS 会问你，它能不能听你说话、替你点击和打字、看你的屏幕。
3. 等它的耳朵到货：一个 481 MB 的语音模型。然后说“打开备忘录”。

不喜欢的话，在面板里点**退出**，再把 Dardo 拖进废纸篓。[终端里的一行命令](#remove-it)会把剩下的也删掉。

Manu

P.S. 学别的之前，先学刹车。放下杯子，按两下 Esc。不管 Dardo 正在做什么，不到 50 毫秒就会停下。连刹车在哪儿都不知道，就别把鼠标交出去。

---

<a id="install"></a>

## 安装

你需要一台 Apple 芯片的 Mac，macOS 14 或更高版本，还有付费的 Claude 订阅：Pro 或更高。

- **第一次打开时**，macOS 会说它来自互联网，Apple 没在里面发现什么坏东西。点**打开**。
- **macOS 提议“退出并重新打开”时**，答应它。Dardo 会自己回来。
- **还没有 Claude Code？** 第一页会从 Anthropic 那里把它取来，你在浏览器里登录有订阅的账号就行。
- **在 macOS 27.3 或更高版本上**，系统问能不能让它点击和打字时，选英文叫 **Override System Protections** 的那一项。选了 **Choose Apps**，Dardo 打的字可能会丢。

从此它会自己更新。要是哪里不对劲，这一行会告诉你缺了什么：

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### 让 Claude 来装

把这段贴给 Claude Code，或者你 Mac 上任何一个能用终端的智能体：

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>智能体读到的内容（英文）</summary>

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

### 卸载

1. 如果你在它的设置里打开过**登录时打开**，先关掉。
2. 在面板里点**退出**，再把 Dardo 从“应用程序”拖进废纸篓。
3. macOS 的“系统设置 > 隐私与安全”里还留着它的名字，在麦克风、点击和打字、屏幕这几个列表里。在那里移除它，或者关掉。
4. 用下面这一行，删掉它留下的东西。第一个文件夹里是它的设置、它的记忆和语音模型；第二个是使用记录，你让它留过才有；第三个是你写在 `config.toml` 里的内容。

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

如果你把 Dardo 加进过 Claude Code，用 `claude mcp remove dardo --scope user` 把它拿掉。Claude Code 会留下，哪怕当初是 Dardo 替你装的。[怎么卸载它](https://code.claude.com/docs/en/setup#uninstall-claude-code)，Anthropic 写了说明（英文）。

<a id="models"></a>

## 模型

思考的是 Claude Code 里的 Sonnet 5.6，把你的话写成文字的是 Cohere Transcribe Nano，就在你的 Mac 上。只有配上 Claude，你才能得到完整的 Dardo。换成别的模型，说话时得按住一个键，长任务也不会在屏幕上列出清单。

<details>
<summary>怎么换别的模型</summary>

新建文件 `~/.config/dardo/config.toml`：

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` 负责思考。只要不是 Claude，`live_provider` 都得设成 off。`stt` 把你说的话写成文字。上面写的 `parakeet:ultra` 懂 25 种欧洲语言，不懂中文。想说中文，就别写 `stt` 这一行，还是由 Cohere Transcribe Nano 来听。

| 你有 | `provider` | 还需要 |
|---|---|---|
| Claude 订阅 | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com)，应用会替你装好 |
| ChatGPT 订阅 | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex)，并且已经登录 |
| 你自己的模型 | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | 能看图的模型 |
| API 密钥 | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`，只有大脑，没有应用。应用不收密钥 |

一直听着，在应用里叫 **Live**。设成 `off` 的话，按两下 Control，第二下按住不放，边按边说。

用订阅的时候，Dardo 启动 `claude` 或 `codex` 的方式跟你自己启动一样，从不去读你是怎么登录的。请先看看你的订阅条款允不允许这样用。

Ollama 的开源模型里，Dardo 优先用 `qwen3-vl:4b-instruct`。还没有人在 Dardo 里测过这类模型，所以没有哪个可以推荐。

</details>

<a id="questions"></a>

## 常见问题

**它是 Skydive 或 Freefall 的翻版吗？** 不是 Skydive 的翻版，是它的[替代品](#compare)。从 Freefall 那里，它继承了能做的事、画面的样子和大部分安全规则。程序是用 Rust 重新写的。[DIFFERENCES.md](../../DIFFERENCES.md)（英文）写了有哪些新东西。

**除了 Claude 订阅，还要花别的钱吗？** 不用。也不用注册什么账号。

**Claude 订阅可以这样用吗？** Dardo 在你的 Mac 上启动的，就是 Anthropic 原装的 `claude` 程序，它从来看不到你的登录信息。订阅能用在哪里，由 Anthropic 说了算，[这是他们的页面](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use)（英文）。

**它比 Claude Code 里的 computer use（操作电脑）好吗？** 它是专为语音操作做的，在浏览器和终端里也能点击、打字。处理文件和代码，Claude Code 更好。还没有人拿两边掐表比过。

**我能打字给它吗？** 在应用里不行。在 Claude Code 里可以：先在设置里打开**让其他程序使用 Dardo**，再写“让 Dardo 打开预算表，告诉我总额”。

**说话的时候要按住一个键吗？** 用 Claude 就不用：它一直听着，直到你关掉麦克风。

**屋里每个人说话，它都听吗？** 都听。它分不出哪个声音是你的。别人说话的时候，关掉麦克风：按两下 Control。手上的事它会做完，你半小时之内回来，它还记得刚才跟你说到哪儿了。

**它听得懂哪些语言？** 十四种：中文、英语、西班牙语、法语、德语、意大利语、葡萄牙语、荷兰语、波兰语、希腊语、阿拉伯语、越南语、日语和韩语。短指令，还有“好的”“不要”“停”，用哪种语言说都不需要 Claude。我整天用英语和西班牙语跟它说话。另外十二种，包括中文，它只听过[电脑合成的声音](../../BENCHMARKS.md#short-orders-in-other-languages)（英文页面），所以请告诉我，它听你说话听得怎么样。它的窗口有 50 种语言：跟着你的 Mac 走，也可以在设置里选。

**它会记得我吗？** 你让它记的，它才记：“记住我的终端是 Ghostty”。问它“关于我，你都记得什么？”，它会全部告诉你；说“全部忘掉”，就都没了。这些写在你 Mac 上的一个文件里，Claude 会连同你说的话一起读。记住了不等于批准了：付款还是要等你开口。

**为什么有第二个箭头跟着我的指针？** 那就是 Dardo。看它的光，就知道它听不听得见你。想让它有话说的时候才出来，就在设置里关掉**在鼠标旁边显示箭头**。

**有 Windows 或 Linux 版吗？** 两个都有了第一个预览版，在终端里用：你打字，语音还没有。放到自己的电脑上用起来怎么样，还没有人告诉过我们。[你可以来当第一个](../../docs/preview.md)（英文）。

<a id="privacy"></a>

## 隐私

Dardo 只跟这几家联系，再没有别人：

- **Claude**，通过你自己的 Claude Code：你说的话（已经转成文字），还有你屏幕的截图。第一张截图发出去之前，它会先问你。
- **GitHub**，每小时一次，还有你打开它的面板时：看看有没有新版本。
- **Hugging Face**，只有一次：下载语音模型。

你的声音留在你的 Mac 上。它不做任何统计。截图里，最前面那个应用的密码、银行卡和验证码输入框都是黑的，它也从来不读。[参考文档](../../docs/REFERENCE.md#privacy-in-detail)（英文）里全都写了。

<a id="safety"></a>

## 安全

屏幕上的一段文字，可能骗过读它的智能体。有什么事你绝不想让 Dardo 做，就别把它单独留在做得到的地方。

- 你开口要的，它直接做，不再多问。
- 你没提过的，它先说一声，等三秒。说“取消”，点一下那个词，或者按 Esc。
- **钱**要等你说“好的，确认付款”。你找银行卡要多久，它就等多久。
- **发给三个人或更多人的消息**要等你一句“好的”，一句管全部；收信人全是你自己点名的，就不用等。“不要发给 Theo”什么时候说都算数。
- “**我不是机器人**”由你来勾选。Dardo 会把那个框指给你看，等你勾好再接着做。
- 有三个开关，管的是它可以不问你就做什么：**发消息**开着，**付款**和**输入密码**关着。
- 你一碰鼠标或键盘，它就停下，除非它正在你的窗口后面干活。
- 最后它会再看一遍屏幕。看不出成没成，它就直说。
- 它从不锁定 Mac，不替你退出登录，也不强制退出应用。

[哪些事要等你点头](../../docs/REFERENCE.md#what-waits-for-your-yes)，参考文档里有；要是你找到了绕过这些检查的办法，[SECURITY.md](../../SECURITY.md) 写了怎么告诉我们（两个都是英文）。

<a id="write-to-me"></a>

## 写信给我

它帮你办了件好事，还是干了件傻事？两种我都想听：**jm.glezderueda at gmail.com**

要是有什么不好用，最好提一个 [issue](https://github.com/manurueda/dardo/issues)。下一个碰上同样麻烦的人，就能在那儿找到答案。

<a id="credits"></a>

## 致谢

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall)，还有每一位给 Freefall 提交过改动的人。它能做的事、画面的样子、它的协议和大部分安全规则，都来自那里。
- [gjordj](https://github.com/gjordj) 和 [cristyansv](https://github.com/cristyansv)，在我没有的那些 Mac 上试用 Dardo，找出了那里的毛病，还修好了。
- aievolutionpl 的 [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent)（MIT），Windows 的按键来自它。
- Cohere（Apache 2.0）、NVIDIA 和 Moondream（CC BY 4.0）的语音模型，还有把它们做成 ONNX 文件的 melser、istupakov 和 Olicorne。
- Vercel 和 basement.studio 的 [Geist](https://github.com/vercel/geist-font)（SIL Open Font License 1.1），字母用的是它。

[MIT](../../LICENSE) 许可证，跟原来的项目一样。

## P.P.S. 写给读到最后的你

12 月 22 日，还没有人听说过 Dardo。后来的事，都在这条线里。那个大台阶，是上 Hacker News 的那天。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="Dardo 在 GitHub 上的星标，逐小时画出。12 月 23 日的大部分时间里，线都贴着零，然后陡然往上，12 月 25 日到了 165" width="830">
  </picture>
</p>

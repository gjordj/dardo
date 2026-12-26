# Dardo: the reference

What the [README](../README.md) has no room for. How to install Dardo and which models it works with
is there.

- [Settings](#settings)
- [What you can say](#what-you-can-say)
- [Privacy, in detail](#privacy-in-detail)
- [What waits for your yes](#what-waits-for-your-yes)
- [Other programs](#other-programs)
- [Windows and Linux](#windows-and-linux)
- [Development](#development)

## Settings

| If you want to | do this |
|---|---|
| mute it, or unmute it | Control twice, in any app, or the switch in the panel. What it is doing goes on to its end. “Mute” and “deja de escuchar” work, too, and end that as well |
| say one thing while it is muted | Control twice, and keep it down the second time while you talk |
| stop whatever it does | Esc twice, or say “stop” |
| go on with your own mouse and keyboard meanwhile | Turn on **Work behind my windows** in the panel. A few apps ignore clicks while they are behind |
| be asked before it sends, deletes or closes | Choose **Ask me** in place of **Count down**, under **Before it acts**, or say “ask me first” |
| have more than three seconds to cancel | **Seconds to cancel**, at the same place, goes from 1 to 10 |
| have no countdown and no questions | Choose **At once** there. Then there is no time to say no, except to money, and only [a few things](#whatever-you-choose) still ask |
| be asked no more about what it is doing now | “Yes to all”, or “don’t ask me again” |
| be asked each time before it sends something | Turn off **Send messages** there |
| let it pay what you ask it to pay | Turn on **Pay** there. You still have three seconds to say “cancel” |
| let it type a password that you tell it | Turn on **Type passwords** there |
| have its windows in another language | **Language**, under **General**. Until you choose, they are as your Mac is. If it is one of the [fourteen](#in-fourteen-languages), Dardo expects you to speak it, too |
| see its arrow only when it has something to say | Turn off **Show the arrow beside my mouse** there |
| leave it out of your screenshots | Turn off **Show Dardo in screenshots and recordings** there |
| see how much of your Claude plan is used | Turn on **Show my Claude usage in the menu bar** there. The number beside the icon is of the limit that ends first, of the week or of five hours. Rest the pointer on it, and it says which one that is and until when |
| have no updates | Write `updates = false` in `~/.config/dardo/config.toml` |
| delete what it knows about you | **Delete all**, at the bottom of the history. Your list, **My words** and your shortcuts stay: you wrote those, and you take them away where they are |

### Its window

It has a list of pages at the left: what you can say, what each version brought, your words, your
shortcuts, the history, and the settings. Some of them open by their names, like an app: “open
Dardo's settings”, “abre el historial de Dardo”, “open my words in Dardo”. So does “the Dardo menu”.
Dardo sees them, too, and changes a setting when you name it: “turn off Live in Dardo”.

### What its arrow, its history and its cards tell you

- **The arrow** is lit while it hears you and gray while it does not. A light runs through
  it while it thinks. The first time that you see each, it says beside it what that means.
- **On a call** it hears nothing as long as another app uses the microphone, and says so.
  Afterwards it listens again by itself, or at once with Control twice.
- **A MacBook with its lid closed** turns its own microphone off. Then Dardo needs a
  headset, and says so.
- **Without internet** the arrow is red, with a small sign beside it. Dardo still hears you
  and does what needs no thinking. The rest waits until the internet is back. When Claude is
  slow to answer, it says that it heard you, and what you say meanwhile is added.
- **The history** opens with a click on anything in the panel: the last 200, by day, with what
  was done for each, how long it took, and why it did not work or what it asked you. **Copy**
  gives you that as text. It begins empty when the app starts, unless you let it keep what you
  ask. Then it also has small pictures of what it opened.
- **A card** shows what did not work and what it tried, with a button to report it.
- **What's new** in a newer version is in the middle of the screen once you pause: a few things,
  and what to say to try each. What you have tried is crossed off, and after a minute all of it
  goes. “What's new?” brings it back.
- **Other keys** to mute it can be picked beside the switch in the panel.
- **Esc twice** mutes the microphone when nothing runs and you are talking, as on the phone.
  Twice again unmutes it.
- **“Cancel”** stops everything, too, and answers no to a question of the app in front of you,
  such as whether a tab may close. If there was something to stop, a question with a text field
  in it stays open. Say “cancel” again, and it closes.

## What you can say

These need no Claude, and run a fifth of a second to half a second after your last word:

| You say | What it does |
|---|---|
| “open Figma” | Opens the app, or goes to it, or to the tab that has it |
| “go to the budget tab” | Finds that tab in your browser or terminal |
| “go to the third tab”, “the last tab” | Goes to that one, with your browser or a terminal in front. In a terminal “go to the third” is enough |
| “scroll down”, “a bit further up” | Scrolls the page in front of you |
| “press Save” | Presses the button that is called so. What is in a menu works as well, and the menu stays closed: “press Export as PDF” |
| “turn off Bluetooth” | Presses that switch when you see it on the screen, and leaves it alone when it is off already |
| “type I'll be late and send it” | Types it where you are, and sends it |
| “take a screenshot” | Saves one, as macOS does |
| “copy the screen” | Puts a picture of it in the clipboard, and shows you that for a moment |
| “tell me when the second tab is done” | [Watches that tab](#watching-a-tab-of-the-terminal) of your terminal, and tells you |
| “next song”, “louder”, “undo”, “close this tab” | Just that |

For everything else Claude reads your words and, where it matters, looks at your screen.
Two of the tasks it was tested with: “Go to Account, put Marta Ruiz in the name and press
Save”, and “Answer Pablo: see you on Thursday at two. And send it”.

### Watching a tab of the terminal

For those who run Claude Code or Codex in the tabs of a terminal, and look at something else
meanwhile. So far it understands this in English and in Spanish.

- **Say which one.** “Tell me when the second tab is done”, “watch the API tab”, “avísame cuando
  termine la segunda pestaña”. “Watch this session” is the one in front of you. It can watch several.
- **It tells you once** when what runs there is done and waits for you, has stopped with an error, or
  has closed. When it asks you something, as whether it may run a command, you hear that and it goes on
  watching. The answer is yours: Dardo never gives it. In a plain shell it is done once the prompt is back.
- **It costs nothing.** Every five seconds it reads the end of the text in that tab, on your Mac. No
  model is asked, no picture is taken, and your mouse and your keys are yours. It believes only what has
  not changed for five seconds.
- **What comes next.** “When it finishes, tell it to run the tests” types “run the tests” there, once,
  and sends it, as if you had said it there. That tab comes to the front for it, unless **Work behind my
  windows** is on. It sends nothing after an error or a question, nor when you had begun to write
  something there: then you hear why.
- **“What are you watching?”** tells you, and “stop watching” ends all of it. “Stop watching the API
  tab” ends one. “Stop”, “cancel”, Esc twice, muting it and quitting end all of it, too. A call does
  not.
- **A tab behind another one** shows for a moment when it begins, so that Dardo can take hold of its
  text. A terminal that says nothing of such a tab cannot be watched there, and Dardo tells you so.

### In fourteen languages

Dardo hears English, Spanish, French, German, Italian, Portuguese, Dutch, Polish, Greek, Arabic,
Vietnamese, Chinese, Japanese and Korean, and answers in the one that you speak. What is in the
table needs no Claude in any of them, whichever one the app is in, but for watching a tab. Only two
things take a moment longer outside English and Spanish: “type …”, and an app whose name you say in
another alphabet than it has.

English and Spanish were tried with a person's voice, the other twelve so far only with those of a
computer. [BENCHMARKS.md](../BENCHMARKS.md#short-orders-in-other-languages) says how well each of
them did. If one is yours, [tell us](https://github.com/manurueda/dardo/issues) what it gets wrong.

### More that it understands

- **Small things, at once,** without asking Claude: “turn the volume up”, “pause the music”,
  “dim the screen”, “undo”, “copy this”, “close this tab”, “go back”, “reload”, “next section”.
  “Again” goes on with a page, the volume or the brightness.
- **Showing you something.** “Show me where the clock is” points at it and clicks nothing. “Go
  through my tabs, three seconds each” shows you one after another.
- **Trying something out.** **Show what it would do**, in the history, goes through a request again
  and touches nothing.
- **Names.** “Learn Supabase” teaches it a word, and **My words** has them all: your products,
  people, places. It hears them better then. If it got one wrong, say so, and that one is gone.
  It knows the names of your apps and of your open tabs and windows by itself.
- **Shortcuts.** One can stand for anything that you can ask for, also for several things
  at once. **Shortcuts** in its window has them, to change and to take away. “One”, “two” and
  “three” go to that tab of the terminal without your help, and you can turn that off there.
- **A list of what you have to do.** “Put buying milk on my list” writes it down. “What do I
  have to do?” shows you all of it, and “I have the milk” takes it off. It stays on your Mac
  from one day to the next. The list is large for a moment when it changes. The rest of the time
  its first line is small at the bottom right, and a click opens the list. Turn off **Show my list
  in the corner**, and it is not there.
- **What it should remember.** “Remember that my terminal is Ghostty”, “from now on write to Marta
  formally”. It tells you what it kept, and goes by that from then on. “What do you remember about
  me?” tells you all of it, “forget what my terminal is” takes one away, and “forget everything”
  all of it, after a yes. Only what you say yourself is kept, and never a password, a code or a
  card. It allows nothing: paying, sending and deleting go by your settings and by what you ask for
  then.
- **A long request** gets a list at the top right of the screen: its parts, crossed off one by one.
  Close it, and the part that it is at is small at the bottom right.
- **A written procedure**, “do what this page says”, gets a line for each of its steps, up to 40.
  Dardo reads it to its end first. It crosses a step off once the screen shows that it worked, and at
  the end you hear how many are done, and which are not and why. When it is broken off, by you or by a
  limit of Claude, “go on” takes the first open one, for a day.
- **Messages to three people or more** are a list, too, of up to twelve: who gets one, and the message
  word for word, or what a long one is about. You see it before anything goes out, and then they go out
  one after another. When you have named all of them yourself, or chose **At once**, nobody asks you.
  When Dardo had to find out who they are, as in a note, one yes is for all of it, or say first what to
  change: “not to Theo”, “shorter”. You can say that later too, in the middle or after a stop. What is
  still open after half an hour, or after “only to Nora”, Dardo asks about once more, and says who it
  is.
- **Changing your mind.** While it works you can add something, or say “not the milk”, and
  that one is not done. What you add has another colour until its turn comes. A part that
  needs your yes waits for you, until you ask for something else. You can hide the list, and it is
  done all the same.
- **“Report this”** opens an issue on GitHub about what did not work, already written. You
  read it there, and send it yourself or not.

## Privacy, in detail

### What Claude gets

- A picture of the screen can go to Claude as soon as you begin to talk, before your words are
  there, because Claude takes longer to read it than to read them. That is so after an order that
  was about the screen, while the screen keeps still. Mute the microphone, or turn Live off, and
  none goes.
- What you told Dardo to remember goes with what you say.
- Claude Code by itself adds the e-mail address of your account and the date to each
  conversation. Dardo never sees that address, and has no way to leave it out.
- While a window of Dardo is open, such as the settings or the history, it is in the pictures
  like that of any app. Its arrow and its questions are not.
- When you ask for a tab and none has that name, your model gets the names of the tabs and windows
  that you have open, at most 40, to find the one you mean. For an app it gets the names of up to
  five that are called nearly so.
- With **Show my Claude usage in the menu bar** on, your Claude Code asks Anthropic how much of
  your plan is used: when you turn it on, and then at most every 15 minutes, while Dardo has nothing
  to do. No model is asked, and no word and no picture of yours goes with it.
- If you picked another model, that one gets all this in place of Claude. The app names everybody
  who gets something, under **What is sent** in the settings.

### What stays on your Mac

- To open no page twice, Dardo reads which one each window of your browsers shows, before it opens
  a link. No model gets those addresses, and no log has them.
- Of a tab of the terminal that it watches for you, it reads the text and keeps none of it. No model
  gets it.
- Your Mac judges which steps are risky, unless you name a model for that (`decider`).
- Settings and memory are files that only you can read, in `~/Library/Application Support/Dardo`.
  The history is in no file, unless you turn on the record below.
- `diary.txt` in that folder says what happened when something did not work. Of your words it
  has only how many letters they had.
- **Delete all**, at the bottom of the history, deletes the history, all that it remembers, your
  notes about apps, the diary, the record with its pictures, what is recorded of your voice, and the
  list of tasks that an older version kept.

### Two switches that are off until you turn them on

They are under **Privacy** in the settings. What they keep never leaves your Mac.

- **Keep what I ask, what came of it and small pictures, for 14 days.** `record.jsonl` in `~/.dardo`
  then has a line for each order: your words, the app in front, what was done, what came of it and
  how long that took. `dardo tried` finds in it what did not work. The folder `pictures` beside it
  has small pictures of the screen, for the history: one for each app, page or tab that Dardo went
  to, and at most six for an order. When Dardo typed something, or you spoke of a password, a key or a
  code, the line has only the number of letters, and there is no picture. The number of a card and
  what goes with it are never in the line: "•••" stands there. A password that you say
  without calling it one is in it, unless it was typed into a password field. Turn the switch off, and
  the record is deleted, with its pictures.
- **Record my voice, for 7 days.** This is there to find out what the speech model misheard. Each
  phrase is kept in the folder `voice`, beside the diary, with the second before it, the words that
  were understood and the name of the microphone. Whoever talks near you is in it, too. While it
  records you, the panel says so. Each phrase goes after 7 days, and its sound before that when all
  of them take more than 1 GB. **Delete what is recorded**, under the switch, takes them at once.

### What cannot be known

The fields for a password are black in the pictures and read by nobody, also while a page shows what is in
them. So are those for the number, the date and the code of a card, and those for a code that was sent to
you. That is so in the app in front, and in the windows that you see behind it. In the app in front, a page
that has just opened with something in such a field can be read for up to half a second.

**Behind the one in front it takes a moment**, because no picture waits for those windows. One that has
just come up there can be read for about a second, and a page that scrolls or changes there by itself for
some seconds. An app that is built with Electron, such as Slack or VS Code, says nothing of its fields
before it was in front once. Share one app only when that matters.

Apps that keep passwords, such as Passwords, 1Password and Bitwarden, are black wherever they stand, from
the first picture on. So is the page where a browser keeps passwords and cards, behind the app in front
after the same moment. Dardo opens them for you, and does not look into them.

It knows a field by what its app or its page calls it. One that is called nothing of the kind looks like
any other, and so does a number that stands in the text of a page.

### “Report this”

“Report this” opens a page of GitHub that everybody can read once you send it. It says what was
tried and what came of it, the app, its version and that of your macOS. What you asked for and what
was typed is not in it, and names in quotes and addresses are left out. Dardo says in its own words
what went wrong, and a name can stand there: read it before you send it.

## What waits for your yes

### Money

Dardo asks before it pays, with what it costs and who gets it when the page says so. It waits for a
yes that says so, too: “yes, pay”, “pay it”, “buy it”, “go ahead and pay”. A “yes” alone pays nothing,
because it can be meant for somebody else in the room. Then Dardo tells you once what to say, and goes
on waiting. Take your time to find your card: this question does not end by itself. When the button has
gone by then, Dardo pays nothing and says so. When it costs something else, it asks again. It says
“Paid” only once the page shows that the shop has the order.

### Three switches

Under **Before it acts** they say what it does without asking you:

- **Send messages** is on. Turn it off, and it asks each time before it sends something, also when you
  told it to.
- **Pay** is off. Turn it on, and what you asked it to pay or buy needs no yes. You always have three
  seconds to say “cancel”, or more if you chose more. Money you never spoke of still waits for “yes, pay”,
  and so does a second payment when Dardo can't tell whether the first one went through.
- **Type passwords** is off. Dardo then types one by itself only when you asked it to sign in. Turn it on,
  and it also types one that you gave it in the same request. It never looks one up.

### Whatever you choose

- These always wait for your yes: money, as said above; a password that you did not ask it to type;
  what another program asks for; a text that hides a command; a line for the terminal that is too long
  to check; a second Dardo; and a change in Dardo itself that you did not name. Apart from money, no
  answer after a minute is a no. While the screen is locked, nothing goes by itself.
- Two more wait, unless you chose **At once**: messages to three people or more whom you have not all
  named yourself (one yes is for all of them, and whoever is not on that list gets nothing by it), and
  what you said not to do. With **At once** Claude looks a second time at what you said not to do, and
  then does it or leaves it. It does not ask you.
- “Yes to all” and “don’t ask me again” end the questions about what it is doing now, whichever way you
  chose. Money, and what is always asked about, wait all the same. With your next request it is as
  before.
- During the countdown anything you say stops it, except “yes” and “thanks”. After “wait, save it
  first” it saves first. The time stands still while you talk.
- With **Ask me** all that it announces waits for your yes, and **Pay** and **Type passwords** do not
  count.
- A file opens by its path, unless it would run something: a script, an installer or a disk image you
  open yourself.

## Other programs

Claude Code, or any other agent that knows MCP, can ask Dardo to do something. Turn on **Let other
programs use Dardo** in the settings, and press **Add** beside Claude Code there.

In a terminal that button is:

```sh
claude mcp add --scope user dardo -- /Applications/Dardo.app/Contents/MacOS/Dardo mcp
```

Then tell Claude Code “ask Dardo to open the budget and tell me the total”. It waits until that is
over, and hears what was done and said and why something was not. Any other agent that knows MCP
starts the same program with `mcp`. You read who asks beside the arrow and in the history, and you
stop it as always. Whatever your settings say, what another program wants to send, pay, delete or
close waits for your yes.

### The command line

The app is also a command:

```sh
alias dardo=/Applications/Dardo.app/Contents/MacOS/Dardo   # where you put it
dardo doctor     # what works here, and what to fix
dardo tried      # what you asked for and looks as if it had not worked
dardo help
```

`dardo serve` opens the brain for a front end of your own, which talks to it as
[protocol](../protocol/README.md) says. It takes API keys from its environment. A voice service of
Google, OpenAI or Qwen can be its `live_provider`, and then your voice goes there. What the app does
not show can be set in `~/.config/dardo/config.toml`: every setting is in
[config](../brain/kernel/src/config/mod.rs).

## Windows and Linux

There is a first preview for both: Dardo in a terminal, where you type what you want and it does it with
your mouse and keyboard. It has the same brain, and no voice yet. Tests try each change in real windows of
both systems, but **nobody has told us yet how it does on a desktop of their own**. [How to try it](preview.md)
takes a page.

The guides for [Windows](../windows/README.md) and [Linux](../linux/README.md) say what works there and
what does not. A shortcut that you tell it holds until the program ends. One that is to stay goes into
`config.toml`, as `mail = "open Gmail"` under `[shortcuts]`.

## Development

```sh
./check.sh        # format, lints and more than 4,400 tests, without network or screen
```

[ARCHITECTURE.md](../ARCHITECTURE.md) says what is where, and [CONTRIBUTING.md](../CONTRIBUTING.md)
how to change it.

### From source

You need [Rust](https://rustup.rs) 1.92 or later and Apple's command line tools
(`xcode-select --install`).

```sh
git clone https://github.com/manurueda/dardo
cd dardo
SIGN=local mac/program/package/build.sh
open target/package/Dardo.app
```

`SIGN=local` signs the app with a certificate made for your Mac, in a keychain of its
own. With it macOS keeps the permissions you gave when you build again. A release has
another signature, so your own build tells you when there is one and does not take it.

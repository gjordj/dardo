# Security

Dardo sees your screen and can use your apps. Treat it like somebody who sits
at your computer.

## Tell us about a hole

Report it privately: on GitHub, **Security > Report a vulnerability**. Please do
not open an issue for it.

What counts, above all:

- a line that acts although the mode, the gate or the user said no
- a picture, a text or a sound that leaves although nobody agreed to it, or that
  shows a password field, what is of a card, an app for passwords or an app that was
  not shared
- a key or a token in a log, an error or a file that others can read
- a page, a file or another program that makes the brain do something

## What it relies on

- **Your account.** A program that runs as you can read what Dardo reads.
  `dardo mcp` comes in through a socket that only you can open. `dardo
  serve` takes whoever connects from this computer, and no page of a browser:
  start it only while you use it.
- **Who asks.** Another program can ask for nothing until you turn on "Let other
  programs use Dardo" in the settings. Then you read who wants what, by the name
  that the program gives itself. What it wants to send, pay, delete or close waits
  for your yes, and no setting turns that off. It hears what Dardo did and told
  you, and gets a picture of the screen after that, or when it asks for one. Claude
  Code sends that to Claude like all it works with, and keeps it with its
  conversations.
- **What apps say of themselves.** A password field is known because its app calls
  it one, or because its name says so in one of the languages that Dardo hears. So are
  the fields for the number, the date and the code of a card, and for a code that was
  sent. All of them are black in a picture, and a model reads the names of the last
  two and whether something is in them. In the windows behind the one in front they
  are black, too, but no picture waits for that: a window that has just come up there
  can be read for about a second. After that they are looked through when something
  changes there, one app each second, so that a page that scrolls or changes by itself
  can be read for some seconds. In the app in front, a page that has just opened with
  something in such a field can be read for up to half a second. An app that is built
  with Electron says nothing of its fields before it was in front once. On Windows and
  Linux only the field that has the keyboard is sure to be black in a picture of the
  whole screen.
  A field that an app draws by itself, without telling the system, looks like any
  other, and so does a number in the text of a page. Share one app instead of the
  screen when that matters. While no app says which field has the keyboard, Return
  runs without a question, and it may send what is there.
- **Which apps keep passwords.** On a Mac, Dardo knows them by a list (`closed.rs` in
  `brain/lines`): it opens them and does not look into them, and no line copies, cuts
  or drags out of them. One that is not in the list looks like any other app, and on
  Windows and Linux all of them do.
- **The gate.** What is risky is found by rules on the words and by a judge, and
  neither is perfect. A page can hold words that are meant to fool the model.
- **Your words.** What you asked for runs without a question, unless it costs money
  or you turned that off for what it sends. That is read from
  what you said or wrote and never from the screen, but it is about the kind of
  thing: after "send it to Ana", a step that sends something else runs too. With
  Live on, whoever the microphone hears can ask for something, but not while you
  are on a call on this Mac.
- **Its own settings.** Dardo sees its own windows like those of any app and can
  use them, and a page can hold words that tell it to choose "At once" in place of
  "Ask me" or to delete what was recorded. So nothing in them changes unless you named
  it yourself, as in "turn off Live in Dardo", or said yes. No switch turns that
  question off, and the app refuses a line that was not checked for its windows. To open
  them, to go from page to page, to look around, to scroll, to open a task of the
  history or a menu and to write in a field needs no question. A setting is known by the
  name that stands beside it: in other words than those, or in another language, you are
  asked once.
- **Whoever talks.** With Live on, everything that the microphone hears goes to
  Claude as words, and a picture of the screen can go along with them or ahead of
  them, when somebody begins to talk. Half a second after another app begins to use
  a microphone, as on a call, it hears nothing more until that is over, unless you
  tell it to with Control twice. What macOS hears by itself, as for "Hey Siri", does
  not count. It knows nothing of a call on a phone beside your Mac: mute it for that.
- **Your silence.** What you did not ask for is on the screen for three seconds, or
  as many as you chose in the settings, and then it happens, unless you say anything
  but a yes or thanks. With "At once" in its place it just happens, and so it does once
  you say "yes to all": also messages to many people, and what you had said not to do, if
  Claude still wants it after a second look. Who does not look does not see it, and while the screen is locked nobody can: then it waits
  for a yes. A password that you did not ask it to type waits for one, and so do what
  another program asks for and a text that hides a command: letters spelled in
  escape codes, or a line that starts another agent. For everything else there is
  "Ask me" under "Before it acts" in the settings: choose it when you leave the agent
  alone, or with pages you do not trust.
- **Your money.** It goes out by a yes that says so, "yes, pay" or "buy it", and never
  by "yes" or by silence. Whoever says the whole of it near the microphone is believed,
  and so is a click on **Yes**. The question waits until you answer. After your yes
  Dardo looks at the button once more, and presses nothing when it is another one or
  costs something else by then. Of an app that says nothing of its buttons it can only
  compare the picture. With **Pay** turned on in the settings, what you asked it to pay
  happens after three seconds, or as many as you chose, unless you say anything but a
  yes. With "Ask me" that switch does not count. Dardo knows that something costs money
  by the words of the button and of the question around it, and by what you asked for: a
  button that hides that it pays, in a request that never spoke of money, looks like any
  other. What it costs is read from there too, and not from the rest of the page: look at
  the total yourself.
- **The names of your tabs.** When you begin to talk, Dardo reads the names of
  the tabs and windows that are open, so that it hears "go to Invoices" right and
  can go there. They stay in the memory of your Mac until the next time. Only when
  none has the name you said does your model get them, to find the one you mean: at
  most 40, and also of those that no picture shows, as in a private window behind
  another. No log of Dardo keeps that list, and with one app shared it is that
  app's alone.
- **The addresses of your pages.** Before it opens a link, Dardo asks your
  browsers which page each of their windows shows, to go there when it is that one.
  It may press a tab to see what is in it, and goes back when it is another page.
  Which tab came up for a link that it opened is in its memory until it ends. Your
  model hears that a page was open already, and never an address. No log has one,
  and no file of a browser is read. Links leave the private windows of Chrome
  alone. Those of other browsers cannot be told from the rest.
- **What you ask, if you want a record.** "Keep what I ask, what came of it and small
  pictures, for 14 days" in the settings is off until you turn it on. Then
  `~/.dardo/record.jsonl` has your words, as they were understood: that is the
  point of it. It also has what other programs asked for, with their names. It never
  has what Dardo typed, what is in your files, or keys. The words of an order are only
  counted when you speak of a password, a key or a code in it, or when something of it
  was typed into a password field. Of the number of a card, of what goes with it and
  of a code, the words stay without the digits. A password that you say for anything
  else, without calling it one, is in it. When a model gives up or asks you something,
  that is there in its own words, which can be about what was on your screen.
  For each app, page or tab that Dardo went to, `~/.dardo/pictures` has a small
  picture of the screen, with all that was there: also a mail or a chat. They are the
  pictures that a model can get, only smaller: what a model may not see is black, and
  there is none while Dardo holds the screen back, nor of an order whose words are only
  counted or lack a number.
  No report has one. Only you can read these files, and so can a program that runs as
  you.
- **Your recordings.** "Record my voice, for 7 days" in the settings is off until
  you turn it on. Then the sound of what you say lies on your disk, with the words
  that were understood: also a password that you say aloud, and what others say near
  you, so tell them. It is in `~/Library/Application Support/Dardo/voice`. Other
  people with an account on this Mac cannot open it, but every program that runs as
  you can. Dardo sends nothing of it anywhere, and while it records you, its menu
  says so. Each phrase goes after 7 days, and "Delete" takes all of them at once. A
  backup of your Mac, such as Time Machine, can hold them for longer.
- **The key of the author.** The app updates itself from the releases of this
  repository, and nothing of a newer version runs before macOS found it whole and
  signed by whoever signed the app that is there. That key is not on GitHub:
  whoever gets into the account can publish a release, and no app takes it.

[README.md](README.md#privacy) says what leaves the computer and what it asks first, and
[docs/REFERENCE.md](docs/REFERENCE.md#privacy-in-detail) has all of it.

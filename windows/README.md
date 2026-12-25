# Dardo for Windows

A first preview: one program, for a terminal. The brain is part of it, so
nothing else has to run, and it opens no port.

`Dardo-for-Windows.zip` holds `dardo.exe` and how to start it. The program is
not signed yet, so Windows warns you before it starts: choose "More info", then
"Run anyway". With Smart App Control on, Windows 11 does not start it at all.

```
dardo                                      # asks you what to do, time after time
dardo --text "find the invoice of March"   # does that and ends
dardo --mode dry-run                       # tells what it would do, and does nothing
dardo --mode background --private notepad --text "write down the date"
dardo doctor                               # which model works here, and what to fix
dardo --help
```

Dardo works with your mouse and keyboard, in any app. Esc twice stops it, and so
does what you press or click yourself while it works; it then lets go of
whatever it held. It neither types nor clicks in the terminal that it runs in:
there its words would be your next request. In VS Code, JetBrains, Alacritty and
WezTerm that is the whole window that was in front as it started. `--mode
background` works in the one app `--private` names, without your mouse; `--mode
guide` explains. `--fake` tries it on a screen that is none, as a dry run, on any
system.

It sees all that your main display shows and nothing of another one: move the app
there, or name it with `--private`. What can be read there is in its pictures, a
password too, and so is what an app for passwords shows. It makes black only the
fields for a password, for a card and for a code that was sent, as the app calls
them: with `--private` each one of that app, else the one that has the keys, and the
others of its form when that one is for a card. Many pages call a password field so
no longer once it shows its letters. What is in any of these fields is told to nobody.

While it works, a click into the classic console selects no text: until such a
selection ends nobody can write there, and Dardo would stand still. While it waits
for your words, and once it has ended, you can select and copy as always. In the
window of Git Bash no program of Windows can read what you type. There Dardo says
how to start it: from Windows Terminal, or with `winpty dardo`.

What you ask for, it does at once. What you did not ask for, such as to send or
delete something, it announces in the terminal for five seconds: type `no`, type
what you want instead, or press Esc twice. A text of several lines it announces
too, as in many apps a new line sends what is written, but not in Notepad or
WordPad. When you want something sent or deleted, it also announces a click on a
place that the app says nothing of. For a few things it waits for your `yes`, and
no answer within a minute is a no; for a payment it waits until you type
`yes, pay`. The terminal comes to the front for that, and then the window again
that it works in. Set `confirmations = true` in `config.toml` and it waits for
your yes every time. Where nobody can answer, as in a script, it does none of
that and says what it left.

It opens an app by its name in the Start menu, a folder, a link and a page of
the settings ("Bluetooth settings"). It finds no tab by its name, as the app
for the Mac does. A folder of another computer (`\\server\share`) it does not
even look for: Windows would sign you in there, and a web page can have named it.

In the background the app gets clicks, drags, text and single keys. No shortcut
such as Ctrl+S reaches it and nothing stays held down, so Dardo goes through
its menus and buttons.

Whoever names no model gets the first that works: a key in the environment, the
plan of a Claude Code or Codex CLI that is signed in, or Ollama. Before the
first picture Dardo says who gets to see what and what it uses, and asks for your
yes, once for each of them (kept in `%USERPROFILE%\.dardo`).

Dardo runs a Claude Code only where nobody else could have put it. It looks
where its own installer and npm put it and on your PATH, and asks Windows who
owns the file and its folder, and who may change them: you, administrators and
Windows itself will do. A folder right in `C:\` does not, unless you took the
others out: there every user may change what is in it. Nor does one on the
network. `DARDO_CLAUDE_BIN` names one that is somewhere else, which has to pass
the same. Of Codex it finds a `codex.exe`, and not the script that npm installs.

`--private` takes the name of the program (`notepad`) and picks its topmost
window. An app from the Store is found by its own program (`CalculatorApp`),
not by ApplicationFrameHost, which draws the frame of them all. Windows
Terminal is refused, because its tabs can hold other programs: start a shell
in a console of its own (`conhost.exe powershell`) and name the shell. When
nothing fits, the error lists the windows it looked at and why each did not
count. Their titles can name your files.

## What it does with Windows

What decides is plain Rust and tested on any system; `src/win` only calls
Windows.

| Part | Windows | Decided in |
|---|---|---|
| Which app, which windows | `OpenProcess` and `GetProcessTimes` (a number and the moment the process was made), `EnumWindows`, `DWMWA_CLOAKED`, `DWMWA_EXTENDED_FRAME_BOUNDS` | `winlist` |
| Pictures of a display | Windows.Graphics.Capture of the monitor, read back through D3D11. Each frame is taken as it comes, so a picture is the newest one | `frame.rs`, console `canvas.rs` |
| Pictures of one app | one capture per window of the app, put on black; a window handed to another app in between is left out | `winlist`, console `canvas.rs` and `privacy.rs` |
| Elements | UI Automation. Of the app that `--private` names all of them, with `ElementFromHandleBuildCache` on its windows. Of the whole screen one at a time: what a click at a place would press (`ElementFromPointBuildCache`) and what has the keys (`GetFocusedElementBuildCache`), or nothing when the app does not answer within 150 ms. What a password field holds, or anything below one, is never read | `uia.rs` |
| Hands, background | `InvokePattern`, `TogglePattern`, `SelectionItemPattern`, `ExpandCollapsePattern` and `ValuePattern.SetValue`; for points and keys, messages to the app's own windows. The pointer never moves | `uia.rs`, `background.rs` |
| Hands, drive | `SendInput`, every record marked as the agent's. None goes to a program with more rights than Dardo has, which `GetTokenInformation` tells | `keys` |
| Its own terminal | `GetConsoleWindow`, or who owns that one, as Windows Terminal does. Where it is hidden, the window in front as the program starts. `SetConsoleMode` takes the clicks of the classic console and gives them back | `win/terminal.rs`, console `terminal` |
| What opens | `shell:AppsFolder`, which is the Start menu, `ms-settings:` and `ShellExecuteW`. An app that runs already only comes to the front | `apps.rs`, console `places.rs` |
| Whose a program is | `GetSecurityInfo` on the file and its folder: the owner, and everybody who may change it | `program/rights.rs` of `dardo-models` |
| The user | `WH_KEYBOARD_LL` and `WH_MOUSE_LL` on a thread of their own, which swallow nothing. If that thread ends, so does Dardo. But Windows drops a hook that takes too long without saying so, and then Esc is not seen | `hooks.rs` |

In Drive mode text goes out one character at a time with 15 ms between them
(faster, Windows 11 Notepad lost and doubled some). Before each the hands look
again: a key of yours, a modifier that you hold or another window in front ends
the line. With `--private` every point is checked against the app before it is
pressed, and nothing is typed unless that app is in front.

Dardo does not see Esc while a window that runs as administrator has the
focus, such as that of the Task Manager: Windows keeps its keys from other
programs. Click another window first. Windows also lets no other program click or
type there, and does not tell them. So Dardo looks before each line, and says it.

One point is one pixel (per-monitor DPI, version 2). With `--private` the
session stays on the display that showed most of the app when it started.

## What has been tried

`cargo test -p dardo-windows` runs what decides, on any system, and also the
whole program with its brain (`tests/e2e_windows`): with a stand-in for Claude
Code (`../console/fixtures/claude.rs`) that replays a script, and with the hands of Drive
mode on a Windows that is none. There it writes a sentence, clicks a button, and
is stopped in the middle of a line. From another system, `cargo clippy --target
x86_64-pc-windows-msvc -p dardo-windows --all-targets` checks the types of the
rest.

GitHub runs all of it on Windows Server 2025 with every change
(`.github/workflows/tests.yml`), and builds and starts the ZIP there before a
release (`packages.yml`). **Nobody has told us yet how it does on a Windows of their own.**

There, or on a desktop that you can give to it, `DARDO_WINDOWS_E2E=1` lets
the rest of `tests/e2e_windows` use the mouse and the keyboard. It opens a small
window of its own (`src/bin/fixture.rs`: a field, a password field with a secret
in it, a button) and Notepad. The whole program fills in that window without the
pointer; with the pointer it writes into Notepad, saves with Ctrl+S and presses
the button. The tests also check that the secret is in no list and told of no
field, that every picture is the newest one and of that window alone, that Esc
twice ends a long line, and that the agent's own Esc is not taken for yours.
`started.rs` starts the real program as terminals do: in a console that is hidden,
in one of its own that has its clicks back at the end and after Ctrl+C, and with
the pipe of Git Bash.

Two things cannot be tried there: a program that runs as administrator, because
the tests do that themselves, and a second display.

If every build script fails with `LNK1104: cannot open file`, the path of the
checkout is too long for the linker: set `CARGO_TARGET_DIR` to a short folder.

## The ZIP and the installer

```
pwsh windows/packaging/build-zip.ps1
pwsh windows/packaging/build-msi.ps1
pwsh windows/packaging/check-msi.ps1 -Msi windows/packaging/out/Dardo-<version>-x64.msi
```

The first builds `Dardo-for-Windows.zip`, unpacks it into a new folder and starts
what is in it. The second builds `Dardo-<version>-x64.msi` with WiX 5:
`dardo.exe` in Program Files and on PATH, and an entry in the Start menu. The
third installs that on a throwaway machine, looks for all of it, and removes it.
The program needs no Visual C++ runtime and holds no path of the machine that
built it; the build fails otherwise. None of them signs or publishes anything.
GitHub runs the first before a release. The other two have not run since the brain
became part of the program, and nobody offers an installer yet.

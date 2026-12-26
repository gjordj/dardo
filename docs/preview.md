# Try Dardo on Windows or Linux

This is a first preview: Dardo in a terminal. You type what you want, and it does it with your
mouse and keyboard. Tests try each change in real windows, but **nobody has told us yet how
it does on a desktop of their own**. Stay with it while it works, and
[tell us](https://github.com/manurueda/dardo/issues) what went wrong.

1. Get [Claude Code](https://claude.com/claude-code) for the terminal, start it once and sign in.
   It does the thinking, and needs a paid Claude plan. On Windows one inside WSL does not count.
   Codex, an API key, Ollama or [a server of your own](#a-model-of-your-own) will do as well.
2. Get `Dardo-for-Windows.zip` or `Dardo-for-Linux.tar.gz` from the
   [releases](https://github.com/manurueda/dardo/releases), and unpack it.
3. **Windows:** double-click `dardo`. Nobody has signed it yet, so Windows warns you: click "More
   info", then "Run anyway". Where Smart App Control is on, it does not start.
   **Linux** (Intel or AMD; Ubuntu 24.04, Debian 13, Fedora 40 or newer): log in with X11, which
   Ubuntu 24.04 calls "Ubuntu on Xorg". Install the two packages that `README.txt` names, and type
   `./dardo`. Nobody has tried Wayland, where you stop it in another way: read `README.txt` first.
4. It asks for your yes, because pictures of your main screen go to the company whose model
   thinks, and because it uses your mouse and keyboard. If you agree, type `y` and press Enter.
5. Type what you want, such as: open Notepad and write a shopping list.

**To stop it,** press Esc twice, or click or press any key while it works. `exit` ends it. Before it
sends or deletes something that you did not ask for, it tells you for five seconds: type `no` and
press Enter, and it does not. A payment waits until you type `yes, pay`.
**It cannot yet** hear you or talk, see a second screen, go to a tab by its name or update itself.

## A model of your own

Any server that speaks the API of OpenAI will do, at its own address, if its model takes pictures:
Dardo works from what is on your screen. With a model named like this, Claude Code is not used.

On Windows, in a Command Prompt; then open a new one and start Dardo there:

```
setx DARDO_PROVIDER "openai-compatible:MODEL"
setx DARDO_OPENAI_COMPATIBLE_BASE_URL "https://your-server/v1"
setx OPENAI_COMPATIBLE_API_KEY "your key"
```

On Linux, in the terminal that you start it from: `export DARDO_PROVIDER=openai-compatible:MODEL`,
and the other two in the same way.

`MODEL` is the name that your server gives it. Leave out the key if it needs none. The address has
to begin with `https://`, unless the server runs on the same computer. `dardo doctor --ping` asks the
model for a word and says whether it answers. How well Dardo does depends on the model: tell us which
one you took.

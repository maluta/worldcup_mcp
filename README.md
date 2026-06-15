# World Cup Stats for Claude (and Codex) — Easy Setup Guide

This little program lets **Claude** (and the **Codex** assistant) answer questions
about the **FIFA World Cup** — scores, matches, standings, top scorers, teams and
players — using real, up-to-date data.

You set it up once. After that, you just chat normally, for example:

> *"Who is the current World Cup top scorer?"*
> *"Show me the results of the latest World Cup matches."*
> *"What group is Brazil in and how are they doing?"*

This guide is written for people who **don't write code**. Follow the steps for
your computer (Windows, Mac, or Linux). It takes about **10–15 minutes**.

> 👩‍💻 Are you technical / a developer? See **[TECHNICAL.md](TECHNICAL.md)** instead.

---

## What you'll need (the big picture)

There are just **4 steps**:

1. **Get a free key** (a password-like code) from the football data website.
2. **Install a tool called Rust** (this is what builds the program). One-time.
3. **Build & install the program** with one command.
4. **Connect it to Claude** and save your key.

Don't worry if some words are new — every command is written out for you to copy.

> **Word bank**
> - **Terminal** (Mac/Linux) or **PowerShell** (Windows): a window where you type
>   commands. We'll show you how to open it.
> - **API key / token:** a private code that proves you're allowed to use the
>   football data service. Keep it secret, like a password.

---

## Step 1 — Get your free football data key

1. Go to **<https://www.football-data.org/client/register>**.
2. Sign up with your email (it's free).
3. They'll email you an **API token** — a long code that looks something like
   `a1b2c3d4e5f6...`.
4. **Copy it and keep it somewhere safe.** You'll paste it in Step 4.

---

## Step 2 — Open your command window

You'll type a few commands. First, open the right window for your system:

- **Windows:** Click Start, type **PowerShell**, and open **Windows PowerShell**.
- **Mac:** Press `Cmd + Space`, type **Terminal**, press Enter.
- **Linux:** Open your **Terminal** app (often `Ctrl + Alt + T`).

Keep this window open for the next steps.

---

## Step 3 — Install Rust (one time only)

"Rust" is the toolkit that turns this program's source code into something your
computer can run. You only ever do this once.

### Windows

1. Go to **<https://rustup.rs>** and download/run the installer (`rustup-init.exe`).
2. When it asks, choose the default option (press Enter / "1").
3. If it mentions you need **"Microsoft C++ Build Tools"**, let it guide you, or
   install **"Visual Studio Build Tools"** from
   <https://visualstudio.microsoft.com/visual-cpp-build-tools/> (pick the
   "Desktop development with C++" option), then restart this step.
4. **Close and reopen PowerShell** when it's done.

### Mac

Paste this into Terminal and press Enter, then follow the prompts (choose the
default option):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

If it says `command not found: curl`, first run `xcode-select --install`, then try
again. When finished, **close and reopen Terminal**.

### Linux

Paste this into Terminal and press Enter, then choose the default option:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

When finished, **close and reopen Terminal** (or run `source "$HOME/.cargo/env"`).

### Check it worked (all systems)

Type this and press Enter:

```bash
cargo --version
```

If you see something like `cargo 1.96.0`, you're good. ✅

---

## Step 4 — Build & install the World Cup program

1. **Get the program's folder onto your computer** (the `worldcup_mcp` folder that
   contains this README). If someone shared it with you, save it somewhere easy to
   find, like your Desktop.

2. **Go into that folder** in your command window. Replace the path with where you
   actually put it:

   - **Windows (PowerShell):**
     ```powershell
     cd "$HOME\Desktop\worldcup_mcp"
     ```
   - **Mac / Linux (Terminal):**
     ```bash
     cd ~/Desktop/worldcup_mcp
     ```

   > Tip: you can type `cd ` (with a space) and then **drag the folder** into the
   > window to fill in the path automatically.

3. **Build and install it** with one command (this takes a couple of minutes the
   first time — that's normal):

   ```bash
   cargo install --path .
   ```

   When it finishes you'll see `Installed package ... (executable 'worldcup-mcp')`.
   The program is now on your computer and ready. ✅

---

## Step 5 — Connect it to Claude and save your key

This is the step where your secret key from Step 1 gets used. Pick the option that
matches how you use Claude.

### If you use **Claude Code** (the command-line / terminal version)

Run **one** command. Replace `PASTE-YOUR-KEY-HERE` with the token from Step 1:

- **Windows (PowerShell):**
  ```powershell
  claude mcp add worldcup -s user --env FOOTBALL_DATA_API_TOKEN=PASTE-YOUR-KEY-HERE -- worldcup-mcp
  ```
- **Mac / Linux (Terminal):**
  ```bash
  claude mcp add worldcup -s user --env FOOTBALL_DATA_API_TOKEN=PASTE-YOUR-KEY-HERE -- worldcup-mcp
  ```

That's it. The `-s user` part means it works in **all** your projects.

**Check it's connected:**

```bash
claude mcp get worldcup
```

Look for **`Status: ✔ Connected`**. 🎉

Now start (or restart) Claude Code and ask it a World Cup question!

### If you use the **Codex** assistant

Open the file `~/.codex/config.toml` in a text editor (create it if it doesn't
exist) and add these lines, pasting your key where shown:

```toml
[mcp_servers.worldcup]
command = "worldcup-mcp"
args = []

[mcp_servers.worldcup.env]
FOOTBALL_DATA_API_TOKEN = "PASTE-YOUR-KEY-HERE"
```

Save the file and restart Codex.

---

## You're done! Try it out

Open Claude (or Codex) and ask things like:

- *"Using the worldcup tools, who won the most recent World Cup?"*
- *"List the finished World Cup matches and their scores."*
- *"Show the current top 5 World Cup goal scorers."*

The assistant will fetch live data and answer. ✨

---

## Help! Something went wrong (Troubleshooting)

### ❌ "Failed to reconnect to worldcup: -32000"

This almost always means **your key is missing or empty**. Fix it by re-adding the
server with your real key (replace `PASTE-YOUR-KEY-HERE`):

```bash
claude mcp remove worldcup -s user
claude mcp add worldcup -s user --env FOOTBALL_DATA_API_TOKEN=PASTE-YOUR-KEY-HERE -- worldcup-mcp
```

Then check `claude mcp get worldcup` shows **Connected**.

### ❌ `cargo: command not found` (or `'cargo' is not recognized`)

Rust isn't installed yet, or you didn't reopen your command window after installing
it. Go back to **Step 3**, finish it, then **close and reopen** the window.

### ❌ `worldcup-mcp: command not found`

The program didn't finish installing. Make sure you ran `cargo install --path .`
from **inside** the `worldcup_mcp` folder (Step 4) and that it ended with
`Installed package`.

### ❌ Windows: an error about "link.exe" or "C++ build tools"

Install the **Visual Studio Build Tools** (the "Desktop development with C++"
option) from
<https://visualstudio.microsoft.com/visual-cpp-build-tools/>, then run
`cargo install --path .` again.

### ❌ It answers some questions but says "restricted / subscription" for others

That's normal. The **free** football data plan only includes certain data (current
competition info, recent matches, teams, standings). Older historical details and
some stats require a paid plan on the football data website.

### ❓ How do I update the program later?

If you get a newer version of the folder, go into it and run:

```bash
cargo install --path . --force
```

### ❓ How do I remove it?

```bash
claude mcp remove worldcup -s user
cargo uninstall worldcup-mcp
```

---

## A note on your key (privacy)

Your API key is private, like a password. The setup above stores it so Claude can
use the program — only on **your** computer. Don't share it or post it online. If
you ever think it leaked, log in to football-data.org and request a new one.

---

*Want the technical details, the list of all 9 tools, or developer setup? See
**[TECHNICAL.md](TECHNICAL.md)**.*

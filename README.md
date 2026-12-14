# HyprPilot

A lightweight, cross-platform AI assistant built for **Arch Linux / Hyprland, Ubuntu 24.04+ / Debian 13+, macOS, and Windows** in **Rust + GTK4 / Libadwaita + WebKitGTK 6.0 (Linux) / Edge WebView2 (Windows) + Ratatui TUI**.

[Product site](https://hyprpilot-telemetry.fly.dev/) · [Documentation portal](https://hyprpilot-telemetry.fly.dev/docs/) · [Latest release](https://github.com/noorulislam770/hyprpilot/releases/latest)

## Features

- **System-Interactive Agent Mode (`Agent` toggle / `:agent`)**:
  - Ask HyprPilot to inspect your local machine or remote servers directly (e.g., *"find the top 20 largest files in `~`"* or *"compare `~/Downloads/voipmonitor.conf` with `192.168.20.121:~/sniffer.conf` and show me the diff"*).
  - Built-in tools: `find_largest_files`, `diff_files` (local & remote SSH unified diffs), `ssh_read_file`, `ssh_run`, `read_file`, `list_dir`, `write_new_file`, and `run_shell` — working across OpenAI, Anthropic, Gemini, Groq, DeepSeek, OpenRouter, and Ollama.
  - **3-Tier Safety Policy**: catastrophic commands (`rm -rf /`, `mkfs`, `dd of=/dev/*`, fork bombs, `shutdown`/`reboot`) are permanently blocked; read-only tools and new-file creation auto-run; mutating/deleting commands pause for one-click **Approve / Reject** in GUI and TUI.
  - **Interactive SSH**: uses `~/.ssh/config` and SSH agent automatically (e.g., `ssh mars`), and opens a one-shot masked **SSH Password** prompt (held only in memory, never saved) when a host requires password auth.
- **Multimodal Attachments & Conversation Export/Import**:
  - Attach images (PNG/JPG/WebP/GIF — native vision across OpenAI, Anthropic, Gemini), PDFs, and UTF-8 code/text files via `+` in GUI or `:attach <path>` in TUI.
  - Export conversations to `.md`, styled `.html`, or `.json` and import `.json` chats via GUI overflow menu or TUI `:export` / `:import`.
- **Provider Key Management, Dimming & Model Token-Tier Colors**:
  - Manage provider API keys visually in GUI Settings (`Ctrl+,`) or interactively inside the TUI via **`Ctrl+K` / `:keys`** (shows the exact `config.toml` storage path and masked keys).
  - Unconfigured providers are dimmed with a `No key` badge; models are color-coded by token/cost tier (`Free`, `Fast`, `Std`, `Heavy`) across GUI and TUI.

- **Dual UI Modes (GUI + TUI)**:
  - **Lightweight Native GUI (`hyprpilot`)**: `Alt + Space` (configurable) toggles a GTK4/Libadwaita window with Native Chat and persistent WebKitGTK portals.
  - **Terminal TUI (`hyprpilot-tui`)**: `Alt + Shift + Space` (configurable) pops open a floating terminal running the fast Ratatui TUI, automatically selecting your last-used provider & model and sharing SQLite history.
  - **Modern chat surface**: centered composer and greeting on a new chat, right-aligned user bubbles, unboxed assistant replies with Copy / Regenerate / stats, Markdown rendered live while streaming, and a jump-to-latest button.
  - **Edit & branch**: edit any earlier prompt (GUI Edit button, or `:edit N` in the TUI) and resend it. HyprPilot starts a new `(branch)` chat with the conversation up to that point; the original chat is kept.
  - **Stop really stops**: Stop closes the connection to the provider, so no more tokens are generated or billed. The partial answer is kept.
  - **Built-in Preview Engine, inside the chat**:
    - **Inline artifacts**: `html`, `svg`, and `markdown` code blocks in replies render as live previews right in the conversation, with Preview / Code tabs, Copy, and Expand.
    - **Viewer sheet** (`Ctrl+E`, or Expand): a full in-window viewer for **HTML**, **SVG**, **PDF** (page-by-page, zoom, `pdftotext` extraction), **Markdown**, **Images** (`png`, `jpg`, `webp`, `gif`), and source/text files. Previewed pages run sandboxed: an isolated web session, no popups, and links open in your browser.
    - Terminal CLI preview: `hyprpilot --preview <file>` (GUI), `hyprpilot-tui --preview <file>` (Kitty inline graphics / ANSI), `hyprpilot-tui --view <file>` (scrollable pager).
- **Shared Session Daemon (`hyprpilotd`)**:
  - GUI and TUI are thin clients of one background daemon that owns all AI streams, SQLite history, and config. Watch the same reply stream live in both at once, or run several chats in parallel; the sidebar shows activity on chats streaming in the background.
  - Started automatically by the first client and upgraded automatically when you install a new build. A daemon that is busy serving another install (for example a dev build) is shared rather than restarted, so two installs never kill each other's chats.
- **Instant Hyprland Toggle (`hyprpilot-toggle`)**:
  - Defaults to `Alt + Space` (GUI) and `Alt + Shift + Space` (TUI), both configurable in Settings or `~/.config/hyprpilot/config.toml`.
  - Launches centered at **50% × 50%** of your screen on first open.
  - Remembers your **exact last floating position, size, and fullscreen state** (`~/.local/state/hyprpilot/window.json`) when toggled away and back.
  - Hides silently into `special:hyprpilot` so chats and logged-in web sessions stay warm in memory with zero reload.
  - Supports fullscreen (`F11` or headerbar button) and `Esc` to hide.
- **Built-in Updater & Friendly CLI**:
  - **GUI**: Always-visible version & update indicator in the sidebar footer (`vX.Y.Z` → `→ vNEW`) and top header bar (`↑ vNEW`), plus a slide-down update banner and **Settings → Updates**. Clicking downloads, SHA-256 verifies, installs all four binaries atomically, and offers one-click **Restart**.
  - **TUI**: Always-visible clickable version & update pill in the 1-row header (`vX.Y.Z` → `vX.Y.Z → vNEW` → `✓ Restart`) plus `:update` modal with live progress and in-place restart.
  - **CLI**: `hyprpilot --check-update` / `--update`, `hyprpilot-tui --check-update` / `--update`, and comprehensive `--help` on all four binaries (`hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, `hyprpilotd`).
- **Dual-Mode AI Support**:
  - **Native Fast Chat**: Pure-Rust SSE streaming for **OpenAI**, **Claude (Anthropic)**, **Google Gemini**, **DeepSeek**, **Groq**, **OpenRouter**, **local Ollama**, and **Custom Bearer Token / Custom Header** endpoints. Includes local SQLite chat history (`~/.local/share/hyprpilot/history.db`), full-text search, "Linux Quick Mode", and one-click code block copy (`wl-copy`).
  - **Embedded Web Portals (WebKitGTK 6.0 on Linux / Edge WebView2 on Windows)**: Persistent web tabs for **ChatGPT**, **Claude**, **Microsoft Copilot**, **Gemini**, **DeepSeek**, and custom URLs. Sign in once — cookies and sessions persist across restarts. On Windows, the Preview sheet and Web Portals render natively via Microsoft Edge WebView2 (`WebView2Loader.dll` bundled).

---

## Install

HyprPilot ships as **four binaries** that must sit together in the same directory on your `PATH`:

| Binary | Role |
| --- | --- |
| `hyprpilot` | GTK4 / Libadwaita GUI |
| `hyprpilot-tui` | Ratatui terminal client and CLI renderer |
| `hyprpilotd` | Shared background session daemon (auto-started) |
| `hyprpilot-toggle` | Fast Hyprland hotkey launcher |

### Runtime Dependencies

- **Arch Linux**:
  ```bash
  sudo pacman -S --needed \
    gtk4 libadwaita webkitgtk-6.0 \
    poppler sqlite wl-clipboard which hyprland
  ```
- **Ubuntu 24.04+ / Debian 13+ (Trixie)**:
  ```bash
  sudo apt update && sudo apt install -y \
    libgtk-4-1 libadwaita-1-0 libwebkitgtk-6.0-4 \
    libsqlite3-0 poppler-utils wl-clipboard xclip
  # For building from source, install the -dev packages:
  # sudo apt install -y build-essential pkg-config libgtk-4-dev libadwaita-1-dev libwebkitgtk-6.0-dev libsqlite3-dev
  ```
- **Ubuntu 22.04 (TUI only)**: GTK 4.6 and libadwaita 1.1 are too old for the GUI (it needs GTK 4.14 and libadwaita 1.5), so 22.04 gets the **TUI + daemon + toggle** edition built against glibc 2.35. It needs no GTK packages; install `poppler-utils wl-clipboard xclip` for PDF previews and clipboard support. On this edition `hyprpilot-toggle` opens the TUI, so both Super+Space and Alt+Space work.
- **macOS (Homebrew)**:
  ```bash
  brew install gtk4 libadwaita pkg-config poppler
  ```
- **Windows**:
  - Prebuilt `hyprpilot-<version>-windows-x86_64.zip` is **self-contained** — includes `hyprpilot.exe` (GTK4/Libadwaita GUI + embedded Microsoft Edge WebView2), `hyprpilot-tui.exe`, `hyprpilotd.exe`, `hyprpilot-toggle.exe`, `WebView2Loader.dll`, and all required GTK4/Libadwaita DLLs and schemas (no MSYS2 install needed to run).

- `poppler` provides `pdfinfo` / `pdftoppm` / `pdftotext` for PDF previews.
- Clipboard auto-detects `wl-copy` (Wayland), `xclip`/`xsel` (X11), `pbcopy` (macOS), `clip.exe` (Windows), and falls back to terminal OSC 52.
- On non-Hyprland desktops (GNOME, KDE, Sway, macOS, Windows), `hyprpilot-toggle` toggles the GUI via IPC or launches the TUI in your system terminal (`kitty`, `foot`, `alacritty`, `wezterm`, `gnome-terminal`, `konsole`, `Terminal.app`, `wt.exe`).

### Option A: Prebuilt Packages from GitHub Releases

- **Ubuntu 24.04+ / Debian 13+ (`.deb`)**:
  ```bash
  VERSION=v0.30.0
  curl -LO "https://github.com/noorulislam770/hyprpilot/releases/download/${VERSION}/hyprpilot_${VERSION#v}_amd64.deb"
  sudo apt install "./hyprpilot_${VERSION#v}_amd64.deb"
  ```
  This `.deb` requires Ubuntu 24.04+ / Debian 13+. On **Ubuntu 22.04** use the TUI-only package. It replaces a `hyprpilot` package that is already installed.
  ```bash
  curl -LO "https://github.com/noorulislam770/hyprpilot/releases/download/${VERSION}/hyprpilot-tui_${VERSION#v}_amd64.deb"
  sudo apt install "./hyprpilot-tui_${VERSION#v}_amd64.deb"
  ```
  Or download `hyprpilot-linux-x86_64-tui.tar.gz` and run `./install.sh`. The installer picks the TUI-only edition by itself whenever glibc is older than 2.39 (`--tui-only` forces it).
- **Arch Linux (`x86_64`)**:
  ```bash
  VERSION=v0.30.0   # or see https://github.com/noorulislam770/hyprpilot/releases/latest
  curl -LO "https://github.com/noorulislam770/hyprpilot/releases/download/${VERSION}/hyprpilot-${VERSION}-linux-x86_64.tar.gz"
  curl -LO "https://github.com/noorulislam770/hyprpilot/releases/download/${VERSION}/SHA256SUMS.txt"
  sha256sum -c --ignore-missing SHA256SUMS.txt

  tar -xzf "hyprpilot-${VERSION}-linux-x86_64.tar.gz"
  install -Dm755 -t ~/.local/bin "hyprpilot-${VERSION}-linux-x86_64"/hyprpilot{,-tui,-toggle,d}
  ```
- **macOS (`aarch64`)**: download `hyprpilot-${VERSION}-macos-aarch64.tar.gz` (includes GTK4 GUI + TUI + Daemon + Toggle; install `brew install gtk4 libadwaita`).
- **Windows (`x86_64`)**: download `hyprpilot-${VERSION}-windows-x86_64.zip`, extract it, and run `hyprpilot.exe` (GTK4 GUI) or `hyprpilot-tui.exe` (TUI) directly — all required GTK4/Libadwaita DLLs and schemas are bundled.

### Option B: Build from Source

```bash
git clone https://github.com/noorulislam770/hyprpilot.git
cd hyprpilot

# Full Linux build (GTK4 GUI + WebKitGTK Portals + TUI + daemon + toggle)
cargo build --release --locked --bins

# GTK4 GUI without WebKitGTK (macOS, or minimal Linux without webkitgtk-6.0)
cargo build --release --locked --no-default-features --features gui --bins

# Headless / TUI + Daemon only (zero GTK/WebKit dependencies — Windows, macOS, SSH servers)
cargo build --release --locked --no-default-features --bins
```

To build a local `.deb` package on Linux:
```bash
./scripts/build-deb.sh target/release dist/

# TUI-only package (Ubuntu 22.04): build with --no-default-features first
cargo build --release --locked --no-default-features --bins
./scripts/build-deb.sh --tui-only target/release dist/
```
```

### Verify

```bash
hyprpilot --version
hyprpilot-tui --version
```

### Upgrading

Install the new binaries over the old ones. The next GUI/TUI launch notices the build changed and restarts `hyprpilotd` automatically. Run `hyprpilot --quit` first if the GUI is running in the background.

---

## Hyprland Setup (Configurable Hotkey)

Run the built-in setup command once:

```bash
hyprpilot --install-hyprland
```

This does two things automatically:
1. Generates **`~/.config/hypr/hyprpilot.lua`** (for ML4W / Lua Hyprland configs) and **`~/.config/hypr/hyprpilot.conf`** (for standard `hyprland.conf`) with:
   - Floating window rule (`50% 50%`, centered by default)
   - Your configured toggle hotkey (default: `ALT + SPACE` -> `hyprpilot-toggle`)
2. Ensures `~/.config/hypr/custom.lua` loads `pcall(require, "hyprpilot")` (or `hyprland.conf` sources `hyprpilot.conf`), then reloads Hyprland.
3. Installs launcher entries (`dev.noor.HyprPilot.desktop`, `dev.noor.HyprPilotTui.desktop`) and the HyprPilot app icon under `~/.local/share/`.

### Changing the Toggle Hotkey
- **Via GUI**: Open **Settings (`Ctrl+,`) → General & Hyprland**, type a new hotkey (e.g. `SUPER + A` or `ALT + Q`), and click **Apply & Reload Hyprland**.
- **Via Config**: Edit `toggle_hotkey` in `~/.config/hyprpilot/config.toml` and run `hyprpilot --install-hyprland`.

---

## Getting Tokens & Using Existing ChatGPT / Claude Logins

HyprPilot gives you two ways to connect to AI models:

1. **Using Your Existing ChatGPT / Claude / Copilot Account (No API Key Needed)**
   - Your Chrome login at `chatgpt.com` or `claude.ai` uses browser web sessions protected by Cloudflare/anti-bot checks, not a developer API key.
   - Switch to **Web Portals (`Ctrl+2`)** inside HyprPilot, select **ChatGPT** (or Claude / Copilot / Gemini / DeepSeek), and sign in **once**. Cookies stay saved in `~/.local/share/hyprpilot/webdata/` across toggles and reboots.

2. **Using Native Fast Chat (`Ctrl+1`) with API Keys or Local Ollama**
   - Open **Settings (`Ctrl+,`) → Native AI & Tokens**, choose a provider, and paste its API key:
     - **Google Gemini (Free tier)**: `https://aistudio.google.com/apikey`
     - **Groq (Free tier, fast Llama)**: `https://console.groq.com/keys`
     - **OpenRouter (includes `:free` models)**: `https://openrouter.ai/keys`
     - **OpenAI API**: `https://platform.openai.com/api-keys` *(separate from `chatgpt.com` Plus/Free web login)*
     - **Claude (Anthropic)**: `https://console.anthropic.com/settings/keys`
     - **DeepSeek**: `https://platform.deepseek.com/api_keys`
     - **Ollama (Local, no key)**: Install & run `ollama serve`, then pick **Ollama (Local)**.
     - **Custom Bearer / Token Endpoint**: For custom/self-hosted gateways accepting a Bearer token or custom headers.
   - Gateways that authenticate with their own headers: set `auth_mode = "custom_headers"` and put the credentials in `extra_headers`; no token is needed, for any provider kind.
   - Optional per provider: `max_output_tokens = 16000` in `config.toml` raises the output cap for providers that require one (Anthropic; default 8192).

---

## Command-Line Usage

```bash
hyprpilot                          # Show the GUI (starts it in the background if needed)
hyprpilot --preview <file>         # Open a file in the GUI preview viewer
hyprpilot --install-hyprland       # Write Hyprland binds/rules and reload Hyprland
hyprpilot --quit                   # Quit the background GUI

hyprpilot-tui                      # Interactive TUI (auto-starts hyprpilotd)
hyprpilot-tui "how do I list open ports?"   # Stream one answer to stdout
hyprpilot-tui -- -rf vs -r         # Use -- when the prompt starts with '-'
hyprpilot-tui --render notes.md    # Render Markdown/HTML/PDF text with ANSI colors
hyprpilot-tui --view report.pdf    # Scrollable pager
hyprpilot-tui --quit               # Stop the background daemon

hyprpilot-toggle [--tui]           # What the Hyprland hotkeys run
```

All four binaries support `--version`; `hyprpilot` and `hyprpilot-tui` also support `--help`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Alt + Space` *(default, configurable)* | Toggle HyprPilot GUI show/hide via Hyprland |
| `Alt + Shift + Space` *(default, configurable)* | Toggle HyprPilot TUI terminal (`hyprpilot-toggle --tui`) |
| `F11` | Toggle Fullscreen |
| `Esc` | Hide window (configurable in Settings) |
| `Ctrl + 1` (`Alt + 1`) / `Ctrl + 2` (`Alt + 2`) | *(GUI)* Switch between Native Chat and Web Portals |
| `Ctrl + E` / `Ctrl + 3` | *(GUI)* Open / close the preview viewer sheet *(TUI: `Ctrl + E`)* |
| `Ctrl + B` or `Ctrl + \` | Toggle Recents sidebar *(TUI: 3-pane layout)* |
| `Ctrl + G` / `F4` / `Alt + H` | *(GUI)* Open sidebar & search chats *(TUI: `Ctrl + G` / `F4` browse history)* |
| `Ctrl + K` / `:keys` | *(TUI)* Open interactive API Key Manager (shows `config.toml` path) *(GUI: `Ctrl + K` searches chats)* |
| `:agent` / `Agent` pill | Toggle System-Interactive Agent Mode (local/SSH tools, unified diffs, approval prompts) |
| `Ctrl + P` (`F2` / `Alt + P`) / `Ctrl + M` (`F3` / `Alt + M`) / `Ctrl + R` (`F5`) | Switch Provider / Switch Model / Refresh Models |
| `Ctrl + O` | Open & preview a local file |
| `Ctrl + N` | Start a new chat |
| `Ctrl + Y` / `Ctrl + L` | Copy last reply / Toggle Linux Quick mode |
| `Ctrl + U` / `Ctrl + X` | Clear composer input / Stop active generation |
| `Ctrl + Shift + R` / `Ctrl + Shift + E` | *(GUI)* Regenerate last reply / Edit & branch last prompt |
| `Alt + Up` / `Alt + Down` | Recall previous / next sent prompt in composer |
| `F1` / `Ctrl + ?` | Open Keyboard Shortcuts / Help |
| `Ctrl + ,` | *(GUI)* Open Settings |
| `Ctrl + Q` | Quit HyprPilot |
| `Enter` / `Shift + Enter` | Send prompt / Insert newline |
| `Ctrl + Backspace` / `Ctrl + W` | *(TUI)* Delete previous word |
| `:edit [N]` | *(TUI)* Edit your Nth prompt (default: last) and resend it as a new branch |
| `:layout save <name>` / `:layout load <name>` / `:layout list` / `:layout delete <name>` | *(TUI)* Named layout presets (pane split, preview side, Zen mode) |

---

## Data & Config Paths

- **Config (mode `0600`)**: `~/.config/hyprpilot/config.toml`
- **Chat History (SQLite)**: `~/.local/share/hyprpilot/history.db`
- **WebKit Portal Cookies/Cache**: `~/.local/share/hyprpilot/webdata/`
- **TUI Settings, Keybinds & Layout Presets**: `~/.config/hyprpilot/tui.toml`
- **Window Geometry State**: `~/.local/state/hyprpilot/window.json` (GUI), `tui-window.json` (TUI)
- **PDF Preview Cache**: `~/.local/state/hyprpilot/pdf-preview/`
- **Daemon & GUI Sockets**: `$XDG_RUNTIME_DIR/hyprpilotd.sock`, `$XDG_RUNTIME_DIR/hyprpilot.sock`

> If `config.toml` ever fails to parse (for example after a hand edit), HyprPilot starts with defaults and first saves an untouched copy as `config.toml.broken-<timestamp>` next to it. Fix that file and move it back to restore your providers and tokens.

---

## Running Tests

```bash
cargo test --offline --locked
# without webkitgtk-6.0 installed:
cargo test --offline --locked --no-default-features
```

---

## Releasing

See [`CHANGELOG.md`](CHANGELOG.md) and [`.ai/CONVENTIONS.md`](.ai/CONVENTIONS.md). In short: bump `Cargo.toml`, add a `## [X.Y.Z] - YYYY-MM-DD` changelog entry, run `./scripts/release.sh --dry-run`, then `./scripts/release.sh`. Pushing the `vX.Y.Z` tag triggers `.github/workflows/release.yml`, which builds, checksums and publishes the GitHub Release.

---

## Architecture Docs, Design Suite & Static Site

Comprehensive architecture diagrams, IPC wire protocol docs, storage schemas, the Cloud Telemetry server (`server/`), and the complete per-release Extended Release Atlas live in `docs/manual/`. The public documentation portal at `/docs/` adds searchable source references and interactive diagrams; its dependency-free static generator lives in `docs/site_gen/`.

Industry-standard Word (`.docx`) engineering deliverables live in `docs/design/`:
- **Master Software Design Document**: `docs/design/HyprPilot_Design_Document.docx`
- **High-Level Design (HLD)**: `docs/design/HyprPilot_HLD.docx`
- **Low-Level Design (LLD)**: `docs/design/HyprPilot_LLD.docx`

```bash
# Regenerate all 7 shared SVGs (docs/assets/), 3 Word (.docx) files, and chapters 09-10
python3 scripts/gen_design_docs.py

# Verify docs & intra-doc links (runs both code-index and design-docs generators)
./scripts/docs.sh check

# Generate and preview the public documentation portal
python3 docs/site_gen/gen_site.py
python3 -m http.server 8081 --bind 127.0.0.1 --directory docs/site

# Build and serve the local Rustdoc + Maintainer Manual + Design Docs site
./scripts/docs.sh serve 8080
```

# HyprPilot — Context & Architecture Summary

> **Version**: see `Cargo.toml` / `CHANGELOG.md` (every binary also reports it with `--version`).
> **Primary AI Context Hub**: See [`.ai/README.md`](.ai/README.md) for architecture invariants, shared GUI/TUI design system tokens, prompt templates, task backlog, and detailed session logs.

## 1. Subsystems & Binaries (`~/.local/bin/`)

- `hyprpilot` (`src/main.rs`): Persistent GTK4/Libadwaita + WebKitGTK 6.0 GUI (`--preview`, `--self-test`, `--install-hyprland`, `--toggle`, `--hide`, `--quit`, `--version`).
  - Chat surface: Recents sidebar grouped by recency, a proportional conversation column, live-streamed Markdown, and inline artifacts (HTML / SVG / Markdown).
  - The preview engine opens as a viewer sheet over the chat; there is no side panel.
  - Editing an earlier prompt branches the chat (`DaemonCmd::BranchFrom`); history is never rewritten in place.
- `hyprpilot-tui` (`src/bin/hyprpilot-tui.rs`): Modal Neovim/Emacs Ratatui client (`--render`, `--preview`, `--view`, `--daemon`, `--quit`, `--version`, and one-shot streaming; use `--` before prompts that start with `-`).
- `hyprpilotd` (`src/bin/hyprpilotd.rs`): Shared background multi-chat daemon owning SQLite WAL history (`HistoryDb`), concurrent SSE streaming, PID lockfiles, and `BUILD_ID` lockstep upgrades (`--version`).
- `hyprpilot-toggle` (`src/bin/hyprpilot-toggle.rs`): Fast Hyprland window/workspace toggle utility (`--tui`, `--version`).

## 2. Config & Data Paths

- `~/.config/hyprpilot/config.toml` — Providers, credentials, Web Portals, hotkeys, theme (`0o600` atomic writes). An unparsable file is preserved as `config.toml.broken-<unix-secs>` before defaults are used.
- `~/.config/hyprpilot/tui.toml` — Separated TUI behavior/keybind config (`zen_mode`, `start_mode`, `show_tips`, `preview_side`, `pane_ratios`, `[layouts.<name>]` presets).
- Both config files are re-read by the daemon before every change it saves, so GUI Settings, the TUI and hand edits never overwrite each other.
- `~/.local/share/hyprpilot/history.db` — Shared SQLite WAL database (`conversations`, `messages` with `model` & `stats_json`).
- `~/.local/share/hyprpilot/webdata/` — Persistent Web Portal session. Previews of model-generated content use an ephemeral WebKit session instead.
- `~/.cache/hyprpilot/icons/` — Bundled `hp-*-symbolic` icons (written on startup).
- `~/.local/share/applications/dev.noor.HyprPilot*.desktop` and `~/.local/share/icons/hicolor/scalable/apps/dev.noor.HyprPilot.svg` — launcher entries and app icon (written by `--install-hyprland` / Settings).
- `$XDG_RUNTIME_DIR/hyprpilotd.sock` — Shared daemon UNIX socket (`hyprpilotd.daemon.lock`, `hyprpilotd.spawn.lock`).

## 3. Release & Docs

- Run `cargo test --offline --locked`, `./scripts/docs.sh check`, and `./scripts/release.sh` before tagging or releasing (`CHANGELOG.md`, `.github/workflows/release.yml`).

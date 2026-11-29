# HyprPilot — Context & Architecture Summary (v0.2.0)

> **Primary AI Context Hub**: See [`.ai/README.md`](.ai/README.md) for architecture invariants, shared GUI/TUI design system tokens, prompt templates, task backlog, and detailed session logs.

## 1. Subsystems & Binaries (`~/.local/bin/`)

- `hyprpilot` (`src/main.rs`): Persistent GTK4/Libadwaita + WebKitGTK 6.0 GUI (`--preview`, `--self-test`, `--install-hyprland`, `--toggle`, `--hide`, `--quit`, `--version`).
- `hyprpilot-tui` (`src/bin/hyprpilot-tui.rs`): Modal Neovim/Emacs Ratatui client (`--render`, `--preview`, `--view`, `--daemon`, `--quit`, `--version`, and one-shot streaming).
- `hyprpilotd` (`src/bin/hyprpilotd.rs`): Shared background multi-chat daemon owning SQLite WAL history (`HistoryDb`), concurrent SSE streaming, PID lockfiles, and `BUILD_ID` lockstep upgrades (`--version`).
- `hyprpilot-toggle` (`src/bin/hyprpilot-toggle.rs`): Fast Hyprland window/workspace toggle utility (`--tui`, `--version`).

## 2. Config & Data Paths

- `~/.config/hyprpilot/config.toml` — Providers, credentials, Web Portals, hotkeys, theme (`0o600` atomic writes).
- `~/.config/hyprpilot/tui.toml` — Separated TUI behavior/keybind config (`zen_mode`, `start_mode`, `show_tips`, `preview_side`, `pane_ratios`).
- `~/.local/share/hyprpilot/history.db` — Shared SQLite WAL database (`conversations`, `messages` with `model` & `stats_json`).
- `$XDG_RUNTIME_DIR/hyprpilotd.sock` — Shared daemon UNIX socket (`hyprpilotd.daemon.lock`, `hyprpilotd.spawn.lock`).

## 3. Release & Docs

- Run `cargo test --offline`, `./scripts/docs.sh check`, and `./scripts/release.sh` before tagging or releasing (`CHANGELOG.md`, `.github/workflows/release.yml`).

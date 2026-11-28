# System Overview & Maintainer Quickstart

HyprPilot (`dev.noor.HyprPilot`, crate `hyprpilot` v0.1.0, Rust Edition 2024) is a dual-frontend AI assistant and multi-format document/artifact preview engine tailored for **Arch Linux** and **Hyprland**.

> **Design Principle:** One shared background session daemon ([`hyprpilotd`](crate::daemon)) owns all conversation state, SQLite persistence, configuration writes, and concurrent AI SSE streams. Both the GTK4/Libadwaita GUI (`hyprpilot`) and the Ratatui terminal UI (`hyprpilot-tui`) are thin visual clients subscribed to that single source of truth.

## Crate Binaries & Responsibilities

| Binary | Entry Point | Role | Primary Consumers |
| --- | --- | --- | --- |
| `hyprpilotd` | `src/bin/hyprpilotd.rs` -> [`run_daemon`](crate::daemon::run_daemon) | Shared session hub, multi-chat SSE executor, SQLite WAL writer | Spawned automatically by GUI or TUI via [`connect_or_spawn_daemon`](crate::daemon::connect_or_spawn_daemon) |
| `hyprpilot` | `src/main.rs` -> [`build_main_window_with_preview`](crate::ui::window::build_main_window_with_preview) | Persistent GTK4 / Libadwaita + WebKitGTK 6.0 desktop client | `hyprpilot-toggle` (`ALT + CTRL + SPACE` or user config), `--preview <file>`, `--self-test` |
| `hyprpilot-tui` | `src/bin/hyprpilot-tui.rs` | Ratatui + Crossterm terminal client & CLI preview/pager tools | `hyprpilot-toggle --tui` (`ALT + SPACE` or user config), `--render`, `--preview`, `--view`, one-shot prompt |
| `hyprpilot-toggle` | `src/bin/hyprpilot-toggle.rs` | Fast Hyprland window visibility & geometry toggle launcher | Hyprland keybinds (`hyprpilot.lua` / `hyprpilot.conf`) |

## Technology Stack

- **Core Runtime & Async**: `tokio` (multi-threaded runtime inside `hyprpilotd` and `hyprpilot`), `serde` / `serde_json`, `anyhow`, `chrono`
- **Networking & Providers**: `reqwest` (`json`, `stream`), `futures-util`, SSE parsers in [`crate::ai`]
- **Persistence**: `rusqlite` (bundled SQLite 3 with `WAL` + `busy_timeout = 5000`) in [`crate::storage::db`], `toml` configs in [`crate::storage::config`]
- **GUI Frontend**: `gtk4` (`v4_14`), `libadwaita` (`v1_6`), optional `webkit6` (`v2_46`, enabled by default via Cargo feature `web-portal`), `pulldown-cmark`
- **TUI Frontend**: `ratatui` (`0.30`), `crossterm` (`0.29`), Kitty graphics (`icat` + `kitty @` remote control)
- **System Tools**: `hyprctl` (Hyprland IPC), `poppler` (`pdfinfo`, `pdftoppm`, `pdftotext`), `wl-copy` (`wl-clipboard`)

## Quickstart Commands for Maintainers

```bash
# Run the full unit + integration test suite (offline-capable)
cargo test --offline

# Build all 4 binaries in release mode (with WebKitGTK portals)
cargo build --release --offline

# Build without WebKitGTK (Native chat + TUI + daemon only)
cargo build --release --no-default-features

# Run headless/display GUI widget & CSS smoke test
./target/release/hyprpilot --self-test

# Install all 4 binaries to ~/.local/bin
install -m 755 target/release/{hyprpilot,hyprpilotd,hyprpilot-tui,hyprpilot-toggle} ~/.local/bin/

# Build and serve this Maintainer Manual + Rustdoc site locally
./scripts/docs.sh serve 8080
```

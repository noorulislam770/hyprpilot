# System Architecture (C4 & ADRs)

HyprPilot separates **state ownership and network I/O** from **UI rendering**. Every conversation, active SSE stream, configuration mutation, and SQLite write lives inside `hyprpilotd`, while `hyprpilot` (GTK4) and `hyprpilot-tui` (Ratatui) render independent viewports over `hyprpilotd.sock`.

![HyprPilot System Context & Process Topology](../assets/c4-system-context.svg)

## Module Map & Ownership Boundaries

| Module | Public Entry Points | Architectural Responsibility |
| --- | --- | --- |
| [`crate::daemon`] | [`run_daemon`](crate::daemon::run_daemon), [`connect_or_spawn_daemon`](crate::daemon::connect_or_spawn_daemon), [`DaemonCmd`](crate::daemon::DaemonCmd), [`DaemonEvent`](crate::daemon::DaemonEvent) | Shared state machine (`DaemonCore`), per-client viewport tracking, concurrent `active_streams`, `BUILD_ID` handshake |
| [`crate::ai`] | [`stream_chat`](crate::ai::stream_chat), [`ResponseStats`](crate::ai::ResponseStats), [`StreamEvent`](crate::ai::StreamEvent), [`fetch_available_models`](crate::ai::models::fetch_available_models) | Provider-agnostic streaming router and token/latency telemetry |
| [`crate::storage`] | [`AppConfig`](crate::storage::config::AppConfig), [`TuiConfig`](crate::storage::config::TuiConfig), [`HistoryDb`](crate::storage::db::HistoryDb) | XDG path resolution, private `0600` config files, SQLite WAL persistence |
| [`crate::hyprland`] | [`toggle_or_launch`](crate::hyprland::toggle_or_launch), [`toggle_tui_or_launch`](crate::hyprland::toggle_tui_or_launch), [`sync_hyprland_config`](crate::hyprland::sync_hyprland_config) | Hyprland Lua/conf rule generation, focused-monitor geometry clamping, Kitty font zoom scaling |
| [`crate::ui`] | [`build_main_window_with_preview`](crate::ui::window::build_main_window_with_preview), [`NativeChatPane`](crate::ui::native_chat::NativeChatPane), [`PreviewPane`](crate::ui::preview::PreviewPane), [`WebPortalPane`](crate::ui::web_portal::WebPortalPane) | GTK4/Libadwaita windowing, live CSS dark/light switching, Markdown widgets, WebKit portals |
| [`crate::preview`] | [`detect_preview_kind`](crate::preview::detect_preview_kind), [`inspect_pdf`](crate::preview::inspect_pdf), [`render_pdf_page_png`](crate::preview::render_pdf_page_png), [`extract_pdf_text`](crate::preview::extract_pdf_text) | Format detection, Poppler PDF inspection/rasterization, HTML-to-Markdown stripping |
| [`crate::markdown`] | [`render_markdown_lines`](crate::markdown::render_markdown_lines), [`render_markdown_ansi`](crate::markdown::render_markdown_ansi) | CommonMark/GFM renderer for Ratatui `Line`s and 24-bit ANSI terminal stdout |

## Architecture Decision Records (ADRs)

### ADR-001: Unified Shared Daemon (`hyprpilotd`) over Peer-to-Peer UI Sync
- **Context**: An earlier design ran independent `stream_chat` loops and `HistoryDb` writers inside both `hyprpilot` (GUI) and `hyprpilot-tui --daemon`, forwarding deltas between `hyprpilot.sock` and `hyprpilot-tui.sock`. That caused split-brain state, dropped startup deltas when a peer wasn't open yet, and blocked switching chats while streaming.
- **Decision**: Consolidate all streaming, DB mutations, and config persistence into `DaemonCore` (`hyprpilotd`), keeping GUI and TUI as thin subscriber clients.
- **Consequences**: Both UIs mirror the same conversation simultaneously, switching away from a streaming chat never interrupts generation, and multiple chats stream concurrently in separate Tokio tasks.

### ADR-002: Compile-Time `HYPRPILOT_BUILD_ID` Handshake for Auto-Upgrade
- **Context**: Because `hyprpilotd` stays alive in the background across terminal and GUI closes, installing rebuilt binaries previously left stale daemons running on `hyprpilotd.sock`.
- **Decision**: `build.rs` injects `HYPRPILOT_BUILD_ID` (build epoch timestamp). On connect, `hyprpilotd` emits [`DaemonEvent::Hello`](crate::daemon::DaemonEvent::Hello). If `build_id != BUILD_ID` and the daemon reports itself `replaceable` (idle, or its binary was upgraded on disk), the client sends [`DaemonCmd::QuitDaemon`](crate::daemon::DaemonCmd::QuitDaemon), waits for socket cleanup, and spawns the new `hyprpilotd`. A busy daemon from a different install is shared instead (v0.5), so two installs on `PATH` no longer replace each other in a loop.
- **Consequences**: Rebuilding and installing binaries automatically upgrades the running daemon on next GUI or TUI launch without manual `kill`.

### ADR-003: SQLite WAL Mode + Daemon-Owned Writes
- **Context**: GUI (`db_search` in [`NativeChatPane`](crate::ui::native_chat::NativeChatPane)) and CLI tools may read `history.db` while `hyprpilotd` writes messages.
- **Decision**: [`HistoryDb`](crate::storage::db::HistoryDb) enables `PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;`. Only `hyprpilotd` executes writes in interactive mode.
- **Consequences**: Readers never block writers or hit `SQLITE_BUSY` during concurrent multi-chat streaming.

### ADR-004: Separation of `config.toml` and `tui.toml`
- **Context**: Provider credentials and Hyprland bindings are shared across frontends, whereas TUI layout ratios, Zen Mode, start mode, and Vim keybinds are TUI-specific and edited frequently by the TUI configurator.
- **Decision**: Store shared settings and secrets in `~/.config/hyprpilot/config.toml` (`0600`) and TUI-specific preferences in `~/.config/hyprpilot/tui.toml`, seeding `tui.toml` from legacy fields on first load via [`TuiConfig::load`](crate::storage::config::TuiConfig::load).
- **Consequences**: Editing TUI preferences never risks clobbering API tokens in `config.toml`.

### ADR-005: Feature-Gated `web-portal` (`webkit6`)
- **Context**: `webkitgtk-6.0` is a heavy native dependency that some minimal Wayland setups omit.
- **Decision**: Gate `webkit6` behind Cargo default feature `web-portal` so `--no-default-features` still builds Native Chat, TUI, Preview (without WebKit HTML rendering), and `hyprpilotd`.

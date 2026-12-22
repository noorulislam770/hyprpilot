# Architecture Blueprint & Invariants

## 1. Binary Topology

| Binary | Entrypoint | Role |
| --- | --- | --- |
| `hyprpilot` | `src/main.rs` | Persistent GTK4 / Libadwaita + WebKitGTK 6.0 (Linux) / Edge WebView2 (Windows, `src/ui/win_webview.rs`) GUI with `--preview`, `--self-test`, `--install-hyprland`, `--toggle`, `--hide`, `--quit`, `--update`, `--report-bug`, `--version` |
| `hyprpilot-tui` | `src/bin/hyprpilot-tui.rs` | Modal Neovim/Emacs Ratatui client (`Ctrl+K`/`:keys` API key manager, `:agent` System Agent Mode, `:attach`, `:export`/`:import`, `:update`, `:bug`) + CLI `--render`, `--preview`, `--view`, `--daemon`, `--quit`, `--version`, and one-shot stdout streaming |
| `hyprpilot-toggle` | `src/bin/hyprpilot-toggle.rs` | Fast cross-platform shortcut launcher (`--tui` for terminal TUI, default for GUI) |
| `hyprpilotd` | `src/bin/hyprpilotd.rs` | Shared background session daemon managing concurrent SSE streams, multi-step System Agent Mode (`src/agent.rs`), SQLite WAL storage, model discovery, and multi-client state sync |

## 2. IPC & Lockstep Handshake (`src/daemon.rs`)

- **Socket & Locks** (`$XDG_RUNTIME_DIR/hyprpilotd.sock` with `0o700` dir):
  - `hyprpilotd.daemon.lock` (PID lockfile via `O_CREAT | O_EXCL` + `LockFileGuard`) guarantees one active daemon.
  - `hyprpilotd.spawn.lock` serializes concurrent auto-spawns from GUI/TUI clients.
- **Build Auto-Upgrade**: `build.rs` computes FNV-1a `HYPRPILOT_BUILD_ID` across `Cargo.toml` and `src/**/*.rs`. On client connect, if `DaemonEvent::Hello { build_id, replaceable }` differs from `BUILD_ID` **and** `replaceable` is true (daemon idle, or its binary replaced on disk), the client sends `DaemonCmd::QuitDaemon`, waits for socket removal, and spawns the new daemon. A busy daemon from another install is shared, never killed. The daemon enforces this too: an unforced `QuitDaemon` (what every build-mismatch client sends, including pre-v0.5.1 clients that ignore `replaceable`) is ignored while other clients are connected or streams are running; only `QuitDaemon { force: true }` (`hyprpilot-tui --quit`) always stops it. Clients reap the daemon child they spawn, so a daemon that exits early never lingers as a zombie.
- **Config single source of truth on disk**: the daemon re-reads `config.toml` / `tui.toml` before every config-changing command and every prompt; GUI Settings reloads from disk when it opens. Never save an in-memory config copy that may be stale.
- **Lockstep Handshake**: Daemon sends **only** `DaemonEvent::Hello` on accept and waits for `DaemonCmd::Handshake { build_id, client_kind }` before streaming `GlobalSnapshot` and `ConversationSync`. Client probes read `Hello` with `read_line_unbuffered` so `BufReader` never swallows initial snapshot frames before cloning the stream.
- **Graceful Shutdown**: `QuitDaemon` and `SIGTERM`/`SIGINT` (`tokio::signal`) set `shutdown_flag`, close active streams, broadcast `DaemonEvent::Shutdown`, checkpoint SQLite WAL (`checkpoint_wal`), unlink `hyprpilotd.sock`, and self-connect to unblock `listener.incoming()`.
- **Process Isolation & Rotating Logs**: `hyprpilotd` ignores `SIGTTIN`/`SIGTTOU`/`SIGPIPE` and calls `setsid()` at startup; agent shell/SSH subprocesses run in isolated `setsid()` sessions/process groups with 250ms post-exit pipe draining so orphaned grandchildren or `ProxyJump` hops can never hang or suspend the daemon. Structured owner-only (`0o600`) logs write to `daemon_log_dir()` (`~/.local/state/hyprpilot/logs/` on Linux, `~/Library/Logs/HyprPilot/` on macOS, `%LOCALAPPDATA%\HyprPilot\Logs\` on Windows), rotate daily or above 5 MiB, compress with pure-Rust GZIP (`.gz`), and prune archives older than 30 days.

## 3. Storage & Configuration (`src/storage/`)

- **`AppConfig`** (`~/.config/hyprpilot/config.toml`): Providers (`OpenAiCompatible`, `Anthropic`, `Gemini`), API/Bearer credentials, Web Portals, active portal ID, toggle hotkeys, `theme_mode`, `gui_zoom_percent`, `hide_on_escape`, `smart_context`, `adaptive_profile` (with locally stored summary in `~/.config/hyprpilot/user_profile.toml`, `0o600`), `web_search_enabled`, `agent_mode`, `auto_failover`, local offload (`route_agent_tasks_to_local`, `local_agent_provider_id`, `use_ocria_for_attachments`), telemetry (`telemetry_enabled`, `telemetry_endpoint`, `telemetry_install_id`), and E2EE sync (`sync_*`).
- **`TuiConfig`** (`~/.config/hyprpilot/tui.toml`): `zen_mode`, `preview_side`, `pane_ratios`, `auto_preview_md`, `start_mode`, `show_tips`, `TuiKeybinds`.
- **`HistoryDb`** (`~/.local/share/hyprpilot/history.db`): SQLite WAL database (`conversations`, `messages` with migrated `model` and `stats_json` columns).

## 4. Non-Negotiable Engineering Invariants

1. **Atomic `0o600` Secret Writes**: Config writes (`write_atomic_file` in `src/storage/config.rs`) MUST create temp files with mode `0o600` BEFORE writing tokens/headers, call `sync_all()`, and atomically `rename()`. Never relax permissions or rewrite on top of in-use files.
2. **Zero Blocking I/O on GTK Main Loop**: PDF rendering (`poppler`), file reads, geometry queries (`hyprctl`), and network requests run on worker threads or the Tokio runtime with stale-generation guards (`render_gen`) in `PreviewPane` and async channels in `NativeChatPane`/`settings.rs`.
3. **Offline Crate Independence**: Never add external dependencies not already cached in `Cargo.lock` without verifying offline builds (`cargo test --offline`). Prefer pure Rust std primitives.
4. **Libadwaita Markup Safety**: `adw::PreferencesGroup` and `adw::ActionRow` parse Pango markup by default. Either escape `&` as `&amp;` in static group titles/descriptions or call `.set_use_markup(false)` on dynamic row data (e.g. URLs, provider/portal names).
5. **Single Source of Truth Across Clients**: Config updates from GUI Settings trigger `DaemonCmd::ReloadConfig`; Web Portal tab changes persist via `DaemonCmd::SetActivePortal`; deleted conversations guard `spawn_stream_task` against writing orphaned assistant rows.
6. **Clean Child Process Reaping**: Any `wl-copy` or `hyprctl` process spawned without synchronous waiting must wait on a background thread (no `<defunct>` zombie accumulation). The GUI opens URLs with `gtk4::UriLauncher` (no child process); never spawn a bare `xdg-open`.
7. **No blocking work on the GTK main thread**: daemon connect/spawn, `hyprctl reload` and other process or network waits run on a worker thread and report back with `glib::MainContext::spawn_local`.

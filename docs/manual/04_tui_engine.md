# Ratatui TUI Engine, Modal Editing & Layout

The terminal frontend (`hyprpilot-tui`, `src/bin/hyprpilot-tui.rs`) combines a full-screen Ratatui client (`TuiClient`) connected to `hyprpilotd` with standalone CLI preview/render commands.

## CLI Modes

| Invocation | Behavior |
| --- | --- |
| `hyprpilot-tui` | Connects to (or spawns) `hyprpilotd` and launches the interactive Ratatui UI |
| `hyprpilot-tui --daemon` | Runs [`run_daemon`](crate::daemon::run_daemon) directly (fallback daemon entry point) |
| `hyprpilot-tui --quit` | Sends `DaemonCmd::QuitDaemon { force: true }` over [`daemon_socket_path`](crate::storage::config::daemon_socket_path) |
| `hyprpilot-tui --render <file \| ->` | Renders Markdown, HTML (via [`html_to_readable_markdown`](crate::preview::html_to_readable_markdown)), or PDF text with 24-bit ANSI colors to stdout |
| `hyprpilot-tui --preview <file>` | Renders PDF pages/images via `kitty +kitten icat` (with ANSI text fallback) |
| `hyprpilot-tui --view <file \| ->` | Opens a standalone scrollable Ratatui pager |
| `hyprpilot-tui <file.md>` | Shorthand for rendering an existing Markdown file to stdout |
| `hyprpilot-tui <prompt...>` | Streams a single stateless AI response directly to stdout |

## Client Architecture & Event Loop

- **Connection**: `TuiClient::connect()` calls `connect_or_spawn_daemon(ClientKind::Tui)` and sends `DaemonCmd::GetState`. After a disconnect, `poll_connection` reconnects on a worker thread with exponential backoff (250 ms up to 8 s) and retries forever, so the render loop never freezes; the footer shows the retry countdown. A prompt the daemon never acknowledges is released after 20 s (`PENDING_SEND_TIMEOUT`).
- **Terminal safety**: `TerminalGuard::enter` exists *before* raw mode / alternate screen are switched on, and installs a panic hook, so an early error or a panic always restores the shell.
- **Loop (`45 ms` poll)**: Each iteration drains `self.rx` (`poll_server()`), increments `self.tick` (driving braille spinners and pulse colors at ~11 FPS), draws the Ratatui frame, and dispatches Crossterm `Key` (`Press | Repeat`) and `Mouse` events.
- **Scroll Lock Preservation (`scroll_chat_up` / `scroll_chat_down`)**:
  - Scrolling up via mouse wheel, `Up`/`k`, `PageUp`, or `Ctrl+U` sets `self.auto_scroll = false` and fixes `scroll_offset` so incoming `DaemonEvent::StreamDelta` chunks never yank the viewport back to the bottom.
  - Scrolling down to `last_max_scroll` (or pressing `G` / submitting a new prompt) re-enables `self.auto_scroll = true`.
  - When `auto_scroll` is paused during streaming, the transcript title shows `Conversation [Paused • G: Bottom]`.

## Modal Editing & Keybindings

`VimMode` supports four modes:
- **`Insert`** *(default)*: Type prompts directly (`Enter` sends via `DaemonCmd::SendPrompt`, `Ctrl+Backspace`/`Ctrl+W` deletes previous word, `Ctrl+U` clears input, `Esc` or `Ctrl+C` enters `Normal` mode without closing the TUI).
- **`Normal`**: Vim navigation (`j`/`k`/`gg`/`G`/`Ctrl+D`/`Ctrl+U`), pane cycling (`Tab`, `F6`, `Ctrl+W h/l/w`, `Alt+1/2/3`), preview (`p`), swap side (`s`), copy picker (`y`), model specs (`I`), Zen toggle (`Z`/`F7`), search (`/` + `n`/`N`), command (`:`).
- **`Search`**: Live substring highlighting across wrapped transcript rows.
- **`Command`**: `:new`/`:clear`, `:stop` (cancels active chat's stream via `DaemonCmd::StopStream`), `:zen`, `:panes`, `:z`/`:zoom`, `:side left|right`, `:layout <l> <c> <r>`, `:layout save|load|delete <name>` / `:layout list` (named presets of pane split, preview side and Zen mode, stored in `tui.toml`), `:edit [N]` (load your Nth prompt, default the last, and resend it as a new branch via `DaemonCmd::BranchFrom`; the original chat is kept), `:m`/`:model`, `:prov`, `:hist`, `:y`/`:copy`, `:r`/`:refresh`, `:o`/`:open`, `:c`/`:config`, `:edit-config`, `:h`/`:help`, `:q`.

## Layout, Wrapping & Mouse Interactivity

- **Zen Mode vs. 3-Pane Split**: `zen_mode` (default `true` in `tui.toml`) renders a focused single-column chat view until toggled off (`Z` / `Alt+Z` / `F7` / `:zen`) or Preview (`p`) is opened. Wide mode uses configurable `pane_ratios` (default `[20, 60, 20]`: History sidebar, Chat + Input, Inspector with Model Specs / Model Switcher / Tips).
- **Display width**: wrapping, truncation (`truncate_ellipsis`) and table padding measure terminal columns with `unicode-width`, so CJK text and emoji (two columns each) no longer overflow panes. Modal viewers, the copy picker preview and the `--view` pager pre-wrap their lines (`prewrap_lines`) so scroll limits match the rendered rows; the copy-lines picker clips long lines instead of wrapping so its cursor stays one row per line.
- **Transcript render cache**: finished messages are rendered through `render_markdown_lines_cached` (memo keyed by content, prefix and width), so long chats are not re-parsed every frame.
- **Tool execution visibility**: Agent and web tool steps stream as an animated `[AI CORE] ══▸ ...` Tactical HUD schematic pipeline with purpose, domain/target telemetry, and lifecycle status. Completed outputs start compact; run `:trace` in Normal mode to expand or compact tool outputs inline, or press `Ctrl+T` / `:holo` to open the interactive Braille topology modal (`Modal::HoloGraph`) with domain filtering, node stepping, and command/output inspection.
- **Style-Preserving Line Wrapping**: Both chat messages and the prompt input box use `wrap_styled_line_preserving_prefix` so colored borders (` │ `) and input prompts (` ❯ `) wrap cleanly without overflowing horizontally; the prompt box grows vertically up to `(height / 3).clamp(4, 12)`.
- **Animated Background Indicators**: Any chat in `active_chat_ids` renders an animated braille spinner (`⠋..⠏`) and pulsing `LightYellow`/`LightMagenta` highlight in `render_history_sidebar`, `Modal::History`, and a `<spinner> N live` badge in the top header bar.
- **Mouse Hitboxes**: Clickable header/footer chips, draggable pane-width dividers (`ResizeDivider`), pane-clamped drag-to-copy (`extract_pane_selection` -> `wl-copy` stripping box borders; without `wl-copy`, e.g. over SSH or on X11, the text goes to the terminal clipboard via OSC 52), inline `[Copy]` buttons, and click-to-preview on assistant artifacts.

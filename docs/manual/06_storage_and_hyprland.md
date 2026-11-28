# Storage Schemas, Security & Hyprland Integration

All persistent user data adheres to XDG Base Directory paths resolved in [`crate::storage::config`], while window rules, multi-monitor placement, and Kitty font scaling live in [`crate::hyprland`].

![Storage ERD & XDG Layout](../assets/storage-erd.svg)

## SQLite Persistence ([`crate::storage::db`])

[`HistoryDb`](crate::storage::db::HistoryDb) manages `~/.local/share/hyprpilot/history.db` using `rusqlite` (`bundled` SQLite):

- **Concurrency & Integrity Pragmas**: `PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;`
- **Tables**:
  - `conversations(id, title, provider_id, model, created_at, updated_at)`
  - `messages(id, conversation_id REFERENCES conversations(id) ON DELETE CASCADE, role, content, created_at)`
  - Index `idx_messages_conv(conversation_id, id)`
- **Search**: `HistoryDb::list_conversations(query)` returns up to 100 conversations ordered by `updated_at DESC, id DESC`, matching `LIKE %query%` across both `conversations.title` and `messages.content` when `query` is non-empty.

## Configuration & Secrets ([`crate::storage::config`])

- **`~/.config/hyprpilot/config.toml` (`0600`)**: [`AppConfig`](crate::storage::config::AppConfig) stores `toggle_hotkey` (default `ALT + SPACE`, commonly overridden to `ALT + CTRL + SPACE` when `grp:alt_shift_toggle` is active), `tui_toggle_hotkey`, `default_view`, `active_provider_id`, `active_portal_id`, `linux_quick_mode`, `hide_on_escape` (default `false`), `theme_mode` (`"system"` / `"light"` / `"dark"`), `custom_system_prompt`, `providers`, and `portals`. Written via [`write_private_file`](crate::storage::config::write_private_file) (`chmod 0600` on Unix).
- **`~/.config/hyprpilot/tui.toml`**: [`TuiConfig`](crate::storage::config::TuiConfig) isolates TUI preferences (`preview_side`, `auto_preview_md`, `zen_mode`, `pane_ratios`, `start_mode`, `show_tips`, `keybinds`).
- **Default Providers**: OpenAI, Claude (Anthropic), Google Gemini (`gemini-3.8-flash`), DeepSeek, Groq, OpenRouter (`openrouter/free`), Ollama (`http://127.0.0.1:11434/v1`), and Custom Bearer Endpoint.

## Hyprland Integration ([`crate::hyprland`])

[`sync_hyprland_config`](crate::hyprland::sync_hyprland_config) generates both `~/.config/hypr/hyprpilot.lua` (ML4W / Hyprland Lua setups) and `~/.config/hypr/hyprpilot.conf` (classic `.conf`), ensures `custom.lua` or `hyprland.conf` sources it, writes `.desktop` entries into `~/.local/share/applications/`, and optionally runs `hyprctl reload`.

- **GUI Toggle (`hyprpilot-toggle`)**: Calls [`toggle_or_launch`](crate::hyprland::toggle_or_launch). When mapped, snapshots window geometry to `~/.local/state/hyprpilot/window.json` and sends `HIDE`; when hidden, sends `SHOW` (or spawns `hyprpilot` detached with `process_group(0)`) and restores bounds on the active workspace and focused monitor.
- **TUI Toggle (`hyprpilot-toggle --tui`)**: Calls [`toggle_tui_or_launch`](crate::hyprland::toggle_tui_or_launch). Launches `kitty` (with `--class dev.noor.HyprPilotTui` and `--listen-on unix:$XDG_RUNTIME_DIR/hyprpilot-kitty.sock`), falling back to `foot`, `alacritty`, or `wezterm`. Tracks `font_size` and `cell_height_px` in `tui-window.json` using [`compute_zoomed_font_size`](crate::hyprland::compute_zoomed_font_size) so `Ctrl+Plus`/`Ctrl+Minus` Kitty zoom persists across toggles.
- **Multi-Monitor Bounds Clamping**: [`clamp_geometry_to_monitor_bounds`](crate::hyprland::clamp_geometry_to_monitor_bounds) inspects `hyprctl -j monitors`, targets the monitor with `focused == true`, clamps dimensions to `(mw - 24) × (mh - 24)` (minimum `360 × 300`), and re-centers any off-screen coordinates from unplugged displays.
- **Hotkey Format & Alt+Shift Note**: [`format_hyprland_hotkey`](crate::storage::config::format_hyprland_hotkey) normalizes user strings into both Lua (`ALT + CTRL + SPACE`) and `.conf` (`ALT CTRL, SPACE`) syntax. Note that Hyprland configs using `kb_options = grp:alt_shift_toggle` intercept `Alt+Shift`, so `ALT + CTRL + SPACE` (GUI) and `ALT + SPACE` (TUI) are recommended when using multi-layout keyboard switching.

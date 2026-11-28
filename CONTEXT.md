# HyprPilot — Context & Architecture Summary

## 1. Architecture Overview
HyprPilot (`/home/noor/hyprpilot`, remote `origin` `git@github.com:noorulislam770/hyprpilot.git`) is a dual-mode (GTK4/Libadwaita GUI + Ratatui TUI) AI assistant for Arch Linux & Hyprland:

- **Binaries** (installed in `/home/noor/.local/bin/`):
  - `hyprpilot` (`src/main.rs`): Persistent GTK4/Libadwaita + WebKitGTK 6.0 GUI with background IPC socket (`hyprpilot.sock`), `--self-test`, `--preview <file>`, `--install-hyprland`, `--toggle`, `--hide`, `--quit`.
  - `hyprpilot-tui` (`src/bin/hyprpilot-tui.rs`): Persistent Ratatui terminal UI + background session daemon (`hyprpilot-tui.sock`), `--render`, `--preview`, `--view`, `--daemon`, `--quit`, and one-shot CLI streaming.
  - `hyprpilot-toggle` (`src/bin/hyprpilot-toggle.rs`): Fast Hyprland keybind toggle launcher (`--tui` for floating Kitty TUI, default for GUI).
- **AI Providers & Telemetry** (`src/ai/`):
  - `mod.rs`: `StreamEvent` (`Delta`, `Stats`, `Done`, `Error`), `ResponseStats` (`input_tokens`, `output_tokens`, `total_tokens`, `duration_ms`, `finish_reason`), and `consume_sse_stream_with_stats`.
  - `openai_compat.rs`, `anthropic.rs`, `gemini.rs`, `models.rs`: Streaming SSE clients with token usage/latency extraction and lightweight model discovery.
- **Storage & Config** (`src/storage/`):
  - `config.rs`:
    - `AppConfig` (`~/.config/hyprpilot/config.toml`): Providers, API/Bearer auth, Web Portals, GUI hotkeys, `theme_mode` (`system`/`light`/`dark`), `hide_on_escape` (default `false`).
    - `TuiConfig` (`~/.config/hyprpilot/tui.toml`): Separated TUI-only settings (`zen_mode` default `true`, `preview_side` default `"right"`, `auto_preview_md`, `pane_ratios` default `[20, 60, 20]`, `start_mode`, `show_tips`, `TuiKeybinds`).
  - `db.rs`: Shared SQLite conversation history (`HistoryDb`).
- **Hyprland Integration** (`src/hyprland/mod.rs`):
  - Supports both Hyprland Lua (`hyprland.lua` / `hyprpilot.lua`) and classic `.conf`.
  - `restore_geometry_for` moves windows to the active workspace (`hl.dsp.window.move`), clamps/centers bounds on the currently focused monitor (`clamp_geometry_to_monitor_bounds`), detaches child processes (`process_group(0)`), and preserves Kitty font zoom.
  - Note: User's `input:kb_options = grp:alt_shift_toggle` intercepts `Alt+Shift`, so GUI is bound to `ALT + CTRL + SPACE` and TUI to `ALT + SPACE`.
- **GUI UI** (`src/ui/` & `assets/`):
  - `window.rs`, `native_chat.rs`, `web_portal.rs`, `preview.rs`, `markdown_gtk.rs`, `settings.rs`, `mod.rs`:
  - Claude Desktop–inspired layout with collapsible sidebar, in-chat `gtk4::Paned` Preview split panel (`Ctrl+3` / `Ctrl+P` / `Preview ↗`), live dark/light CSS switching (`assets/style.css` & `assets/style_light.css` via `adw::StyleManager`), and hotkey-recorder Settings.
- **Preview & Markdown** (`src/preview.rs`, `src/markdown.rs`):
  - Supports HTML (`WebView` / stripped terminal Markdown), SVG, PDF (`pdftoppm`, `pdftotext`, `pdfinfo`), Markdown, Images, and source/text files.

## 2. Completed Work (Verified)
- **GUI & Preview Engine**:
  - In-chat split Preview panel (`Preview ↗` on code blocks, `Ctrl+3`/`Ctrl+P`, `--preview <file>`).
  - Live Dark/Light theme switching following system `StyleManager` or Settings override.
  - Fixed multi-monitor / disconnected-monitor placement and active-workspace routing (`52c933d`), and updated GUI hotkey to `ALT + CTRL + SPACE`.
- **TUI 2.0**:
  - Neovim/Emacs modal editing (`INSERT`, `NORMAL`, `SEARCH` `/`, `COMMAND` `:`), 5-tab Help & TUI Configurator (`Modal::Help`, `?`/`F1`/`:config`), and separated `~/.config/hyprpilot/tui.toml`.
  - Zen Mode (`zen_mode = true` by default, toggle via `Alt+Z`, `F7`, `Z`, or `:zen`), configurable `20/60/20` fullscreen layout, interchangeable middle right-sidebar slot (Models ↔ Preview with `Model Specs` on top and `Tips & Shortcuts` on bottom).
  - Style-preserving line wrapping (`wrap_styled_line_preserving_prefix`) for both chat transcript and vertically expanding prompt input box (`d3da00b`).
  - Full mouse interactivity: pane-clamped drag selection & auto-copy, draggable pane-width dividers, click-to-preview on assistant artifacts, click-away dismissal, inline `[Copy]` buttons on responses/code blocks, Preview bar `[Copy (y)]` & `[Full]` modal (`Modal::PreviewFull`), clickable `Model Specs` modal (`Modal::ModelSpecs`), and per-response token/latency stats.
  - Prevented `Esc` and `Ctrl+C` from closing/hiding GUI or TUI (`c41077f`).
- **Latest Verification** (at `d3da00b`):
  - `cargo test --offline`: **31 passed, 0 failed** (19 lib, 7 TUI, 5 integration).
  - `cargo build --release --offline` succeeded; binaries installed to `/home/noor/.local/bin/`.
  - `/home/noor/.local/bin/hyprpilot --self-test` printed `GUI_SELF_TEST_OK`.

## 3. Exact Next Steps
1. Push the local commit `d3da00b` (`Wrap and vertically expand TUI prompt box for long inputs`) to GitHub:
   ```bash
   git -C /home/noor/hyprpilot push origin main
   ```
   (Note: `CONTEXT.md` itself is newly created; commit it as well if you want it tracked in git.)
2. Verify interactively in `hyprpilot-tui` (`Alt+Space`) that long typed prompts expand the input box vertically without horizontal overflow.

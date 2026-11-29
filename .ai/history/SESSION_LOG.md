# Session & Engineering History Log

Chronological decision & engineering ledger so any AI model or maintainer has complete context.

---

## `v0.2.0` — Architecture Hardening, TUI/GUI UX Cohesion & Release Pipeline (2026-11-29)

### Commits
- **`5cc8e28`** — `fix: harden daemon handshake/storage, TUI modals/search/input, and GTK4 async UX`
- **`0943fd1` / `81eda13`** — Theme alignment, TUI redesign (`theme::` Obsidian Slate + Sky Focus `#69BEE1` + Terracotta `#D97757`), 2-row history cards with spacing, `render_modal_shell`/`render_modal_footer`, `BUILD_ID` daemon upgrade handshake

### 3-Cycle Multi-Agent Audit & Fix Summary
1. **Cycle 1 — Backend Daemon, IPC, Storage, AI & Preview Core**:
   - `build.rs`: Hashed all `src/**/*.rs` + `Cargo.toml` for `HYPRPILOT_BUILD_ID`.
   - `src/daemon.rs` & `Cargo.toml`: Lockstep `Hello` -> `Handshake` protocol using unbuffered `read_line_unbuffered`, PID lockfiles (`hyprpilotd.daemon.lock`, `hyprpilotd.spawn.lock`), `tokio` `"signal"` graceful shutdown + `checkpoint_wal`. Eliminated `message_stats_cache` in favor of SQLite `model` & `stats_json` columns (`src/storage/db.rs`), prevented orphaned writes after `DeleteConversation` and lost replies on failed `RegenerateLast`, added `SetActivePortal` & `FetchModelsForProvider`, and avoided overwriting valid active models in `spawn_daemon_fetch`.
   - `src/storage/config.rs`: Atomic `0o600`-before-write temp-file `AppConfig::save`/`TuiConfig::save`; stopped forcing `gemini-2.5-flash`/`gemini-2.0-flash` rewrites.
   - `src/ai/*`: Raw `Vec<u8>` SSE buffering (UTF-8 multi-byte + EOF-safe), `15s/90s` client timeouts, consecutive same-role coalescing for Anthropic/Gemini, Gemini multi-part concatenation, OpenAI 400 fallback without `stream_options`.
   - `src/preview.rs` & `src/ui/mod.rs`: Canonical path+mtime FNV-1a hashed PDF PNG cache (24-file LRU), safe HTML comment/script/style stripper, background `child.wait()` for `wl-copy`.
2. **Cycle 2 — Markdown & Ratatui TUI**:
   - `src/markdown.rs`: Calibrated truecolor RGBs (removed raw `DarkGray`/`White`), language-aware code highlighting, unclosed streaming code/table EOF flush.
   - `src/bin/hyprpilot-tui.rs`: Wired `start_mode`, `show_tips = false`, dynamic custom `keybinds` + 16-item Help Tab 5, `render_inner_scrollbar` across inner panes/modals, wrapped transcript search (landing on Match `1/N`) + exact column drag highlight, full char-cursor editing (`Left`/`Right`/`Home`/`End`/`Delete`/`Ctrl+A`/`Shift+Enter`/`Alt+Up`/`Down`), clickable `[■ Stop (Ctrl+X)]`, `extract_fenced_blocks` 1:1 `[Copy]` alignment, wrapped quote/code gutters, `"error"` callout cards, Preview `[◀]`/`[▶]`/`[Copy (y)]`/`[Full]`/`[×]` & clamped `G`, `/` modal filter, `'q'` close, `'d'` delete, `'r'` fetch.
3. **Cycle 3 — GTK4 / Libadwaita GUI**:
   - `src/main.rs` & `src/ui/window.rs`: Removed early `hyprpilot.sock` unlink race, offloaded `snapshot_and_save_geometry()`, restored active chat title after Web Portal switches, `Esc` dismisses `PreviewPane` before hiding, unified ViewSwitcher without sidebar duplication.
   - `src/ui/native_chat.rs`, `src/ui/markdown_gtk.rs`, `assets/style*.css`: Empty `send_btn` disable + placeholder overlay + `pending_send` guard, live `w_badge`, `chips_flow` homogeneity, `.hypr-empty-state`, `adw::AlertDialog` delete confirm, theme-aware inline `<code>`, table Pango leak fix, HTML escaping, auto-reset copy feedback.
   - `src/ui/preview.rs`, `src/ui/web_portal.rs`, `src/ui/settings.rs`: Worker-thread PDF/Poppler + file reads with `render_gen` cancellation, `gio::File::uri()`, `FlowBox` format pills, `.hypr-preview-info` vs `.hypr-preview-error`, portal tab persistence + deleted `WebView` pruning + loading spinner + clickable copy URL, Settings `ProviderKind` combo + live selector refresh + delete profile + non-clobbering fetches + lock-key filtering + clean Pango XML escaping (`--self-test` zero warnings).

### Verification Baseline (`v0.2.0`)
- `cargo test --offline`: **41 passed, 0 failed** (22 lib, 14 `hyprpilot-tui`, 5 integration), 0 warnings.
- `./scripts/docs.sh check`: Indexed 26 files, `cargo doc` passed with 0 warnings / 0 broken links.
- `./target/release/hyprpilot --self-test`: `GUI_SELF_TEST_OK` (0 GTK warnings).
- Live PTY `hyprpilot-tui` + multi-client `hyprpilotd` socket probe: passed cleanly.

---

## `v0.1.0` — Initial Architecture through Multi-Chat Daemon & Maintainer Portal (2026-11-26 .. 2026-11-28)
- `9c11453` -> `627a843`: Initial GTK4 GUI, SQLite history, Hyprland toggle, WebKitGTK portals, model discovery.
- `a983b15` -> `d3da00b`: Ratatui TUI, `tui.toml`, Zen mode, Neovim/Emacs modal system, preview engine (`HTML`/`SVG`/`PDF`/`MD`/`Image`), mouse drag/panes/modals, token telemetry.
- `bd5dbc2` -> `392a3fa`: Extracted shared `hyprpilotd` multi-chat session daemon unifying GUI and TUI clients.
- `64373ce` -> `47e1679`: Added automated code-index/call-graph generator (`scripts/gen_code_index.py`), SVG architecture diagrams, and Rustdoc Maintainer Manual (`scripts/docs.sh`).

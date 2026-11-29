# Active Tasks & Roadmap

## Current Status (`v0.3.0`)
- [x] **Cycle 1–3 Fixes** committed (`5cc8e28`) across backend daemon, TUI, Markdown, and GTK4 GUI
- [x] **41/41 tests passing** (`cargo test --offline`) with zero compiler warnings
- [x] **Maintainer Docs** verified (`./scripts/docs.sh check`, 26 files indexed)
- [x] **Live QA** verified (`--self-test`, live PTY `hyprpilot-tui`, multi-client `hyprpilotd` probe)
- [x] **`.ai/` Workspace**, `CHANGELOG.md`, `v0.2.0` versioning + `--version` flags, and GitHub Release pipeline added
- [x] **GitHub Release `v0.2.0`** published (tag pushed manually after Antigravity sandbox push failure)
- [x] **`v0.2.1` full-code review fixes** (config data-loss guard, Settings edit preservation, TUI arg validation, model-click offset, `--locked` builds, README) — 44/44 tests

## Next / Future Backlog (P2 Polish & Enhancements)
- [x] **`v0.2.1` published** (GitHub Release, Latest at the time)
- [x] **`v0.3.0`**: GUI Recents redesign + recent-chat open fix (3 root causes)
- [ ] **Main chat window redesign + inline preview engine** (in progress after `v0.3.0`)

## Known Issues Backlog (from 2026-11-29 full-code review, target `v0.3.0`)
### P1
- [ ] **GUI startup blocks GTK main loop** on `connect_or_spawn_daemon` (`src/ui/native_chat.rs` ~L317 → `src/daemon.rs` spawn/poll loops); move to a worker thread.
- [ ] **Stop does not cancel HTTP**: aborted stream tasks keep reading the provider body (`src/daemon.rs` ~L1209, `src/ai/mod.rs` ignores send errors) — tokens still billed. Propagate cancellation / bail on closed channel.
- [ ] **Config split-brain**: daemon saves its in-memory `AppConfig` (`SelectModel`, `SelectProvider`, `SetActivePortal`, Quick Mode, model fetch) without reloading, so it can overwrite GUI Settings writes. Make the daemon the sole writer (GUI sends config patches) or reload-merge before save.
- [ ] **Mixed-build daemon thrash**: any client with a different `BUILD_ID` sends `QuitDaemon`, killing other clients' streams (two installs on PATH fight forever).
- [ ] **TUI daemon reconnect** runs synchronously in `poll_server` (freezes UI) and never retries after failure.
- [ ] **`pending_send` can stick** in the TUI if the daemon drops a prompt silently.
- [ ] **Settings `hyprctl reload`** runs synchronously on the GTK main thread (`src/ui/settings.rs` → `sync_hyprland_config`).
- [ ] **`hyprpilot --preview <relative path>`** forwarded to a running GUI resolves against the GUI's cwd; canonicalize before sending.
- [ ] **Anthropic/Gemini reject `CustomHeaders` auth** without a token (`src/ai/anthropic.rs`, `src/ai/gemini.rs` ~L19).
- [ ] **Hyprland bind injection**: `toggle_cmd` / hotkey interpolated unquoted into Lua/`exec` (`src/hyprland/mod.rs` ~L589-606) — breaks with spaces in path.
### P2
- [ ] Per-frame full transcript markdown re-render in TUI (cache per message); quadratic GUI streaming label updates.
- [ ] Model-generated HTML/SVG previews run with JavaScript enabled; consider disabling JS or isolating session.
- [ ] Failed streams leave consecutive user turns; `"[Stopped]"` placeholder is stored and sent back to the model.
- [ ] `max_tokens` hard-coded to 4096 (Anthropic); 90s read timeout may kill long reasoning pauses; model lists not paginated.
- [ ] Display-width (CJK/emoji) handled as char count in TUI layout; scroll limits ignore wrapped rows in CopyPicker/CopyLines/MarkdownViewer/pager.
- [ ] Raw mode enabled before `TerminalGuard` exists; no panic hook restoring the terminal.
- [ ] Clipboard is `wl-copy` only (no OSC52 fallback); `xdg-open` children not reaped; GUI socket listener serial with no read timeout.
- [ ] Default Gemini/Anthropic fallback model IDs may be stale (`src/storage/config.rs`).
- [ ] No `.desktop` file / icon for `dev.noor.HyprPilot`; no `rust-version` in `Cargo.toml`.
- [ ] **Inline GUI Edit & Branch/Retry**: Allow editing an earlier user prompt in GUI/TUI and branching from that message.
- [ ] **TUI Config Export / Profiles**: Per-workspace or named TUI layout presets via `:layout save <name>`.
- [ ] **Streaming Cancel Partial Save**: Optionally persist partial assistant tokens when clicking Stop (`■ Stop`) marked `[stopped]` instead of discarding them.

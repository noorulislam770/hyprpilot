# Active Tasks & Roadmap

## Current Status (`v0.34.1` released)
- [x] **Public Documentation Portal**: Added searchable user/maintainer docs, linked Rust source references, interactive diagrams, and `/docs/` static serving from the telemetry server image.
- [x] **Cycle 1–3 Fixes** committed (`5cc8e28`) across backend daemon, TUI, Markdown, and GTK4 GUI
- [x] **Maintainer Docs** verified (`./scripts/docs.sh check`)
- [x] **Live QA** verified (`--self-test`, live PTY `hyprpilot-tui`, multi-client `hyprpilotd` probe)
- [x] **`.ai/` Workspace**, `CHANGELOG.md`, versioning + `--version` flags, and GitHub Release pipeline
- [x] **Releases** `v0.2.0` – `v0.34.1` (Latest published **`v0.34.1`**: Multi-hop SSH per-hop password handling, daemon isolation & shutdown-panic fix, and rotating GZIP daemon logs with 30-day retention.)

See [`.ai/UX_CHECKLIST.md`](UX_CHECKLIST.md) for the active prioritized cross-platform UX backlog and [`.ai/CLOUD_SERVER_ARCHITECTURE.md`](CLOUD_SERVER_ARCHITECTURE.md) for the free-tier telemetry/sync backend blueprint.
- [x] **2026-11-29 Known Issues Backlog — all items closed** (60/60 tests, zero compiler warnings; see `CHANGELOG.md` → `[0.5.0]`)

## Prioritized User Reports (2026-12-16)

### P1 — Reliability & installation
- [x] **#13 Ubuntu 22 package compatibility**: Merged TUI-only edition (PR `#16`): glibc-2.35 TUI/daemon/toggle build, `hyprpilot-tui` `.deb`, automatic installer edition detection, `hyprpilot-toggle` TUI fallback, and `ubuntu-2204-tui` CI/Release jobs. Full GUI `.deb` keeps strict GTK 4.14 / Libadwaita 1.5 / WebKitGTK 2.46 / glibc 2.39 minimums.
- [x] **#10 Windows GUI console lifetime**: Windows GTK CI builds the GUI, stages its portable DLL bundle, and passes `hyprpilot.exe --self-test` from the staged package.
- [x] **#11 Windows installer PATH failure**: Fixed trailing-backslash `-SourceDir "%~dp0"` quoting in `scripts/install-windows.bat`, extracted pure `Resolve-HyprPilotPathAddition` / `Resolve-HyprPilotPathRemoval` helpers in `scripts/install-windows.ps1` with non-fatal uninstall warnings, and added `-SelfTestPath` verified on native PowerShell in Windows CI (`v0.32.1`).
- [x] **#14 TUI active conversation restore**: Daemon retains the last selected TUI conversation across client relaunch; regression unit test passes.
- [x] **#15 Silent empty/blocked turns & pending-prompt feedback**: Added five-minute approval/SSH-password expiry and private rotating stderr logs (`v0.30.0`), plus Gemini `promptFeedback.blockReason` errors, malformed/empty-turn error reporting without blank assistant rows, and clear active-stream status notices when prompts arrive mid-stream (`v0.32.1`).

### P2 — Usability & model support
- [x] **#17 Groq `openai/gpt-oss-120b` native tool calling**: Added OpenAI `tools`/`tool_choice: "auto"` declarations, streamed `delta.tool_calls` assembly, `StreamEvent::Activity` reasoning keep-alive, `x_groq.usage`, `failed_generation` recovery, HTTP 400 fallback for legacy servers, and unconditional bottom scroll for error cards (`v0.32.1`).
- [x] **#8 Agent execution details**: Added cross-provider live execution graphs with per-call purpose/status, expandable GUI steps, TUI `:trace` output inspection, and persisted completed traces.
- [x] **#9 GUI zoom**: Added persistent app UI zoom (70–180%) via Ctrl/Cmd + `+` / `-` / `0`, Ctrl/Cmd + mouse wheel, and overflow-menu controls.
- [x] **#12 Local models**: Settings can route Agent Mode exclusively to a selected loopback OpenAI-compatible provider (opt-in, no cloud fallback) and can parse PDF/image attachments locally through LiteParse's OCRia Nano-1 backend.

## Known Issues Backlog (from the 2026-11-29 full-code review) — completed
### P1
- [x] **GUI startup blocked the GTK main loop** on `connect_or_spawn_daemon` → first connect runs on a worker thread (`connect_daemon_in_background`, shared with reconnect).
- [x] **Stop did not cancel HTTP** → the daemon aborts the provider task and the SSE reader bails when the receiver is gone. Live-verified: a local SSE server saw the connection close after 9 of 100 tokens.
- [x] **Config split-brain** → the daemon re-reads `config.toml` / `tui.toml` before every config-changing command and every prompt; GUI Settings reloads from disk on open; offline GUI writes go through `update_config_offline`. Live-verified with an external edit plus `select_model`.
- [x] **Mixed-build daemon thrash** → `Hello { replaceable }`: a different build only replaces an idle or upgraded-on-disk daemon; otherwise it shares it.
- [x] **TUI reconnect froze the UI / never retried** → background reconnect with exponential backoff, retried forever (`poll_connection`).
- [x] **`pending_send` could stick in the TUI** → released after 20 s (`PENDING_SEND_TIMEOUT`).
- [x] **Settings `hyprctl reload` on the GTK main thread** → `sync_hyprland_in_background`.
- [x] **`hyprpilot --preview <relative path>`** → canonicalized before forwarding over IPC.
- [x] **Anthropic/Gemini rejected `CustomHeaders` auth without a token** → `AuthMode::requires_token`.
- [x] **Hyprland bind injection** → toggle command shell-quoted and Lua-escaped; tests cover paths with spaces and quotes.
### P2
- [x] Per-frame transcript Markdown re-render in TUI → `render_markdown_lines_cached`. (GUI streaming was already throttled in `v0.4.0`.)
- [x] Model-generated HTML/SVG previews → `sandboxed_preview_webview` (ephemeral session, no popups, no file-URL cross reads, links open externally). JavaScript stays **on** on purpose so interactive artifacts work.
- [x] Failed streams left consecutive user turns; `"[Stopped]"` stored and sent back → empty stops store nothing; `history_for_model` drops legacy placeholders and merges same-role turns for every provider.
- [x] `max_tokens` hard-coded 4096 → per-provider `max_output_tokens` (default 8192); read timeout 90 s → 300 s; Anthropic/Gemini model lists paginated.
- [x] Display width (CJK/emoji) in TUI → `unicode-width` in wrapping/truncation/table padding; modal/pager scroll limits use pre-wrapped rows (`prewrap_lines`); copy-lines picker clips instead of wrapping.
- [x] Raw mode before `TerminalGuard`; no panic hook → `TerminalGuard::enter` + panic hook.
- [x] Clipboard `wl-copy` only → OSC 52 fallback in the TUI; `xdg-open` → `gtk4::UriLauncher`; GUI socket listener → per-connection thread with read timeout and size cap.
- [x] Stale default model IDs → `DEFAULT_*_MODEL` constants (Anthropic `claude-opus-5-5`).
- [x] `.desktop` file / icon → `dev.noor.HyprPilot(.Tui).desktop` + `assets/dev.noor.HyprPilot.svg` (installed, shipped in release tarballs); `rust-version = "1.92"` (highest dependency MSRV: gtk4/pango/soup3).
### Features
- [x] **Edit & Branch**: GUI Edit button + banner and TUI `:edit [N]` → `DaemonCmd::BranchFrom` / `HistoryDb::branch_conversation`. The original chat is never modified. Live-verified.
- [x] **TUI Layout Profiles**: `:layout save|load|delete <name>`, `:layout list` → `[layouts.<name>]` in `tui.toml`. Live-verified.
- [x] **Streaming Cancel Partial Save**: partial tokens are kept as the reply on Stop (no marker is stored, so nothing extra is sent back to the model).

## Next
- [x] **Daemon killed by a stale (pre-upgrade) GUI** → unforced `QuitDaemon` refused while the daemon is shared; spawned daemons reaped.
- [x] **Cross-platform port (`feat/cross-platform`)**: `src/platform/` abstraction layer (IPC, process, fs, clipboard, desktop), optional `gui` & `web-portal` Cargo features, `libadwaita v1_5` for Ubuntu 24.04, `scripts/build-deb.sh`, pure-Rust SHA-256 cross-platform updater, desktop-aware Settings/toggle, and 4-OS GitHub Actions CI/Release matrix (verified 4/4 green on Arch, Ubuntu 24.04, macOS Apple Silicon, and Windows x86_64).
- [x] **Ubuntu 22.04 TUI edition**: glibc-2.35 TUI/daemon/toggle build, `hyprpilot-tui` `.deb`, installer edition detection, and toggle falls back to the TUI.
- [ ] Optional: GUI on Ubuntu 22.04 (GTK 4.6 / libadwaita 1.1), via a compatibility layer or a Flatpak build that bundles a newer GNOME runtime.
- [x] Optional: TUI `:edit` picker UI (`Modal::EditPicker` when `:edit` is run without `N` on 2+ prompts); GUI branch indicator (`⑂`) in Recents.

# Active Tasks & Roadmap

## Current Status (`v0.19.0` released)
- [x] **Cycle 1–3 Fixes** committed (`5cc8e28`) across backend daemon, TUI, Markdown, and GTK4 GUI
- [x] **Maintainer Docs** verified (`./scripts/docs.sh check`)
- [x] **Live QA** verified (`--self-test`, live PTY `hyprpilot-tui`, multi-client `hyprpilotd` probe)
- [x] **`.ai/` Workspace**, `CHANGELOG.md`, versioning + `--version` flags, and GitHub Release pipeline
- [x] **Releases** `v0.2.0`, `v0.2.1` (full-code review fixes), `v0.3.0` (Recents redesign + recent-chat open fix), `v0.4.0` (chat window redesign + in-chat preview engine), `v0.4.1` (proportional column + doc sweep), `v0.5.0` (review backlog + edit & branch + layout presets), `v0.5.1` (stale GUI no longer kills a shared daemon), `v0.5.2` (GUI header logo, auto-open sidebar on start/fullscreen, welcome recent chats, hover tooltips, TUI `Ctrl+M` fix), `v0.6.0` (GUI keyboard shortcuts + Keyboard Shortcuts dialog), `v0.6.1` (narrow-window header breakpoint, `Ctrl+U` borrow panic, search focus, runtime app icon), `v0.7.0` (Sprint 1 Design Overhaul: CSS comment fix, 100% bundled icons, segmented switcher, decluttered Welcome/Header/Composer, TUI 1-row header + truecolor Markdown + `:edit` picker), `v0.8.0` (Sprint 2: Rename & Pin conversations across Daemon/GUI/TUI, editorial tables, real artifact titles, error Retry + streaming cursor, Settings delete confirm & Test button, individual Shortcuts keycaps, Web Portal nav state), `v0.9.0` (Sprint 3: compact 2-row TUI sidebar with Sky Focus active bar & `★`/`⑂` badges, curated TUI footer, time-of-day TUI greeting, `show_tips = false` default, Light-theme token alignment & `:focus-visible` rings), `v0.10.0` (Built-in GUI/TUI/CLI self-updater with SHA-256 verification + rich friendly `--help` across all 4 binaries), `v0.10.1` (Always-visible clickable version & update controls in GUI sidebar footer, GUI top bar, and TUI header bar), `v0.11.0` (Cross-platform port: Ubuntu/Debian `.deb`, macOS Apple Silicon GTK4 GUI + TUI, Windows x86_64 TUI + Daemon, `src/platform/` abstraction, pure-Rust SHA-256 updater, fast cached 4-OS CI & Release matrix), `v0.11.1` (Self-contained Windows x86_64 GTK4 GUI `hyprpilot.exe` + MSYS2 UCRT64 DLL/schema bundle), `v0.12.0` (Animated Linux/macOS/Windows installers with default keybindings + built-in Bug Reporter, sanitized diagnostics, GitHub issue status notifications, and automated triage pipeline), `v0.12.1` (Windows `install-windows.ps1` quoting fix + bug reporting & issue tracking without `gh` CLI — Fixes #1; rejected invalid #2), `v0.12.2` (Bundled `GETTING_STARTED.html`/`.txt` in all platform releases + in-app GUI & TUI `:guide` API key onboarding), `v0.13.0` (Cycle 1: First-run Welcome API key onboarding CTA + Claude/ChatGPT/Gemini GUI visual polish + workspace cleanup), `v0.14.0` (Cycle 2: File & image attachments via GUI `+` button & TUI `:attach` + native multimodal vision for OpenAI, Anthropic, and Gemini), `v0.15.0` (Cycle 3: Conversation export to `.md`/`.html`/`.json` and JSON import in GUI & TUI), `v0.16.0` (Cycle 4: Native package manager distribution — Arch AUR `PKGBUILD`, macOS Homebrew formula, Windows WinGet manifests, and automated SHA-256 generation in CI), `v0.17.0` (Embedded Microsoft Edge WebView2 on Windows for live HTML/SVG Preview panel, persistent Web Portals, inline HTML Open Live Preview / Open in Browser actions, and automatic `WebView2Loader.dll` bundling), `v0.18.0` (Windows GTK4 GUI startup runtime fix + interactive TUI `:keys` API key manager + dimmed unconfigured providers & color-coded model tiers — Fixes #4, Fixes #3), `v0.19.0` (System-Interactive Agent Mode with local/SSH tools, unified diffs, 3-tier safety policy, interactive Approval & SSH Password prompts in GUI & TUI, plus TUI `Ctrl+K` API Keys discoverability)
- [x] **2026-11-29 Known Issues Backlog — all items closed** (60/60 tests, zero compiler warnings; see `CHANGELOG.md` → `[0.5.0]`)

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
- [x] Optional: TUI `:edit` picker UI (`Modal::EditPicker` when `:edit` is run without `N` on 2+ prompts); GUI branch indicator (`⑂`) in Recents.
